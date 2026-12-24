// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::types::MountableDevice;

pub fn get_mountable_devices() -> Result<Vec<MountableDevice>, String> {
    #[cfg(target_os = "linux")]
    {
        linux_get_mountable_devices()
    }

    #[cfg(target_os = "macos")]
    {
        macos_get_mountable_devices()
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        Ok(Vec::new())
    }
}

#[cfg(target_os = "macos")]
fn macos_get_mountable_devices() -> Result<Vec<MountableDevice>, String> {
    use crate::process_runner::run_command_captured;
    use std::process::Command;
    use std::time::Duration;

    let mut diskutil = Command::new("diskutil");
    diskutil.args(["list", "-plist"]);
    let diskutil_output = run_command_captured(diskutil, None, Duration::from_secs(10))
        .map_err(|run_error| run_error.describe("diskutil"))?;

    if !diskutil_output.is_success() {
        return Err(format!("diskutil failed: {}", diskutil_output.error_text()));
    }

    let mut plutil = Command::new("plutil");
    plutil.args(["-convert", "json", "-o", "-", "-"]);
    let json_output = run_command_captured(
        plutil,
        Some(diskutil_output.stdout.as_str()),
        Duration::from_secs(10),
    )
    .map_err(|run_error| run_error.describe("plutil"))?;

    if !json_output.is_success() {
        return Err(format!("plutil failed: {}", json_output.error_text()));
    }

    let mut devices = parse_macos_diskutil_devices(&json_output.stdout)?;
    devices.retain_mut(|device| enrich_macos_mountable_device(device));
    Ok(devices)
}

#[cfg(target_os = "macos")]
fn enrich_macos_mountable_device(device: &mut MountableDevice) -> bool {
    use crate::process_runner::run_command_captured;
    use std::process::Command;
    use std::time::Duration;

    let identifier = device
        .device_path
        .strip_prefix("/dev/")
        .unwrap_or(device.device_path.as_str());
    let mut diskutil = Command::new("diskutil");
    diskutil.args(["info", "-plist", identifier]);
    let Ok(diskutil_output) = run_command_captured(diskutil, None, Duration::from_secs(10)) else {
        return true;
    };
    if !diskutil_output.is_success() {
        return true;
    }

    let mut plutil = Command::new("plutil");
    plutil.args(["-convert", "json", "-o", "-", "-"]);
    let Ok(json_output) = run_command_captured(
        plutil,
        Some(diskutil_output.stdout.as_str()),
        Duration::from_secs(10),
    ) else {
        return true;
    };
    if !json_output.is_success() {
        return true;
    }

    let Ok(info) = serde_json::from_str::<serde_json::Value>(&json_output.stdout) else {
        return true;
    };
    apply_macos_diskutil_info(device, &info)
}

#[cfg(any(target_os = "macos", test))]
fn parse_macos_diskutil_devices(json: &str) -> Result<Vec<MountableDevice>, String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|error| format!("diskutil output is not valid JSON: {error}"))?;
    let disks = value
        .get("AllDisksAndPartitions")
        .and_then(|entry| entry.as_array())
        .ok_or_else(|| "diskutil output is missing AllDisksAndPartitions".to_string())?;

    let mut devices = Vec::new();
    for disk in disks {
        collect_macos_mountable_devices(disk, &mut devices);
    }
    Ok(devices)
}

#[cfg(any(target_os = "macos", test))]
fn collect_macos_mountable_devices(node: &serde_json::Value, devices: &mut Vec<MountableDevice>) {
    if let Some(device) = macos_mountable_device_from_node(node) {
        devices.push(device);
    }

    for key in ["Partitions", "APFSVolumes"] {
        if let Some(children) = node.get(key).and_then(|entry| entry.as_array()) {
            for child in children {
                collect_macos_mountable_devices(child, devices);
            }
        }
    }
}

