// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs;
use std::io::{Read, Write};
#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::StreamExt;
use semver::Version;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tauri::{ipc::Channel, State};
use tokio::sync::Mutex;

const GITHUB_RELEASES_API_URL: &str =
    "https://api.github.com/repos/aleksey-hoffman/sigma-file-manager/releases?per_page=100";
const RELEASES_URL: &str = "https://github.com/aleksey-hoffman/sigma-file-manager/releases";
const MAX_INSTALLER_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;
const MAX_RELEASE_REDIRECTS: usize = 10;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    latest_version: String,
    release_url: String,
    installer_file_name: String,
    downloaded_file_name: Option<String>,
}

// Only the native release check can select an installer. The webview never supplies
// a URL, a destination path or the expected hash.
#[derive(Default)]
pub struct Updater(Mutex<Option<Installer>>);

#[derive(Clone, Debug)]
struct Installer {
    version: Version,
    tag: String,
    name: String,
    size: u64,
    digest: String,
    downloaded: Option<PathBuf>,
}

impl Installer {
    fn info(&self) -> UpdateInfo {
        UpdateInfo {
            latest_version: self.version.to_string(),
            release_url: format!("{RELEASES_URL}/tag/{}", self.tag),
            installer_file_name: self.name.clone(),
            downloaded_file_name: self
                .downloaded
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned()),
        }
    }

    fn matches_file(&self, path: &Path) -> bool {
        let Ok(metadata) = path.symlink_metadata() else {
            return false;
        };
        if !metadata.is_file() || metadata.len() != self.size {
            return false;
        }
        #[cfg(target_os = "linux")]
        if metadata.permissions().mode() & 0o111 == 0 {
            return false;
        }
        let Ok(file) = fs::File::open(path) else {
            return false;
        };
        let mut hash = Sha256::new();
        let mut reader = file.take(self.size + 1);
        let mut buffer = [0; 64 * 1024];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => return sha256_digest(hash) == self.digest,
                Ok(n) => hash.update(&buffer[..n]),
                Err(_) => return false,
            }
        }
    }

    // A missing or unusable download folder must not hide a release.
    fn with_existing_download(mut self, directory: Option<&Path>) -> Self {
        if let Some(directory) = directory {
            if let Ok((path, true)) = self.destination(directory) {
                self.downloaded = Some(path);
            }
        }
        self
    }

    // Never overwrite an unrelated file in Downloads or beside a portable app.
    fn destination(&self, directory: &Path) -> Result<(PathBuf, bool), String> {
        let (stem, extension) = self
            .name
            .rsplit_once('.')
            .ok_or("Missing installer extension")?;
        for index in 1..=1000 {
            let path = if index == 1 {
                directory.join(&self.name)
            } else {
                directory.join(format!("{stem} ({index}).{extension}"))
            };
            if !crate::utils::path_entry_exists(&path) {
                return Ok((path, false));
            }
            if self.matches_file(&path) {
                return Ok((path, true));
            }
        }
        Err("Could not find a free installer file name".into())
    }
}

fn sha256_digest(hash: Sha256) -> String {
    let hex: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("sha256:{hex}")
}

fn installer_suffix(os: &str, arch: &str, portable: bool, chromium: bool) -> Option<&'static str> {
    match os {
        "windows" if portable => Some("-windows-portable.zip"),
        "windows" => Some("-windows-setup.exe"),
        "linux" if chromium => Some("-linux.chromium-x86_64.AppImage"),
        "linux" => Some("-linux.AppImage"),
        "macos" if arch == "aarch64" => Some("-macos-aarch64.dmg"),
        "macos" if arch == "x86_64" => Some("-macos-x86_64.dmg"),
        _ => None,
    }
}

