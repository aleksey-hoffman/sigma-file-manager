// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs::{self, File};
use std::io::Write;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::ptr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::Com::StructuredStorage::{IStorage, StgCreateDocfile};
use windows::Win32::System::Com::{
    IDataObject, IStream, DVASPECT_CONTENT, FORMATETC, STGC_DEFAULT, STGMEDIUM, STGM_CREATE,
    STGM_READWRITE, STGM_SHARE_EXCLUSIVE, STREAM_SEEK_SET, TYMED_HGLOBAL, TYMED_ISTORAGE,
    TYMED_ISTREAM,
};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::ReleaseStgMedium;
use windows::Win32::UI::Shell::{FD_ATTRIBUTES, FD_FILESIZE, FD_WRITESTIME, FILEDESCRIPTORW};

const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;
const STAGING_FOLDER_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);
const FILETIME_TICKS_AT_UNIX_EPOCH: u64 = 116_444_736_000_000_000;
const STREAM_BUFFER_SIZE: usize = 1024 * 1024;

#[derive(Debug, PartialEq)]
struct VirtualFile {
    descriptor_index: usize,
    relative_path: PathBuf,
    is_directory: bool,
    size: Option<u64>,
    modified: Option<SystemTime>,
}

pub(crate) fn data_format(format: u16, index: i32, tymed: u32) -> FORMATETC {
    FORMATETC {
        cfFormat: format,
        ptd: ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: index,
        tymed,
    }
}

fn file_descriptor_format() -> u16 {
    unsafe { RegisterClipboardFormatW(w!("FileGroupDescriptorW")) as u16 }
}

fn file_contents_format() -> u16 {
    unsafe { RegisterClipboardFormatW(w!("FileContents")) as u16 }
}

fn filetime_to_system_time(ticks: u64) -> Option<SystemTime> {
    let ticks_since_unix_epoch = ticks.checked_sub(FILETIME_TICKS_AT_UNIX_EPOCH)?;
    UNIX_EPOCH.checked_add(Duration::from_nanos(
        ticks_since_unix_epoch.checked_mul(100)?,
    ))
}

fn safe_relative_path(name: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();

    for component in name.split(['\\', '/']) {
        let trimmed = component.trim().trim_end_matches('.');

        if trimmed.is_empty() {
            continue;
        }

        let cleaned: String = trimmed
            .chars()
            .map(|character| {
                if character < ' ' || "<>:\"|?*".contains(character) {
                    '_'
                } else {
                    character
                }
            })
            .collect();

        path.push(cleaned);
    }

    if path.as_os_str().is_empty() {
        None
    } else {
        Some(path)
    }
}

fn parse_file_group_descriptor(bytes: &[u8]) -> Vec<VirtualFile> {
    let count_size = size_of::<u32>();
    let descriptor_size = size_of::<FILEDESCRIPTORW>();

    let Some(count_bytes) = bytes.get(..count_size) else {
        return Vec::new();
    };

    let declared_count = u32::from_le_bytes(count_bytes.try_into().unwrap_or_default()) as usize;
    let available_count = (bytes.len() - count_size) / descriptor_size;
    let mut files = Vec::new();

    for index in 0..declared_count.min(available_count) {
        let offset = count_size + index * descriptor_size;
        let descriptor =
            unsafe { ptr::read_unaligned(bytes[offset..].as_ptr() as *const FILEDESCRIPTORW) };

        let flags = descriptor.dwFlags;
        let attributes = descriptor.dwFileAttributes;
        let name_buffer = descriptor.cFileName;
        let name_length = name_buffer
            .iter()
            .position(|character| *character == 0)
            .unwrap_or(name_buffer.len());
        let name = String::from_utf16_lossy(&name_buffer[..name_length]);

        let Some(relative_path) = safe_relative_path(&name) else {
            continue;
        };

        let size = if flags & FD_FILESIZE.0 as u32 != 0 {
            Some(((descriptor.nFileSizeHigh as u64) << 32) | descriptor.nFileSizeLow as u64)
        } else {
            None
        };

        let modified = if flags & FD_WRITESTIME.0 as u32 != 0 {
            let write_time = descriptor.ftLastWriteTime;
            filetime_to_system_time(
                ((write_time.dwHighDateTime as u64) << 32) | write_time.dwLowDateTime as u64,
            )
        } else {
            None
        };

        files.push(VirtualFile {
            descriptor_index: index,
            relative_path,
            is_directory: flags & FD_ATTRIBUTES.0 as u32 != 0
                && attributes & FILE_ATTRIBUTE_DIRECTORY != 0,
            size,
            modified,
        });
    }

    files
}

