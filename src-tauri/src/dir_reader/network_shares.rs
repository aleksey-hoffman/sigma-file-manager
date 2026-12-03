// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::types::NetworkShareParams;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NetworkProtocol {
    Smb,
    Nfs,
    Sshfs,
}

#[derive(Debug, PartialEq, Eq)]
struct NetworkShareRequest {
    protocol: NetworkProtocol,
    host: String,
    port: Option<u16>,
    username: Option<String>,
    domain: Option<String>,
    password: Option<String>,
    remote_path: String,
    mount_name: String,
}

const URL_SCHEME_PREFIXES: [&str; 6] = [
    "smb://", "cifs://", "nfs://", "sftp://", "ssh://", "file://",
];

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

fn strip_url_scheme(value: &str) -> &str {
    URL_SCHEME_PREFIXES
        .iter()
        .find_map(|prefix| {
            value
                .get(..prefix.len())
                .filter(|start| start.eq_ignore_ascii_case(prefix))
                .map(|_| &value[prefix.len()..])
        })
        .unwrap_or(value)
}

fn split_location(host_input: &str) -> (String, String) {
    let without_scheme = strip_url_scheme(host_input.trim());
    let without_leading_separators = without_scheme.trim_start_matches(['\\', '/']);
    let mut segments = without_leading_separators.splitn(2, ['\\', '/']);
    let host = segments.next().unwrap_or_default().trim().to_string();
    let path = segments.next().unwrap_or_default().trim().to_string();
    (host, path)
}

fn split_domain_user(username: &str) -> (Option<String>, String) {
    match username.split_once('\\') {
        Some((domain, user)) if !domain.is_empty() => (Some(domain.to_string()), user.to_string()),
        _ => (None, username.to_string()),
    }
}

fn normalize_remote_path(protocol: NetworkProtocol, path: &str) -> Result<String, String> {
    let unified = path.trim().replace('\\', "/");

    match protocol {
        NetworkProtocol::Smb => {
            let share_path = unified.trim_matches('/').to_string();

            if share_path.is_empty() {
                return Err("Enter the name of the shared folder".to_string());
            }

            Ok(share_path)
        }
        NetworkProtocol::Nfs => {
            let export_path = unified.trim_end_matches('/').trim_start_matches('/');

            if export_path.is_empty() {
                return Err("Enter the exported path, for example /export/share".to_string());
            }

            Ok(format!("/{}", export_path))
        }
        NetworkProtocol::Sshfs => Ok(path.trim().to_string()),
    }
}

fn derive_mount_name(host: &str, remote_path: &str) -> String {
    remote_path
        .rsplit(['/', '\\'])
        .find(|segment| !segment.is_empty() && *segment != "~")
        .unwrap_or(host)
        .to_string()
}

fn validate_mount_name(mount_name: &str) -> Result<(), String> {
    let is_invalid = mount_name.is_empty()
        || mount_name == "."
        || mount_name == ".."
        || mount_name.len() > 255
        || mount_name
            .chars()
            .any(|character| matches!(character, '/' | '\\' | '\0') || character.is_control());

    if is_invalid {
        return Err(format!(
            "\"{}\" cannot be used as a folder name",
            mount_name
        ));
    }

    Ok(())
}

