// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use crate::extensions::HTTP_USER_AGENT;
use crate::utils::unique_path_with_index;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const READ_TIMEOUT: Duration = Duration::from_secs(20);
const MEDIA_HEADER_LENGTH: u64 = 32;
const MEDIA_EXTENSIONS: [&str; 11] = [
    "jpg", "jpeg", "png", "gif", "webp", "mp4", "webm", "ogg", "mov", "avi", "mkv",
];
const NOT_MEDIA_ERROR: &str = "The downloaded file is not a supported image or video";

fn verify_file_readable(path: &Path) -> bool {
    fs::File::open(path)
        .and_then(|mut file| {
            let mut buf = [0u8; 1];
            file.read_exact(&mut buf)
        })
        .is_ok()
}

async fn wait_until_file_readable(path: &Path) -> Result<(), String> {
    for _ in 0..50 {
        if verify_file_readable(path) {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    Err(format!(
        "File not readable after retries: {}",
        path.display()
    ))
}

fn http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();

    CLIENT
        .get_or_init(|| {
            // No total timeout: a large video on a slow connection is fine as long as data keeps coming.
            reqwest::Client::builder()
                .user_agent(HTTP_USER_AGENT)
                .connect_timeout(CONNECT_TIMEOUT)
                .read_timeout(READ_TIMEOUT)
                .build()
                .map_err(|error| format!("Failed to create HTTP client: {}", error))
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn detect_media_extension(header: &[u8]) -> Option<&'static str> {
    if let Ok(format) = image::guess_format(header) {
        return match format {
            image::ImageFormat::Jpeg => Some("jpg"),
            image::ImageFormat::Png => Some("png"),
            image::ImageFormat::Gif => Some("gif"),
            image::ImageFormat::WebP => Some("webp"),
            _ => None,
        };
    }

    if header.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Some("webm");
    }

    if header.starts_with(b"OggS") {
        return Some("ogg");
    }

    if header.starts_with(b"RIFF") && header.get(8..12) == Some(b"AVI ".as_slice()) {
        return Some("avi");
    }

    match header.get(4..8)? {
        b"ftyp" => match header.get(8..12)? {
            b"avif" | b"avis" | b"heic" | b"heix" | b"mif1" | b"msf1" => None,
            b"qt  " => Some("mov"),
            _ => Some("mp4"),
        },
        b"moov" | b"mdat" | b"wide" => Some("mov"),
        _ => None,
    }
}

fn detect_file_media_extension(path: &Path) -> Option<&'static str> {
    let mut header = Vec::with_capacity(MEDIA_HEADER_LENGTH as usize);
    fs::File::open(path)
        .ok()?
        .take(MEDIA_HEADER_LENGTH)
        .read_to_end(&mut header)
        .ok()?;
    detect_media_extension(&header)
}

fn with_media_extension(filename: &str, detected_extension: &str) -> String {
    let path = Path::new(filename);
    let is_supported = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            MEDIA_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        });

    if is_supported {
        filename.to_string()
    } else {
        path.with_extension(detected_extension)
            .to_string_lossy()
            .to_string()
    }
}

fn have_same_content(left: &Path, right: &Path) -> bool {
    let same_size = match (fs::metadata(left), fs::metadata(right)) {
        (Ok(left), Ok(right)) => left.len() == right.len(),
        _ => false,
    };

    same_size && matches!((fs::read(left), fs::read(right)), (Ok(left), Ok(right)) if left == right)
}

/// Downloads next to the destination, so an interrupted download never leaves a partial file
/// under the final name.
async fn download_to_temporary_file(
    url: &str,
    directory: &Path,
) -> Result<tempfile::NamedTempFile, String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("URL must be http or https".to_string());
    }

    fs::create_dir_all(directory)
        .map_err(|error| format!("Failed to create directory: {}", error))?;

    let mut response = http_client()?
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Failed to download: {}", error))?;

    if !response.status().is_success() {
        return Err(format!(
            "Download failed with status: {}",
            response.status()
        ));
    }

    let mut file = tempfile::Builder::new()
        .suffix(".part")
        .tempfile_in(directory)
        .map_err(|error| format!("Failed to create file: {}", error))?;

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Failed to read response: {}", error))?
    {
        file.write_all(&chunk)
            .map_err(|error| format!("Failed to write file: {}", error))?;
    }

    file.flush()
        .map_err(|error| format!("Failed to write file: {}", error))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Some network and FUSE mounts reject this, but the file is complete either way.
        let _ = file
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o644));
    }

    Ok(file)
}

