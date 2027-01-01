// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::TempDir;

use super::browse::read_archive_dir;
use super::compress::create_archive_from_sources;
use super::errors::{
    ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS, ARCHIVE_ERROR_PASSWORD_REQUIRED,
    ARCHIVE_ERROR_RAR_NEEDS_PROGRAM, ARCHIVE_ERROR_UNSAFE_PATH, ARCHIVE_ERROR_WRONG_PASSWORD,
    ARCHIVE_JOB_CANCELLED,
};
use super::extract::{extract_archive, ExtractOptions, RootFolder, Selection};
use super::jobs::ProgressSink;
use super::listing::read_listing;
use super::session::{copy_entries_to_temp, remember_password};

const STORY: &str = "The quick brown fox jumps over the lazy dog.\n";

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/archive/fixtures")
        .join(name)
}

fn options<'a>(password: Option<&'a str>, sink: Option<&'a ProgressSink>) -> ExtractOptions<'a> {
    ExtractOptions {
        password: password.map(str::as_bytes),
        encoding: None,
        root_folder: RootFolder::Keep,
        keeps_times: true,
        selection: None,
        conflict_resolutions: None,
        sink,
    }
}

fn extract(archive: &Path, destination: &Path, password: Option<&str>) -> Result<(), String> {
    extract_archive(archive, destination, options(password, None))
}

/// Files with their content and folders with an empty one, by the path from `root`.
fn read_tree(root: &Path) -> HashMap<String, Vec<u8>> {
    walkdir::WalkDir::new(root)
        .min_depth(1)
        .into_iter()
        .map(|entry| {
            let entry = entry.unwrap();
            let name = entry.path().strip_prefix(root).unwrap();
            let content = if entry.file_type().is_dir() {
                Vec::new()
            } else {
                fs::read(entry.path()).unwrap()
            };
            (name.to_string_lossy().replace('\\', "/"), content)
        })
        .collect()
}

/// Folders and files of several kinds, including one that is bigger than any buffer.
fn write_sources(root: &Path) -> PathBuf {
    let source = root.join("project");
    fs::create_dir_all(source.join("empty folder")).unwrap();
    fs::create_dir_all(source.join("docs/ünïcode")).unwrap();
    fs::write(source.join("empty.txt"), b"").unwrap();
    fs::write(source.join("docs/ünïcode/ファイル.txt"), b"unicode").unwrap();
    let numbers: Vec<u8> = (0..300_000u32).flat_map(u32::to_le_bytes).collect();
    fs::write(source.join("numbers.bin"), numbers).unwrap();
    File::options()
        .write(true)
        .open(source.join("numbers.bin"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000))
        .unwrap();
    source
}

fn append_tar_file(builder: &mut tar::Builder<impl Write>, name: &str, content: &[u8]) {
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o644);
    // The crate refuses to write unsafe names, so they go in as bytes.
    header.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
    header.set_cksum();
    builder.append(&header, content).unwrap();
}

fn write_tar(path: &Path, files: &[(&str, &[u8])]) {
    let mut builder = tar::Builder::new(File::create(path).unwrap());
    for (name, content) in files {
        append_tar_file(&mut builder, name, content);
    }
    builder.finish().unwrap();
}

fn compress_with(codec: &str, content: &[u8]) -> Vec<u8> {
    match codec {
        "gz" => {
            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            encoder.write_all(content).unwrap();
            encoder.finish().unwrap()
        }
        "bz2" => {
            let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
            encoder.write_all(content).unwrap();
            encoder.finish().unwrap()
        }
        "xz" => {
            let mut encoder = xz2::write::XzEncoder::new(Vec::new(), 1);
            encoder.write_all(content).unwrap();
            encoder.finish().unwrap()
        }
        _ => zstd::stream::encode_all(content, 1).unwrap(),
    }
}

