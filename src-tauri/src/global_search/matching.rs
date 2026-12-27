// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use icu_normalizer::properties::{CanonicalCombiningClassMap, CanonicalCombiningClassMapBorrowed};
use icu_normalizer::{DecomposingNormalizer, DecomposingNormalizerBorrowed};
use memchr::memmem::Finder;

const NORMALIZER: DecomposingNormalizerBorrowed<'static> = DecomposingNormalizer::new_nfkd();
const COMBINING_CLASSES: CanonicalCombiningClassMapBorrowed<'static> =
    CanonicalCombiningClassMap::new();

const EXACT_NAME_SCORE: f32 = 1.0;
const EXACT_STEM_SCORE: f32 = 0.98;
const PREFIX_SCORE: f32 = 0.8;
const WORD_START_SCORE: f32 = 0.6;
const MIDDLE_SCORE: f32 = 0.4;
const SPLIT_WORD_SCORE: f32 = 0.31;
const MAX_TYPO_SCORE: f32 = 0.3;
/// Together the bonuses are too small to lift a match over the next score above.
const PHRASE_BONUS: f32 = 0.05;
const COVERAGE_BONUS: f32 = 0.08;

/// Shorter words are not split: `(1)` or `c#` would find every name with a word on `1` or `c`.
const MIN_SPLIT_WORD_CHARS: usize = 3;

const MAX_TYPO_WORD_CHARS: usize = 64;
const MIN_TYPO_PREFIX_CHARS: usize = 5;
const TYPO_PREFIX_PENALTY: f32 = 0.8;

const WORD_START: u8 = 1;
/// A letter after a digit, or a digit after a letter.
const RUN_START: u8 = 2;
/// The `R` in `quarterlyReport`.
const HUMP_START: u8 = 4;
const SEPARATOR: u8 = 8;
const ANY_START: u8 = WORD_START | RUN_START | HUMP_START;

fn is_diacritic(character: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&character)
}

/// Visits every character of `text` in the form names are compared in: compatibility
/// decomposed, without diacritics, lowercase. The first argument is the character before
/// lowercasing.
fn for_each_folded_char(text: &str, mut visit: impl FnMut(char, char)) {
    for character in text.chars() {
        if character.is_ascii() {
            visit(character, character.to_ascii_lowercase());
            continue;
        }

        for decomposed in NORMALIZER.normalize_iter(std::iter::once(character)) {
            if is_diacritic(decomposed) {
                continue;
            }
            for lowercase in decomposed.to_lowercase() {
                match lowercase {
                    'ß' => {
                        visit(decomposed, 's');
                        visit(decomposed, 's');
                    }
                    'æ' => {
                        visit(decomposed, 'a');
                        visit(decomposed, 'e');
                    }
                    'œ' => {
                        visit(decomposed, 'o');
                        visit(decomposed, 'e');
                    }
                    'ø' => visit(decomposed, 'o'),
                    'ł' => visit(decomposed, 'l'),
                    'đ' => visit(decomposed, 'd'),
                    'ı' => visit(decomposed, 'i'),
                    'ς' => visit(decomposed, 'σ'),
                    _ => visit(decomposed, lowercase),
                }
            }
        }
    }
}