fn parse_request(params: NetworkShareParams) -> Result<NetworkShareRequest, String> {
    let protocol = match params.protocol.as_str() {
        "smb" => NetworkProtocol::Smb,
        "nfs" => NetworkProtocol::Nfs,
        "sshfs" => NetworkProtocol::Sshfs,
        unknown => return Err(format!("Unknown protocol: {}", unknown)),
    };

    let (mut host, path_from_host) = split_location(&params.host);
    let mut username = non_empty(params.username).map(|user| user.trim().to_string());

    if let Some((user_from_host, host_part)) = host.clone().rsplit_once('@') {
        if username.is_none() && !user_from_host.is_empty() {
            username = Some(user_from_host.to_string());
        }
        host = host_part.to_string();
    }

    let mut port = params.port;

    if let Some((host_part, port_text)) = host.clone().split_once(':') {
        let is_host_with_port = !port_text.contains(':')
            && !port_text.is_empty()
            && port_text
                .chars()
                .all(|character| character.is_ascii_digit());

        if is_host_with_port {
            let host_port = port_text
                .parse::<u16>()
                .map_err(|_| "The port must be a number from 1 to 65535".to_string())?;
            port = port.or(Some(host_port));
            host = host_part.to_string();
        }
    }

    if host.is_empty() {
        return Err("Enter the server address".to_string());
    }

    if host
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(format!("\"{}\" is not a valid server address", host));
    }

    if port == Some(0) {
        return Err("The port must be a number from 1 to 65535".to_string());
    }

    let remote_path_input = if params.remote_path.trim().is_empty() {
        path_from_host
    } else {
        params.remote_path
    };
    let remote_path = normalize_remote_path(protocol, &remote_path_input)?;

    let (domain, username) = match username {
        Some(user) => {
            let (domain, user) = split_domain_user(&user);
            (domain, Some(user))
        }
        None => (None, None),
    };

    let mount_name = non_empty(params.mount_name)
        .map(|name| name.trim().to_string())
        .unwrap_or_else(|| derive_mount_name(&host, &remote_path));

    if cfg!(not(windows)) {
        validate_mount_name(&mount_name)?;
    }

    Ok(NetworkShareRequest {
        protocol,
        host,
        port,
        username,
        domain,
        password: params.password.filter(|password| !password.is_empty()),
        remote_path,
        mount_name,
    })
}

pub fn mount_network_share(params: NetworkShareParams) -> Result<String, String> {
    let request = parse_request(params)?;

    #[cfg(windows)]
    {
        windows_mount::mount(&request)
    }

    #[cfg(unix)]
    {
        unix_mount::mount(&request)
    }
}

#[cfg(windows)]
pub(super) use windows_mount::disconnect_network_drive;

#[cfg(unix)]
pub(super) use unix_mount::remove_managed_mount_dir;