#[test]
fn created_archives_give_back_the_same_files() {
    let temp = TempDir::new().unwrap();
    let source = write_sources(temp.path());

    for name in ["out.zip", "out.7z", "out.tar.gz", "out.tgz"] {
        let archive = temp.path().join(name);
        let destination = temp.path().join(format!("from {name}"));
        create_archive_from_sources(std::slice::from_ref(&source), &archive, None).unwrap();
        extract(&archive, &destination, None).unwrap();

        assert_eq!(
            read_tree(&destination.join("project")),
            read_tree(&source),
            "{name}"
        );
        let modified = |root: &Path| {
            fs::metadata(root.join("numbers.bin"))
                .unwrap()
                .modified()
                .unwrap()
        };
        assert_eq!(
            modified(&destination.join("project")),
            modified(&source),
            "{name}"
        );
    }
}

#[test]
fn every_compression_of_a_tar_and_of_a_single_file_is_read() {
    let temp = TempDir::new().unwrap();
    let plain = temp.path().join("plain.tar");
    write_tar(&plain, &[("docs/story.txt", STORY.as_bytes())]);
    let tar = fs::read(&plain).unwrap();

    for codec in ["gz", "bz2", "xz", "zst"] {
        let archive = temp.path().join(format!("archive.tar.{codec}"));
        fs::write(&archive, compress_with(codec, &tar)).unwrap();
        let destination = temp.path().join(format!("tar {codec}"));
        extract(&archive, &destination, None).unwrap();
        assert_eq!(
            fs::read(destination.join("docs/story.txt")).unwrap(),
            STORY.as_bytes()
        );

        let file = temp.path().join(format!("story.txt.{codec}"));
        fs::write(&file, compress_with(codec, STORY.as_bytes())).unwrap();
        let destination = temp.path().join(format!("file {codec}"));
        extract(&file, &destination, None).unwrap();
        assert_eq!(
            fs::read(destination.join("story.txt")).unwrap(),
            STORY.as_bytes()
        );
    }
}

#[test]
fn seven_zip_archives_of_other_programs_are_read() {
    for (name, password) in [
        ("ppmd.7z", None),
        ("filter.7z", None),
        ("encrypted.7z", Some("secret")),
        ("encrypted-names.7z", Some("secret")),
    ] {
        let temp = TempDir::new().unwrap();
        extract(&fixture(name), temp.path(), password).unwrap();
        assert_eq!(
            fs::read_to_string(temp.path().join("docs/story.txt")).unwrap(),
            STORY.repeat(40),
            "{name}"
        );
        assert_eq!(
            fs::read_to_string(temp.path().join("hello.txt")).unwrap(),
            "hello from the archive\n",
            "{name}"
        );
    }
}

#[test]
fn passwords_are_checked_before_anything_stays_on_the_disk() {
    for name in ["encrypted.7z", "encrypted-names.7z"] {
        let temp = TempDir::new().unwrap();
        let destination = temp.path().join("out");
        for (password, error) in [
            (None, ARCHIVE_ERROR_PASSWORD_REQUIRED),
            (Some("wrong"), ARCHIVE_ERROR_WRONG_PASSWORD),
        ] {
            assert_eq!(
                extract(&fixture(name), &destination, password).unwrap_err(),
                error,
                "{name}"
            );
            assert!(!destination.exists(), "{name}");
        }
    }
}

#[test]
fn rar_archives_of_both_generations_are_read() {
    let temp = TempDir::new().unwrap();
    extract(&fixture("rar4.rar"), &temp.path().join("4"), None).unwrap();
    let text = "test text document\r\n";
    assert_eq!(
        read_tree(&temp.path().join("4")),
        HashMap::from([
            ("test.txt".to_string(), text.as_bytes().to_vec()),
            // The target of the link, not a link that could lead anywhere.
            ("testlink".to_string(), b"test.txt".to_vec()),
            ("testdir".to_string(), Vec::new()),
            ("testdir/test.txt".to_string(), text.as_bytes().to_vec()),
            ("testemptydir".to_string(), Vec::new()),
        ])
    );

    extract(&fixture("rar5-solid.rar"), &temp.path().join("5"), None).unwrap();
    let files = read_tree(&temp.path().join("5"));
    assert_eq!(files.len(), 4);
    assert!(files.values().all(|content| content.len() == 4096));

    extract(&fixture("rar5-hard-link.rar"), &temp.path().join("h"), None).unwrap();
    let files = read_tree(&temp.path().join("h"));
    assert_eq!(files["file.txt"].len(), 5);
    assert_eq!(files["file.txt"], files["hardlink.txt"]);
}