async fn finish_download(
    file: tempfile::NamedTempFile,
    destination: &Path,
) -> Result<String, String> {
    file.persist(destination)
        .map_err(|error| format!("Failed to save file: {}", error))?;
    wait_until_file_readable(destination).await?;
    Ok(destination.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn list_cached_backgrounds(cache_dir: String) -> Vec<String> {
    let Ok(entries) = fs::read_dir(&cache_dir) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| detect_file_media_extension(path).is_some())
        .map(|path| path.to_string_lossy().to_string())
        .collect()
}

#[tauri::command]
pub async fn resolve_background_source_to_cache(
    url: String,
    cache_dir: String,
    filename: String,
    replace_existing: bool,
) -> Result<String, String> {
    let directory = Path::new(&cache_dir);
    let destination = directory.join(&filename);

    if !replace_existing && detect_file_media_extension(&destination).is_some() {
        return Ok(destination.to_string_lossy().to_string());
    }

    let file = download_to_temporary_file(&url, directory).await?;

    if detect_file_media_extension(file.path()).is_none() {
        return Err(NOT_MEDIA_ERROR.to_string());
    }

    match finish_download(file, &destination).await {
        // Another window may have saved the same file first and be showing it already.
        Err(_) if !replace_existing && detect_file_media_extension(&destination).is_some() => {
            Ok(destination.to_string_lossy().to_string())
        }
        result => result,
    }
}

#[tauri::command]
pub async fn download_custom_background(
    url: String,
    destination_dir: String,
    filename: String,
) -> Result<String, String> {
    let directory = Path::new(&destination_dir);
    let file = download_to_temporary_file(&url, directory).await?;
    let extension =
        detect_file_media_extension(file.path()).ok_or_else(|| NOT_MEDIA_ERROR.to_string())?;
    let destination = directory.join(with_media_extension(&filename, extension));

    if have_same_content(file.path(), &destination) {
        return Ok(destination.to_string_lossy().to_string());
    }

    let destination = unique_path_with_index(&destination, 1, "file", None, None);
    finish_download(file, &destination).await
}

#[tauri::command]
pub async fn download_url_to_path(url: String, dest_path: String) -> Result<String, String> {
    let destination = Path::new(&dest_path);
    let directory = destination
        .parent()
        .ok_or_else(|| "Invalid destination path".to_string())?;

    if destination.exists() {
        return Ok(dest_path);
    }

    let file = download_to_temporary_file(&url, directory).await?;
    finish_download(file, destination).await
}

#[tauri::command]
pub async fn copy_files_to_backgrounds(
    source_paths: Vec<String>,
    destination_path: String,
) -> Result<Vec<String>, String> {
    let destination = Path::new(&destination_path);

    if !destination.exists() {
        fs::create_dir_all(destination)
            .map_err(|error| format!("Failed to create directory: {}", error))?;
    }

    if !destination.is_dir() {
        return Err("Destination is not a directory".to_string());
    }

    let mut copied_paths: Vec<String> = Vec::new();

    for source_path_str in &source_paths {
        let source = Path::new(source_path_str);

        if !source.exists() || !source.is_file() {
            continue;
        }

        let file_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| "Invalid source path".to_string())?;

        let unique_dest =
            unique_path_with_index(&destination.join(file_name), 1, "file", None, None);

        fs::copy(source, &unique_dest).map_err(|error| format!("Failed to copy: {}", error))?;

        wait_until_file_readable(&unique_dest).await?;
        copied_paths.push(unique_dest.to_string_lossy().to_string());
    }

    Ok(copied_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0, 1];

    fn serve(status: &str, declared_length: usize, body: &[u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let mut response = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {declared_length}\r\nConnection: close\r\n\r\n"
        )
        .into_bytes();
        response.extend_from_slice(body);
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut request = [0_u8; 4096];
                let _ = stream.read(&mut request);
                let _ = stream.write_all(&response);
            }
        });
        format!("http://{address}/image.jpg")
    }

    fn file_names(directory: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(directory)
            .expect("read dir")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }

    async fn resolve(url: String, directory: &Path) -> Result<String, String> {
        resolve_background_source_to_cache(
            url,
            directory.to_string_lossy().to_string(),
            "image.jpg".to_string(),
            false,
        )
        .await
    }

    async fn add_custom(url: String, directory: &Path, filename: &str) -> Result<String, String> {
        download_custom_background(
            url,
            directory.to_string_lossy().to_string(),
            filename.to_string(),
        )
        .await
    }

    #[tokio::test]
    async fn failed_downloads_leave_nothing_in_the_cache() {
        let directory = tempfile::tempdir().expect("tempdir");
        let error_page = b"<!doctype html><title>Sign in</title>";

        for url in [
            serve("404 Not Found", JPEG.len(), JPEG),
            serve("200 OK", error_page.len(), error_page),
            serve("200 OK", JPEG.len() + 100, JPEG),
        ] {
            assert!(resolve(url, directory.path()).await.is_err());
            assert!(file_names(directory.path()).is_empty());
        }
    }

    #[tokio::test]
    async fn cached_background_is_used_without_the_network() {
        let directory = tempfile::tempdir().expect("tempdir");
        fs::write(directory.path().join("image.jpg"), JPEG).expect("write");

        let result = resolve("http://127.0.0.1:1/image.jpg".to_string(), directory.path()).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn unusable_cached_file_is_downloaded_again() {
        let directory = tempfile::tempdir().expect("tempdir");
        let cached = directory.path().join("image.jpg");
        fs::write(&cached, b"<html>").expect("write");
        let cache_dir = directory.path().to_string_lossy().to_string();
        assert!(list_cached_backgrounds(cache_dir).await.is_empty());

        resolve(serve("200 OK", JPEG.len(), JPEG), directory.path())
            .await
            .expect("download");

        assert_eq!(fs::read(&cached).expect("read"), JPEG);
    }

    #[tokio::test]
    async fn broken_cached_background_is_replaced_only_by_a_complete_download() {
        let directory = tempfile::tempdir().expect("tempdir");
        let cached = directory.path().join("image.jpg");
        let truncated = &JPEG[..10];
        fs::write(&cached, truncated).expect("write");

        let replace = |url: String| {
            resolve_background_source_to_cache(
                url,
                directory.path().to_string_lossy().to_string(),
                "image.jpg".to_string(),
                true,
            )
        };

        assert!(replace(serve("404 Not Found", JPEG.len(), JPEG))
            .await
            .is_err());
        assert_eq!(fs::read(&cached).expect("read"), truncated);

        replace(serve("200 OK", JPEG.len(), JPEG))
            .await
            .expect("download");
        assert_eq!(fs::read(&cached).expect("read"), JPEG);
        assert_eq!(file_names(directory.path()), ["image.jpg"]);
    }

    #[tokio::test]
    async fn custom_background_keeps_other_files_with_the_same_name() {
        let directory = tempfile::tempdir().expect("tempdir");
        let mut other = JPEG.to_vec();
        other.push(1);

        for body in [JPEG, other.as_slice(), JPEG] {
            add_custom(
                serve("200 OK", body.len(), body),
                directory.path(),
                "image.jpg",
            )
            .await
            .expect("download");
        }

        assert_eq!(file_names(directory.path()), ["image (1).jpg", "image.jpg"]);
    }

    #[tokio::test]
    async fn custom_background_gets_an_extension_the_app_can_list() {
        let directory = tempfile::tempdir().expect("tempdir");

        add_custom(
            serve("200 OK", JPEG.len(), JPEG),
            directory.path(),
            "photo.php",
        )
        .await
        .expect("download");

        assert_eq!(file_names(directory.path()), ["photo.jpg"]);
    }

    #[test]
    fn detects_video_containers_and_rejects_unsupported_images() {
        assert_eq!(detect_media_extension(b"\0\0\0\x20ftypisom"), Some("mp4"));
        assert_eq!(detect_media_extension(b"\0\0\0\x14ftypqt  "), Some("mov"));
        assert_eq!(
            detect_media_extension(&[0x1A, 0x45, 0xDF, 0xA3, 1]),
            Some("webm")
        );
        assert_eq!(detect_media_extension(b"RIFF\0\0\0\0AVI LIST"), Some("avi"));
        assert_eq!(detect_media_extension(b"\0\0\0\x20ftypavif"), None);
        assert_eq!(detect_media_extension(b"<html>"), None);
        assert_eq!(detect_media_extension(b""), None);
    }
}