unsafe fn read_hglobal_bytes(hglobal: HGLOBAL, size_limit: Option<u64>) -> Option<Vec<u8>> {
    let pointer = unsafe { GlobalLock(hglobal) };

    if pointer.is_null() {
        return None;
    }

    let global_size = unsafe { GlobalSize(hglobal) } as u64;
    let length = size_limit.map_or(global_size, |limit| limit.min(global_size)) as usize;
    let bytes = unsafe { std::slice::from_raw_parts(pointer as *const u8, length) }.to_vec();
    let _ = unsafe { GlobalUnlock(hglobal) };

    Some(bytes)
}

unsafe fn read_virtual_files(data_object: &IDataObject) -> Vec<VirtualFile> {
    let format = data_format(file_descriptor_format(), -1, TYMED_HGLOBAL.0 as u32);

    let Ok(mut medium) = (unsafe { data_object.GetData(&format) }) else {
        return Vec::new();
    };

    let bytes = unsafe { read_hglobal_bytes(medium.u.hGlobal, None) }.unwrap_or_default();
    unsafe { ReleaseStgMedium(&mut medium) };

    parse_file_group_descriptor(&bytes)
}

pub(crate) unsafe fn count_virtual_files(data_object: &IDataObject) -> usize {
    let mut top_level_file_count = 0;
    let mut top_level_folders = Vec::new();

    for file in unsafe { read_virtual_files(data_object) } {
        let mut components = file.relative_path.iter();
        let first_component = components.next().map(PathBuf::from);
        let is_nested = components.next().is_some();

        if !is_nested && !file.is_directory {
            top_level_file_count += 1;
        } else if !top_level_folders.contains(&first_component) {
            top_level_folders.push(first_component);
        }
    }

    top_level_file_count + top_level_folders.len()
}

fn write_stream(stream: &IStream, target: &Path) -> Result<(), String> {
    let _ = unsafe { stream.Seek(0, STREAM_SEEK_SET, None) };
    let mut file = File::create(target).map_err(|error| error.to_string())?;
    let mut buffer = vec![0u8; STREAM_BUFFER_SIZE];

    loop {
        let mut bytes_read = 0u32;
        unsafe {
            stream
                .Read(
                    buffer.as_mut_ptr() as *mut _,
                    buffer.len() as u32,
                    Some(&mut bytes_read),
                )
                .ok()
                .map_err(|error| error.to_string())?;
        }

        if bytes_read == 0 {
            return Ok(());
        }

        file.write_all(&buffer[..bytes_read as usize])
            .map_err(|error| error.to_string())?;
    }
}

fn write_storage(storage: &IStorage, target: &Path) -> Result<(), String> {
    let wide_target: Vec<u16> = target.as_os_str().encode_wide().chain([0]).collect();

    unsafe {
        let destination = StgCreateDocfile(
            PCWSTR(wide_target.as_ptr()),
            STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE,
            0,
        )
        .map_err(|error| error.to_string())?;

        storage
            .CopyTo(None, None, &destination)
            .map_err(|error| error.to_string())?;
        destination
            .Commit(STGC_DEFAULT.0 as u32)
            .map_err(|error| error.to_string())
    }
}