#[cfg(windows)]
mod windows_mount {
    use super::{NetworkProtocol, NetworkShareRequest};
    use crate::utils::normalize_path;
    use windows::core::{HRESULT, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{BOOL, ERROR_EXTENDED_ERROR, NO_ERROR, WIN32_ERROR};
    use windows::Win32::NetworkManagement::WNet::{
        WNetCancelConnection2W, WNetGetConnectionW, WNetGetLastErrorW, WNetUseConnectionW,
        CONNECT_REDIRECT, CONNECT_UPDATE_PROFILE, NETRESOURCEW, RESOURCETYPE_DISK,
    };

    fn to_wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn from_wide(buffer: &[u16]) -> String {
        let length = buffer
            .iter()
            .position(|&character| character == 0)
            .unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }

    fn describe_error(error_code: WIN32_ERROR) -> String {
        if error_code == ERROR_EXTENDED_ERROR {
            let mut provider_error = 0u32;
            let mut message_buffer = [0u16; 512];
            let mut provider_buffer = [0u16; 128];
            let lookup_result = unsafe {
                WNetGetLastErrorW(
                    &mut provider_error,
                    &mut message_buffer,
                    &mut provider_buffer,
                )
            };

            if lookup_result == NO_ERROR {
                let message = from_wide(&message_buffer);

                if !message.trim().is_empty() {
                    return message.trim().to_string();
                }
            }
        }

        let message = HRESULT::from_win32(error_code.0).message();

        if message.trim().is_empty() {
            format!("Windows error {}", error_code.0)
        } else {
            message.trim().to_string()
        }
    }

    fn drive_letter_remote_name(drive_letter: char) -> Option<String> {
        let local_name = to_wide(&format!("{}:", drive_letter));
        let mut remote_buffer = vec![0u16; 1024];
        let mut buffer_length = remote_buffer.len() as u32;
        let result = unsafe {
            WNetGetConnectionW(
                PCWSTR(local_name.as_ptr()),
                PWSTR(remote_buffer.as_mut_ptr()),
                &mut buffer_length,
            )
        };

        if result != NO_ERROR {
            return None;
        }

        Some(from_wide(&remote_buffer))
    }

    fn find_mapped_drive_letter(unc_path: &str) -> Option<char> {
        let wanted = unc_path.trim_end_matches('\\').to_lowercase();

        ('A'..='Z').find(|&drive_letter| {
            drive_letter_remote_name(drive_letter)
                .map(|remote_name| remote_name.trim_end_matches('\\').to_lowercase() == wanted)
                .unwrap_or(false)
        })
    }

    fn drive_root(access_name: &str) -> String {
        normalize_path(&format!("{}\\", access_name.trim_end_matches('\\')))
    }

    fn map_network_drive(
        unc_path: &str,
        username: Option<&str>,
        password: Option<&str>,
    ) -> Result<String, String> {
        if let Some(drive_letter) = find_mapped_drive_letter(unc_path) {
            return Ok(drive_root(&format!("{}:", drive_letter)));
        }

        let mut remote_name = to_wide(unc_path);
        let username_wide = username.map(to_wide);
        let password_wide = password.map(to_wide);
        let resource = NETRESOURCEW {
            dwType: RESOURCETYPE_DISK,
            lpRemoteName: PWSTR(remote_name.as_mut_ptr()),
            ..Default::default()
        };
        let mut access_name = [0u16; 64];
        let mut access_name_length = access_name.len() as u32;
        let mut connection_result = 0u32;

        let result = unsafe {
            WNetUseConnectionW(
                None,
                &resource,
                password_wide
                    .as_ref()
                    .map_or(PCWSTR::null(), |wide| PCWSTR(wide.as_ptr())),
                username_wide
                    .as_ref()
                    .map_or(PCWSTR::null(), |wide| PCWSTR(wide.as_ptr())),
                CONNECT_REDIRECT | CONNECT_UPDATE_PROFILE,
                PWSTR(access_name.as_mut_ptr()),
                Some(&mut access_name_length),
                Some(&mut connection_result),
            )
        };

        if result != NO_ERROR {
            return Err(describe_error(result));
        }

        let assigned_name = from_wide(&access_name);

        if assigned_name.is_empty() {
            return find_mapped_drive_letter(unc_path)
                .map(|drive_letter| drive_root(&format!("{}:", drive_letter)))
                .ok_or_else(|| {
                    format!(
                        "Connected to {}, but no drive letter was assigned",
                        unc_path
                    )
                });
        }

        Ok(drive_root(&assigned_name))
    }

    pub(super) fn mount(request: &NetworkShareRequest) -> Result<String, String> {
        match request.protocol {
            NetworkProtocol::Smb => {
                if let Some(port) = request.port.filter(|port| *port != 445) {
                    return Err(format!(
                        "Windows can only connect to shared folders on port 445, not {}",
                        port
                    ));
                }

                let unc_path = format!(
                    "\\\\{}\\{}",
                    request.host,
                    request.remote_path.replace('/', "\\")
                );
                let username = request.username.as_ref().map(|user| match &request.domain {
                    Some(domain) => format!("{}\\{}", domain, user),
                    None => user.clone(),
                });

                map_network_drive(
                    &unc_path,
                    username.as_deref(),
                    request.password.as_deref(),
                )
            }
            NetworkProtocol::Sshfs => Err(
                "SSHFS is not available on Windows. Use SMB, or install SSHFS-Win and map the drive from File Explorer"
                    .to_string(),
            ),
            NetworkProtocol::Nfs => Err(
                "NFS is not available here. Enable \"Services for NFS\" in Windows Features and map the drive from File Explorer"
                    .to_string(),
            ),
        }
    }

    pub fn disconnect_network_drive(drive_letter: &str) -> Result<(), String> {
        let local_name = to_wide(drive_letter);
        let result = unsafe {
            WNetCancelConnection2W(
                PCWSTR(local_name.as_ptr()),
                CONNECT_UPDATE_PROFILE,
                BOOL::from(true),
            )
        };

        if result != NO_ERROR {
            return Err(describe_error(result));
        }

        Ok(())
    }
}

#[cfg(unix)]
mod unix_mount {
    use super::{NetworkProtocol, NetworkShareRequest};
    use crate::process_runner::{run_command_captured, CapturedOutput, ProcessRunError};
    use std::fs;
    use std::os::unix::fs::MetadataExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;