fn pick_upgrade(body: &str, current: &Version, suffix: &str) -> Result<Option<Installer>, String> {
    let releases: Vec<Value> = serde_json::from_str(body)
        .map_err(|error| format!("Invalid GitHub releases feed: {error}"))?;
    let Some((version, tag, asset)) = releases
        .iter()
        .filter_map(|release| {
            if release.get("draft")?.as_bool()? {
                return None;
            }
            let tag = release.get("tag_name")?.as_str()?;
            let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
            if !version.cmp_precedence(current).is_gt() {
                return None;
            }
            let name = format!("Sigma-File-Manager-{version}{suffix}");
            let asset = release
                .get("assets")?
                .as_array()?
                .iter()
                .find(|asset| asset["name"] == name)?;
            Some((version, tag, asset))
        })
        .max_by(|a, b| a.0.cmp_precedence(&b.0))
    else {
        return Ok(None);
    };

    let size = asset["size"]
        .as_u64()
        .filter(|size| (1..=MAX_INSTALLER_DOWNLOAD_BYTES).contains(size))
        .ok_or("Invalid installer size")?;
    let digest = asset["digest"]
        .as_str()
        .filter(|digest| {
            digest.strip_prefix("sha256:").is_some_and(|hex| {
                hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        })
        .ok_or("Missing or invalid installer checksum")?;
    Ok(Some(Installer {
        name: format!("Sigma-File-Manager-{version}{suffix}"),
        tag: tag.to_string(),
        version,
        size,
        digest: digest.to_ascii_lowercase(),
        downloaded: None,
    }))
}

fn should_follow_release_redirect(url: &reqwest::Url, previous_hops: usize) -> bool {
    previous_hops < MAX_RELEASE_REDIRECTS
        && url.scheme() == "https"
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "api.github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
                    | "github-releases.githubusercontent.com"
            )
        )
}

fn build_http_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("sigma-file-manager")
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(timeout_secs))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if should_follow_release_redirect(attempt.url(), attempt.previous().len()) {
                attempt.follow()
            } else {
                attempt.error("Redirect target is not an allowed GitHub release URL")
            }
        }))
        .build()
        .map_err(|error| error.to_string())
}

fn download_dir() -> Option<PathBuf> {
    if let Some(root) = crate::app_dirs::isolated_root() {
        return Some(root.join("downloads"));
    }
    crate::app_dirs::portable_mode()
        .map(|mode| mode.app_dir.clone())
        .or_else(dirs::download_dir)
}

#[tauri::command]
pub fn app_updates_managed_externally() -> bool {
    std::env::var_os("SNAP").is_some()
        || std::env::var_os("FLATPAK_ID").is_some()
        || crate::windows_installation::is_windows_store_installation()
}

#[tauri::command]
pub async fn check_for_updates(
    app_handle: tauri::AppHandle,
    updater: State<'_, Updater>,
) -> Result<Option<UpdateInfo>, String> {
    if app_updates_managed_externally() {
        return Ok(None);
    }
    let Some(suffix) = installer_suffix(
        std::env::consts::OS,
        std::env::consts::ARCH,
        crate::app_dirs::is_portable(),
        cfg!(feature = "cef"),
    ) else {
        return Ok(None);
    };

    let mut selected = updater.0.lock().await;
    let body = build_http_client(15)?
        .get(GITHUB_RELEASES_API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| format!("Failed to fetch releases feed: {error}"))?
        .text()
        .await
        .map_err(|error| error.to_string())?;

    let Some(installer) = pick_upgrade(&body, &app_handle.package_info().version, suffix)? else {
        *selected = None;
        return Ok(None);
    };
    let installer = tokio::task::spawn_blocking(move || {
        installer.with_existing_download(download_dir().as_deref())
    })
    .await
    .map_err(|error| error.to_string())?;
    let info = installer.info();
    *selected = Some(installer);
    Ok(Some(info))
}