/// Needs 7-Zip or UnRAR, so without them it checks that the message says so.
#[test]
fn encrypted_rar_is_read_with_an_installed_program() {
    for name in ["rar4-encrypted.rar", "rar5-encrypted-names.rar"] {
        let temp = TempDir::new().unwrap();
        let destination = temp.path().join("out");
        assert_eq!(
            extract(&fixture(name), &destination, None).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert!(!destination.exists());

        match extract(&fixture(name), &destination, Some("password")) {
            Ok(()) => {
                assert_eq!(read_tree(&destination).len(), 4, "{name}");
                let other = temp.path().join("other");
                assert_eq!(
                    extract(&fixture(name), &other, Some("wrong")).unwrap_err(),
                    ARCHIVE_ERROR_WRONG_PASSWORD,
                    "{name}"
                );
                assert!(!other.exists());
            }
            Err(message) => assert_eq!(message, ARCHIVE_ERROR_RAR_NEEDS_PROGRAM, "{name}"),
        }
    }
}

#[test]
fn damaged_archives_fail_clearly_and_leave_nothing() {
    let temp = TempDir::new().unwrap();
    let source = write_sources(temp.path());
    for name in ["a.zip", "a.7z", "a.tar.gz"] {
        create_archive_from_sources(std::slice::from_ref(&source), &temp.path().join(name), None)
            .unwrap();
    }
    fs::copy(fixture("rar5-solid.rar"), temp.path().join("a.rar")).unwrap();

    for name in ["a.zip", "a.7z", "a.tar.gz", "a.rar"] {
        let content = fs::read(temp.path().join(name)).unwrap();
        let half = content.len() / 2;
        let mut flipped = content.clone();
        for byte in &mut flipped[half..half + 8] {
            *byte ^= 0x5A;
        }

        for (kind, damaged) in [
            ("cut", &content[..half]),
            ("flipped", &flipped[..]),
            ("noise", &[0x42; 5000][..]),
        ] {
            let archive = temp.path().join(format!("{kind}-{name}"));
            fs::write(&archive, damaged).unwrap();
            let destination = temp.path().join(format!("out-{kind}-{name}"));
            assert_eq!(
                extract(&archive, &destination, None),
                Err(ARCHIVE_ERROR_CORRUPTED.to_string()),
                "{kind} {name}"
            );
            assert!(!destination.exists(), "{kind} {name}");
        }
    }
}

/// What comes after the last file, a folder or a link, must not keep the checksum from being read.
#[test]
fn a_wrong_checksum_is_noticed_whatever_entry_is_last() {
    let temp = TempDir::new().unwrap();
    for last in ["file", "folder", "hard link"] {
        let mut builder = tar::Builder::new(Vec::new());
        append_tar_file(&mut builder, "story.txt", STORY.as_bytes());
        let mut header = tar::Header::new_gnu();
        header.set_size(0);
        header.set_mode(0o755);
        match last {
            "folder" => {
                header.set_entry_type(tar::EntryType::Directory);
                builder
                    .append_data(&mut header, "empty/", &b""[..])
                    .unwrap();
            }
            "hard link" => {
                header.set_entry_type(tar::EntryType::Link);
                builder
                    .append_link(&mut header, "same.txt", "story.txt")
                    .unwrap();
            }
            _ => {}
        }
        let mut content = compress_with("gz", &builder.into_inner().unwrap());
        let archive = temp.path().join(format!("{last}.tar.gz"));
        fs::write(&archive, &content).unwrap();
        extract(&archive, &temp.path().join(format!("good {last}")), None).unwrap();

        // A gzip file ends with the checksum and the size of the content, four bytes each.
        let checksum = content.len() - 8;
        content[checksum] ^= 0x5A;
        let damaged = temp.path().join(format!("damaged {last}.tar.gz"));
        fs::write(&damaged, &content).unwrap();
        let destination = temp.path().join(format!("out {last}"));
        assert_eq!(
            extract(&damaged, &destination, None),
            Err(ARCHIVE_ERROR_CORRUPTED.to_string()),
            "{last}"
        );
        assert!(!destination.exists(), "{last}");
    }
}

#[test]
fn names_that_lead_out_of_the_archive_are_refused() {
    let temp = TempDir::new().unwrap();
    for (index, name) in ["../out.txt", "a/../../out.txt"].iter().enumerate() {
        let archive = temp.path().join(format!("{index}.tar"));
        write_tar(&archive, &[("good.txt", b"1"), (name, b"2")]);
        let destination = temp.path().join("inside/of/folder");
        assert_eq!(
            extract(&archive, &destination, None).unwrap_err(),
            ARCHIVE_ERROR_UNSAFE_PATH
        );
        assert!(!temp.path().join("inside").exists());
    }

    let archive = temp.path().join("out.zip");
    let mut zip = zip::ZipWriter::new(File::create(&archive).unwrap());
    for name in ["good.txt", "a/../../out.txt"] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
    }
    zip.finish().unwrap();
    let destination = temp.path().join("inside/of/folder");
    assert_eq!(
        extract(&archive, &destination, None).unwrap_err(),
        ARCHIVE_ERROR_UNSAFE_PATH
    );
    assert!(!temp.path().join("inside").exists());

    // A path from the root of the drive goes into the destination, like with every other program.
    let archive = temp.path().join("absolute.tar");
    write_tar(&archive, &[("/etc/file.txt", b"1")]);
    extract(&archive, &temp.path().join("absolute"), None).unwrap();
    assert!(temp.path().join("absolute/etc/file.txt").is_file());
}