    const MOUNT_TIMEOUT: Duration = Duration::from_secs(60);

    fn managed_mount_base() -> Result<PathBuf, String> {
        dirs::cache_dir()
            .map(|directory| directory.join("sigma-file-manager").join("mounts"))
            .ok_or_else(|| "Could not find a folder for the mount point".to_string())
    }

    pub fn remove_managed_mount_dir(mount_point: &str) {
        let Ok(base) = managed_mount_base() else {
            return;
        };
        let mount_path = Path::new(mount_point);

        if mount_path.parent() == Some(base.as_path()) {
            let _ = fs::remove_dir(mount_path);
        }
    }

    fn is_mount_point(path: &Path) -> Result<bool, String> {
        let metadata = fs::metadata(path).map_err(|metadata_error| {
            format!("{} is not available: {}", path.display(), metadata_error)
        })?;
        let parent_metadata = path
            .parent()
            .map(fs::metadata)
            .transpose()
            .map_err(|metadata_error| metadata_error.to_string())?;

        Ok(parent_metadata.is_some_and(|parent| parent.dev() != metadata.dev()))
    }

    fn prepare_mount_point(mount_name: &str) -> Result<PathBuf, String> {
        let base = managed_mount_base()?;
        fs::create_dir_all(&base).map_err(|create_error| {
            format!("Could not create {}: {}", base.display(), create_error)
        })?;
        let mount_point = base.join(mount_name);

        if mount_point.exists() {
            if is_mount_point(&mount_point)? {
                return Err(format!(
                    "Something is already mounted as \"{}\". Choose another name",
                    mount_name
                ));
            }

            let is_empty = fs::read_dir(&mount_point)
                .map(|mut entries| entries.next().is_none())
                .unwrap_or(false);

            if !is_empty {
                return Err(format!(
                    "{} is not empty. Choose another name",
                    mount_point.display()
                ));
            }

            return Ok(mount_point);
        }

        fs::create_dir(&mount_point).map_err(|create_error| {
            format!(
                "Could not create {}: {}",
                mount_point.display(),
                create_error
            )
        })?;

        Ok(mount_point)
    }

    fn bracket_ipv6(host: &str) -> String {
        if host.matches(':').count() > 1 && !host.starts_with('[') {
            format!("[{}]", host)
        } else {
            host.to_string()
        }
    }

    fn describe_run_error(program: &str, run_error: &ProcessRunError) -> String {
        match run_error {
            ProcessRunError::TimedOut(timeout) => {
                format!("The server did not answer in {} seconds", timeout.as_secs())
            }
            _ => run_error.describe(program),
        }
    }

    fn run_mount_command(
        program: &str,
        command: Command,
        stdin_input: Option<&str>,
        missing_tool_message: &str,
    ) -> Result<CapturedOutput, String> {
        run_command_captured(command, stdin_input, MOUNT_TIMEOUT).map_err(|run_error| {
            if run_error.is_missing_program() {
                missing_tool_message.to_string()
            } else {
                describe_run_error(program, &run_error)
            }
        })
    }

    fn sshfs_source(request: &NetworkShareRequest) -> String {
        let host = bracket_ipv6(&request.host);

        match &request.username {
            Some(username) => format!("{}@{}:{}", username, host, request.remote_path),
            None => format!("{}:{}", host, request.remote_path),
        }
    }

