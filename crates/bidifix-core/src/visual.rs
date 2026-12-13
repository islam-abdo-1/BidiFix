use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::layout::arabic_score;
use crate::report::{ChangeKind, FixReport};
use crate::script::{
    fold_arabic, is_arabic_letter, is_arabicish, COMMON_ARABIC_PHRASES, COMMON_ARABIC_WORDS,
};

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

/// Byte ranges enclosed by explicit directional embeddings/overrides or
/// isolates (U+202A..U+202E, U+2066..U+2069), terminators included.
/// Text inside them is explicitly ordered and must not be reversed.
fn explicit_override_ranges(line: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut stack: Vec<u8> = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in line.char_indices() {
        match ch {
            '\u{202A}' | '\u{202B}' | '\u{202D}' | '\u{202E}' => {
                if stack.is_empty() {
                    start = Some(index);
                }
                stack.push(0);
            }
            '\u{2066}' | '\u{2067}' | '\u{2068}' => {
                if stack.is_empty() {
                    start = Some(index);
                }
                stack.push(1);
            }
            '\u{202C}' => {
                if let Some(pos) = stack.iter().rposition(|kind| *kind == 0) {
                    stack.remove(pos);
                    if stack.is_empty() {
                        if let Some(s) = start.take() {
                            ranges.push((s, index + ch.len_utf8()));
                        }
                    }
                }
            }
            '\u{2069}' => {
                if let Some(pos) = stack.iter().rposition(|kind| *kind == 1) {
                    stack.remove(pos);
                    if stack.is_empty() {
                        if let Some(s) = start.take() {
                            ranges.push((s, index + ch.len_utf8()));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        ranges.push((s, line.len()));
    }
    ranges
}

fn repair_line(line: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut last = 0usize;
    let mut reversed = 0usize;

    let overrides = explicit_override_ranges(line);
    for (start, end) in arabic_spans(line) {
        out.push_str(&line[last..start]);
        let span = &line[start..end];
        let corrected = if overrides.iter().any(|(os, oe)| start < *oe && *os < end) {
            None
        } else {
            corrected_span(span)
        };
        match corrected {
            Some(corrected) => {
                out.push_str(&corrected);
                reversed += 1;
            }
            None => out.push_str(span),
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

fn corrected_span(span: &str) -> Option<String> {
    // Tatweel-bearing spans are never reversed: elongation is a deliberate
    // styling choice, and reversing around it corrupts words like الـ.
    if span.contains('\u{0640}') {
        return None;
    }
    // NFC, not NFKC: lexicon scoring folds presentation forms itself
    // (script::fold_arabic), and NFKC here could leak compatibility
    // rewrites (²→2, ½→1⁄2) into a reversed span's output words.
    let normalized: String = span.nfc().collect();
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }

    let original_score = score_sequence(words.iter().copied());
    let full_reverse = reverse_graphemes(span);
    let word_reverse = words.iter().rev().copied().collect::<Vec<_>>().join(" ");

    // Per-word orientation: the layout stage may already have flipped
    // some tokens (ابحرم→مرحبا), leaving a span whose remaining words are
    // still letter-reversed. Flip each word's letters only when the
    // flipped form is a common word and the current form is not, then
    // try both word orders. The gates below are unchanged, so correct
    // spans (whose words are common as-is) keep their orientation.
    let oriented: Vec<String> = words
        .iter()
        .map(|word| {
            let reversed = reverse_graphemes(word);
            let rev_common = COMMON_ARABIC_WORDS.contains(&fold_arabic(&reversed));
            let orig_common = COMMON_ARABIC_WORDS.contains(&fold_arabic(word));
            // Dictionary support, or a trigram-plausibility flip: the
            // reversed form reads like Arabic and the current form does
            // not (اليزج → جزيلا, رونلا → النور).
            let use_reversed = (rev_common && !orig_common)
                || (crate::layout::arabic_trigram_plausible(&reversed)
                    && !crate::layout::arabic_trigram_plausible(word));
            if use_reversed {
                reversed
            } else {
                (*word).to_string()
            }
        })
        .collect();
    let per_word = oriented.join(" ");
    let per_word_rev = oriented.iter().rev().cloned().collect::<Vec<_>>().join(" ");

    let full_score = score_sequence(full_reverse.split_whitespace());
    let word_score = score_sequence(word_reverse.split_whitespace());
    let per_word_score = score_sequence(per_word.split_whitespace());
    let per_word_rev_score = score_sequence(per_word_rev.split_whitespace());

    let candidates = [
        (&full_reverse, full_score),
        (&word_reverse, word_score),
        (&per_word, per_word_score),
        (&per_word_rev, per_word_rev_score),
    ];
    let (candidate, candidate_score) = candidates
        .into_iter()
        .max_by_key(|(_, score)| *score)
        .unwrap_or((&full_reverse, full_score));

    // Require real evidence, not a single coincidental dictionary word. A
    // correct span such as "وبعدين احسب ال" reversed starts with "لا", which
    // is itself a common word, and must not be rewritten on that alone.
    // Structural alternative for the full grapheme reverse: at least two
    // dictionary words in the reversed form AND a large Arabic-score gain
    // over the original (visual copies score far better as Arabic when
    // read in logical order). Correct spans fail the dictionary floor or
    // lose Arabic score when reversed, so they stay untouched.
    let full_reverse_accept = candidate == &full_reverse && {
        let orig_arabic: i32 = words.iter().map(|word| arabic_score(word)).sum();
        let rev_arabic: i32 = full_reverse.split_whitespace().map(arabic_score).sum();
        candidate_score >= 20 && rev_arabic >= orig_arabic + 60
    };
    if (candidate_score >= MIN_REVERSE_SCORE && candidate_score > original_score + 10)
        || full_reverse_accept
    {
        Some(candidate.to_string())
    } else {
        None
    }
}

/// Minimum combined common-word/phrase score a reversal must reach. One
/// common word scores 10 and one known two-word phrase scores 45, so 25
/// demands at least a phrase-level match or several known words.
const MIN_REVERSE_SCORE: i32 = 25;

fn score_sequence<'a>(words: impl Iterator<Item = &'a str>) -> i32 {
    let folded: Vec<String> = words
        .map(fold_arabic)
        .filter(|word| !word.is_empty())
        .collect();
    if folded.is_empty() {
        return 0;
    }

    let mut score = 0i32;
    for word in &folded {
        if COMMON_ARABIC_WORDS.contains(word) {
            score += 10;
        }
    }

    for pair in folded.windows(2) {
        let phrase = format!("{} {}", pair[0], pair[1]);
        if COMMON_ARABIC_PHRASES.contains(&phrase) {
            score += 25;
        }
    }

    score
}

fn reverse_graphemes(text: &str) -> String {
    text.graphemes(true).rev().collect()
}

#[cfg(test)]
mod tests {
    use crate::{fix, FixOptions};

    fn run(input: &str) -> String {
        fix(input, &FixOptions::default())
            .expect("fix succeeds")
            .text
    }

    #[test]
    fn does_not_reverse_correct_arabic_before_a_latin_word() {
        // The span ends in the fragment "ال" attached to "loss". Reversing it
        // would start with "لا", a common word, but that is not evidence the
        // span is in visual order.
        let input = "استخدم الدالة `softmax(x)` وبعدين احسب الloss.";
        assert_eq!(run(input), input);
    }

    #[test]
    fn still_repairs_visual_order_phrases() {
        assert_eq!(run("ملاعلاب ابحرم"), "مرحبا بالعالم");
        assert_eq!(run("العالم مرحبا"), "مرحبا العالم");
    }

    #[test]
    fn debug_rev1_internals() {
        // TEMPORARY diagnostic (removed once the cause is known):
        // dump span candidates for the battery-v2 visual cases.
        use super::{corrected_span, reverse_graphemes, score_sequence};
        use crate::script::{fold_arabic, COMMON_ARABIC_WORDS};
        let mut report = String::new();
        for span in [
            "يد ةركفلل ريبك ناسحتسا هدنع",
            "ةركفلل ريبك",
            "يد هدنع",
            "امام اي ةدراهنلا هيا ىشعتته",
        ] {
            let words: Vec<&str> = span.split_whitespace().collect();
            let full_reverse = reverse_graphemes(span);
            let oriented: Vec<String> = words
                .iter()
                .map(|word| {
                    let reversed = reverse_graphemes(word);
                    let rev_common = COMMON_ARABIC_WORDS.contains(&fold_arabic(&reversed));
                    let orig_common = COMMON_ARABIC_WORDS.contains(&fold_arabic(word));
                    let use_reversed = (rev_common && !orig_common)
                        || (crate::layout::arabic_trigram_plausible(&reversed)
                            && !crate::layout::arabic_trigram_plausible(word));
                    format!(
                        "{word}->rev={reversed},rc={rev_common},oc={orig_common},use={use_reversed},out={}",
                        if use_reversed { &reversed } else { word }
                    )
                })
                .collect();
            let opts = FixOptions::default();
            let mut freport = crate::report::FixReport::default();
            let post_layout = crate::layout::repair(span, &opts, &mut freport);
            report.push_str(&format!(
                "\nSPAN {span:?} post_layout={post_layout:?} corrected={corrected:?} full={full_reverse:?} full_score={} orig_score={} oriented={oriented:?}",
                score_sequence(full_reverse.split_whitespace()),
                score_sequence(words.iter().copied()),
                corrected = corrected_span(&post_layout),
            ));
        }
        panic!("DEBUG{report}");
    }
}
