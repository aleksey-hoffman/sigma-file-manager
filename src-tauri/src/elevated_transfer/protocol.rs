// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What the app and its administrator helper say to each other. Every message is its length and
//! then its JSON. The helper answers a request with updates, and the app answers each update with
//! one byte, so neither side has to read and write at the same time.

#![cfg_attr(not(windows), allow(dead_code))]

use crate::file_operations::{RetryItem, RetryReport, TransferProgress};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io;

pub const HELPER_FLAG: &str = "--sigma-file-transfer-as-administrator";
pub const PIPE_PREFIX: &str = r"\\.\pipe\sigma-file-manager-administrator-";
pub const CONTINUE: u8 = 0;
pub const CANCEL: u8 = 1;
const MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
pub enum HelperUpdate {
    /// Nothing changed. It is still sent, so a cancel gets through.
    Working,
    Progress(TransferProgress),
    Finished(RetryReport),
}

#[derive(Debug, PartialEq, Eq)]
pub struct HelperArguments {
    pub pipe_id: String,
    pub request_hash: String,
}

impl HelperArguments {
    pub fn to_parameters(&self) -> String {
        format!("{HELPER_FLAG} {} {}", self.pipe_id, self.request_hash)
    }

    /// `None` when the app was started for something else.
    pub fn parse(mut arguments: impl Iterator<Item = String>) -> Option<io::Result<Self>> {
        if arguments.next()? != HELPER_FLAG {
            return None;
        }

        let is_hex = |value: &String| value.chars().all(|digit| digit.is_ascii_hexdigit());
        let mut next = |length: usize| {
            arguments
                .next()
                .filter(|value| value.len() == length && is_hex(value))
        };
        let parsed = next(32)
            .zip(next(64))
            .map(|(pipe_id, request_hash)| Self {
                pipe_id,
                request_hash,
            })
            .ok_or_else(|| io::ErrorKind::InvalidInput.into());
        Some(parsed)
    }
}

pub fn hash_of(request: &[u8]) -> String {
    Sha256::digest(request)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn encode(message: &impl Serialize) -> io::Result<Vec<u8>> {
    let body = serde_json::to_vec(message)?;
    let mut bytes = (body.len() as u32).to_le_bytes().to_vec();
    message_length(std::array::from_fn(|index| bytes[index]))?;
    bytes.extend(body);
    Ok(bytes)
}

pub fn message_length(bytes: [u8; 4]) -> io::Result<usize> {
    let length = u32::from_le_bytes(bytes) as usize;

    if length <= MAX_MESSAGE_BYTES {
        Ok(length)
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

/// Accepts only the list that the user agreed to.
pub fn decode_request(body: &[u8], expected_hash: &str) -> io::Result<Vec<RetryItem>> {
    let refused = |reason: &str| io::Error::new(io::ErrorKind::InvalidData, reason);

    if hash_of(body) != expected_hash {
        return Err(refused("The list of items is not the one that was sent"));
    }

    let items: Vec<RetryItem> = serde_json::from_slice(body)?;

    if items.is_empty() || !items.iter().all(RetryItem::is_valid) {
        return Err(refused("The list of items is not valid"));
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Option<io::Result<HelperArguments>> {
        HelperArguments::parse(arguments.iter().map(ToString::to_string))
    }

    #[test]
    fn helper_arguments_round_trip_and_refuse_anything_else() {
        let arguments = HelperArguments {
            pipe_id: "0a".repeat(16),
            request_hash: hash_of(b"request"),
        };
        let parameters = arguments.to_parameters();
        let parts: Vec<&str> = parameters.split(' ').collect();

        assert_eq!(parse(&parts).unwrap().unwrap(), arguments);
        assert!(parse(&["C:\\folder"]).is_none());
        assert!(parse(&[]).is_none());
        assert!(parse(&[HELPER_FLAG]).unwrap().is_err());
        assert!(parse(&[HELPER_FLAG, r"..\other", parts[2]])
            .unwrap()
            .is_err());
    }

    #[test]
    fn a_changed_or_unsafe_request_is_refused() {
        let root = std::env::temp_dir();
        let request = |source: &std::path::Path| {
            serde_json::to_vec(&[RetryItem::Transfer {
                source: source.to_owned(),
                target: root.join("target"),
                replaced_version: None,
                is_move: false,
            }])
            .unwrap()
        };
        let body = request(&root.join("source"));
        let hash = hash_of(&body);

        assert_eq!(decode_request(&body, &hash).unwrap().len(), 1);
        assert!(decode_request(&request(&root.join("other")), &hash).is_err());

        for source in [
            std::path::PathBuf::from("relative"),
            root.join("folder").join("..").join("source"),
        ] {
            let body = request(&source);
            assert!(decode_request(&body, &hash_of(&body)).is_err());
        }
    }
}