#[cfg(any(target_os = "macos", test))]
fn macos_mountable_device_from_node(node: &serde_json::Value) -> Option<MountableDevice> {
    let device_path = node.get("DeviceIdentifier")?.as_str()?.trim();
    if device_path.is_empty() {
        return None;
    }

    if node.get("OSInternal").and_then(|entry| entry.as_bool()) == Some(true) {
        return None;
    }

    let mount_point = node
        .get("MountPoint")
        .and_then(|entry| entry.as_str())
        .unwrap_or("")
        .trim();
    if !mount_point.is_empty() {
        return None;
    }

    let name = node
        .get("VolumeName")
        .and_then(|entry| entry.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())?;

    if is_macos_system_volume_name(name) {
        return None;
    }

    let identifier_tail = device_path.strip_prefix("disk").unwrap_or(device_path);
    if identifier_tail.matches('s').count() > 1 {
        return None;
    }

    let file_system = node
        .get("Content")
        .and_then(|entry| entry.as_str())
        .unwrap_or("")
        .to_string();
    let size = node.get("Size").and_then(|entry| entry.as_u64()).unwrap_or(0);

    Some(MountableDevice {
        name: name.to_string(),
        device_path: format!("/dev/{device_path}"),
        file_system,
        size,
        is_removable: false,
    })
}

#[cfg(any(target_os = "macos", test))]
fn apply_macos_diskutil_info(device: &mut MountableDevice, info: &serde_json::Value) -> bool {
    let mount_point = info
        .get("MountPoint")
        .and_then(|entry| entry.as_str())
        .unwrap_or("")
        .trim();
    if !mount_point.is_empty() {
        return false;
    }

    if let Some(file_system) = info
        .get("FilesystemName")
        .or_else(|| info.get("FilesystemUserVisibleName"))
        .and_then(|entry| entry.as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        device.file_system = file_system.to_string();
    }

    device.is_removable = info.get("Removable").and_then(|entry| entry.as_bool()).unwrap_or(false)
        || info.get("RemovableMedia").and_then(|entry| entry.as_bool()).unwrap_or(false)
        || info.get("Ejectable").and_then(|entry| entry.as_bool()).unwrap_or(false);

    true
}

#[cfg(any(target_os = "macos", test))]
fn is_macos_system_volume_name(name: &str) -> bool {
    matches!(
        name,
        "Recovery"
            | "Preboot"
            | "Update"
            | "VM"
            | "Data"
            | "iSCPreboot"
            | "xART"
            | "Hardware"
            | "Macintosh HD"
    )
}

#[cfg(target_os = "linux")]
fn linux_get_mountable_devices() -> Result<Vec<MountableDevice>, String> {
    use crate::process_runner::run_command_captured;

    let mut command = std::process::Command::new("lsblk");
    command.args([
        "-J",
        "-b",
        "-p",
        "-o",
        "NAME,FSTYPE,LABEL,SIZE,MOUNTPOINT,RM,HOTPLUG,TYPE,PARTTYPE,MODEL",
    ]);

    let output = run_command_captured(command, None, std::time::Duration::from_secs(10))
        .map_err(|run_error| run_error.describe("lsblk"))?;

    if !output.is_success() {
        return Err(format!("lsblk failed: {}", output.error_text()));
    }

    parse_lsblk_devices(&output.stdout)
}

#[cfg(any(target_os = "linux", test))]
mod lsblk {
    use super::MountableDevice;
    use serde_json::Value;

    const UNMOUNTABLE_FILE_SYSTEMS: [&str; 10] = [
        "swap",
        "lvm2_member",
        "crypto_luks",
        "linux_raid_member",
        "zfs_member",
        "bcache",
        "bitlocker",
        "ddf_raid_member",
        "isw_raid_member",
        "vmfs_volume_member",
    ];

    const SYSTEM_PARTITION_TYPES: [&str; 6] = [
        "c12a7328-f81f-11d2-ba4b-00a0c93ec93b",
        "de94bba4-06d1-4d40-a16a-bfd50179d6ac",
        "21686148-6449-6e6f-744e-656564454649",
        "e3c9e316-0b5c-4db8-817d-f92df00215ae",
        "0xef",
        "0x27",
    ];

    fn text(node: &Value, key: &str) -> Option<String> {
        node.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }

    fn flag(node: &Value, key: &str) -> bool {
        match node.get(key) {
            Some(Value::Bool(value)) => *value,
            Some(Value::Number(value)) => value.as_u64() == Some(1),
            Some(Value::String(value)) => value.trim() == "1" || value.trim() == "true",
            _ => false,
        }
    }

