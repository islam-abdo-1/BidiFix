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
pub(crate) fn repair(input: &str, report: &mut FixReport, explicit: bool) -> String {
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

        let (repaired, count) = repair_line(line, explicit);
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

fn repair_line(line: &str, explicit: bool) -> (String, usize) {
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
            corrected_span(span, explicit)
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

fn push_trimmed_span(
    input: &str,
    mut start: usize,
    mut end: usize,
    spans: &mut Vec<(usize, usize)>,
) {
    while start < end {
        let ch = input[start..]
            .chars()
            .next()
            .expect("span start is a char boundary");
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

fn corrected_span(span: &str, explicit: bool) -> Option<String> {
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

    // Canonicalize kinds by text: a candidate whose text equals the full
    // grapheme reverse IS a full reverse structurally, whatever produced it.
    let kind_of = |text: &str, kind: SpanKind| {
        if text == full_reverse {
            SpanKind::FullReverse
        } else {
            kind
        }
    };
    let candidates = [
        SpanCandidate {
            kind: SpanKind::FullReverse,
            text: &full_reverse,
            score: full_score,
            dict_score: dict_word_score(full_reverse.split_whitespace()),
        },
        SpanCandidate {
            kind: kind_of(&word_reverse, SpanKind::WordReverse),
            text: &word_reverse,
            score: word_score,
            dict_score: dict_word_score(word_reverse.split_whitespace()),
        },
        SpanCandidate {
            kind: kind_of(&per_word, SpanKind::PerWord),
            text: &per_word,
            score: per_word_score,
            dict_score: dict_word_score(per_word.split_whitespace()),
        },
        SpanCandidate {
            kind: kind_of(&per_word_rev, SpanKind::PerWordReverse),
            text: &per_word_rev,
            score: per_word_rev_score,
            dict_score: dict_word_score(per_word_rev.split_whitespace()),
        },
    ];
    let original_dict_score = dict_word_score(words.iter().copied());

    // Structural evidence for the full reverse: at least two dictionary
    // words in the reversed form AND a large Arabic-score gain over the
    // original (visual copies score far better as Arabic when read in
    // logical order). Correct spans fail the dictionary floor or lose
    // Arabic score when reversed, so they stay untouched.
    let orig_arabic: i32 = words.iter().map(|word| arabic_score(word)).sum();
    let rev_arabic: i32 = full_reverse.split_whitespace().map(arabic_score).sum();
    let structural_ok = rev_arabic >= orig_arabic + 60;

    select_span_candidate(
        original_score,
        original_dict_score,
        words.len(),
        &candidates,
        structural_ok,
        explicit,
    )
    .map(|idx| candidates[idx].text.to_string())
}

/// Which rewrite of a span produced a candidate text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpanKind {
    FullReverse,
    WordReverse,
    PerWord,
    PerWordReverse,
}

struct SpanCandidate<'a> {
    kind: SpanKind,
    text: &'a str,
    score: i32,
    /// Dictionary-word component of `score` (10 per known word, no
    /// phrase points). Kept separate so a phrase-only gain cannot
    /// pass the eligibility gate on its own (see select_span_candidate).
    dict_score: i32,
}

/// Tie margin for span candidate scores. Scores are built from 10 points
/// per dictionary word and 25 per known phrase, so a difference below 5
/// is less than half a word's worth of evidence and counts as a tie.
const TIE_EPSILON: i32 = 4;

/// Pure decision: given the original span score and the candidate
/// rewrites, pick the winning candidate index or `None` (leave the span
/// unchanged). Extracted from `corrected_span` so the tie rules are
/// unit-testable without the rest of the pipeline.
///
/// Eligibility: a candidate needs score >= 25 and more than
/// original + 10, plus order evidence that is not a lone accidental
/// phrase match. Order evidence has two acceptable forms:
/// (a) a strictly higher dictionary-word score than the original —
///     the reversal makes more words recognizable, which is direct
///     evidence the order (or letters) were wrong; or
/// (b) a net phrase gain of at least ceil((words - 1) / 2) — phrase
///     matches are the only order-sensitive evidence in the score,
///     and a span offers (words - 1) adjacent pairs where one can
///     match by chance, so a single matched bigram in a long span is
///     expected under the null and must not flip it, while in a
///     two-word span the single pair IS the order decision and one
///     match is the whole evidence. The required net gain therefore
///     scales with the number of pairs the null had to work with.
/// The one exception is the full grapheme reverse, which may also
/// qualify structurally (score >= 20 with a large whole-span
/// Arabic-score gain, computed by the caller): there the gain is
/// measured over every word's Arabic-score, not one bigram.
///
/// Structural precedence: an eligible full grapheme reverse whose
/// whole-span Arabic-score gain holds wins in both modes when it is
/// within one dictionary word (10 points) of the best score.
/// It is the exact inverse of visual-order copying, while per-word
/// candidates are composites that can outscore it by keeping
/// reversed-letter tokens that happen to be dictionary words in
/// both readings. When the full reverse does not pass structurally
/// (e.g. the layout stage already flipped some tokens), per-word
/// candidates decide on their own eligibility as before.
///
/// Ties (top eligible candidates within `TIE_EPSILON`):
/// - if the full reverse is among them and its structural evidence
///   holds, it wins in both modes: whole-span Arabic-score gain is
///   span-level evidence, not a single word's luck;
/// - in explicit mode (the user selected this text and asked for the
///   bidi/visual fix), the remaining tie is broken by structural
///   priority: full reverse, then per-word-reversed, then word order,
///   then per-word;
/// - in automatic mode a tie without structural evidence fails safe:
///   the span is left unchanged.
fn select_span_candidate(
    original_score: i32,
    original_dict_score: i32,
    span_words: usize,
    candidates: &[SpanCandidate<'_>],
    structural_ok: bool,
    explicit: bool,
) -> Option<usize> {
    // Phrase points are the residual score - dict_score, in 25s.
    let phrase_count = |score: i32, dict_score: i32| (score - dict_score) / 25;
    let original_phrases = phrase_count(original_score, original_dict_score);
    let required_net_phrases = (span_words.saturating_sub(1)).div_ceil(2) as i32;
    let eligible = |c: &SpanCandidate<'_>| {
        let dict_gain = c.dict_score > original_dict_score;
        let phrase_gain =
            phrase_count(c.score, c.dict_score) - original_phrases >= required_net_phrases;
        (c.score >= MIN_REVERSE_SCORE
            && c.score > original_score + 10
            && (dict_gain || phrase_gain))
            || (c.kind == SpanKind::FullReverse && structural_ok && c.score >= 20)
    };
    let mut best: Option<usize> = None;
    for (i, c) in candidates.iter().enumerate() {
        if eligible(c) && best.map_or(true, |b| c.score > candidates[b].score) {
            best = Some(i);
        }
    }
    let best = best?;
    // Structural precedence (see the doc comment): an eligible full
    // reverse with whole-span Arabic-score evidence beats per-word
    // composites even when they score one dictionary word higher by
    // keeping both-readings-are-words tokens unflipped.
    let best_score = candidates[best].score;
    if structural_ok {
        if let Some(i) = candidates.iter().position(|c| {
            c.kind == SpanKind::FullReverse && eligible(c) && c.score + 10 >= best_score
        }) {
            return Some(i);
        }
    }
    // Distinct texts tied at the top (within epsilon).
    let tied: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, c)| eligible(c) && c.score >= best_score - TIE_EPSILON)
        .map(|(i, _)| i)
        .collect();
    let distinct_texts: Vec<&str> = tied.iter().map(|&i| candidates[i].text).collect();
    let mut uniq: Vec<&str> = Vec::new();
    for t in distinct_texts {
        if !uniq.contains(&t) {
            uniq.push(t);
        }
    }
    if uniq.len() <= 1 {
        // One distinct winning text; prefer the full-reverse entry when
        // several kinds produced it.
        if let Some(i) = tied
            .iter()
            .copied()
            .find(|&i| candidates[i].kind == SpanKind::FullReverse)
        {
            return Some(i);
        }
        return Some(best);
    }
    if structural_ok {
        if let Some(i) = tied
            .iter()
            .copied()
            .find(|&i| candidates[i].kind == SpanKind::FullReverse)
        {
            return Some(i);
        }
    }
    if explicit {
        for kind in [
            SpanKind::FullReverse,
            SpanKind::PerWordReverse,
            SpanKind::WordReverse,
            SpanKind::PerWord,
        ] {
            if let Some(i) = tied.iter().copied().find(|&i| candidates[i].kind == kind) {
                return Some(i);
            }
        }
    }
    None
}