fn fold_into(text: &str, folded: &mut String) {
    folded.clear();
    if text.is_ascii() {
        folded.push_str(text);
        folded.make_ascii_lowercase();
        return;
    }
    for_each_folded_char(text, |_, character| folded.push(character));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharKind {
    Separator,
    Digit,
    Uppercase,
    Letter,
}

/// Marks where words start in the folded text, one entry per byte.
fn mark_words(text: &str, marks: &mut Vec<u8>) {
    marks.clear();
    let mut previous_kind = CharKind::Separator;
    let mut previous_position = 0;
    let mut is_second_uppercase = false;

    for_each_folded_char(text, |original, folded| {
        let position = marks.len();
        marks.resize(position + folded.len_utf8(), 0);

        let kind = if original.is_uppercase() {
            CharKind::Uppercase
        } else if original.is_numeric() {
            CharKind::Digit
        } else if original.is_alphanumeric() {
            CharKind::Letter
        } else if !original.is_ascii() && COMBINING_CLASSES.get_u8(original) != 0 {
            return;
        } else {
            CharKind::Separator
        };

        marks[position] = match (previous_kind, kind) {
            (_, CharKind::Separator) => SEPARATOR,
            (CharKind::Separator, _) => WORD_START,
            (CharKind::Digit, CharKind::Digit) => 0,
            (CharKind::Digit, _) | (_, CharKind::Digit) => RUN_START,
            (CharKind::Letter, CharKind::Uppercase) => HUMP_START,
            _ => 0,
        };

        if kind == CharKind::Letter && is_second_uppercase {
            marks[previous_position] |= HUMP_START;
        }

        is_second_uppercase = kind == CharKind::Uppercase && previous_kind == CharKind::Uppercase;
        previous_kind = kind;
        previous_position = position;
    });
}

fn char_set(text: &str) -> u64 {
    text.chars()
        .fold(0, |set, character| set | 1 << (character as u32 % 64))
}

/// A run of letters and digits inside a query word.
struct QueryPart {
    finder: Finder<'static>,
    characters: Vec<char>,
    char_set: u64,
    allowed_typos: usize,
}

impl QueryPart {
    fn new(text: &str) -> Self {
        let characters: Vec<char> = text.chars().collect();
        let letter_count = characters
            .iter()
            .filter(|character| !character.is_numeric())
            .count();
        let allowed_typos = if characters.len() > MAX_TYPO_WORD_CHARS {
            0
        } else {
            match letter_count {
                0..=3 => 0,
                4..=7 => 1,
                _ => 2,
            }
        };

        Self {
            finder: Finder::new(text).into_owned(),
            characters,
            char_set: char_set(text),
            allowed_typos,
        }
    }

    fn is_in(&self, name: &str) -> bool {
        self.finder.find(name.as_bytes()).is_some()
    }

    /// How similar the closest word of the name is, from 0 to 1.
    fn typo_similarity(&self, name: &str, marks: &[u8]) -> Option<f32> {
        marks
            .iter()
            .enumerate()
            .filter(|(_, mark)| **mark & (WORD_START | RUN_START) != 0)
            .filter_map(|(start, _)| self.word_similarity(name, marks, start))
            .reduce(f32::max)
    }

    /// Optimal string alignment distance to the word at `start`, or to its beginning when the
    /// query word is long enough: an insertion, a deletion, a replacement and a swap of
    /// neighbors each count as one typo.
    fn word_similarity(&self, name: &str, marks: &[u8], start: usize) -> Option<f32> {
        let query_length = self.characters.len();
        let mut before_previous = [0usize; MAX_TYPO_WORD_CHARS + 1];
        let mut previous = [0usize; MAX_TYPO_WORD_CHARS + 1];
        let mut current = [0usize; MAX_TYPO_WORD_CHARS + 1];
        for (index, distance) in previous[..=query_length].iter_mut().enumerate() {
            *distance = index;
        }

        let mut previous_name_char = None;
        let mut best: Option<f32> = None;

        for (column, (offset, name_char)) in name[start..].char_indices().enumerate() {
            if marks[start + offset] & SEPARATOR != 0 || column >= query_length + self.allowed_typos
            {
                break;
            }

            current[0] = column + 1;
            let mut closest = current[0];
            for row in 1..=query_length {
                let query_char = self.characters[row - 1];
                let mut distance = (previous[row] + 1)
                    .min(current[row - 1] + 1)
                    .min(previous[row - 1] + usize::from(query_char != name_char));
                if row > 1
                    && previous_name_char == Some(query_char)
                    && self.characters[row - 2] == name_char
                {
                    distance = distance.min(before_previous[row - 2] + 1);
                }
                current[row] = distance;
                closest = closest.min(distance);
            }

            let distance = current[query_length];
            if distance <= self.allowed_typos {
                let end = start + offset + name_char.len_utf8();
                let is_whole_word = marks
                    .get(end)
                    .is_none_or(|mark| mark & (SEPARATOR | RUN_START) != 0);
                let similarity = 1.0 - distance as f32 / query_length as f32;
                let similarity = if is_whole_word {
                    Some(similarity)
                } else if query_length >= MIN_TYPO_PREFIX_CHARS {
                    Some(similarity * TYPO_PREFIX_PENALTY)
                } else {
                    None
                };
                best = best.into_iter().chain(similarity).reduce(f32::max);
            }
            if closest > self.allowed_typos {
                break;
            }

            previous_name_char = Some(name_char);
            std::mem::swap(&mut before_previous, &mut previous);
            std::mem::swap(&mut previous, &mut current);
        }

        best
    }
}

/// Splits a query into words. Text in quotes stays together and has to be in the name as it is
/// typed; quotes that are not closed yet reach to the end.
fn split_words(query: &str) -> Vec<(&str, bool)> {
    let mut words = Vec::new();
    let mut rest = query.trim_start();

    while !rest.is_empty() {
        let quoted = rest
            .strip_prefix('"')
            .map(|text| text.split_once('"').unwrap_or((text, "")));

        if let Some((text, after)) = quoted.filter(|(text, _)| !text.trim().is_empty()) {
            words.push((text.trim(), true));
            rest = after.trim_start();
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            words.push((&rest[..end], false));
            rest = rest[end..].trim_start();
        }
    }

    words.retain(|(word, _)| *word != "\"\"");
    words
}

struct QueryWord {
    finder: Finder<'static>,
    is_literal: bool,
    starts_with_separator: bool,
    ends_with_separator: bool,
    parts: Vec<QueryPart>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Placement {
    /// Only the parts of the word are in the name, such as `my-file` in `my_file`.
    SplitWord,
    Middle,
    WordStart,
}

impl QueryWord {
    fn new(text: &str) -> Self {
        let mut marks = Vec::new();
        mark_words(text, &mut marks);
        let is_separator = |position: usize| marks[position] & SEPARATOR != 0;
        let last_char_start = text.char_indices().last().map_or(0, |(start, _)| start);

        let mut parts = Vec::new();
        let mut part_start = None;
        for (position, _) in text.char_indices() {
            match (part_start, is_separator(position)) {
                (Some(start), true) => {
                    parts.push(QueryPart::new(&text[start..position]));
                    part_start = None;
                }
                (None, false) => part_start = Some(position),
                _ => {}
            }
        }
        if let Some(start) = part_start {
            parts.push(QueryPart::new(&text[start..]));
        }

        Self {
            finder: Finder::new(text).into_owned(),
            is_literal: false,
            starts_with_separator: is_separator(0),
            ends_with_separator: is_separator(last_char_start),
            parts,
        }
    }

    fn literal(text: &str) -> Self {
        Self {
            is_literal: true,
            ..Self::new(text)
        }
    }

    fn can_split(&self) -> bool {
        if self.is_literal {
            return false;
        }
        let part_chars: usize = self.parts.iter().map(|part| part.characters.len()).sum();
        part_chars >= MIN_SPLIT_WORD_CHARS
    }

    fn may_be_in(&self, name: &str) -> bool {
        self.finder.find(name.as_bytes()).is_some()
            || (self.can_split() && self.parts.iter().all(|part| part.is_in(name)))
    }

    fn placement(&self, name: &str, marks: &[u8], whole_words: bool) -> Option<Placement> {
        let word_length = self.finder.needle().len();
        let placement = self
            .finder
            .find_iter(name.as_bytes())
            .filter(|start| {
                !whole_words
                    || (starts_at_word(marks, *start, self.starts_with_separator)
                        && (self.ends_with_separator || ends_at_word(marks, start + word_length)))
            })
            .map(|start| {
                if self.starts_with_separator || marks[start] & ANY_START != 0 {
                    Placement::WordStart
                } else {
                    Placement::Middle
                }
            })
            .max();

        placement.or_else(|| {
            let has_split_parts = self.can_split()
                && self.parts.iter().all(|part| {
                    let part_length = part.finder.needle().len();
                    part.finder.find_iter(name.as_bytes()).any(|start| {
                        if whole_words {
                            starts_at_word(marks, start, false)
                                && ends_at_word(marks, start + part_length)
                        } else {
                            marks[start] & ANY_START != 0
                        }
                    })
                });
            has_split_parts.then_some(Placement::SplitWord)
        })
    }
}

fn starts_at_word(marks: &[u8], start: usize, starts_with_separator: bool) -> bool {
    starts_with_separator || marks[start] & WORD_START != 0
}

fn ends_at_word(marks: &[u8], end: usize) -> bool {
    marks.get(end).is_none_or(|mark| mark & SEPARATOR != 0)
}

/// How a name matched, best first. The search view puts names of a better rank first.
pub(super) fn match_rank(score: f32) -> u8 {
    [
        EXACT_STEM_SCORE,
        PREFIX_SCORE,
        WORD_START_SCORE,
        MIDDLE_SCORE,
        SPLIT_WORD_SCORE,
    ]
    .iter()
    .position(|lowest_score| score >= *lowest_score)
    .unwrap_or(5) as u8
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MatchKind {
    Literal,
    Typo,
}

/// Reused between names, so matching a name allocates nothing.
#[derive(Default)]
pub(super) struct MatchBuffers {
    folded_name: String,
    marks: Vec<u8>,
}

/// Decides whether a file name matches a query and how well. The index and the folders read
/// from the disk both use it, so they agree on every name.
pub(super) struct NameMatcher {
    phrase: Finder<'static>,
    words: Vec<QueryWord>,
    whole_words: bool,
    typo_tolerance: bool,
}

impl NameMatcher {
    /// Returns `None` for a blank query.
    pub(super) fn new(query: &str, whole_words: bool, typo_tolerance: bool) -> Option<Self> {
        let mut folded_query = String::new();
        fold_into(query, &mut folded_query);
        let texts = split_words(&folded_query);
        let phrase = if texts.iter().any(|(_, is_literal)| *is_literal) {
            let texts: Vec<&str> = texts.iter().map(|(text, _)| *text).collect();
            texts.join(" ")
        } else {
            folded_query.trim().to_string()
        };
        let mut words: Vec<QueryWord> = texts
            .iter()
            .map(|(text, is_literal)| match text.trim_matches('*') {
                _ if *is_literal => QueryWord::literal(text),
                "" => QueryWord::new(text),
                without_wildcards => QueryWord::new(without_wildcards),
            })
            .collect();

        // The dash in `report - final` and a bracket that is not closed yet should not hide
        // names, but a query made only of such characters has to find them.
        if words.iter().any(|word| !word.parts.is_empty()) {
            words.retain(|word| word.is_literal || !word.parts.is_empty());
        }

        (!words.is_empty()).then(|| Self {
            phrase: Finder::new(&phrase).into_owned(),
            words,
            whole_words,
            typo_tolerance: typo_tolerance && !whole_words,
        })
    }

    pub(super) fn finds_typos(&self) -> bool {
        self.typo_tolerance
            && self
                .words
                .iter()
                .filter(|word| !word.is_literal)
                .flat_map(|word| &word.parts)
                .any(|part| part.allowed_typos > 0)
    }

    pub(super) fn score(&self, name: &str, buffers: &mut MatchBuffers) -> Option<f32> {
        self.score_kind(name, MatchKind::Literal, buffers)
            .or_else(|| self.score_kind(name, MatchKind::Typo, buffers))
    }

    pub(super) fn score_kind(
        &self,
        name: &str,
        kind: MatchKind,
        buffers: &mut MatchBuffers,
    ) -> Option<f32> {
        fold_into(name, &mut buffers.folded_name);
        match kind {
            MatchKind::Literal => self.literal_score(name, buffers),
            MatchKind::Typo if self.typo_tolerance => self.typo_score(name, buffers),
            MatchKind::Typo => None,
        }
    }

    fn literal_score(&self, name: &str, buffers: &mut MatchBuffers) -> Option<f32> {
        let folded_name = buffers.folded_name.as_str();
        if !self.words.iter().all(|word| word.may_be_in(folded_name)) {
            return None;
        }

        mark_words(name, &mut buffers.marks);
        let marks = buffers.marks.as_slice();
        let placement = self
            .words
            .iter()
            .map(|word| word.placement(folded_name, marks, self.whole_words))
            .min()??;

        let phrase = self.phrase.needle();
        let phrase_position = self.phrase.find(folded_name.as_bytes());

        if phrase.len() == folded_name.len() && phrase_position == Some(0) {
            return Some(EXACT_NAME_SCORE);
        }
        if phrase_position == Some(0) && folded_name.rfind('.') == Some(phrase.len()) {
            return Some(EXACT_STEM_SCORE);
        }

        let placement_score = match placement {
            _ if phrase_position == Some(0) => PREFIX_SCORE,
            Placement::WordStart => WORD_START_SCORE,
            Placement::Middle => MIDDLE_SCORE,
            Placement::SplitWord => SPLIT_WORD_SCORE,
        };
        let phrase_bonus = if phrase_position.is_some() {
            PHRASE_BONUS
        } else {
            0.0
        };
        let coverage = (phrase.len() as f32 / folded_name.len() as f32).min(1.0);

        Some(placement_score + phrase_bonus + coverage * COVERAGE_BONUS)
    }

    fn typo_score(&self, name: &str, buffers: &mut MatchBuffers) -> Option<f32> {
        let folded_name = buffers.folded_name.as_str();
        let has_literal_words = self
            .words
            .iter()
            .filter(|word| word.is_literal)
            .all(|word| word.finder.find(folded_name.as_bytes()).is_some());
        if !has_literal_words {
            return None;
        }

        let name_chars = char_set(folded_name);
        let parts = || {
            self.words
                .iter()
                .filter(|word| !word.is_literal)
                .flat_map(|word| &word.parts)
        };

        // Every typo brings in at most one character the name does not have.
        let could_match = |part: &QueryPart| {
            (part.char_set & !name_chars).count_ones() as usize <= part.allowed_typos
                && (part.allowed_typos > 0 || part.is_in(folded_name))
        };
        if !parts().all(could_match) {
            return None;
        }

        let mut part_count = 0;
        let mut typo_count = 0;
        let mut similarity_sum = 0.0;
        buffers.marks.clear();

        for part in parts() {
            part_count += 1;
            if part.is_in(folded_name) {
                similarity_sum += 1.0;
                continue;
            }
            if buffers.marks.is_empty() {
                mark_words(name, &mut buffers.marks);
            }
            typo_count += 1;
            similarity_sum += part.typo_similarity(folded_name, &buffers.marks)?;
        }

        (typo_count > 0).then(|| MAX_TYPO_SCORE * similarity_sum / part_count as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(query: &str, name: &str) -> Option<f32> {
        NameMatcher::new(query, false, true)
            .unwrap()
            .score(name, &mut MatchBuffers::default())
    }

    fn matches_literally(query: &str, name: &str) -> bool {
        score(query, name).is_some_and(|score| score >= SPLIT_WORD_SCORE)
    }

    fn matches_whole_words(query: &str, name: &str) -> bool {
        NameMatcher::new(query, true, true)
            .unwrap()
            .score(name, &mut MatchBuffers::default())
            .is_some()
    }

    #[test]
    fn better_matches_score_higher() {
        let names = [
            "report",
            "report.pdf",
            "report final.pdf",
            "reporting-guide-2026.pdf",
            "my report.pdf",
            "quarterlyReport.pdf",
            "newsreporter.pdf",
            "reprot.pdf",
            "reprotings.pdf",
        ];
        let scores: Vec<f32> = names
            .iter()
            .map(|name| score("report", name).unwrap_or_else(|| panic!("{name} is not found")))
            .collect();

        assert!(
            scores.is_sorted_by(|better, worse| better > worse),
            "{scores:?}"
        );
        assert_eq!(
            scores.into_iter().map(match_rank).collect::<Vec<_>>(),
            [0, 0, 1, 1, 2, 2, 3, 5, 5]
        );
    }

    #[test]
    fn words_match_in_any_order_and_all_are_required() {
        assert!(matches_literally("report annual", "Annual_Report-2026.pdf"));
        assert!(matches_literally("2026 rep", "Annual_Report-2026.pdf"));
        assert_eq!(score("annual budget", "Annual_Report-2026.pdf"), None);
        assert!(
            score("annual report", "annual report.pdf")
                > score("report annual", "annual report.pdf")
        );
    }

    #[test]
    fn separators_and_brackets_are_matched_or_skipped() {
        for (query, name) in [
            ("report (1)", "report (1).pdf"),
            ("(1)", "report (1).pdf"),
            ("[draft]", "notes [draft].md"),
            ("report (", "report.pdf"),
            ("my-file", "my_file.txt"),
            ("report - final", "report final.txt"),
            ("*.js", "main.js"),
            ("*report*", "annual_reports.txt"),
            (".pdf", "report.pdf"),
            ("c++", "learn C++.txt"),
            ("(", "report (1).pdf"),
        ] {
            assert!(matches_literally(query, name), "{query} in {name}");
        }
        assert_eq!(score("(", "report.pdf"), None);
        assert_eq!(score("(1)", "report 1.pdf"), None);
        assert!(score("my-file", "amy-file.txt") > score("my-file", "my_file.txt"));
    }

    #[test]
    fn case_diacritics_and_unicode_forms_are_folded() {
        for (query, name) in [
            ("resume", "Résumé.pdf"),
            ("résumé", "Re\u{301}sume\u{301}.pdf"),
            ("отчет", "ОТЧЁТ.docx"),
            ("istanbul", "İSTANBUL.jpg"),
            ("strasse", "Straße.txt"),
            ("STRASSE", "straße.txt"),
            ("οδος", "ΟΔΟΣ.txt"),
            ("report", "Ｒｅｐｏｒｔ.txt"),
            ("ガイド", "カ\u{3099}イト\u{3099}.pdf"),
            (
                "한글",
                "\u{1112}\u{1161}\u{11ab}\u{1100}\u{1173}\u{11af}.hwp",
            ),
        ] {
            assert!(matches_literally(query, name), "{query} in {name}");
        }
    }

    #[test]
    fn quoted_text_is_matched_as_typed() {
        for (query, name) in [
            ("\"annual report\"", "The Annual Report.pdf"),
            ("\"kind:of\" 2026", "2026 kind:of blue.mp3"),
            ("\"annual rep", "annual report.pdf"),
            ("\"-\" annual", "annual - report.pdf"),
            ("7\" tablet", "tablet 7\".txt"),
            ("say \"", "say \"hi\".txt"),
            ("\"\" annual", "annual.pdf"),
        ] {
            assert!(matches_literally(query, name), "{query} in {name}");
        }
        assert_eq!(score("\"annual report\"", "annual_report.pdf"), None);
        assert_eq!(score("\"annual report\"", "report annual.pdf"), None);
        assert_eq!(score("\"annual reprot\"", "annual report.pdf"), None);
        assert_eq!(score("\"-\" annual", "annual.pdf"), None);
        assert!(score("\"annual report\" budgte", "budget annual report.pdf").is_some());
        assert_eq!(
            score("\"annual report\"", "annual report.pdf"),
            score("annual report", "annual report.pdf")
        );
        assert!(NameMatcher::new("\"\"", false, true).is_none());
    }

    #[test]
    fn whole_word_search_needs_complete_words() {
        assert!(matches_whole_words("exile", "Exile by Someone.jpg"));
        assert!(matches_whole_words("report", "report(1).pdf"));
        assert!(matches_whole_words("my-file", "my_file.txt"));
        assert!(!matches_whole_words("exile", "Exiled by Someone.jpg"));
        assert!(!matches_whole_words(
            "exile missing",
            "Exile by Someone.jpg"
        ));
        assert!(!matches_whole_words("(", "report.pdf"));
    }

    #[test]
    fn typos_are_limited_by_word_length() {
        assert!(score("quartrely", "QuarterlyReport.xlsx").is_some());
        assert!(score("budgte", "budget.txt").is_some());
        assert!(score("reprot", "report2026.txt").is_some());
        assert_eq!(score("budget", "widget"), None);
        assert_eq!(score("cat", "car.txt"), None);
        assert_eq!(score("2025", "2026"), None);
        assert_eq!(
            NameMatcher::new("budgte", false, false)
                .unwrap()
                .score("budget.txt", &mut MatchBuffers::default()),
            None
        );
    }
}