    fn size(node: &Value) -> u64 {
        match node.get("size") {
            Some(Value::Number(value)) => value.as_u64().unwrap_or(0),
            Some(Value::String(value)) => value.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }

    fn is_mountable(node: &Value) -> bool {
        let Some(file_system) = text(node, "fstype") else {
            return false;
        };

        if UNMOUNTABLE_FILE_SYSTEMS.contains(&file_system.to_lowercase().as_str()) {
            return false;
        }

        if text(node, "type").as_deref() == Some("loop") {
            return false;
        }

        if text(node, "mountpoint").is_some() {
            return false;
        }

        let is_system_partition = text(node, "parttype")
            .map(|partition_type| {
                SYSTEM_PARTITION_TYPES.contains(&partition_type.to_lowercase().as_str())
            })
            .unwrap_or(false);

        !is_system_partition
    }

    fn collect(
        node: &Value,
        is_removable: bool,
        model: Option<&str>,
        devices: &mut Vec<MountableDevice>,
    ) {
        let Some(device_path) = text(node, "name") else {
            return;
        };

        if is_mountable(node) {
            let device_name = device_path
                .rsplit('/')
                .next()
                .unwrap_or(&device_path)
                .to_string();
            let name = text(node, "label")
                .or_else(|| model.map(str::to_string))
                .unwrap_or(device_name);

            devices.push(MountableDevice {
                name,
                device_path: device_path.clone(),
                file_system: text(node, "fstype").unwrap_or_default(),
                size: size(node),
                is_removable,
            });
        }

        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for child in children {
                collect(child, is_removable, model, devices);
            }
        }
    }

    pub fn parse_lsblk_devices(json: &str) -> Result<Vec<MountableDevice>, String> {
        let root: Value = serde_json::from_str(json)
            .map_err(|parse_error| format!("Could not read the lsblk output: {}", parse_error))?;
        let block_devices = root
            .get("blockdevices")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut devices = Vec::new();

        for disk in &block_devices {
            let is_removable = flag(disk, "rm") || flag(disk, "hotplug");
            let model = text(disk, "model");
            collect(disk, is_removable, model.as_deref(), &mut devices);
        }

        devices.sort_by(|first, second| {
            second
                .is_removable
                .cmp(&first.is_removable)
                .then_with(|| first.device_path.cmp(&second.device_path))
        });

        Ok(devices)
    }
}

#[cfg(any(target_os = "linux", test))]
use lsblk::parse_lsblk_devices;

#[cfg(test)]
mod tests {
    use super::parse_lsblk_devices;

    #[test]
    fn lists_unmounted_partitions_with_a_file_system() {
        let json = r#"{"blockdevices": [
            {"name": "/dev/nvme0n1", "fstype": null, "label": null, "size": 512110190592,
             "mountpoint": null, "rm": false, "hotplug": false, "type": "disk", "parttype": null,
             "model": "Samsung SSD 970",
             "children": [
                {"name": "/dev/nvme0n1p1", "fstype": "vfat", "label": null, "size": 314572800,
                 "mountpoint": null, "rm": false, "hotplug": false, "type": "part",
                 "parttype": "c12a7328-f81f-11d2-ba4b-00a0c93ec93b", "model": null},
                {"name": "/dev/nvme0n1p2", "fstype": "ntfs", "label": "Windows", "size": 200000000000,
                 "mountpoint": null, "rm": false, "hotplug": false, "type": "part",
                 "parttype": "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7", "model": null},
                {"name": "/dev/nvme0n1p3", "fstype": "ext4", "label": null, "size": 300000000000,
                 "mountpoint": "/", "rm": false, "hotplug": false, "type": "part",
                 "parttype": "0fc63daf-8483-4772-8e79-3d69d8477de4", "model": null},
                {"name": "/dev/nvme0n1p4", "fstype": "swap", "label": null, "size": 8000000000,
                 "mountpoint": null, "rm": false, "hotplug": false, "type": "part",
                 "parttype": "0657fd6d-a4ab-43c4-84e5-0933c84b4f4f", "model": null}
             ]},
            {"name": "/dev/sdb", "fstype": null, "label": null, "size": 31914983424,
             "mountpoint": null, "rm": true, "hotplug": true, "type": "disk", "parttype": null,
             "model": "Ultra USB 3.0",
             "children": [
                {"name": "/dev/sdb1", "fstype": "exfat", "label": null, "size": 31913934848,
                 "mountpoint": null, "rm": true, "hotplug": true, "type": "part",
                 "parttype": "0x7", "model": null}
             ]},
            {"name": "/dev/loop0", "fstype": "squashfs", "label": null, "size": 4096,
             "mountpoint": null, "rm": false, "hotplug": false, "type": "loop", "parttype": null,
             "model": null}
        ]}"#;

        let devices = parse_lsblk_devices(json).unwrap();
        let paths: Vec<&str> = devices
            .iter()
            .map(|device| device.device_path.as_str())
            .collect();

        assert_eq!(paths, ["/dev/sdb1", "/dev/nvme0n1p2"]);
        assert!(devices[0].is_removable);
        assert_eq!(devices[0].name, "Ultra USB 3.0");
        assert_eq!(devices[0].size, 31913934848);
        assert!(!devices[1].is_removable);
        assert_eq!(devices[1].name, "Windows");
        assert_eq!(devices[1].file_system, "ntfs");
    }

    #[test]
    fn reads_the_string_values_of_older_lsblk_versions() {
        let json = r#"{"blockdevices": [
            {"name": "/dev/mmcblk0", "fstype": null, "label": null, "size": "15931539456",
             "mountpoint": null, "rm": "0", "hotplug": "1", "type": "disk", "parttype": null,
             "model": null,
             "children": [
                {"name": "/dev/mmcblk0p1", "fstype": "vfat", "label": "CAMERA", "size": "15930490880",
                 "mountpoint": null, "rm": "0", "hotplug": "1", "type": "part", "parttype": "0xc",
                 "model": null}
             ]}
        ]}"#;

        let devices = parse_lsblk_devices(json).unwrap();

        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "CAMERA");
        assert_eq!(devices[0].size, 15930490880);
        assert!(devices[0].is_removable);
    }

    #[test]
    fn whole_disk_without_partitions_is_listed_by_its_device_name() {
        let json = r#"{"blockdevices": [
            {"name": "/dev/sdc", "fstype": "ext4", "label": null, "size": 1000,
             "mountpoint": null, "rm": false, "hotplug": true, "type": "disk", "parttype": null,
             "model": null}
        ]}"#;

        let devices = parse_lsblk_devices(json).unwrap();

        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "sdc");
    }

    #[test]
    fn invalid_output_is_an_error() {
        assert!(parse_lsblk_devices("lsblk: unknown column").is_err());
    }
}