async fn write_stream_to_destination<S, B, E>(
    mut stream: S,
    dest_path: &Path,
    installer: &Installer,
    mut on_progress: impl FnMut(u64),
) -> Result<(), String>
where
    S: futures_util::Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
{
    let mut file = tempfile::Builder::new()
        .suffix(".part")
        .tempfile_in(dest_path.parent().ok_or("Invalid download folder")?)
        .map_err(|error| format!("Failed to create installer file: {error}"))?;
    let mut downloaded = 0;
    let mut last_emit = 0;
    let mut hash = Sha256::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("Failed to read installer: {error}"))?;
        let bytes = chunk.as_ref();
        downloaded += bytes.len() as u64;
        if downloaded > installer.size {
            return Err("Download exceeds expected installer size".into());
        }
        hash.update(bytes);
        file.write_all(bytes)
            .map_err(|error| format!("Failed to write installer: {error}"))?;
        if downloaded - last_emit >= 256 * 1024 {
            last_emit = downloaded;
            on_progress(downloaded);
        }
    }
    if downloaded != installer.size {
        return Err(format!(
            "Incomplete download: expected {} bytes, got {downloaded}",
            installer.size
        ));
    }
    if sha256_digest(hash) != installer.digest {
        return Err("Installer checksum mismatch".into());
    }
    file.flush().map_err(|error| error.to_string())?;
    #[cfg(target_os = "linux")]
    {
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(0o755))
            .map_err(|error| format!("Failed to set installer permissions: {error}"))?;
    }
    file.persist_noclobber(dest_path)
        .map_err(|error| format!("Failed to save installer: {error}"))?;
    on_progress(downloaded);
    Ok(())
}

fn selected_installer<'a>(
    selected: &'a mut Option<Installer>,
    version: &str,
) -> Result<&'a mut Installer, String> {
    if app_updates_managed_externally() {
        return Err("Installer download is not available for this distribution.".into());
    }
    selected
        .as_mut()
        .filter(|installer| installer.version.to_string() == version)
        .ok_or_else(|| "Update changed. Check for updates again.".into())
}

#[tauri::command]
pub async fn download_release_installer(
    updater: State<'_, Updater>,
    version: String,
    on_progress: Channel<u8>,
) -> Result<UpdateInfo, String> {
    let mut selected = updater.0.lock().await;
    let installer = selected_installer(&mut selected, &version)?;
    let directory = download_dir().ok_or("Could not resolve Downloads folder")?;
    let candidate = installer.clone();
    let (path, verified) = tokio::task::spawn_blocking(move || {
        fs::create_dir_all(&directory)
            .map_err(|error| format!("Failed to create download folder: {error}"))?;
        candidate.destination(&directory)
    })
    .await
    .map_err(|error| error.to_string())??;
    if !verified {
        let response = build_http_client(900)?
            .get(format!(
                "{RELEASES_URL}/download/{}/{}",
                installer.tag, installer.name
            ))
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| format!("Failed to download installer: {}", error.without_url()))?;
        if response
            .content_length()
            .is_some_and(|size| size != installer.size)
        {
            return Err("Unexpected installer size".into());
        }
        write_stream_to_destination(response.bytes_stream(), &path, installer, |downloaded| {
            let _ = on_progress.send((downloaded * 100 / installer.size).min(99) as u8);
        })
        .await?;
    }
    installer.downloaded = Some(path);
    Ok(installer.info())
}