/// Minimum combined common-word/phrase score a reversal must reach. One
/// common word scores 10 and one known two-word phrase scores 45, so 25
/// demands at least a phrase-level match or several known words.
const MIN_REVERSE_SCORE: i32 = 25;

/// Dictionary-word component of `score_sequence` (10 per known word,
/// no phrase points), used by the phrase-only-gain gate.
fn dict_word_score<'a>(words: impl Iterator<Item = &'a str>) -> i32 {
    words
        .map(fold_arabic)
        .filter(|word| !word.is_empty())
        .map(|word| {
            if COMMON_ARABIC_WORDS.contains(word.as_str()) {
                10
            } else {
                0
            }
        })
        .sum()
}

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
    fn span_structural_full_reverse_beats_higher_per_word_score() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        // Per-word composites outscore the full reverse by keeping
        // both-readings-are-words tokens; with structural evidence
        // the exact inverse still wins.
        let candidates = [
            SpanCandidate {
                kind: SpanKind::FullReverse,
                text: "أ",
                score: 140,
                dict_score: 140,
            },
            SpanCandidate {
                kind: SpanKind::PerWordReverse,
                text: "ب",
                score: 150,
                dict_score: 150,
            },
        ];
        assert_eq!(
            select_span_candidate(50, 50, 16, &candidates, true, false),
            Some(0)
        );
        // Without structural evidence the higher score stands.
        assert_eq!(
            select_span_candidate(50, 50, 16, &candidates, false, false),
            Some(1)
        );
        // Far behind on score (per-token letter reversal, order
        // already logical): the exact-inverse prior is worth at
        // most one dictionary word, so the higher score wins.
        let far_behind = [
            SpanCandidate {
                kind: SpanKind::FullReverse,
                text: "أ",
                score: 20,
                dict_score: 20,
            },
            SpanCandidate {
                kind: SpanKind::PerWord,
                text: "ب",
                score: 45,
                dict_score: 20,
            },
        ];
        assert_eq!(
            select_span_candidate(0, 0, 2, &far_behind, true, false),
            Some(1)
        );
    }

    #[test]
    fn corrected_span_repairs_rejected_validation_spans() {
        // The three validation visual-order spans the full pipeline
        // previously left unchanged (EXPERIMENTS E10/E14). Calling
        // corrected_span directly separates span scoring from the
        // layout stage: acceptance here + rejection in run() would
        // indict the layout stage; rejection here indicts scoring.
        use super::corrected_span;
        for (input, expected) in [
            (
                "تيشمو هتباسو كحرف ىف كلصقرا ىنا ينم دعو كل و هجاح كنم بلط شدحم اهدر ناك",
                "كان ردها محدش طلب منك حاجه و لك وعد مني انى ارقصلك فى فرحك وسابته ومشيت",
            ),
            (
                "رتسلاب رمأ انبر الو هضرب لمكأ اه",
                "ها أكمل برضه ولا ربنا أمر بالستر",
            ),
            (
                "شاهلونيم نكمم نيدباعلا ربكأ لا ةتوملا تام",
                "مات الموتة ال أكبر العابدين ممكن مينولهاش",
            ),
        ] {
            assert_eq!(corrected_span(input, false).as_deref(), Some(expected));
        }
    }

    #[test]
    fn still_repairs_visual_order_phrases() {
        assert_eq!(run("ملاعلاب ابحرم"), "مرحبا بالعالم");
        assert_eq!(run("العالم مرحبا"), "مرحبا العالم");
    }

    #[test]
    fn repairs_genuinely_reversed_known_sentences_in_auto() {
        // The phrase-gain gate must not break legitimate reversals:
        // (a) letters+order reversed, original tokens are not
        // dictionary words, the corrective reading is fully known
        // (dictionary gain > 0) -> repairs in automatic mode;
        // (b) only word order reversed (layout already fixed the
        // letters), dictionary tied, one net phrase in a two-word
        // span -> repairs via the scaled phrase rule.
        assert_eq!(run("ملاعلاب ابحرم"), "مرحبا بالعالم");
        assert_eq!(run("ابحرم ملاعلاب"), "مرحبا بالعالم");
        assert_eq!(run("العالم مرحبا"), "مرحبا العالم");
    }

    // Pure tie-breaking rules for select_span_candidate (abstract
    // texts/scores; no lexicon involved). Epsilon = 4 (see the
    // constant): scores differ by <5 only on a near-exact tie.
    #[test]
    fn span_tie_auto_fails_safe_without_structural_evidence() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        let candidates = [
            SpanCandidate {
                kind: SpanKind::FullReverse,
                text: "أ",
                score: 40,
                dict_score: 40,
            },
            SpanCandidate {
                kind: SpanKind::PerWordReverse,
                text: "ب",
                score: 40,
                dict_score: 40,
            },
        ];
        assert_eq!(
            select_span_candidate(0, 0, 4, &candidates, false, false),
            None
        );
    }

    #[test]
    fn span_tie_structural_full_reverse_wins_in_auto() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        let candidates = [
            SpanCandidate {
                kind: SpanKind::FullReverse,
                text: "أ",
                score: 40,
                dict_score: 40,
            },
            SpanCandidate {
                kind: SpanKind::PerWordReverse,
                text: "ب",
                score: 40,
                dict_score: 40,
            },
        ];
        assert_eq!(
            select_span_candidate(0, 0, 4, &candidates, true, false),
            Some(0)
        );
    }

    #[test]
    fn span_tie_explicit_uses_structural_priority() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        let candidates = [
            SpanCandidate {
                kind: SpanKind::WordReverse,
                text: "أ",
                score: 40,
                dict_score: 40,
            },
            SpanCandidate {
                kind: SpanKind::PerWordReverse,
                text: "ب",
                score: 40,
                dict_score: 40,
            },
        ];
        assert_eq!(
            select_span_candidate(0, 0, 4, &candidates, false, true),
            Some(1)
        );
    }

    #[test]
    fn span_clear_winner_and_gates() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        let candidates = [
            SpanCandidate {
                kind: SpanKind::FullReverse,
                text: "أ",
                score: 20,
                dict_score: 20,
            },
            SpanCandidate {
                kind: SpanKind::PerWordReverse,
                text: "ب",
                score: 50,
                dict_score: 50,
            },
        ];
        // Clear winner by score.
        assert_eq!(
            select_span_candidate(0, 0, 4, &candidates, false, false),
            Some(1)
        );
        // Full reverse alone qualifies structurally at score 20.
        let only_full = [SpanCandidate {
            kind: SpanKind::FullReverse,
            text: "أ",
            score: 20,
            dict_score: 20,
        }];
        assert_eq!(
            select_span_candidate(0, 0, 4, &only_full, true, false),
            Some(0)
        );
        assert_eq!(
            select_span_candidate(0, 0, 4, &only_full, false, false),
            None
        );
        // Not above original + 10: nothing is eligible.
        assert_eq!(
            select_span_candidate(45, 0, 4, &candidates, false, false),
            None
        );
    }

    #[test]
    fn span_phrase_only_gain_scales_with_span_length() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        // Candidate wins only via one phrase (+25) with the dictionary
        // score tied (net phrase gain 1). In a six-word span that is
        // one accidental match among five pairs: not eligible in
        // either mode. In a two-word span the single pair is the
        // whole order decision: eligible.
        let candidates = [SpanCandidate {
            kind: SpanKind::WordReverse,
            text: "ب",
            score: 85,
            dict_score: 60,
        }];
        assert_eq!(
            select_span_candidate(60, 60, 6, &candidates, false, false),
            None
        );
        assert_eq!(
            select_span_candidate(60, 60, 6, &candidates, false, true),
            None
        );
        assert_eq!(
            select_span_candidate(60, 60, 2, &candidates, false, false),
            Some(0)
        );
        let with_dict_gain = [SpanCandidate {
            dict_score: 70,
            ..SpanCandidate {
                kind: SpanKind::WordReverse,
                text: "ب",
                score: 85,
                dict_score: 60,
            }
        }];
        assert_eq!(
            select_span_candidate(60, 60, 6, &with_dict_gain, false, false),
            Some(0)
        );
        let full_structural = [SpanCandidate {
            kind: SpanKind::FullReverse,
            text: "أ",
            score: 85,
            dict_score: 60,
        }];
        assert_eq!(
            select_span_candidate(60, 60, 6, &full_structural, true, false),
            Some(0)
        );
    }

    #[test]
    fn span_selection_is_permutation_invariant() {
        use super::{select_span_candidate, SpanCandidate, SpanKind};
        fn make() -> [SpanCandidate<'static>; 3] {
            [
                SpanCandidate {
                    kind: SpanKind::WordReverse,
                    text: "ج",
                    score: 40,
                    dict_score: 40,
                },
                SpanCandidate {
                    kind: SpanKind::PerWordReverse,
                    text: "ب",
                    score: 40,
                    dict_score: 40,
                },
                SpanCandidate {
                    kind: SpanKind::PerWord,
                    text: "د",
                    score: 40,
                    dict_score: 40,
                },
            ]
        }
        fn picked<'a>(cs: &[SpanCandidate<'a>]) -> Option<&'a str> {
            select_span_candidate(0, 0, 3, cs, false, true).map(|i| cs[i].text)
        }
        assert_eq!(picked(&make()), Some("ب"));
        let mut reversed = make();
        reversed.reverse();
        assert_eq!(picked(&reversed), Some("ب"));
        let mut rotated = make();
        rotated.rotate_left(1);
        assert_eq!(picked(&rotated), Some("ب"));
    }

    #[test]
    fn correct_sentence_with_accidental_reversed_phrase_stays() {
        // Regression: reversing this correct sentence produces the known
        // phrase من تاني while the dictionary score is unchanged
        // (60 = 60 in the score replica). A phrase-only gain must not
        // flip a correct span in automatic mode.
        // Provenance: EDC validation-split line (pool behind the
        // 14/748 Arabic FP failures in EXPERIMENTS E10), used here as
        // a dev regression case only; validation and the sealed test
        // split are disjoint by construction, so it cannot enter v3.
        let input = "انا توهت تاني من الحكاية اصلا";
        assert_eq!(run(input), input);
    }

    #[test]
    fn repairs_visual_order_oov_sentences() {
        // Regression (battery v2 visual-order cases, dev set): whole-span
        // grapheme reversals of sentences containing OOV words. The
        // full reverse must win ties via its structural evidence.
        assert_eq!(
            run("يد ةركفلل ريبك ناسحتسا هدنع"),
            "عنده استحسان كبير للفكرة دي"
        );
        assert_eq!(
            run("ديدجلا رارقلا نم حضاو جاعزنا هيف"),
            "فيه انزعاج واضح من القرار الجديد"
        );
        assert_eq!(
            run("امام اي ةدراهنلا هيا ىشعتته"),
            "هتتعشى ايه النهاردة يا ماما"
        );
        assert_eq!(run("لوط ىلع اشعلا دعب حلاصتنه"), "هنتصالح بعد العشا على طول");
    }
}