#[test]
fn a_link_in_a_tar_never_becomes_a_real_link() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("links.tar");
    let mut builder = tar::Builder::new(File::create(&archive).unwrap());
    let link = |builder: &mut tar::Builder<File>, kind, name: &str, target: &str| {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(0);
        header.set_mode(0o777);
        builder.append_link(&mut header, name, target).unwrap();
    };
    append_tar_file(&mut builder, "real.txt", b"content");
    link(&mut builder, tar::EntryType::Symlink, "way-out", "../..");
    link(&mut builder, tar::EntryType::Link, "same.txt", "real.txt");
    link(
        &mut builder,
        tar::EntryType::Link,
        "foreign.txt",
        "/etc/passwd",
    );
    builder.finish().unwrap();
    drop(builder);

    let destination = temp.path().join("out");
    extract(&archive, &destination, None).unwrap();
    assert!(!destination.join("way-out").is_symlink());
    assert_eq!(fs::read(destination.join("way-out")).unwrap(), b"../..");
    assert_eq!(fs::read(destination.join("same.txt")).unwrap(), b"content");
    assert_eq!(fs::read(destination.join("foreign.txt")).unwrap(), b"");
}

#[test]
fn the_last_of_several_files_with_one_name_wins() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("log.tar");
    write_tar(
        &archive,
        &[("log.txt", b"old"), ("other", b"-"), ("log.txt", b"new")],
    );
    extract(&archive, &temp.path().join("out"), None).unwrap();
    assert_eq!(fs::read(temp.path().join("out/log.txt")).unwrap(), b"new");
}

#[test]
fn a_huge_size_in_a_header_doesnt_take_memory_or_space() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("huge.tar");
    let mut header = tar::Header::new_gnu();
    header.set_path("big.bin").unwrap();
    header.set_size(1 << 60);
    header.set_mode(0o644);
    header.set_cksum();
    let mut content = header.as_bytes().to_vec();
    content.extend_from_slice(&[1; 1024]);
    fs::write(&archive, content).unwrap();

    let destination = temp.path().join("out");
    assert!(extract(&archive, &destination, None).is_err());
    assert!(!destination.exists());
}

