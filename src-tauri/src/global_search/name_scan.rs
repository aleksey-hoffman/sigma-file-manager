// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Finds names by reading every distinct name in the index. Tokens and n-grams would miss some
//! substrings or grow the index several times over, while the term dictionary of `name_lower`
//! already holds each lowercase name once and is fast enough to read in full on every search.

use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};
use tantivy::columnar::Column;
use tantivy::postings::TermInfo;
use tantivy::schema::IndexRecordOption;
use tantivy::{
    DocAddress, DocId, DocSet, InvertedIndexReader, Searcher, SegmentReader, TERMINATED,
};

use super::filter::{EntryFilter, WantedTypes};
use super::matching::MatchBuffers;
use super::state::GlobalSearchIndexFields;

const NAMES_PER_TASK: u64 = 8192;
const CANCEL_CHECK_EVERY_NAMES: usize = 1024;

struct Segment<'a> {
    reader: &'a SegmentReader,
    names: std::sync::Arc<InvertedIndexReader>,
    is_file: Column<u64>,
    is_dir: Column<u64>,
    modified_time: Column<u64>,
}

struct NameMatch {
    score: f32,
    wanted_types: WantedTypes,
    segment_index: usize,
    name_ordinal: u64,
}

struct Candidate {
    score: f32,
    modified_time: u64,
    address: DocAddress,
}

fn open_segments<'a>(
    searcher: &'a Searcher,
    fields: &GlobalSearchIndexFields,
) -> tantivy::Result<Vec<Segment<'a>>> {
    searcher
        .segment_readers()
        .iter()
        .map(|reader| {
            Ok(Segment {
                reader,
                names: reader.inverted_index(fields.name_lower)?,
                is_file: numbers(reader, fields.is_file)?,
                is_dir: numbers(reader, fields.is_dir)?,
                modified_time: numbers(reader, fields.modified_time)?,
            })
        })
        .collect()
}