#[tauri::command]
pub async fn open_release_installer(
    updater: State<'_, Updater>,
    version: String,
) -> Result<bool, String> {
    let mut selected = updater.0.lock().await;
    let installer = selected_installer(&mut selected, &version)?;
    let candidate = installer.clone();
    let opened = tokio::task::spawn_blocking(move || {
        let Some(path) = candidate
            .downloaded
            .as_ref()
            .filter(|path| candidate.matches_file(path))
        else {
            return Ok(false);
        };
        let result = crate::open_with::open_with_default(vec![path.to_string_lossy().into_owned()]);
        if !result.success {
            return Err(result
                .error
                .unwrap_or_else(|| "Failed to open installer".to_string()));
        }
        Ok(true)
    })
    .await
    .map_err(|error| error.to_string())??;
    if !opened {
        installer.downloaded = None;
    }
    Ok(opened)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HELLO_DIGEST: &str =
        "sha256:b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";

    fn release(version: &str, suffixes: &[&str]) -> Value {
        let assets: Vec<_> = suffixes
            .iter()
            .map(|suffix| {
                json!({
                    "name": format!("Sigma-File-Manager-{version}{suffix}"),
                    "size": 11,
                    "digest": HELLO_DIGEST,
                })
            })
            .collect();
        json!({"tag_name": format!("v{version}"), "draft": false, "assets": assets})
    }

    fn installer() -> Installer {
        let feed = json!([release("2.3.0", &["-windows-setup.exe"])]);
        pick_upgrade(
            &feed.to_string(),
            &Version::new(2, 2, 0),
            "-windows-setup.exe",
        )
        .unwrap()
        .unwrap()
    }

    #[test]
    fn release_redirects_follow_github_hosts_only() {
        let allowed =
            reqwest::Url::parse("https://release-assets.githubusercontent.com/asset").unwrap();
        assert!(should_follow_release_redirect(&allowed, 1));
        assert!(!should_follow_release_redirect(
            &allowed,
            MAX_RELEASE_REDIRECTS
        ));
        for url in [
            "http://objects.githubusercontent.com/asset",
            "https://evilgithub.com/asset",
            "https://localhost/asset",
            "https://github.com:444/asset",
            "https://github.com.example.com/asset",
        ] {
            assert!(!should_follow_release_redirect(
                &reqwest::Url::parse(url).unwrap(),
                1
            ));
        }
    }

    #[test]
    fn selects_highest_installable_semver_even_with_drafts_and_non_app_tags() {
        let suffix = "-windows-setup.exe";
        let mut draft = release("3.0.0", &[suffix]);
        draft["draft"] = json!(true);
        let mut unrelated = release("4.0.0", &[suffix]);
        unrelated["tag_name"] = json!("api-v4.0.0");
        let feed = json!([
            draft,
            unrelated,
            release(
                "2.4.0",
                &[
                    "-windows.msixbundle",
                    "-windows-portable.exe",
                    "-windows-setup-unsigned.exe"
                ]
            ),
            release("2.3.0-beta.10", &[suffix]),
            release("2.3.0-beta.2", &[suffix])
        ])
        .to_string();
        let best = pick_upgrade(&feed, &Version::new(2, 2, 0), suffix)
            .unwrap()
            .unwrap();
        assert_eq!(best.tag, "v2.3.0-beta.10");
        assert!(pick_upgrade(&feed, &Version::new(2, 3, 0), suffix)
            .unwrap()
            .is_none());
        let feed = json!([release("2.3.0", &[suffix])]).to_string();
        assert!(pick_upgrade(&feed, &Version::new(2, 3, 0), suffix)
            .unwrap()
            .is_none());
        assert!(
            pick_upgrade(&feed, &Version::parse("2.3.0-rc.2").unwrap(), suffix)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn matches_only_the_build_and_version_in_the_release() {
        let assets = [
            "-windows-portable.zip",
            "-windows-setup.exe",
            "-linux.AppImage",
            "-linux.chromium-x86_64.AppImage",
            "-macos-aarch64.dmg",
            "-macos-x86_64.dmg",
        ];
        let feed = json!([release("2.3.0", &assets)]).to_string();
        for (os, arch, portable, chromium, expected) in [
            ("windows", "x86_64", true, false, 0),
            ("windows", "x86_64", false, false, 1),
            ("linux", "x86_64", true, false, 2),
            ("linux", "x86_64", true, true, 3),
            ("macos", "aarch64", false, false, 4),
            ("macos", "x86_64", false, false, 5),
        ] {
            let suffix = installer_suffix(os, arch, portable, chromium).unwrap();
            let current = Version::new(2, 2, 0);
            let best = pick_upgrade(&feed, &current, suffix).unwrap().unwrap();
            assert_eq!(
                best.name,
                format!("Sigma-File-Manager-2.3.0{}", assets[expected])
            );
            let mut other = release("2.3.0", &assets);
            other["assets"][expected]["name"] =
                json!(format!("Sigma-File-Manager-2.2.0{}", assets[expected]));
            let bad_feed = json!([
                other,
                release(
                    "2.4.0",
                    &["-windows-portable-unsigned.zip", "-linux-cef.AppImage"]
                )
            ])
            .to_string();
            assert!(pick_upgrade(&bad_feed, &current, suffix).unwrap().is_none());
        }
    }

    // Older updaters select the first AppImage in GitHub's alphabetical listing.
    #[test]
    fn webkit_appimage_sorts_before_chromium_appimage_for_older_updaters() {
        let webkit = installer_suffix("linux", "x86_64", true, false).unwrap();
        let chromium = installer_suffix("linux", "x86_64", true, true).unwrap();
        assert!(webkit < chromium);
        assert!(webkit.to_ascii_lowercase() < chromium.to_ascii_lowercase());
    }

    #[test]
    fn malformed_feed_or_missing_integrity_data_is_not_reported_as_up_to_date() {
        let current = Version::new(2, 2, 0);
        let suffix = "-windows-setup.exe";
        assert!(pick_upgrade("not JSON", &current, suffix).is_err());
        for (key, value) in [
            ("digest", Value::Null),
            ("digest", json!("sha256:0123")),
            ("size", json!(0)),
            ("size", json!(MAX_INSTALLER_DOWNLOAD_BYTES + 1)),
        ] {
            let mut item = release("2.3.0", &[suffix]);
            item["assets"][0][key] = value;
            assert!(pick_upgrade(&json!([item]).to_string(), &current, suffix).is_err());
        }
    }

    #[tokio::test]
    async fn reuses_only_verified_downloads_and_preserves_unrelated_files() {
        let temp = tempfile::tempdir().unwrap();
        let installer = installer();
        let (original, existing) = installer.destination(temp.path()).unwrap();
        assert!(!existing);
        fs::write(&original, b"wrong bytes").unwrap();
        let (path, existing) = installer.destination(temp.path()).unwrap();
        assert!(!existing);
        assert_ne!(original, path);
        let mut progress = 0;
        let stream = futures_util::stream::iter([Ok::<&[u8], &str>(b"hello "), Ok(b"world")]);
        write_stream_to_destination(stream, &path, &installer, |n| progress = n)
            .await
            .unwrap();
        assert_eq!(progress, 11);
        assert_eq!(fs::read(&original).unwrap(), b"wrong bytes");
        assert_eq!(fs::read(&path).unwrap(), b"hello world");
        assert_eq!(
            installer.destination(temp.path()).unwrap(),
            (path.clone(), true)
        );
        let cached = installer
            .clone()
            .with_existing_download(Some(temp.path()))
            .info();
        let unavailable = installer.clone().with_existing_download(None).info();
        assert_eq!(
            cached.downloaded_file_name.as_deref(),
            path.file_name().unwrap().to_str()
        );
        assert_eq!(unavailable.release_url, cached.release_url);
        assert!(unavailable.downloaded_file_name.is_none());
        fs::write(&path, b"wrong again").unwrap();
        assert!(!installer.matches_file(&path));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn skips_a_matching_appimage_without_execute_permission() {
        let temp = tempfile::tempdir().unwrap();
        let suffix = "-linux.AppImage";
        let feed = json!([release("2.3.0", &[suffix])]);
        let installer = pick_upgrade(&feed.to_string(), &Version::new(2, 2, 0), suffix)
            .unwrap()
            .unwrap();
        let path = temp.path().join(&installer.name);
        fs::write(&path, b"hello world").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let (destination, reusable) = installer.destination(temp.path()).unwrap();
        assert!(!reusable);
        assert_ne!(destination, path);
        assert!(!installer.matches_file(&path));

        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(installer.destination(temp.path()).unwrap(), (path, true));
    }

    #[tokio::test]
    async fn never_publishes_corrupt_truncated_or_interrupted_downloads() {
        let temp = tempfile::tempdir().unwrap();
        let installer = installer();
        let path = temp.path().join(&installer.name);
        for chunks in [
            vec![Ok::<&[u8], &str>(b"hello")],
            vec![Ok(b"wrong bytes")],
            vec![Ok(b"hello world!")],
            vec![Ok(b"hello"), Err("connection reset")],
        ] {
            let stream = futures_util::stream::iter(chunks);
            assert!(
                write_stream_to_destination(stream, &path, &installer, |_| {})
                    .await
                    .is_err()
            );
            assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
        }
    }

    #[tokio::test]
    async fn never_replaces_a_file_created_during_download() {
        let temp = tempfile::tempdir().unwrap();
        let installer = installer();
        let path = temp.path().join(&installer.name);
        fs::write(&path, b"keep").unwrap();
        let stream = futures_util::stream::iter([Ok::<&[u8], &str>(b"hello world")]);
        assert!(
            write_stream_to_destination(stream, &path, &installer, |_| {})
                .await
                .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), b"keep");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }
}