#[cfg(test)]
mod macos_diskutil {
    use super::{apply_macos_diskutil_info, parse_macos_diskutil_devices, MountableDevice};

    #[test]
    fn lists_unmounted_named_volumes_and_skips_system_volumes() {
        let json = r#"{
            "AllDisksAndPartitions": [
                {
                    "DeviceIdentifier": "disk3",
                    "APFSVolumes": [
                        {"DeviceIdentifier": "disk3s1", "VolumeName": "Macintosh HD", "MountPoint": null, "Size": 100},
                        {"DeviceIdentifier": "disk3s3", "VolumeName": "Recovery", "Size": 50},
                        {"DeviceIdentifier": "disk3s9", "VolumeName": "Backup", "Size": 200, "OSInternal": false}
                    ]
                },
                {
                    "DeviceIdentifier": "disk4",
                    "Partitions": [
                        {"DeviceIdentifier": "disk4s1", "VolumeName": "USB", "MountPoint": "/Volumes/USB", "Size": 300},
                        {"DeviceIdentifier": "disk4s2", "VolumeName": "PHOTOS", "Size": 400, "Content": "Windows_NTFS"}
                    ]
                }
            ]
        }"#;

        let devices = parse_macos_diskutil_devices(json).unwrap();
        let names: Vec<_> = devices.iter().map(|device| device.name.as_str()).collect();

        assert_eq!(names, vec!["Backup", "PHOTOS"]);
        assert_eq!(devices[1].device_path, "/dev/disk4s2");
        assert_eq!(devices[1].file_system, "Windows_NTFS");
        assert!(!devices[1].is_removable);
    }

    #[test]
    fn diskutil_info_fills_filesystem_and_removable_and_drops_mounted_volumes() {
        let mut device = MountableDevice {
            name: "PHOTOS".to_string(),
            device_path: "/dev/disk4s2".to_string(),
            file_system: String::new(),
            size: 400,
            is_removable: false,
        };
        let info = serde_json::json!({
            "FilesystemName": "ExFAT",
            "Removable": true,
            "Ejectable": true,
            "MountPoint": ""
        });

        assert!(apply_macos_diskutil_info(&mut device, &info));
        assert_eq!(device.file_system, "ExFAT");
        assert!(device.is_removable);

        let mounted = serde_json::json!({
            "FilesystemName": "ExFAT",
            "MountPoint": "/Volumes/PHOTOS"
        });
        assert!(!apply_macos_diskutil_info(&mut device, &mounted));
    }
}