unsafe fn write_medium(medium: &STGMEDIUM, size: Option<u64>, target: &Path) -> Result<(), String> {
    if medium.tymed == TYMED_ISTREAM.0 as u32 {
        let stream = unsafe { medium.u.pstm.as_ref() }.ok_or("Empty stream")?;
        return write_stream(stream, target);
    }

    if medium.tymed == TYMED_ISTORAGE.0 as u32 {
        let storage = unsafe { medium.u.pstg.as_ref() }.ok_or("Empty storage")?;
        return write_storage(storage, target);
    }

    if medium.tymed == TYMED_HGLOBAL.0 as u32 {
        let bytes = unsafe { read_hglobal_bytes(medium.u.hGlobal, size) }
            .ok_or("Could not read file contents")?;
        return fs::write(target, bytes).map_err(|error| error.to_string());
    }

    Err(format!("Unsupported storage type: {}", medium.tymed))
}

unsafe fn write_file_contents(
    data_object: &IDataObject,
    file: &VirtualFile,
    target: &Path,
) -> Result<(), String> {
    let format = data_format(
        file_contents_format(),
        file.descriptor_index as i32,
        (TYMED_ISTREAM.0 | TYMED_ISTORAGE.0 | TYMED_HGLOBAL.0) as u32,
    );

    let mut medium = unsafe { data_object.GetData(&format) }.map_err(|error| error.to_string())?;
    let result = unsafe { write_medium(&medium, file.size, target) };
    unsafe { ReleaseStgMedium(&mut medium) };
    result?;

    if let Some(modified) = file.modified {
        if let Ok(written_file) = File::options().write(true).open(target) {
            let _ = written_file.set_modified(modified);
        }
    }

    Ok(())
}

fn staging_root() -> PathBuf {
    std::env::temp_dir()
        .join("sigma-file-manager")
        .join("dropped-files")
}

pub(crate) fn remove_stale_staging_folders() {
    let Ok(entries) = fs::read_dir(staging_root()) else {
        return;
    };

    for entry in entries.flatten() {
        let is_stale = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > STAGING_FOLDER_MAX_AGE);

        if is_stale {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn create_staging_folder() -> Result<PathBuf, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let folder = staging_root().join(format!("{}-{timestamp}", std::process::id()));
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    Ok(folder)
}

unsafe fn write_virtual_files(
    data_object: &IDataObject,
    files: &[VirtualFile],
    staging_folder: &Path,
) -> Result<Vec<String>, String> {
    let mut top_level_paths: Vec<PathBuf> = Vec::new();

    for file in files {
        let mut target = staging_folder.join(&file.relative_path);

        if file.is_directory {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }

            if target.exists() {
                target = crate::file_operations::unique_sibling_path(&target)?;
            }

            unsafe { write_file_contents(data_object, file, &target) }
                .map_err(|error| format!("{}: {error}", file.relative_path.display()))?;
        }

        let relative_target = target.strip_prefix(staging_folder).unwrap_or(&target);

        if let Some(Component::Normal(first_component)) = relative_target.components().next() {
            let top_level_path = staging_folder.join(first_component);

            if !top_level_paths.contains(&top_level_path) {
                top_level_paths.push(top_level_path);
            }
        }
    }

    Ok(top_level_paths
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect())
}

pub(crate) unsafe fn stage_virtual_files(data_object: &IDataObject) -> Result<Vec<String>, String> {
    let files = unsafe { read_virtual_files(data_object) };

    if files.is_empty() {
        return Ok(Vec::new());
    }

    let staging_folder = create_staging_folder()?;
    let result = unsafe { write_virtual_files(data_object, &files, &staging_folder) };

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging_folder);
    }

    result
}

fn staging_folder_of(path: &Path) -> Option<PathBuf> {
    let root = staging_root();
    let relative_path = path.strip_prefix(&root).ok()?;

    if relative_path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }

    let folder_name = relative_path.iter().next()?;
    Some(root.join(folder_name))
}