    fn mount_sshfs(request: &NetworkShareRequest, mount_point: &Path) -> Result<(), String> {
        let port = request.port.unwrap_or(22).to_string();
        let mut command = Command::new("sshfs");
        command
            .arg(sshfs_source(request))
            .arg(mount_point)
            .args(["-p", &port])
            .args(["-o", "StrictHostKeyChecking=accept-new"])
            .args(["-o", "ServerAliveInterval=15"])
            .args(["-o", "ServerAliveCountMax=3"])
            .args(["-o", "ConnectTimeout=15"]);

        let stdin_input = request.password.as_ref().map(|password| {
            command.args(["-o", "password_stdin"]);
            format!("{}\n", password)
        });

        let missing_tool_message = if cfg!(target_os = "macos") {
            "SSHFS is not installed. Install macFUSE and SSHFS, then try again"
        } else {
            "SSHFS is not installed. Install the sshfs package, then try again"
        };
        let output = run_mount_command(
            "sshfs",
            command,
            stdin_input.as_deref(),
            missing_tool_message,
        )?;

        if output.is_success() {
            return Ok(());
        }

        let error_text = output.error_text();

        if error_text.contains("Connection reset by peer") {
            return Err(format!(
                "Could not sign in to {} on port {}. Check the address, port, user name and password",
                request.host, port
            ));
        }

        Err(format!("SSHFS: {}", error_text))
    }

    fn mount_with_system_mount(
        file_system_type: &str,
        source: &str,
        mount_point: &Path,
        options: Option<&str>,
        environment: &[(&str, &str)],
    ) -> Result<(), String> {
        let mut command = Command::new("mount");
        command
            .args(["-t", file_system_type, source])
            .arg(mount_point);

        if let Some(options) = options {
            command.args(["-o", options]);
        }

        for (name, value) in environment {
            command.env(name, value);
        }

        let output =
            run_mount_command("mount", command, None, "The mount command is not available")?;

        if output.is_success() {
            return Ok(());
        }

        let error_text = output.error_text();
        let needs_root =
            error_text.contains("only root") || error_text.contains("must be superuser");

        if needs_root {
            return Err(format!(
                "{}. Mounting {} needs administrator rights on this system",
                error_text,
                file_system_type.to_uppercase()
            ));
        }

        Err(error_text)
    }

    fn encode_path(path: &str) -> String {
        path.split('/')
            .map(|segment| urlencoding::encode(segment).into_owned())
            .collect::<Vec<_>>()
            .join("/")
    }

    fn location_uri(scheme: &str, host: &str, port: Option<u16>, path: &str) -> String {
        let host = bracket_ipv6(host);
        let port = port.map(|port| format!(":{}", port)).unwrap_or_default();
        let path = encode_path(path.trim_start_matches('/'));
        format!("{}://{}{}/{}", scheme, host, port, path)
    }

    #[cfg(target_os = "linux")]
    mod gio {
        use super::{describe_run_error, run_command_captured, MOUNT_TIMEOUT};
        use std::process::Command;
        use std::time::{Duration, Instant};

        const READY_TIMEOUT: Duration = Duration::from_secs(5);
        const READY_POLL_INTERVAL: Duration = Duration::from_millis(250);

        pub enum GioMountError {
            Unavailable,
            Failed(String),
        }

        fn local_path(uri: &str) -> Option<String> {
            let mut command = Command::new("gio");
            command.args(["info", uri]);
            let output = run_command_captured(command, None, MOUNT_TIMEOUT).ok()?;

            if !output.is_success() {
                return None;
            }

            output
                .stdout
                .lines()
                .find_map(|line| line.strip_prefix("local path: "))
                .map(|path| path.trim().to_string())
                .filter(|path| !path.is_empty())
        }

        pub(super) fn mounted_user_name(local_path: &str) -> Option<String> {
            let (_, details) = local_path.rsplit('/').next()?.split_once(':')?;

            details
                .split(',')
                .find_map(|pair| pair.strip_prefix("user="))
                .map(|user| {
                    urlencoding::decode(user)
                        .map(|decoded| decoded.into_owned())
                        .unwrap_or_else(|_| user.to_string())
                })
        }

        fn wait_until_readable(path: &str) {
            let started = Instant::now();

            while std::fs::read_dir(path).is_err() && started.elapsed() < READY_TIMEOUT {
                std::thread::sleep(READY_POLL_INTERVAL);
            }
        }

        fn is_unavailable_error(error_text: &str) -> bool {
            let lowercase = error_text.to_lowercase();
            lowercase.contains("not supported")
                || lowercase.contains("cannot autolaunch d-bus")
                || lowercase.contains("unable to autolaunch")
        }