fn split_into_tasks(segments: &[Segment<'_>]) -> Vec<(usize, Range<u64>)> {
    segments
        .iter()
        .enumerate()
        .flat_map(|(segment_index, segment)| {
            let name_count = segment.names.terms().num_terms() as u64;
            (0..name_count)
                .step_by(NAMES_PER_TASK as usize)
                .map(move |start| {
                    let end = (start + NAMES_PER_TASK).min(name_count);
                    (segment_index, start..end)
                })
        })
        .collect()
}

/// The entries whose lowercase names score best, at most `limit` of them, best first.
pub(super) fn find_candidates(
    searcher: &Searcher,
    fields: &GlobalSearchIndexFields,
    filter: &EntryFilter,
    limit: usize,
    request: &AtomicBool,
    score_name: impl Fn(&str, &mut MatchBuffers) -> Option<f32> + Sync,
) -> tantivy::Result<Vec<DocAddress>> {
    let segments = open_segments(searcher, fields)?;

    let mut matches = split_into_tasks(&segments)
        .into_par_iter()
        .map(|(segment_index, ordinals)| {
            let mut task_matches = Vec::new();
            let mut buffers = MatchBuffers::default();
            scan_names(
                &segments[segment_index],
                ordinals,
                filter,
                request,
                |name, wanted_types, name_ordinal, _| {
                    if let Some(score) = score_name(name, &mut buffers) {
                        task_matches.push(NameMatch {
                            score,
                            wanted_types,
                            segment_index,
                            name_ordinal,
                        });
                    }
                    Ok(())
                },
            )?;
            tantivy::Result::Ok(task_matches)
        })
        .try_reduce(Vec::new, |mut all_matches, mut task_matches| {
            if all_matches.len() < task_matches.len() {
                std::mem::swap(&mut all_matches, &mut task_matches);
            }
            all_matches.append(&mut task_matches);
            Ok(all_matches)
        })?;

    matches.par_sort_unstable_by(|match_a, match_b| match_b.score.total_cmp(&match_a.score));

    let mut candidates: Vec<Candidate> = Vec::new();

    for equal_matches in matches.chunk_by(|match_a, match_b| match_a.score == match_b.score) {
        if candidates.len() >= limit || request.load(Ordering::Relaxed) {
            break;
        }
        for name_match in equal_matches {
            collect_entries(&segments, name_match, &mut candidates)?;
        }
    }

    candidates.sort_unstable_by(|candidate_a, candidate_b| {
        candidate_b
            .score
            .total_cmp(&candidate_a.score)
            .then_with(|| candidate_b.modified_time.cmp(&candidate_a.modified_time))
    });
    candidates.truncate(limit);

    Ok(candidates
        .into_iter()
        .map(|candidate| candidate.address)
        .collect())
}

/// The most recently changed entries that pass the filter, newest first.
pub(super) fn find_newest(
    searcher: &Searcher,
    fields: &GlobalSearchIndexFields,
    filter: &EntryFilter,
    limit: usize,
    request: &AtomicBool,
) -> tantivy::Result<Vec<DocAddress>> {
    let segments = open_segments(searcher, fields)?;
    let keep_newest = |newest: &mut BinaryHeap<Reverse<(u64, DocAddress)>>, entry| {
        if newest.len() < limit {
            newest.push(Reverse(entry));
        } else if newest.peek().is_some_and(|Reverse(oldest)| entry > *oldest) {
            newest.pop();
            newest.push(Reverse(entry));
        }
    };

    let newest = split_into_tasks(&segments)
        .into_par_iter()
        .map(|(segment_index, ordinals)| {
            let segment = &segments[segment_index];
            let mut newest = BinaryHeap::new();
            scan_names(
                segment,
                ordinals,
                filter,
                request,
                |_, wanted_types, _, term_info| {
                    visit_entries(
                        segment,
                        term_info,
                        wanted_types,
                        |document, modified_time| {
                            let address = DocAddress::new(segment_index as u32, document);
                            keep_newest(&mut newest, (modified_time, address));
                        },
                    )
                },
            )?;
            Ok(newest)
        })
        .try_reduce(BinaryHeap::new, |mut all_newest, task_newest| {
            for Reverse(entry) in task_newest {
                keep_newest(&mut all_newest, entry);
            }
            tantivy::Result::Ok(all_newest)
        })?;

    Ok(newest
        .into_sorted_vec()
        .into_iter()
        .map(|Reverse((_, address))| address)
        .collect())
}

fn numbers(reader: &SegmentReader, field: tantivy::schema::Field) -> tantivy::Result<Column<u64>> {
    reader
        .fast_fields()
        .u64(reader.schema().get_field_name(field))
}

/// Visits the names that pass the filter with the types their entries need, their ordinals and
/// where their entries are listed.
fn scan_names(
    segment: &Segment<'_>,
    ordinals: Range<u64>,
    filter: &EntryFilter,
    request: &AtomicBool,
    mut visit: impl FnMut(&str, WantedTypes, u64, &TermInfo) -> tantivy::Result<()>,
) -> tantivy::Result<()> {
    if request.load(Ordering::Relaxed) {
        return Ok(());
    }

    let names = segment.names.terms();
    let mut first_name = Vec::new();
    names.ord_to_term(ordinals.start, &mut first_name)?;
    let mut stream = names.range().ge(first_name).into_stream()?;

    for scanned_count in 0..(ordinals.end - ordinals.start) as usize {
        let was_cancelled = scanned_count.is_multiple_of(CANCEL_CHECK_EVERY_NAMES)
            && request.load(Ordering::Relaxed);
        if was_cancelled || !stream.advance() {
            break;
        }
        let Ok(name) = std::str::from_utf8(stream.key()) else {
            continue;
        };
        let wanted_types = filter.wanted_types(name);
        if !wanted_types.is_empty() {
            visit(name, wanted_types, stream.term_ord(), stream.value())?;
        }
    }

    Ok(())
}

fn collect_entries(
    segments: &[Segment<'_>],
    name_match: &NameMatch,
    candidates: &mut Vec<Candidate>,
) -> tantivy::Result<()> {
    let segment = &segments[name_match.segment_index];
    let names = segment.names.terms();
    let mut name = Vec::new();
    names.ord_to_term(name_match.name_ordinal, &mut name)?;
    let Some(term_info) = names.get(&name)? else {
        return Ok(());
    };

    visit_entries(
        segment,
        &term_info,
        name_match.wanted_types,
        |document, modified_time| {
            candidates.push(Candidate {
                score: name_match.score,
                modified_time,
                address: DocAddress::new(name_match.segment_index as u32, document),
            });
        },
    )
}

fn visit_entries(
    segment: &Segment<'_>,
    term_info: &TermInfo,
    wanted_types: WantedTypes,
    mut visit: impl FnMut(DocId, u64),
) -> tantivy::Result<()> {
    let mut postings = segment
        .names
        .read_postings_from_terminfo(term_info, IndexRecordOption::Basic)?;

    while postings.doc() != TERMINATED {
        let document = postings.doc();
        let is_set = |column: &Column<u64>| column.first(document) == Some(1);

        if !segment.reader.is_deleted(document)
            && wanted_types.includes(is_set(&segment.is_file), is_set(&segment.is_dir))
        {
            visit(document, segment.modified_time.first(document).unwrap_or(0));
        }
        postings.advance();
    }

    Ok(())
}
