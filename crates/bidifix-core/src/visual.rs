use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::report::{ChangeKind, FixReport};
use crate::script::{fold_arabic, is_arabic_letter, is_arabicish, COMMON_ARABIC_WORDS};

/// Reverse high-confidence visual-order Arabic runs.
///
/// PDF extractors and some legacy Windows apps store Arabic in visual order:
/// letters and words are already reversed for display. This pass normalizes the
/// run, compares it with its reverse against a small common-word list, and only
/// rewrites the run when the reversed form is clearly more likely.
pub(crate) fn repair(input: &str, report: &mut FixReport) -> String {
    if input.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(input.len());
    let mut reversed = 0usize;
    let mut in_fence = false;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }

        let trimmed = line.trim_start();
        let is_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if is_fence {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence || is_indented_code(line) {
            out.push_str(line);
            continue;
        }

        let (repaired, count) = repair_line(line);
        reversed += count;
        out.push_str(&repaired);
    }

    report.add(ChangeKind::VisualOrder, reversed);
    out
}

fn repair_line(line: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut last = 0usize;
    let mut reversed = 0usize;

    for (start, end) in arabic_spans(line) {
        out.push_str(&line[last..start]);
        let span = &line[start..end];
        if should_reverse(span) {
            out.push_str(&reverse_graphemes(span));
            reversed += 1;
        } else {
            out.push_str(span);
        }
        last = end;
    }
    out.push_str(&line[last..]);

    (out, reversed)
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

fn arabic_spans(input: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0usize;

    for (index, ch) in input.char_indices() {
        if is_arabicish(ch) || ch == ' ' || ch == '\t' {
            if start.is_none() {
                start = Some(index);
            }
            end = index + ch.len_utf8();
        } else if let Some(span_start) = start.take() {
            push_trimmed_span(input, span_start, end, &mut spans);
        }
    }

    if let Some(span_start) = start {
        push_trimmed_span(input, span_start, end, &mut spans);
    }

    spans
}

fn push_trimmed_span(input: &str, mut start: usize, mut end: usize, spans: &mut Vec<(usize, usize)>) {
    while start < end {
        let ch = input[start..].chars().next().expect("span start is a char boundary");
        if ch == ' ' || ch == '\t' {
            start += ch.len_utf8();
        } else {
            break;
        }
    }
    while end > start {
        let ch = input[..end]
            .chars()
            .next_back()
            .expect("span end is a char boundary");
        if ch == ' ' || ch == '\t' {
            end -= ch.len_utf8();
        } else {
            break;
        }
    }

    if end <= start {
        return;
    }

    let letters = input[start..end]
        .chars()
        .filter(|ch| is_arabic_letter(*ch))
        .count();
    if letters >= 2 {
        spans.push((start, end));
    }
}

fn should_reverse(span: &str) -> bool {
    let normalized: String = span.nfkc().collect();
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.is_empty() {
        return false;
    }

    let original_score = score_words(words.iter().copied());
    if original_score == words.len() {
        return false;
    }

    let reversed_words: Vec<String> = words
        .iter()
        .rev()
        .map(|word| reverse_graphemes(word))
        .collect();
    let reversed_score = score_words(reversed_words.iter().map(String::as_str));

    reversed_score > original_score && reversed_score > 0
}

fn score_words<'a>(words: impl Iterator<Item = &'a str>) -> usize {
    words
        .filter(|word| {
            let folded = fold_arabic(word);
            !folded.is_empty() && COMMON_ARABIC_WORDS.contains(&folded)
        })
        .count()
}

fn reverse_graphemes(text: &str) -> String {
    text.graphemes(true).rev().collect()
}