#[test]
fn existing_files_and_a_cancelled_job_keep_the_destination_as_it_was() {
    let temp = TempDir::new().unwrap();
    let source = write_sources(temp.path());

    for name in ["a.zip", "a.7z", "a.tar.gz"] {
        let archive = temp.path().join(name);
        create_archive_from_sources(std::slice::from_ref(&source), &archive, None).unwrap();
        let destination = temp.path().join(format!("out-{name}"));
        fs::create_dir_all(destination.join("project")).unwrap();
        fs::write(destination.join("project/numbers.bin"), b"mine").unwrap();
        let before = read_tree(&destination);

        assert_eq!(
            extract(&archive, &destination, None).unwrap_err(),
            ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS,
            "{name}"
        );
        assert_eq!(read_tree(&destination), before, "{name}");

        let cancel = Arc::new(AtomicBool::new(false));
        let (sink, _progress) = ProgressSink::for_test(cancel.clone());
        cancel.store(true, Ordering::Relaxed);
        let cancelled = temp.path().join(format!("cancelled-{name}"));
        assert_eq!(
            extract_archive(&archive, &cancelled, options(None, Some(&sink))).unwrap_err(),
            ARCHIVE_JOB_CANCELLED,
            "{name}"
        );
        assert!(!cancelled.exists(), "{name}");
    }
}

#[test]
fn picked_entries_come_without_the_folders_around_them() {
    let temp = TempDir::new().unwrap();
    let source = write_sources(temp.path());

    for name in ["a.zip", "a.7z", "a.tar.gz"] {
        let archive = temp.path().join(name);
        create_archive_from_sources(std::slice::from_ref(&source), &archive, None).unwrap();
        let selection = Selection {
            base: PathBuf::from("project"),
            paths: HashSet::from([PathBuf::from("project/docs")]),
        };
        let destination = temp.path().join(format!("out-{name}"));
        extract_archive(
            &archive,
            &destination,
            ExtractOptions {
                selection: Some(&selection),
                ..options(None, None)
            },
        )
        .unwrap();
        assert_eq!(
            read_tree(&destination),
            HashMap::from([
                ("docs".to_string(), Vec::new()),
                ("docs/ünïcode".to_string(), Vec::new()),
                ("docs/ünïcode/ファイル.txt".to_string(), b"unicode".to_vec()),
            ]),
            "{name}"
        );
    }
}

#[test]
fn an_archive_is_shown_like_a_folder() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("site.tar");
    write_tar(
        &archive,
        &[
            ("index.html", b"12345"),
            ("img/a/one.png", b"123"),
            ("img/two.png", b"1234"),
            ("../evil.txt", b"1"),
        ],
    );

    let root = read_archive_dir(&archive, false).unwrap().unwrap();
    let names: Vec<_> = root
        .entries
        .iter()
        .map(|entry| (entry.name.as_str(), entry.is_dir, entry.size))
        .collect();
    assert_eq!(names, [("img", true, 7), ("index.html", false, 5)]);
    assert_eq!(root.archive.as_ref().unwrap().inner_path, "");

    let inner = read_archive_dir(&archive.join("img/a"), false)
        .unwrap()
        .unwrap();
    assert_eq!(inner.entries[0].name, "one.png");
    assert!(inner.entries[0].path.ends_with("site.tar/img/a/one.png"));
    assert_eq!(inner.archive.unwrap().inner_path, "img/a");

    assert!(read_archive_dir(&archive.join("missing"), false)
        .unwrap()
        .is_err());
    assert!(read_archive_dir(&temp.path().join("missing"), false).is_none());

    // The list is read again when the file changes.
    write_tar(&archive, &[("other.txt", b"a longer content"), ("x", b"")]);
    let changed = read_archive_dir(&archive, false).unwrap().unwrap();
    assert_eq!(changed.entries.len(), 2);
}