pub(crate) fn discard_staged_virtual_files(paths: &[String]) {
    let mut staging_folders: Vec<PathBuf> = Vec::new();

    for path in paths {
        if let Some(folder) = staging_folder_of(Path::new(path)) {
            if !staging_folders.contains(&folder) {
                staging_folders.push(folder);
            }
        }
    }

    for folder in staging_folders {
        let _ = fs::remove_dir_all(folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::ManuallyDrop;
    use windows::core::{implement, HRESULT};
    use windows::Win32::Foundation::{BOOL, DV_E_FORMATETC, E_NOTIMPL};
    use windows::Win32::System::Com::{
        IAdviseSink, IDataObject_Impl, IEnumFORMATETC, IEnumSTATDATA, STGMEDIUM_0,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GMEM_MOVEABLE};
    use windows::Win32::UI::Shell::SHCreateMemStream;

    enum TestContents {
        Stream(Vec<u8>),
        Global(Vec<u8>),
    }

    #[implement(IDataObject)]
    struct TestDataObject {
        descriptor: Vec<u8>,
        contents: Vec<Option<TestContents>>,
    }

    fn global_medium(bytes: &[u8]) -> windows::core::Result<STGMEDIUM> {
        unsafe {
            let hglobal = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1))?;
            let pointer = GlobalLock(hglobal);
            ptr::copy_nonoverlapping(bytes.as_ptr(), pointer as *mut u8, bytes.len());
            let _ = GlobalUnlock(hglobal);

            Ok(STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 { hGlobal: hglobal },
                pUnkForRelease: ManuallyDrop::new(None),
            })
        }
    }

    #[allow(non_snake_case)]
    impl IDataObject_Impl for TestDataObject_Impl {
        fn GetData(&self, format: *const FORMATETC) -> windows::core::Result<STGMEDIUM> {
            let format = unsafe { &*format };

            if format.cfFormat == file_descriptor_format() {
                return global_medium(&self.descriptor);
            }

            if format.cfFormat != file_contents_format() {
                return Err(DV_E_FORMATETC.into());
            }

            match self
                .contents
                .get(format.lindex as usize)
                .and_then(Option::as_ref)
            {
                Some(TestContents::Stream(bytes)) => Ok(STGMEDIUM {
                    tymed: TYMED_ISTREAM.0 as u32,
                    u: STGMEDIUM_0 {
                        pstm: ManuallyDrop::new(unsafe { SHCreateMemStream(Some(bytes)) }),
                    },
                    pUnkForRelease: ManuallyDrop::new(None),
                }),
                Some(TestContents::Global(bytes)) => global_medium(bytes),
                None => Err(DV_E_FORMATETC.into()),
            }
        }

        fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> windows::core::Result<()> {
            Err(E_NOTIMPL.into())
        }

        fn QueryGetData(&self, _: *const FORMATETC) -> HRESULT {
            E_NOTIMPL
        }

        fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, _: *mut FORMATETC) -> HRESULT {
            E_NOTIMPL
        }

        fn SetData(
            &self,
            _: *const FORMATETC,
            _: *const STGMEDIUM,
            _: BOOL,
        ) -> windows::core::Result<()> {
            Err(E_NOTIMPL.into())
        }

        fn EnumFormatEtc(&self, _: u32) -> windows::core::Result<IEnumFORMATETC> {
            Err(E_NOTIMPL.into())
        }

        fn DAdvise(
            &self,
            _: *const FORMATETC,
            _: u32,
            _: Option<&IAdviseSink>,
        ) -> windows::core::Result<u32> {
            Err(E_NOTIMPL.into())
        }

        fn DUnadvise(&self, _: u32) -> windows::core::Result<()> {
            Err(E_NOTIMPL.into())
        }

        fn EnumDAdvise(&self) -> windows::core::Result<IEnumSTATDATA> {
            Err(E_NOTIMPL.into())
        }
    }

    #[test]
    fn stages_stream_and_memory_contents_from_a_data_object() {
        let large_pdf: Vec<u8> = (0..STREAM_BUFFER_SIZE * 2 + 123)
            .map(|index| (index % 251) as u8)
            .collect();
        let first_image = b"first image".to_vec();
        let second_image = b"second image".to_vec();
        let drawing = b"drawing".to_vec();
        let mut global_with_padding = drawing.clone();
        global_with_padding.extend_from_slice(&[0; 16]);

        let data_object: IDataObject = TestDataObject {
            descriptor: descriptor_bytes(
                5,
                &[
                    descriptor("report.pdf", 0, 0, 0),
                    descriptor("image001.png", 0, 0, 0),
                    descriptor("image001.png", 0, 0, 0),
                    descriptor(
                        "Drawings",
                        FD_ATTRIBUTES.0 as u32,
                        FILE_ATTRIBUTE_DIRECTORY,
                        0,
                    ),
                    descriptor(
                        "Drawings\\plan.dwg",
                        FD_FILESIZE.0 as u32,
                        0,
                        drawing.len() as u64,
                    ),
                ],
            ),
            contents: vec![
                Some(TestContents::Stream(large_pdf.clone())),
                Some(TestContents::Global(first_image.clone())),
                Some(TestContents::Stream(second_image.clone())),
                None,
                Some(TestContents::Global(global_with_padding)),
            ],
        }
        .into();

        assert_eq!(unsafe { count_virtual_files(&data_object) }, 4);

        let staged_paths = unsafe { stage_virtual_files(&data_object) }.unwrap();
        let staging_folder = Path::new(&staged_paths[0]).parent().unwrap().to_path_buf();
        let names: Vec<String> = staged_paths
            .iter()
            .map(|path| {
                Path::new(path)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();

        assert_eq!(
            names,
            ["report.pdf", "image001.png", "image001 (1).png", "Drawings"]
        );
        assert_eq!(
            fs::read(staging_folder.join("report.pdf")).unwrap(),
            large_pdf
        );
        assert_eq!(
            fs::read(staging_folder.join("image001.png")).unwrap(),
            first_image
        );
        assert_eq!(
            fs::read(staging_folder.join("image001 (1).png")).unwrap(),
            second_image
        );
        assert_eq!(
            fs::read(staging_folder.join("Drawings").join("plan.dwg")).unwrap(),
            drawing
        );

        fs::remove_dir_all(staging_folder).unwrap();
    }

    #[test]
    fn reads_each_file_by_its_descriptor_index_after_skipping_unusable_names() {
        let data_object: IDataObject = TestDataObject {
            descriptor: descriptor_bytes(
                3,
                &[
                    descriptor("...", 0, 0, 0),
                    descriptor("first.pdf", 0, 0, 0),
                    descriptor("second.pdf", 0, 0, 0),
                ],
            ),
            contents: vec![
                Some(TestContents::Stream(b"unusable".to_vec())),
                Some(TestContents::Stream(b"first".to_vec())),
                Some(TestContents::Global(b"second".to_vec())),
            ],
        }
        .into();

        let staged_paths = unsafe { stage_virtual_files(&data_object) }.unwrap();
        let staging_folder = Path::new(&staged_paths[0]).parent().unwrap().to_path_buf();

        assert_eq!(staged_paths.len(), 2);
        assert_eq!(
            fs::read(staging_folder.join("first.pdf")).unwrap(),
            b"first"
        );
        assert_eq!(
            fs::read(staging_folder.join("second.pdf")).unwrap(),
            b"second"
        );

        discard_staged_virtual_files(&staged_paths);

        assert!(!staging_folder.exists());
    }

    #[test]
    fn discards_only_folders_inside_the_staging_root() {
        let outside_folder =
            std::env::temp_dir().join(format!("sfm-virtual-files-outside-{}", std::process::id()));
        fs::create_dir_all(&outside_folder).unwrap();

        discard_staged_virtual_files(&[
            outside_folder.to_string_lossy().to_string(),
            staging_root()
                .join("..")
                .join("..")
                .join(outside_folder.file_name().unwrap())
                .to_string_lossy()
                .to_string(),
            staging_root().to_string_lossy().to_string(),
        ]);

        assert!(outside_folder.exists());
        fs::remove_dir_all(outside_folder).unwrap();
    }

    #[test]
    fn removes_the_staging_folder_when_a_file_cannot_be_read() {
        let written_name = format!("cleanup-check-{}.pdf", std::process::id());
        let data_object: IDataObject = TestDataObject {
            descriptor: descriptor_bytes(
                2,
                &[
                    descriptor(&written_name, 0, 0, 0),
                    descriptor("missing.pdf", 0, 0, 0),
                ],
            ),
            contents: vec![Some(TestContents::Stream(b"report".to_vec())), None],
        }
        .into();

        let error = unsafe { stage_virtual_files(&data_object) }.unwrap_err();

        let leftover_files: Vec<PathBuf> = fs::read_dir(staging_root())
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.path().join(&written_name))
                    .filter(|path| path.exists())
                    .collect()
            })
            .unwrap_or_default();

        assert!(error.contains("missing.pdf"));
        assert!(leftover_files.is_empty());
    }

    fn descriptor(name: &str, flags: u32, attributes: u32, size: u64) -> FILEDESCRIPTORW {
        let mut descriptor = FILEDESCRIPTORW::default();
        let mut name_buffer = [0u16; 260];

        for (index, character) in name.encode_utf16().enumerate() {
            name_buffer[index] = character;
        }

        descriptor.cFileName = name_buffer;
        descriptor.dwFlags = flags;
        descriptor.dwFileAttributes = attributes;
        descriptor.nFileSizeHigh = (size >> 32) as u32;
        descriptor.nFileSizeLow = size as u32;
        descriptor
    }

    fn descriptor_bytes(declared_count: u32, descriptors: &[FILEDESCRIPTORW]) -> Vec<u8> {
        let mut bytes = declared_count.to_le_bytes().to_vec();

        for descriptor in descriptors {
            let descriptor_slice = unsafe {
                std::slice::from_raw_parts(
                    descriptor as *const FILEDESCRIPTORW as *const u8,
                    size_of::<FILEDESCRIPTORW>(),
                )
            };
            bytes.extend_from_slice(descriptor_slice);
        }

        bytes
    }

    #[test]
    fn parses_names_sizes_and_folders() {
        let bytes = descriptor_bytes(
            2,
            &[
                descriptor(
                    "Attachments",
                    FD_ATTRIBUTES.0 as u32,
                    FILE_ATTRIBUTE_DIRECTORY,
                    0,
                ),
                descriptor(
                    "Attachments\\report.pdf",
                    FD_FILESIZE.0 as u32,
                    0,
                    5_000_000_000,
                ),
            ],
        );

        let files = parse_file_group_descriptor(&bytes);

        assert_eq!(files.len(), 2);
        assert!(files[0].is_directory);
        assert_eq!(files[0].size, None);
        assert!(!files[1].is_directory);
        assert_eq!(
            files[1].relative_path,
            PathBuf::from("Attachments").join("report.pdf")
        );
        assert_eq!(files[1].size, Some(5_000_000_000));
    }

    #[test]
    fn ignores_a_count_larger_than_the_data() {
        let bytes = descriptor_bytes(50, &[descriptor("report.pdf", 0, 0, 0)]);

        assert_eq!(parse_file_group_descriptor(&bytes).len(), 1);
        assert!(parse_file_group_descriptor(&[1, 0]).is_empty());
    }

    #[test]
    fn keeps_names_inside_the_staging_folder() {
        assert_eq!(
            safe_relative_path("..\\..\\Windows\\evil.dll"),
            Some(PathBuf::from("Windows").join("evil.dll"))
        );
        assert_eq!(
            safe_relative_path("C:\\Users\\report.pdf"),
            Some(PathBuf::from("C_").join("Users").join("report.pdf"))
        );
        assert_eq!(
            safe_relative_path("Re: invoice?.pdf"),
            Some(PathBuf::from("Re_ invoice_.pdf"))
        );
        assert_eq!(safe_relative_path("..."), None);
    }

    #[test]
    fn converts_write_time() {
        assert_eq!(
            filetime_to_system_time(FILETIME_TICKS_AT_UNIX_EPOCH + 10_000_000),
            Some(UNIX_EPOCH + Duration::from_secs(1))
        );
        assert_eq!(filetime_to_system_time(0), None);
    }
}
