// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

const MAX_TEXT_CHARACTERS: usize = 256;

/// One line of readable text, or nothing.
pub fn clean_text(text: &str) -> Option<String> {
    let text = text.split('\0').next().unwrap_or_default();
    let words: Vec<&str> = text
        .split(|character: char| character.is_whitespace() || character.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    let line: String = words
        .join(" ")
        .chars()
        .filter(|character| !is_direction_control(*character))
        .take(MAX_TEXT_CHARACTERS)
        .collect();

    (!line.is_empty()).then_some(line)
}

/// These could make a title look like other parts of the window.
fn is_direction_control(character: char) -> bool {
    matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

pub fn text_from_bytes(bytes: &[u8]) -> Option<String> {
    match std::str::from_utf8(bytes) {
        Ok(text) => clean_text(text),
        Err(_) => clean_text(
            &encoding_rs::WINDOWS_1252
                .decode_without_bom_handling(bytes)
                .0,
        ),
    }
}

pub fn first_number(text: &str) -> Option<u32> {
    text.trim()
        .split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// The first four digits of a date such as `2019-05-03`.
pub fn year(text: &str) -> Option<u32> {
    first_number(text.trim().get(..4)?).filter(|year| (1000..=9999).contains(year))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_one_clean_line() {
        assert_eq!(clean_text(" A\r\n B\0junk").as_deref(), Some("A B"));
        assert_eq!(clean_text("\u{202e}gpj.exe").as_deref(), Some("gpj.exe"));
        assert_eq!(clean_text(" \0"), None);
        assert_eq!(clean_text(&"é".repeat(999)).unwrap().chars().count(), 256);
        assert_eq!(text_from_bytes(b"Caf\xe9").as_deref(), Some("Café"));
    }

    #[test]
    fn numbers_and_years_come_from_the_start() {
        assert_eq!(first_number("7/12"), Some(7));
        assert_eq!(first_number("side A"), None);
        assert_eq!(year("2019-05-03"), Some(2019));
        assert_eq!(year("éé"), None);
        assert_eq!(year("0000"), None);
    }
}