#[cfg(windows)]
#[test]
fn names_that_look_alike_are_all_listed() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("names.tar");
    write_tar(&archive, &[("c:d.txt", b"1"), ("c_d.txt", b"22")]);

    let contents = read_archive_dir(&archive, false).unwrap().unwrap();
    assert_eq!(contents.entries.len(), 2);
    let paths: Vec<_> = contents
        .entries
        .iter()
        .map(|entry| entry.path.clone())
        .collect();
    let copies = copy_entries_to_temp(&paths, false, None).unwrap();
    for (entry, copy) in contents.entries.iter().zip(&copies) {
        assert_eq!(fs::metadata(copy).unwrap().len(), entry.size);
        let _ = fs::remove_dir_all(Path::new(copy).parent().unwrap());
    }
}

#[test]
fn a_real_folder_with_the_name_of_an_archive_stays_a_folder() {
    let temp = TempDir::new().unwrap();
    let folder = temp.path().join("backup.zip");
    fs::create_dir(&folder).unwrap();
    assert!(read_archive_dir(&folder, false).is_none());
    assert!(read_archive_dir(&folder.join("missing"), false).is_none());
}

#[test]
fn a_file_from_an_archive_is_opened_as_a_read_only_copy() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("encrypted.7z");
    fs::copy(fixture("encrypted.7z"), &archive).unwrap();
    let entry = archive
        .join("docs/story.txt")
        .to_string_lossy()
        .into_owned();

    assert_eq!(
        copy_entries_to_temp(std::slice::from_ref(&entry), true, None).unwrap_err(),
        ARCHIVE_ERROR_PASSWORD_REQUIRED
    );
    remember_password(&archive, b"secret".to_vec());

    let copies = copy_entries_to_temp(std::slice::from_ref(&entry), true, None).unwrap();
    let copy = Path::new(&copies[0]);
    assert_eq!(copy.file_name().unwrap(), "story.txt");
    assert_eq!(fs::read_to_string(copy).unwrap(), STORY.repeat(40));
    assert!(fs::metadata(copy).unwrap().permissions().readonly());
    assert_eq!(copy_entries_to_temp(&[entry], true, None).unwrap(), copies);

    fs::remove_dir_all(copy.parent().unwrap()).unwrap();
}

fn assert_copies_keep_their_content(names: &[&str]) {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("names.tar");
    let files: Vec<_> = names.iter().map(|name| (*name, name.as_bytes())).collect();
    write_tar(&archive, &files);
    let entries: Vec<_> = names
        .iter()
        .map(|name| format!("{}/{name}", archive.to_string_lossy()))
        .collect();

    let copies = copy_entries_to_temp(&entries, false, None).unwrap();
    for (name, copy) in names.iter().zip(&copies) {
        assert_eq!(fs::read_to_string(copy).unwrap(), *name, "{copy}");
    }
    for copy in &copies {
        let _ = fs::remove_dir_all(Path::new(copy).parent().unwrap());
    }
}

#[test]
fn entries_with_equal_names_on_the_disk_are_copied_apart() {
    assert_copies_keep_their_content(&["Makefile", "makefile", "MAKEFILE", "other.txt"]);
}

#[cfg(windows)]
#[test]
fn entries_that_windows_gives_one_name_are_copied_apart() {
    assert_copies_keep_their_content(&["what?.txt", "what*.txt", "what_.txt", "10:30.txt"]);
}

#[test]
fn a_hundred_thousand_entries_are_listed_once() {
    let temp = TempDir::new().unwrap();
    let archive = temp.path().join("big.tar");
    let names: Vec<String> = (0..100_000)
        .map(|index| format!("folder-{}/file-{index}.txt", index % 100))
        .collect();
    let files: Vec<(&str, &[u8])> = names.iter().map(|name| (name.as_str(), &b""[..])).collect();
    write_tar(&archive, &files);

    let root = read_archive_dir(&archive, false).unwrap().unwrap();
    assert_eq!(root.entries.len(), 100);
    assert_eq!(root.entries[0].item_count, Some(1000));
    assert!(Arc::ptr_eq(
        &read_listing(&archive, None).unwrap(),
        &read_listing(&archive, None).unwrap()
    ));
}