        pub fn mount(
            uri: &str,
            username: Option<&str>,
            domain: Option<&str>,
            password: Option<&str>,
            allow_anonymous: bool,
        ) -> Result<String, GioMountError> {
            let mut command = Command::new("gio");
            command.arg("mount");

            let stdin_input = match username {
                Some(username) => Some(format!(
                    "{}\n{}\n{}\n",
                    username,
                    domain.unwrap_or_default(),
                    password.unwrap_or_default()
                )),
                None => {
                    if allow_anonymous {
                        command.arg("-a");
                    }
                    None
                }
            };
            command.arg(uri);

            let output = match run_command_captured(command, stdin_input.as_deref(), MOUNT_TIMEOUT)
            {
                Ok(output) => output,
                Err(run_error) if run_error.is_missing_program() => {
                    return Err(GioMountError::Unavailable)
                }
                Err(run_error) => {
                    return Err(GioMountError::Failed(describe_run_error("gio", &run_error)))
                }
            };

            let error_text = output.error_text();
            let is_already_mounted = error_text.to_lowercase().contains("already mounted");

            if !output.is_success() && !is_already_mounted {
                if is_unavailable_error(&error_text) {
                    return Err(GioMountError::Unavailable);
                }

                if stdin_input.is_some() && output.stderr.trim().is_empty() {
                    return Err(GioMountError::Failed(
                        "The user name or password is incorrect".to_string(),
                    ));
                }

                if error_text.contains("Anonymous access denied") {
                    return Err(GioMountError::Failed(
                        "This share needs a user name and password".to_string(),
                    ));
                }

                let message = error_text
                    .lines()
                    .rev()
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or(&error_text)
                    .trim()
                    .trim_start_matches("gio: ")
                    .to_string();
                return Err(GioMountError::Failed(message));
            }

            if let Some(path) = local_path(uri) {
                if is_already_mounted {
                    if let Some(requested_user) = username {
                        let mounted_user = mounted_user_name(&path);

                        if !mounted_user
                            .as_deref()
                            .is_some_and(|mounted| mounted.eq_ignore_ascii_case(requested_user))
                        {
                            return Err(GioMountError::Failed(format!(
                                "This share is already connected as {}. Disconnect it first to sign in as {}",
                                mounted_user.unwrap_or_else(|| "a guest".to_string()),
                                requested_user
                            )));
                        }
                    }
                }

                wait_until_readable(&path);
                return Ok(path);
            }

            if !is_already_mounted {
                let mut unmount_command = Command::new("gio");
                unmount_command.args(["mount", "-u", uri]);
                let _ = run_command_captured(unmount_command, None, MOUNT_TIMEOUT);
            }

            Err(GioMountError::Failed(format!(
                "{} cannot be opened as a folder because gvfs-fuse is not running. Install the gvfs-fuse package, sign in again, then try again",
                uri
            )))
        }
    }

    fn with_mount_point(
        request: &NetworkShareRequest,
        mount_action: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<String, String> {
        let mount_point = prepare_mount_point(&request.mount_name)?;
        let mount_result = mount_action(&mount_point);

        if mount_result.is_err() {
            let _ = fs::remove_dir(&mount_point);
        }

        mount_result.map(|_| mount_point.to_string_lossy().to_string())
    }

    #[cfg(target_os = "linux")]
    fn mount_smb(request: &NetworkShareRequest) -> Result<String, String> {
        let uri = location_uri("smb", &request.host, request.port, &request.remote_path);

        match gio::mount(
            &uri,
            request.username.as_deref(),
            request.domain.as_deref(),
            request.password.as_deref(),
            true,
        ) {
            Ok(local_path) => return Ok(local_path),
            Err(gio::GioMountError::Failed(message)) => return Err(message),
            Err(gio::GioMountError::Unavailable) => {}
        }

        let share_path = request.remote_path.clone();
        let source = format!("//{}/{}", request.host, share_path);
        let user_id = unsafe { libc::getuid() };
        let group_id = unsafe { libc::getgid() };
        let mut options = vec![format!("uid={}", user_id), format!("gid={}", group_id)];

        if let Some(port) = request.port {
            options.push(format!("port={}", port));
        }

        match &request.username {
            Some(username) => {
                if username.contains(',') {
                    return Err("The user name cannot contain a comma".to_string());
                }
                options.push(format!("username={}", username));

                if let Some(domain) = &request.domain {
                    options.push(format!("domain={}", domain));
                }
            }
            None => options.push("guest".to_string()),
        }

        let options = options.join(",");
        let password = request.password.clone().unwrap_or_default();

        with_mount_point(request, |mount_point| {
            mount_with_system_mount(
                "cifs",
                &source,
                mount_point,
                Some(&options),
                &[("PASSWD", password.as_str())],
            )
        })
    }

    #[cfg(any(target_os = "macos", test))]
    fn applescript_string(value: &str) -> String {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }

    #[cfg(target_os = "macos")]
    fn mount_smb(request: &NetworkShareRequest) -> Result<String, String> {
        let location = location_uri("smb", &request.host, request.port, &request.remote_path);
        let location = match &request.username {
            Some(username) => {
                let mut user = urlencoding::encode(username).into_owned();

                if let Some(domain) = &request.domain {
                    user = format!("{};{}", urlencoding::encode(domain), user);
                }

                location.replacen("smb://", &format!("smb://{}@", user), 1)
            }
            None => location,
        };
        let password_clause = request
            .password
            .as_deref()
            .map(|password| format!(" with password {}", applescript_string(password)))
            .unwrap_or_default();
        let script = format!(
            "set mountedVolume to mount volume {}{}\nPOSIX path of (mountedVolume as alias)\n",
            applescript_string(&location),
            password_clause
        );

        let output = run_mount_command(
            "osascript",
            Command::new("osascript"),
            Some(&script),
            "The osascript command is not available",
        )?;

        if !output.is_success() {
            let error_text = output.error_text();
            return Err(error_text
                .split_once("execution error: ")
                .map(|(_, message)| message.trim().to_string())
                .unwrap_or(error_text));
        }

        let mount_point = output.stdout.trim().trim_end_matches('/').to_string();

        if mount_point.starts_with('/') {
            Ok(mount_point)
        } else {
            Err(format!(
                "Connected to {}, but its folder was not found",
                location
            ))
        }
    }

    fn mount_nfs(request: &NetworkShareRequest) -> Result<String, String> {
        #[cfg(target_os = "linux")]
        {
            let uri = location_uri("nfs", &request.host, request.port, &request.remote_path);

            match gio::mount(&uri, None, None, None, false) {
                Ok(local_path) => return Ok(local_path),
                Err(gio::GioMountError::Failed(message)) => return Err(message),
                Err(gio::GioMountError::Unavailable) => {}
            }
        }

        let source = format!("{}:{}", bracket_ipv6(&request.host), request.remote_path);

        with_mount_point(request, |mount_point| {
            mount_with_system_mount("nfs", &source, mount_point, None, &[])
        })
    }

    pub(super) fn mount(request: &NetworkShareRequest) -> Result<String, String> {
        match request.protocol {
            NetworkProtocol::Sshfs => {
                with_mount_point(request, |mount_point| mount_sshfs(request, mount_point))
            }
            NetworkProtocol::Smb => mount_smb(request),
            NetworkProtocol::Nfs => mount_nfs(request),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn sshfs_source_omits_the_user_when_none_is_given() {
            let request = NetworkShareRequest {
                protocol: NetworkProtocol::Sshfs,
                host: "fe80::1".to_string(),
                port: None,
                username: None,
                domain: None,
                password: None,
                remote_path: String::new(),
                mount_name: "server".to_string(),
            };

            assert_eq!(sshfs_source(&request), "[fe80::1]:");
        }

        #[test]
        fn applescript_strings_escape_quotes_and_backslashes() {
            assert_eq!(applescript_string(r#"pa"ss\word"#), r#""pa\"ss\\word""#);
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn gvfs_folder_name_gives_the_signed_in_user() {
            assert_eq!(
                gio::mounted_user_name(
                    "/run/user/1000/gvfs/smb-share:server=nas,share=media,user=alex"
                ),
                Some("alex".to_string())
            );
            assert_eq!(
                gio::mounted_user_name("/run/user/1000/gvfs/smb-share:server=nas,share=media"),
                None
            );
        }

        #[test]
        fn location_uri_encodes_share_names() {
            assert_eq!(
                location_uri("smb", "nas.local", None, "Shared Media/Photos 2024"),
                "smb://nas.local/Shared%20Media/Photos%202024"
            );
            assert_eq!(
                location_uri("smb", "fe80::1", Some(4450), "data"),
                "smb://[fe80::1]:4450/data"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(protocol: &str, host: &str, remote_path: &str) -> NetworkShareParams {
        NetworkShareParams {
            protocol: protocol.to_string(),
            host: host.to_string(),
            port: None,
            username: None,
            password: None,
            remote_path: remote_path.to_string(),
            mount_name: None,
        }
    }

    #[test]
    fn pasted_unc_path_is_split_into_host_and_share() {
        let request = parse_request(params("smb", "\\\\nas\\media\\movies", "")).unwrap();

        assert_eq!(request.host, "nas");
        assert_eq!(request.remote_path, "media/movies");
        assert_eq!(request.mount_name, "movies");
    }

    #[test]
    fn pasted_smb_url_is_split_into_host_and_share() {
        let request = parse_request(params("smb", "SMB://192.168.1.5/data/", "")).unwrap();

        assert_eq!(request.host, "192.168.1.5");
        assert_eq!(request.remote_path, "data");
    }

    #[test]
    fn smb_share_path_is_required() {
        assert!(parse_request(params("smb", "nas", " / ")).is_err());
    }

    #[test]
    fn nfs_export_path_gets_a_leading_slash() {
        let request = parse_request(params("nfs", "nas", "export/share/")).unwrap();

        assert_eq!(request.remote_path, "/export/share");
    }

    #[test]
    fn sshfs_user_can_be_given_in_the_host_field() {
        let request = parse_request(params("sshfs", "bob@server.lan", "")).unwrap();

        assert_eq!(request.host, "server.lan");
        assert_eq!(request.username.as_deref(), Some("bob"));
        assert_eq!(request.remote_path, "");
        assert_eq!(request.mount_name, "server.lan");
    }

    #[test]
    fn domain_is_split_from_the_user_name() {
        let mut share_params = params("smb", "fileserver", "team");
        share_params.username = Some("CORP\\alice".to_string());

        let request = parse_request(share_params).unwrap();

        assert_eq!(request.domain.as_deref(), Some("CORP"));
        assert_eq!(request.username.as_deref(), Some("alice"));
    }

    #[test]
    fn empty_password_is_treated_as_no_password() {
        let mut share_params = params("smb", "nas", "media");
        share_params.username = Some("alice".to_string());
        share_params.password = Some(String::new());

        assert_eq!(parse_request(share_params).unwrap().password, None);
    }

    #[test]
    fn zero_port_is_rejected() {
        let mut share_params = params("sshfs", "server", "/srv");
        share_params.port = Some(0);

        assert!(parse_request(share_params).is_err());
    }

    #[test]
    fn port_can_be_given_in_the_host_field() {
        let request = parse_request(params("sshfs", "server.lan:2222", "/srv")).unwrap();

        assert_eq!(request.host, "server.lan");
        assert_eq!(request.port, Some(2222));
    }

    #[test]
    fn ipv6_host_is_not_read_as_a_port() {
        let request = parse_request(params("sshfs", "fe80::1", "/srv")).unwrap();

        assert_eq!(request.host, "fe80::1");
        assert_eq!(request.port, None);
    }

    #[test]
    fn host_with_spaces_is_rejected() {
        assert!(parse_request(params("smb", "my nas", "media")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn mount_name_cannot_leave_the_mount_folder() {
        for mount_name in ["..", "../etc", "a/b", "."] {
            let mut share_params = params("sshfs", "server", "/srv");
            share_params.mount_name = Some(mount_name.to_string());

            assert!(
                parse_request(share_params).is_err(),
                "{} should be rejected",
                mount_name
            );
        }
    }
}
