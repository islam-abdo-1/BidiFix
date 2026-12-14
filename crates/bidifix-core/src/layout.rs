use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use unicode_segmentation::UnicodeSegmentation;

use crate::options::{FixOptions, Strictness};
use crate::protect;
use crate::report::{ChangeKind, FixReport};
use crate::script::{fold_arabic, is_arabic_letter, is_arabic_mark, COMMON_ARABIC_WORDS};

/// Stage 3: repair text typed with the wrong keyboard layout.
///
/// The two common mistakes are:
///
/// * Arabic was intended but the English layout was active, producing Latin
///   gibberish such as `lvpfh` for `مرحبا`.
/// * English was intended but the Arabic layout was active, producing Arabic
///   gibberish such as `اثممخ` for `hello`.
///
/// A character substitution alone is not enough: many real English words would
/// turn into Arabic letters. The pass therefore scores both sides of a
/// candidate with small language models (common words, vowels, common letter
/// pairs) and only rewrites a line when the evidence points one way. Words that
/// already look correct in the source language are left alone, which keeps
/// intentionally mixed text intact.
pub(crate) fn repair(input: &str, options: &FixOptions, report: &mut FixReport) -> String {
    if options.strictness == Strictness::Light || input.is_empty() {
        return input.to_string();
    }

    let mask = protect::protected_mask(input);
    // The layout-only preset (main shortcut) is an explicit user request
    // to convert this selection: tokens that are not correct words in
    // their own script convert even without a line hint.
    let explicit_layout =
        options.fix_layout && !options.fix_visual_order && !options.fix_direction;
    let defer_same_script = options.fix_visual_order;
    let mut out = String::with_capacity(input.len());
    let mut converted = 0usize;
    let mut same_script_reversed = 0usize;
    let mut in_fence = false;
    let mut line_start = 0usize;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }

        let trimmed = line.trim_start();
        let is_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if is_fence {
            in_fence = !in_fence;
            out.push_str(line);
            line_start += line.len() + 1;
            continue;
        }
        if in_fence || is_indented_code(line) {
            out.push_str(line);
            line_start += line.len() + 1;
            continue;
        }

        let line_end = line_start + line.len();
        let line_mask = &mask[line_start..line_end];
        let (fixed, cross, same) = repair_line(line, line_mask, explicit_layout, defer_same_script);
        converted += cross;
        same_script_reversed += same;
        out.push_str(&fixed);
        line_start = line_end + 1;
    }

    report.add(ChangeKind::Layout, converted);
    // A same-script reversal is really a visual-order repair, not a layout
    // conversion, so report it under that kind.
    report.add(ChangeKind::VisualOrder, same_script_reversed);
    out
}

fn repair_line(
    line: &str,
    mask: &[bool],
    explicit_layout: bool,
    defer_same_script: bool,
) -> (String, usize, usize) {
    if looks_like_code_line(line) {
        return (line.to_string(), 0, 0);
    }

    let hint = detect_direction(line, mask);

    let arabic_token_count = token_ranges(line)
        .iter()
        .filter(|(start, end)| {
            !mask
                .get(*start..*end)
                .map_or(true, |slice| slice.iter().any(|flag| *flag))
                && classify(&line[*start..*end]).script == Script::Arabic
        })
        .count();
    // When the visual-order stage will also run, defer per-token
    // same-script flips on multi-word Arabic lines to it: flipping one
    // token poisons the span evidence it needs (ملاعلاب ابحرم). Single
    // tokens and the layout-only preset (no visual stage) still flip here.
    let allow_same_script = !(defer_same_script && arabic_token_count >= 2);

    // First pass: convert each token on its own evidence, as before.
    struct Outcome {
        start: usize,
        end: usize,
        replacement: String,
        conversion: Conversion,
    }
    let mut outcomes: Vec<Outcome> = Vec::new();
    for (start, end) in token_ranges(line) {
        let token = &line[start..end];
        let protected = mask
            .get(start..end)
            .map(|slice| slice.iter().any(|flag| *flag))
            .unwrap_or(true);

        let (replacement, conversion) = if protected {
            (token.to_string(), Conversion::None)
        } else {
            convert_token(token, hint, allow_same_script)
        };
        outcomes.push(Outcome {
            start,
            end,
            replacement,
            conversion,
        });
    }

    // Second pass (line completion): individual gates reject perfectly good
    // conversions for short or inflected words — an Arabic word like معا
    // scores ~9 on its own, so `luh` at the end of a wrong-layout sentence
    // stays Latin even when five neighbours already converted confidently.
    // Once the line direction is established by the hint (aggregate score
    // evidence over the whole line, no token-count or majority condition),
    // the remaining low-confidence tokens in the same script follow the
    // line instead of being judged alone. Tokens that already look correct
    // in their own script (source >= SOURCE_KEEP) are never eligible, so a
    // deliberate English word inside Arabic gibberish keeps its spelling
    // whenever it scores like real English.
    if let Some(direction) = hint {
        for outcome in &mut outcomes {
                if outcome.conversion != Conversion::None {
                    continue;
                }
                let token = &line[outcome.start..outcome.end];
                if mask
                    .get(outcome.start..outcome.end)
                    .map(|slice| slice.iter().any(|flag| *flag))
                    .unwrap_or(true)
                {
                    continue;
                }
                // A standalone `,` between spaces is the Arabic و typed on
                // the English layout (the و key sits on `,`). It classifies
                // as no-script, so completion handles it explicitly once
                // the line direction is established.
                if direction == Direction::ToArabic && token == "," {
                    outcome.replacement = "و".to_string();
                    outcome.conversion = Conversion::CrossScript;
                    continue;
                }
                // Frequency-list false friends (`agh` is in the big
                // frequency dictionary, but in an established wrong-layout
                // line it is the Arabic keys the user pressed, not an
                // English word): a token whose only dictionary evidence is
                // the frequency list (never the curated core vocabulary)
                // converts by direct mapping at completion time, even
                // though it scored like correct English.
                if direction == Direction::ToArabic {
                    let info = classify(token);
                    let dict_only =
                        word_in(&EN_WORDS, token) && !word_in(&EN_CURATED, token);
                    if info.script == Script::Latin
                        && info.mapped >= 2
                        && !info.all_upper
                        && !info.has_marks
                        && !has_inner_upper(token)
                        && english_score(token) >= SOURCE_KEEP
                        && dict_only
                        // A frequency-list word whose spelling is still
                        // strongly plausible English (`rhythm`) is a real
                        // word, not a false friend: only truly implausible
                        // spellings (`agh`) lose the bypass protection.
                        && !matches!(english_trigram_avg(token), Some(avg) if avg > -3.2)
                    {
                        outcome.replacement = map_latin_to_arabic(token);
                        outcome.conversion = Conversion::CrossScript;
                        continue;
                    }
                }
            if let Some(candidate) = completion_candidate(token, direction) {
                outcome.replacement = candidate;
                outcome.conversion = Conversion::CrossScript;
            }
        }
    }

    // Explicit layout shortcut with no line hint: the user selected this
    // text and asked for layout conversion, so any token that is not a
    // correct, understandable word in its own script converts — even a
    // single letter (`h` → ا). Correct words stay untouched.
    // ...but only when no token in the line already reads correctly:
    // a coherent correct word anywhere (قال in a correct Arabic sentence,
    // المعادلة next to a variable x) disables this pass for the line.
    let any_correct_in_line = outcomes.iter().any(|outcome| {
        let token = &line[outcome.start..outcome.end];
        let protected = mask
            .get(outcome.start..outcome.end)
            .map_or(true, |slice| slice.iter().any(|flag| *flag));
        if protected {
            return false;
        }
        let info = classify(token);
        (info.script == Script::Latin && is_correct_english(token))
            || (info.script == Script::Arabic && is_correct_arabic_explicit(token))
    });
    if explicit_layout && hint.is_none() && !any_correct_in_line {
        for outcome in &mut outcomes {
            if outcome.conversion != Conversion::None {
                continue;
            }
            let token = &line[outcome.start..outcome.end];
            if mask
                .get(outcome.start..outcome.end)
                .map(|slice| slice.iter().any(|flag| *flag))
                .unwrap_or(true)
            {
                continue;
            }
            let info = classify(token);
            let candidate = match info.script {
                Script::Latin
                    if info.mapped >= 1
                        && !token.starts_with('.')
                        && !info.all_upper
                        && !info.has_marks
                        && !has_inner_upper(token)
                        && !is_correct_english(token) =>
                {
                    best_completion_candidate(token, Direction::ToArabic)
                }
                Script::Arabic
                    if info.mapped >= 2
                        && !info.has_marks
                        && !has_inner_upper(token)
                        && !is_correct_arabic_explicit(token) =>
                {
                    best_completion_candidate(token, Direction::ToLatin)
                }
                _ => None,
            };
            if let Some(replacement) = candidate {
                outcome.replacement = replacement;
                outcome.conversion = Conversion::CrossScript;
            }
        }
    }

    // Standalone-token lines with no hint (a single pasted name/word):
    // a Latin token that is not a correct English word and whose Arabic
    // keyboard reading is plausible Arabic converts even without line
    // context (k,vihk → نورهان). Correct English stays. Arabic standalone
    // tokens keep the stricter hint requirement above, because a lone
    // Arabic fragment is too easily a real short word (سشص stays).
    if hint.is_none() && !explicit_layout {
        let word_tokens = outcomes
            .iter()
            .filter(|outcome| {
                let token = &line[outcome.start..outcome.end];
                let info = classify(token);
                info.mapped >= 1 && matches!(info.script, Script::Latin | Script::Arabic)
            })
            .count();
        if word_tokens == 1 {
            for outcome in &mut outcomes {
                if outcome.conversion != Conversion::None {
                    continue;
                }
                let token = &line[outcome.start..outcome.end];
                if mask
                    .get(outcome.start..outcome.end)
                    .map(|slice| slice.iter().any(|flag| *flag))
                    .unwrap_or(true)
                {
                    continue;
                }
                let info = classify(token);
                if info.script == Script::Latin
                    && info.mapped >= 2
                    && !info.all_upper
                    && !info.has_marks
                    && !has_inner_upper(token)
                    && !token.starts_with('.')
                    && !is_correct_english(token)
                {
                    if let Some(candidate) = best_completion_candidate(token, Direction::ToArabic) {
                        if arabic_score(&candidate) >= 10 {
                            outcome.replacement = candidate;
                            outcome.conversion = Conversion::CrossScript;
                        }
                    }
                }
                // Symmetric case for a lone Arabic token (a name typed on
                // the Arabic layout): 5+ mapped letters that are not
                // correct Arabic convert to their Latin keyboard reading.
                // Shorter fragments stay: they collide too densely with
                // real short words (سشص must not become "saw" on a guess).
                if info.script == Script::Arabic
                    && info.mapped >= 5
                    && !info.has_marks
                    && !has_inner_upper(token)
                    && !is_correct_arabic(token)
                {
                    if let Some(candidate) =
                        best_completion_candidate(token, Direction::ToLatin)
                    {
                        // Stricter floor for standalone Arabic tokens:
                        // correct-but-unlisted Egyptian verbs (بيشتغل)
                        // must not flip to Latin nonsense on a guess.
                        if english_score(&candidate) >= 25 {
                            outcome.replacement = candidate;
                            outcome.conversion = Conversion::CrossScript;
                        }
                    }
                }
            }
        }
    }

    let mut out = String::with_capacity(line.len());
    let mut last = 0usize;
    let mut converted = 0usize;
    let mut same_script_reversed = 0usize;
    for outcome in &outcomes {
        out.push_str(&line[last..outcome.start]);
        match outcome.conversion {
            Conversion::CrossScript => converted += 1,
            Conversion::SameScript => same_script_reversed += 1,
            Conversion::None => {}
        }
        out.push_str(&outcome.replacement);
        last = outcome.end;
    }
    out.push_str(&line[last..]);

    (out, converted, same_script_reversed)
}

/// Is this token a candidate for line completion in `direction`? Only
/// low-confidence words in the direction's source script qualify; words
/// that already read correctly in their own script never do.
fn completion_eligible(token: &str, direction: Direction) -> bool {
    if token.starts_with('.') || is_abbreviation_token(token) {
        return false;
    }
    let info = classify(token);
    if info.mapped < 1 || info.all_upper || info.has_marks || has_inner_upper(token) {
        return false;
    }
    // Short tokens carrying layout punctuation are keyboard-shaped, not
    // English words: in `i,` the comma is the و key, in `]i`/`[hi.` the
    // brackets/dot are layout keys (ده/جاهز). Sentence punctuation on
    // longer tokens (hello,) does not trigger this.
    let letters = token.chars().filter(|ch| ch.is_ascii_alphabetic()).count();
    let layout_punct_bypass = letters <= 4
        && token
            .chars()
            .any(|ch| matches!(ch, ',' | '.' | ';' | '[' | ']' | '`' | '/'));
    match direction {
        Direction::ToArabic => {
            info.script == Script::Latin && (layout_punct_bypass || !is_correct_english(token))
        }
        Direction::ToLatin => info.script == Script::Arabic && !is_correct_arabic(token),
    }
}

/// Best converted reading for a token in `direction`, chosen between the
/// direct keyboard mapping, its reverse (visual-order copies), and — for
/// Arabic→Latin — the letter-name readings from `arabic_to_latin_variants`.
/// Conversion always happens here; callers decide eligibility (correct
/// words in their own script are never sent here by the hint path, and
/// the explicit-shortcut path checks correctness itself).
fn best_completion_candidate(token: &str, direction: Direction) -> Option<String> {
    match direction {
        Direction::ToArabic => {
            let direct = map_latin_to_arabic(token);
            let direct_score = arabic_score(&direct);
            let reversed = map_latin_to_arabic(&reverse_graphemes(token));
            let reversed_score = arabic_score(&reversed);
            // The reversed reading wins only with dictionary support and a
            // clear margin: bigram luck must not override the keys the
            // user actually pressed (اروح was beating حورا otherwise).
            let (best, best_score) =
                if COMMON_ARABIC_WORDS.contains(&fold_arabic(&reversed))
                    && reversed_score > direct_score + 20
                {
                    (reversed, reversed_score)
                } else {
                    (direct, direct_score)
                };
            // Floors: a candidate that is not even plausible Arabic (rare
            // correct English like `zephyr` maps to keyboard nonsense)
            // must not replace the token — relative to the source score,
            // with a small absolute allowance for short real words whose
            // dictionary score is low (رحمه).
            (best != token
                && best_score >= english_score(token).min(40) - 30
                && best_score >= -15)
                .then_some(best)
        }
        Direction::ToLatin => {
            let direct = map_arabic_to_latin_single_pass(token);
            let score_of = |variant: &str, penalized: bool| {
                english_score(variant) - if penalized { GH_VARIANT_PENALTY } else { 0 }
            };
            let mut best_direct: Option<(String, i32)> = None;
            for (variant, penalized) in arabic_to_latin_variants(token) {
                if !is_valid_latin_candidate(&variant) {
                    continue;
                }
                let score = score_of(&variant, penalized);
                if best_direct.as_ref().map_or(true, |(_, s)| score > *s) {
                    best_direct = Some((variant, score));
                }
            }
            // Reversed-source readings need a dictionary word and a clear
            // margin over the direct reading (مشابه → ifhal must not win
            // over the direct map by bigram luck).
            let mut best_reversed: Option<(String, i32)> = None;
            for (variant, penalized) in arabic_to_latin_variants(&reverse_graphemes(token)) {
                if !is_valid_latin_candidate(&variant) || !is_dictionary_word(&variant) {
                    continue;
                }
                let score = score_of(&variant, penalized);
                if best_reversed.as_ref().map_or(true, |(_, s)| score > *s) {
                    best_reversed = Some((variant, score));
                }
            }
            let chosen = match (best_direct, best_reversed) {
                (Some(direct_best), Some(reversed_best)) if reversed_best.1 > direct_best.1 + 20 => {
                    Some(reversed_best.0)
                }
                (Some((variant, _)), _) => Some(variant),
                (None, Some((variant, _))) => Some(variant),
                (None, None) => None,
            };
            match chosen {
                Some(variant) if variant != token && english_score(&variant) >= 20 => {
                    Some(variant)
                }
                _ if direct != token
                    && is_valid_latin_candidate(&direct)
                    && english_score(&direct) >= 20 =>
                {
                    Some(direct)
                }
                _ => None,
            }
        }
    }
}

fn completion_candidate(token: &str, direction: Direction) -> Option<String> {
    if !completion_eligible(token, direction) {
        return None;
    }
    best_completion_candidate(token, direction)
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Conversion {
    None,
    /// The token moved between scripts (wrong keyboard layout).
    CrossScript,
    /// The token was only letter-reversed within its own script.
    SameScript,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    ToArabic,
    ToLatin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    Arabic,
    Mixed,
    None,
}

#[derive(Debug, Clone, Copy)]
struct TokenInfo {
    script: Script,
    mapped: usize,
    all_upper: bool,
    has_marks: bool,
}

fn detect_direction(line: &str, mask: &[bool]) -> Option<Direction> {
    let mut to_arabic = 0i32;
    let mut to_latin = 0i32;

    for (start, end) in token_ranges(line) {
        if mask
            .get(start..end)
            .map(|slice| slice.iter().any(|flag| *flag))
            .unwrap_or(true)
        {
            continue;
        }

        let token = &line[start..end];
        let info = classify(token);
        match info.script {
            Script::Latin => {
                // Two-key tokens may vote too (`gh` for لا): the aggregate
                // evidence threshold below, not a per-token letter count,
                // keeps a lone collision from flipping a line.
                if info.mapped < 2 || info.all_upper || is_abbreviation_token(token) {
                    continue;
                }
                let source = english_score(token);
                if source >= SOURCE_CONFIDENT {
                    continue;
                }
                let (candidate, target) = best_latin_to_arabic(token);
                if target >= TARGET_CONFIDENT && candidate.as_str() != token {
                    to_arabic += (target - source).max(40);
                } else if info.mapped >= 4
                    && !token
                        .chars()
                        .filter(|ch| ch.is_ascii_alphabetic())
                        .any(|ch| has_latin_vowel(ch.to_ascii_lowercase()))
                {
                    // A vowel-less Latin run of 4+ keys is almost never a
                    // real English word (rhythm/gypsy keep their y): it is
                    // Arabic typed on the English layout. Vote modestly so
                    // lines of uncommon names can still establish a hint
                    // for the relaxed gate in convert_token.
                    to_arabic += 35;
                }
            }
            Script::Arabic => {
                if info.mapped < 3 || info.has_marks {
                    continue;
                }
                let source = arabic_score(token);
                if source >= SOURCE_CONFIDENT {
                    continue;
                }
                let (candidate, target) = best_arabic_to_latin(token);
                // Short frequency-list-only hits must not vote for their own
                // conversion: a real Arabic word such as فهم would otherwise
                // manufacture the very hint that then "authorizes" flipping it.
                if is_large_only_short(&candidate) {
                    continue;
                }
                if target >= TARGET_CONFIDENT && candidate.as_str() != token {
                    to_latin += (target - source).max(40);
                }
            }
            Script::Mixed | Script::None => {}
        }
    }

    if to_arabic >= EVIDENCE_THRESHOLD && to_arabic >= to_latin + EVIDENCE_MARGIN {
        Some(Direction::ToArabic)
    } else if to_latin >= EVIDENCE_THRESHOLD && to_latin >= to_arabic + EVIDENCE_MARGIN {
        Some(Direction::ToLatin)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
struct Candidate {
    text: String,
    score: i32,
    same_script: bool,
    direction: Direction,
}

fn convert_token(
    token: &str,
    hint: Option<Direction>,
    allow_same_script: bool,
) -> (String, Conversion) {
    let info = classify(token);
    if info.script == Script::None || info.script == Script::Mixed {
        return (token.to_string(), Conversion::None);
    }
    // Dot-leading tokens are filenames/extensions and identifiers
    // (`.lnk`, `.cfg`), not prose words: never convert them.
    if token.starts_with('.') {
        return (token.to_string(), Conversion::None);
    }
    // Abbreviations (Mr./Dr./e.g./etc.) are never layout errors.
    if is_abbreviation_token(token) {
        return (token.to_string(), Conversion::None);
    }
    if info.all_upper || info.has_marks || has_inner_upper(token) || info.mapped < 2 {
        return (token.to_string(), Conversion::None);
    }

    let source_score = match info.script {
        Script::Latin => english_score(token),
        Script::Arabic => arabic_score(token),
        Script::Mixed | Script::None => 0,
    };

    // A word that already looks correct in its own script is never touched.
    // This is what keeps ordinary English and Arabic sentences intact while
    // still allowing a line to contain errors in both directions.
    // Exception: when the line hint points the OTHER way (a hint-backed
    // name line), a dictionary word in the token's script may still be a
    // name typed on the wrong layout (شلايخ in a ToLatin line) — the
    // name-tier gate below decides, with its own plausibility checks.
    let opposite_hint = matches!(
        (info.script, hint),
        (Script::Arabic, Some(Direction::ToLatin)) | (Script::Latin, Some(Direction::ToArabic))
    );
    if source_score >= SOURCE_KEEP && !opposite_hint {
        return (token.to_string(), Conversion::None);
    }

    let mut best = Candidate {
        text: token.to_string(),
        // With an opposite hint the source dictionary score must not
        // outrank every candidate by construction (شلايخ scores 100 as
        // Arabic, its name reading abdo scores 20): start from the floor
        // and let the tier gates below decide conversion or not.
        score: if opposite_hint { i32::MIN } else { source_score },
        same_script: true,
        direction: match info.script {
            Script::Latin => Direction::ToArabic,
            _ => Direction::ToLatin,
        },
    };
    let mut candidates = Vec::with_capacity(4);

    match info.script {
        Script::Latin => {
            push_candidate(
                &mut candidates,
                token,
                map_latin_to_arabic(token),
                Direction::ToArabic,
                false,
                info.mapped,
                hint,
                false,
            );
            push_candidate(
                &mut candidates,
                token,
                map_latin_to_arabic(&reverse_graphemes(token)),
                Direction::ToArabic,
                false,
                info.mapped,
                hint,
                false,
            );
            // A Latin word copied from a visual-order source may have its
            // letters reversed. Only accept a real dictionary word, and
            // only from four mapped characters up: three-letter reversals
            // collide with other real words (god/dog, live/evil pairs).
            // A known English word is already in its intended order; the
            // narrow -aid -> -ay lemma below also covers inflected forms
            // such as `repaid`, whose reverse (`diaper`) is a dictionary
            // word too. Unknown tokens (`olleh`, `hsilgne`) still take the
            // reversal path.
            if info.mapped >= 4
                && source_score < SOURCE_KEEP - 10
                && !is_known_english_word(token)
            {
                push_candidate(
                    &mut candidates,
                    token,
                    reverse_graphemes(token),
                    Direction::ToLatin,
                    true,
                    info.mapped,
                    hint,
                    false,
                );
            }
        }
        Script::Arabic => {
            let forward = arabic_to_latin_variants(token);
            let forward_is_word = forward
                .iter()
                .filter(|variant| is_valid_latin_candidate(&variant.0))
                .any(|variant| is_dictionary_word(&variant.0));

            for (variant, used_gh) in forward {
                push_candidate(
                    &mut candidates,
                    token,
                    variant,
                    Direction::ToLatin,
                    false,
                    info.mapped,
                    hint,
                    used_gh,
                );
            }

            // A visually reversed token only wins when the forward reading is
            // not already a dictionary word. Without this guard pairs such
            // as saw/was and part/trap would flip in the wrong direction.
            if !forward_is_word {
                for (variant, used_gh) in arabic_to_latin_variants(&reverse_graphemes(token)) {
                    push_candidate(
                        &mut candidates,
                        token,
                        variant,
                        Direction::ToLatin,
                        false,
                        info.mapped,
                        hint,
                        used_gh,
                    );
                }
            }

            // Same-script reversal, guarded by a character-trigram
            // plausibility veto: dictionary asymmetry alone must not flip
            // a word that reads like plausible Arabic (مالك → كلام was
            // the reported case), so a token whose trigrams are common in
            // the lexicon corpus is never reversed here. Genuine visual
            // copies score implausibly as-is and still flip; compound
            // cases (reversed AND wrong layout) are covered by the
            // reversed cross-script candidates above regardless.
            if info.mapped >= 4
                && allow_same_script
                && source_score < SOURCE_KEEP - 10
                && !fold_arabic(token).starts_with("ال")
                && !arabic_trigram_plausible(token)
            {
                push_candidate(
                    &mut candidates,
                    token,
                    reverse_graphemes(token),
                    Direction::ToArabic,
                    true,
                    info.mapped,
                    hint,
                    false,
                );
            }
        }
        Script::Mixed | Script::None => {}
    }

    for candidate in candidates {
        if candidate.score > best.score {
            best = candidate;
        }
    }

    if best.text == token {
        return (token.to_string(), Conversion::None);
    }

    // A line whose other tokens already point one way (the hint) needs far
    // less evidence per remaining word: without this, only dictionary words
    // convert and every inflected or uncommon Arabic word stays behind.
    // Words that already look correct in their own script were returned
    // above, so the relaxed gate only ever sees words scoring low as-is.
    //
    // Names are the extreme case: a transliterated name (عبده read as
    // abdo) is in no dictionary and scores ~20, so even the hint tier
    // rejects it while its neighbour (islam, dictionary 128) converts.
    // When the whole line already points ToLatin, a 5+-key token whose
    // Arabic reading scores low, converting to a plausible vowel-bearing
    // Latin candidate, is a name on the wrong layout, not Arabic prose.
    let name_hint = !best.same_script
        && hint == Some(Direction::ToLatin)
        && best.direction == Direction::ToLatin
        && info.mapped >= 5
        && (source_score < SOURCE_KEEP || opposite_hint)
        && is_valid_latin_candidate(&best.text)
        && best
            .text
            .chars()
            .any(|ch| matches!(ch.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y'));
    let (required_score, required_delta) = if best.same_script {
        (SAME_SCRIPT_CONFIDENT, SAME_SCRIPT_DELTA)
    } else if name_hint && opposite_hint {
        // Scores across two different lexicons are not comparable: when
        // the line hint itself established the direction, a plausible
        // name candidate converts on its own merit (score >= 20).
        (NAME_HINT_CONVERT_CONFIDENT, i32::MIN / 2)
    } else if name_hint {
        (NAME_HINT_CONVERT_CONFIDENT, NAME_HINT_CROSS_SCRIPT_DELTA)
    } else if hint == Some(best.direction) {
        (HINT_CONVERT_CONFIDENT, HINT_CROSS_SCRIPT_DELTA)
    } else {
        (CONVERT_CONFIDENT, CROSS_SCRIPT_DELTA)
    };

    if best.score >= required_score && best.score - source_score >= required_delta {
        let conversion = if best.same_script {
            Conversion::SameScript
        } else {
            Conversion::CrossScript
        };
        (best.text, conversion)
    } else {
        (token.to_string(), Conversion::None)
    }
}

#[allow(clippy::too_many_arguments)]
fn push_candidate(
    candidates: &mut Vec<Candidate>,
    token: &str,
    text: String,
    direction: Direction,
    same_script: bool,
    mapped: usize,
    hint: Option<Direction>,
    gh_expanded: bool,
) {
    if text == token {
        return;
    }

    if direction == Direction::ToLatin && !same_script && !is_valid_latin_candidate(&text) {
        return;
    }

    let Some(raw_score) = script_score(&text) else {
        return;
    };
    // Prefer the single-key `b` reading of `لا` over the two-key `gh`
    // reading unless a dictionary score overwhelms the difference.
    let score = if gh_expanded {
        raw_score - GH_VARIANT_PENALTY
    } else {
        raw_score
    };

    if same_script {
        if mapped < 4 || score < SAME_SCRIPT_CONFIDENT {
            return;
        }
    } else {
        let short_allowed = direction == Direction::ToLatin
            && mapped == 2
            && SAFE_SHORT_EN.contains(&text.to_ascii_lowercase().as_str());

        // Short frequency-list-only English words collide with real Arabic
        // triliteral roots (فهم -> til, فشل -> tag). On their own there is no
        // way to tell them apart, so require line evidence pointing ToLatin.
        if direction == Direction::ToLatin
            && hint != Some(Direction::ToLatin)
            && is_large_only_short(&text)
        {
            return;
        }

        // One-key tokens are too ambiguous to convert on their own
        // (`a`, `i`). Two-key words convert toward Arabic when the score
        // gates below pass (`gh` → لا), but toward Latin they still need
        // line evidence: two-letter Arabic fragments collide with short
        // English words (شف/at, هي/in) and real Arabic must not flip.
        let min_mapped = if direction == Direction::ToLatin { 3 } else { 2 };
        if mapped < min_mapped && hint != Some(direction) && !short_allowed {
            return;
        }
    }

    candidates.push(Candidate {
        text,
        score,
        same_script,
        direction,
    });
}

fn script_score(text: &str) -> Option<i32> {
    let mut latin = 0usize;
    let mut arabic = 0usize;

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            latin += 1;
        } else if is_arabic_letter(ch) {
            arabic += 1;
        }
    }

    if latin > 0 && arabic == 0 {
        Some(english_score(text))
    } else if arabic > 0 && latin == 0 {
        Some(arabic_score(text))
    } else {
        None
    }
}

fn has_inner_upper(text: &str) -> bool {
    let mut chars = text.chars();
    let _ = chars.next();
    chars.any(|ch| ch.is_ascii_uppercase())
}

/// A Latin candidate is only plausible when its core is alphabetic. Arabic
/// letters such as `ك` map to `;`, so a dictionary hit that ignores those
/// characters would accept arbitrary Arabic words by accident.
fn is_valid_latin_candidate(text: &str) -> bool {
    let trimmed = text.trim_end_matches(['.', ',', '!', '?']);
    if trimmed.is_empty() {
        return false;
    }

    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() {
        return false;
    }

    let mut last = first;
    for ch in chars {
        if !ch.is_ascii_alphabetic() && ch != '\'' {
            return false;
        }
        last = ch;
    }
    last.is_ascii_alphabetic()
}

fn normalized_word(text: &str) -> String {
    text.chars()
        .filter(|ch| ch.is_ascii_alphabetic() || *ch == '\'')
        .collect::<String>()
        .to_ascii_lowercase()
}

fn word_in(set: &HashSet<&'static str>, text: &str) -> bool {
    let lower = normalized_word(text);
    if lower.is_empty() {
        return false;
    }
    if set.contains(lower.as_str()) {
        return true;
    }
    if lower.contains('\'') {
        let flat: String = lower.chars().filter(|ch| *ch != '\'').collect();
        return set.contains(flat.as_str());
    }
    false
}

/// Dictionary membership with the same normalisation as `english_score`.
fn is_dictionary_word(text: &str) -> bool {
    word_in(&EN_WORDS, text)
}

/// A token that is already a known English word, including the narrow
/// `-aid -> -ay` lemma used to recognise forms such as `repaid` (whose
/// reverse, `diaper`, is also a dictionary word). Used only by the
/// same-script reversal branch: a known word is already in its intended
/// order and must not be reversed. This is not a general English
/// morphology layer; the root fix is lexicon coverage (see E20).
fn is_known_english_word(text: &str) -> bool {
    let lower = normalized_word(text);
    if lower.is_empty() {
        return false;
    }
    if EN_WORDS.contains(lower.as_str()) {
        return true;
    }
    let Some(stem) = lower.strip_suffix("aid") else {
        return false;
    };
    if stem.len() < 2 || !stem.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return false;
    }
    EN_WORDS.contains(format!("{stem}ay").as_str())
}

/// True for short candidates whose only dictionary evidence is the large
/// frequency list. Arabic triliteral roots collide with many short English
/// words (`فهم` -> `til`, `فشل` -> `tag`), so these need line evidence from
/// other tokens instead of converting on their own.
fn is_large_only_short(text: &str) -> bool {
    let letters = text.chars().filter(|ch| ch.is_ascii_alphabetic()).count();
    letters <= 4 && word_in(&EN_WORDS, text) && !word_in(&EN_CURATED, text)
}

fn reverse_graphemes(text: &str) -> String {
    text.graphemes(true).rev().collect()
}

const SOURCE_CONFIDENT: i32 = 50;
const SOURCE_KEEP: i32 = 80;
const TARGET_CONFIDENT: i32 = 50;
const CONVERT_CONFIDENT: i32 = 40;
const SAME_SCRIPT_CONFIDENT: i32 = 90;
const CROSS_SCRIPT_DELTA: i32 = 45;
/// Relaxed cross-script gate used only when the line hint already points
/// at this candidate's direction.
const HINT_CONVERT_CONFIDENT: i32 = 25;
const HINT_CROSS_SCRIPT_DELTA: i32 = 20;
/// Name tier: hint-backed ToLatin transliteration of a 5+-key token that
/// scores low as Arabic. Names live in no dictionary, so the bar is a
/// plausible vowel-bearing Latin candidate rather than a strong score.
const NAME_HINT_CONVERT_CONFIDENT: i32 = 20;
const NAME_HINT_CROSS_SCRIPT_DELTA: i32 = 8;
/// Score penalty for reading `لا` as `gh` instead of the single `b` key.
const GH_VARIANT_PENALTY: i32 = 10;
const SAME_SCRIPT_DELTA: i32 = 60;
const EVIDENCE_THRESHOLD: i32 = 60;
const EVIDENCE_MARGIN: i32 = 40;
/// Short words whose Arabic-layout form is not a common Arabic word, so they
/// can be repaired even when they appear on their own.
const SAFE_SHORT_EN: &[&str] = &[
    "no", "ok", "is", "my", "do", "go", "it", "we", "he", "me", "up", "us", "or", "on", "so",
];

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

/// Do not transliterate source-code-looking lines. The shared heuristic
/// lives in `script::looks_like_code_line` so layout, spacing and
/// direction all skip the same lines.
fn looks_like_code_line(line: &str) -> bool {
    crate::script::looks_like_code_line(line)
}

fn token_ranges(line: &str) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start: Option<usize> = None;

    for (index, ch) in line.char_indices() {
        if is_token_char(ch) {
            if start.is_none() {
                start = Some(index);
            }
        } else if let Some(token_start) = start.take() {
            ranges.push((token_start, index));
        }
    }

    if let Some(token_start) = start {
        ranges.push((token_start, line.len()));
    }

    ranges
}

fn is_token_char(ch: char) -> bool {
    ch.is_ascii_alphabetic()
        || is_arabic_letter(ch)
        || is_arabic_mark(ch)
        || matches!(ch, '[' | ']' | ';' | '\'' | '`' | ',' | '.' | '/')
}

fn classify(text: &str) -> TokenInfo {
    let mut latin = 0usize;
    let mut arabic = 0usize;
    let mut mapped = 0usize;
    let mut upper = 0usize;
    let mut has_marks = false;

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            latin += 1;
            if ch.is_ascii_uppercase() {
                upper += 1;
            }
            if arabic_for_latin(ch).is_some() {
                mapped += 1;
            }
        } else if ch == '\u{0640}' || is_arabic_mark(ch) {
            // Tatweel (U+0640) has bidi class AL, so it must be checked
            // before is_arabic_letter or it counts as a plain letter and
            // tatweel-bearing words become eligible for reversal.
            has_marks = true;
        } else if is_arabic_letter(ch) {
            arabic += 1;
            mapped += 1;
        } else if is_mapped_punctuation(ch) {
            mapped += 1;
        }
    }

    let script = if latin > 0 && arabic == 0 {
        Script::Latin
    } else if arabic > 0 && latin == 0 {
        Script::Arabic
    } else if latin == 0 && arabic == 0 {
        Script::None
    } else {
        Script::Mixed
    };

    TokenInfo {
        script,
        mapped,
        all_upper: latin > 0 && upper == latin,
        has_marks,
    }
}

fn is_mapped_punctuation(ch: char) -> bool {
    matches!(ch, '[' | ']' | ';' | '\'' | '`' | ',' | '.' | '/')
}

fn arabic_for_latin(ch: char) -> Option<&'static str> {
    Some(match ch.to_ascii_lowercase() {
        'q' => "ض",
        'w' => "ص",
        'e' => "ث",
        'r' => "ق",
        't' => "ف",
        'y' => "غ",
        'u' => "ع",
        'i' => "ه",
        'o' => "خ",
        'p' => "ح",
        '[' => "ج",
        ']' => "د",
        'a' => "ش",
        's' => "س",
        'd' => "ي",
        'f' => "ب",
        'g' => "ل",
        'h' => "ا",
        'j' => "ت",
        'k' => "ن",
        'l' => "م",
        ';' => "ك",
        '\'' => "ط",
        'z' => "ئ",
        'x' => "ء",
        'c' => "ؤ",
        'v' => "ر",
        'b' => "لا",
        'n' => "ى",
        'm' => "ة",
        ',' => "و",
        '.' => "ز",
        '/' => "ظ",
        '`' => "ذ",
        _ => return None,
    })
}

fn latin_for_arabic(ch: char) -> Option<char> {
    Some(match ch {
        'ض' => 'q',
        'ص' => 'w',
        'ث' => 'e',
        'ق' => 'r',
        'ف' => 't',
        'غ' => 'y',
        'ع' => 'u',
        'ه' => 'i',
        'خ' => 'o',
        'ح' => 'p',
        'ج' => '[',
        'د' => ']',
        'ش' => 'a',
        'س' => 's',
        'ي' => 'd',
        'ب' => 'f',
        'ل' => 'g',
        'ا' => 'h',
        'ت' => 'j',
        'ن' => 'k',
        'م' => 'l',
        'ك' => ';',
        'ط' => '\'',
        'ئ' => 'z',
        'ء' => 'x',
        'ؤ' => 'c',
        'ر' => 'v',
        'ى' => 'n',
        'ة' => 'm',
        'و' => ',',
        'ز' => '.',
        'ظ' => '/',
        'ذ' => '`',
        _ => return None,
    })
}

fn map_latin_to_arabic(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match arabic_for_latin(ch) {
            Some(mapped) => out.push_str(mapped),
            None => out.push(ch),
        }
    }
    out
}

/// Single-pass Arabic-to-Latin mapping (`لا` reads as the `b` key). Used as
/// a performance fallback for very long tokens, where variant expansion
/// would be quadratic; real words are far below the bound.
fn map_arabic_to_latin_single_pass(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0usize;

    while index < chars.len() {
        if index + 1 < chars.len() {
            let latin = match (chars[index], chars[index + 1]) {
                ('ل', 'ا') => Some('b'),
                ('ل', 'أ') => Some('G'),
                ('ل', 'إ') => Some('T'),
                ('ل', 'آ') => Some('B'),
                _ => None,
            };
            if let Some(latin) = latin {
                out.push(latin);
                index += 2;
                continue;
            }
        }

        match latin_for_arabic(chars[index]) {
            Some(latin) => out.push(latin),
            None => out.push(chars[index]),
        }
        index += 1;
    }

    out
}

/// Expand the ambiguous Arabic sequence `لا`.
///
/// The English `b` key produces `لا`, but so do the separate `g` and `h`
/// keys. Both readings are kept so words such as `brought`, `night` and
/// `nightclub` can be scored correctly instead of being truncated to
/// `broubt` or `nibtclub`.
fn arabic_to_latin_variants(text: &str) -> Vec<(String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() > 64 {
        return vec![(map_arabic_to_latin_single_pass(text), false)];
    }
    // Each variant carries a flag: did it read a `لا` as `gh` (the two-key
    // reading) rather than the single `b` key? The `gh` reading earns a
    // small score penalty in push_candidate so the common `b` reading wins
    // ties (عبده as abdo, not aghdo), while real `gh` dictionary words
    // (night, brought) still win by their dictionary score.
    let mut variants = vec![(String::new(), false)];
    let mut index = 0usize;

    while index < chars.len() {
        if chars[index] == 'ل' && index + 1 < chars.len() {
            match chars[index + 1] {
                'ا' => {
                    let mut expanded = Vec::with_capacity(variants.len() * 2);
                    for (mut variant, used_gh) in variants {
                        let mut with_b = variant.clone();
                        with_b.push('b');
                        expanded.push((with_b, used_gh));
                        variant.push_str("gh");
                        expanded.push((variant, true));
                    }
                    variants = expanded;
                    if variants.len() > 64 {
                        variants.truncate(64);
                    }
                    index += 2;
                    continue;
                }
                'أ' => {
                    for (variant, _) in &mut variants {
                        variant.push('G');
                    }
                    index += 2;
                    continue;
                }
                'إ' => {
                    for (variant, _) in &mut variants {
                        variant.push('T');
                    }
                    index += 2;
                    continue;
                }
                'آ' => {
                    for (variant, _) in &mut variants {
                        variant.push('B');
                    }
                    index += 2;
                    continue;
                }
                _ => {}
            }
        }

        match latin_for_arabic(chars[index]) {
            Some(latin) => {
                for (variant, _) in &mut variants {
                    variant.push(latin);
                }
            }
            None => {
                for (variant, _) in &mut variants {
                    variant.push(chars[index]);
                }
            }
        }
        index += 1;
    }

    variants
}

fn best_latin_to_arabic(text: &str) -> (String, i32) {
    let mut best = map_latin_to_arabic(text);
    let mut best_score = arabic_score(&best);

    for variant in latin_variants(text) {
        let score = arabic_score(&variant);
        if score > best_score {
            best = variant;
            best_score = score;
        }
    }

    (best, best_score)
}

fn best_arabic_to_latin(text: &str) -> (String, i32) {
    let mut best = text.to_string();
    let mut best_score = 0i32;

    for (variant, used_gh) in arabic_to_latin_variants(text) {
        if !is_valid_latin_candidate(&variant) {
            continue;
        }
        let score = english_score(&variant) - if used_gh { GH_VARIANT_PENALTY } else { 0 };
        if score > best_score {
            best = variant;
            best_score = score;
        }
    }

    (best, best_score)
}

fn latin_variants(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() < 2 {
        return Vec::new();
    }

    let lead = chars[0];
    let trail = chars[chars.len() - 1];
    let lead_is_punctuation = is_mapped_punctuation(lead);
    let trail_is_punctuation = is_mapped_punctuation(trail);
    let mut variants = Vec::with_capacity(3);

    if lead_is_punctuation {
        let core: String = chars[1..].iter().collect();
        variants.push(format!("{lead}{}", map_latin_to_arabic(&core)));
    }
    if trail_is_punctuation {
        let core: String = chars[..chars.len() - 1].iter().collect();
        variants.push(format!("{}{trail}", map_latin_to_arabic(&core)));
    }
    if lead_is_punctuation && trail_is_punctuation && chars.len() > 2 {
        let core: String = chars[1..chars.len() - 1].iter().collect();
        variants.push(format!("{lead}{}{trail}", map_latin_to_arabic(&core)));
    }

    variants
}

fn has_latin_vowel(ch: char) -> bool {
    matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

fn english_score(text: &str) -> i32 {
    let lower: String = text
        .chars()
        .filter(|ch| ch.is_ascii_alphabetic() || *ch == '\'')
        .collect::<String>()
        .to_ascii_lowercase();
    if lower.is_empty() {
        return 0;
    }

    let letters: Vec<char> = lower
        .chars()
        .filter(|ch| ch.is_ascii_alphabetic())
        .collect();
    if letters.is_empty() {
        return 0;
    }

    let mut score = 0i32;
    if EN_WORDS.contains(lower.as_str()) {
        score += 100;
    }
    if lower.contains('\'') {
        let flat: String = lower.chars().filter(|ch| *ch != '\'').collect();
        if EN_WORDS.contains(flat.as_str()) {
            score += 80;
        }
    }

    let len = letters.len();
    if len >= 3 {
        let vowels = letters.iter().filter(|ch| has_latin_vowel(**ch)).count();
        if vowels == 0 {
            score -= 25;
        } else {
            score += 10 + (vowels.min(3) as i32) * 5;
        }
        if vowels * 3 < len {
            score -= 10;
        }
        for pair in letters.windows(2) {
            if is_en_bigram(pair[0], pair[1]) {
                score += 4;
            }
        }
        if lower.ends_with("ing")
            || lower.ends_with("tion")
            || lower.ends_with("ed")
            || lower.ends_with("ly")
            || lower.ends_with("er")
            || lower.ends_with("est")
        {
            score += 6;
        }
    }

    if has_triple_repeat(&letters) {
        score -= 10;
    }

    score
}

/// A conditional character-trigram model: (trigram counts, bigram-context
/// counts, vocabulary size). Built over this repo's own lexicons at
/// runtime, so the engine stays fully offline with no bundled binaries.
type TrigramModel = (HashMap<(char, char, char), u32>, HashMap<(char, char), u32>, f64);

/// Character-trigram model over the lexicon corpus, used only as a
/// plausibility veto for same-script reversal: a token whose trigrams are
/// common Arabic (average conditional log-probability above the threshold)
/// reads like a real word as-is and must never be flipped just because its
/// reverse happens to be in the dictionary. Genuine visual-order copies
/// (ابحرم) score as implausible as-is and still flip.
static ARABIC_TRIGRAM_MODEL: LazyLock<TrigramModel> = LazyLock::new(|| {
    let mut tri: HashMap<(char, char, char), u32> = HashMap::new();
    let mut bi: HashMap<(char, char), u32> = HashMap::new();
    let mut vocab: HashSet<char> = HashSet::new();
    for word in COMMON_ARABIC_WORDS.iter() {
        let chars: Vec<char> = word.chars().collect();
        vocab.extend(chars.iter().copied());
        let mut padded = vec!['^', '^'];
        padded.extend(chars);
        for window in padded.windows(3) {
            *tri.entry((window[0], window[1], window[2])).or_insert(0) += 1;
            *bi.entry((window[0], window[1])).or_insert(0) += 1;
        }
    }
    (tri, bi, vocab.len().max(1) as f64)
});

pub(crate) fn arabic_trigram_avg(token: &str) -> Option<f64> {
    let folded = fold_arabic(token);
    let chars: Vec<char> = folded.chars().collect();
    if chars.len() < 3 {
        return None;
    }
    let (tri, bi, vocab) = &*ARABIC_TRIGRAM_MODEL;
    let mut padded = vec!['^', '^'];
    padded.extend(chars.iter().copied());
    let mut sum = 0.0f64;
    for window in padded.windows(3) {
        let count = tri.get(&(window[0], window[1], window[2])).copied().unwrap_or(0) as f64;
        let context = bi.get(&(window[0], window[1])).copied().unwrap_or(0) as f64;
        sum += ((count + 0.1) / (context + 0.1 * vocab)).ln();
    }
    Some(sum / chars.len() as f64)
}

pub(crate) fn arabic_trigram_plausible(token: &str) -> bool {
    match arabic_trigram_avg(token) {
        None => true,
        Some(avg) => avg > ARABIC_TRIGRAM_THRESHOLD,
    }
}

/// Plausibility threshold for Arabic trigram spelling. Chosen on a
/// validation split (held-out training sentences, never the test set)
/// from the false-positive budget: correct out-of-dictionary spellings
/// above the line stay protected, keyboard/visual gibberish below it
/// may convert. See accuracy_report_v3.md for the validation curve.
const ARABIC_TRIGRAM_THRESHOLD: f64 = -2.73;

/// English character-trigram model over the frequency dictionary plus the
/// curated core vocabulary (two independent sources in this repo), used
/// with the dictionary score as the "correct English word" test: a token
/// in the dictionary OR with plausible English trigrams is a correct,
/// understandable word and is left alone; only implausible tokens
/// (keyboard gibberish like `lvpfh`, `hsghl`) convert. Threshold
/// calibrated on the corpus: correct words (including rare ones like
/// zephyr and fjord) average above -4.0/char, gibberish below it.
static ENGLISH_TRIGRAM_MODEL: LazyLock<TrigramModel> = LazyLock::new(|| {
    let mut tri: HashMap<(char, char, char), u32> = HashMap::new();
    let mut bi: HashMap<(char, char), u32> = HashMap::new();
    let mut vocab: HashSet<char> = HashSet::new();
    for word in EN_WORDS.iter().chain(EN_CURATED.iter()) {
        let chars: Vec<char> = word
            .chars()
            .filter(|ch| ch.is_ascii_alphabetic() || *ch == '\'')
            .collect();
        if chars.is_empty() {
            continue;
        }
        vocab.extend(chars.iter().copied());
        let mut padded = vec!['^', '^'];
        padded.extend(chars);
        for window in padded.windows(3) {
            *tri.entry((window[0], window[1], window[2])).or_insert(0) += 1;
            *bi.entry((window[0], window[1])).or_insert(0) += 1;
        }
    }
    (tri, bi, vocab.len().max(1) as f64)
});

fn english_trigram_avg(token: &str) -> Option<f64> {
    let chars: Vec<char> = token
        .chars()
        .map(|ch| ch.to_ascii_lowercase())
        .filter(|ch| ch.is_ascii_alphabetic() || *ch == '\'')
        .collect();
    if chars.len() < 3 {
        return None;
    }
    let (tri, bi, vocab) = &*ENGLISH_TRIGRAM_MODEL;
    let mut padded = vec!['^', '^'];
    padded.extend(chars.iter().copied());
    let mut sum = 0.0f64;
    for window in padded.windows(3) {
        let count = tri.get(&(window[0], window[1], window[2])).copied().unwrap_or(0) as f64;
        let context = bi.get(&(window[0], window[1])).copied().unwrap_or(0) as f64;
        sum += ((count + 0.1) / (context + 0.1 * vocab)).ln();
    }
    Some(sum / chars.len() as f64)
}

fn english_trigram_plausible(token: &str) -> bool {
    // Calibrated on the corpus: rare but correct English (zephyr, fjord,
    // syzygy, onomatopoeia) averages above -4.0/char, while keyboard
    // gibberish (lvpfh, hsghl, ugjdi) falls below it.
    matches!(english_trigram_avg(token), Some(avg) if avg > -4.0)
}

/// A token is "correct and understandable" in its own script when the
/// dictionary score says so or the character model finds its spelling
/// plausible. Correct tokens are never converted; anything else is
/// keyboard gibberish and converts by key mapping.
/// Abbreviation tokens are never layout errors: `Mr.` and `Dr.` in
/// prose, dotted forms like `e.g.`/`i.e.`, and short lowercase forms
/// like `etc.`/`vs.` must survive every conversion path. The rule is
/// by pattern, not by word list: a short alphabetic core ending in a
/// period, either capitalized (Mr./Mrs./Ms./Dr./Prof./St.) or a
/// dotted sequence of single-letter parts (e.g./i.e.), or one of the
/// lowercase short forms that are abbreviations by shape. A trailing
/// period on a longer lowercase word is sentence punctuation, not an
/// abbreviation, and stays convertible when it is gibberish.
fn is_abbreviation_token(token: &str) -> bool {
    let Some(core) = token.strip_suffix('.') else {
        return false;
    };
    if core.is_empty() || core.len() > 7 {
        return false;
    }
    if core.contains('.') {
        return core
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_alphabetic()));
    }
    if !core.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return false;
    }
    let mut chars = core.chars();
    let first = chars.next().expect("core is non-empty");
    if first.is_ascii_uppercase() && core.len() <= 5 {
        return true;
    }
    matches!(core.to_ascii_lowercase().as_str(), "etc" | "vs")
}

fn is_correct_english(token: &str) -> bool {
    if is_abbreviation_token(token) {
        return true;
    }
    if english_score(token) >= SOURCE_KEEP {
        return true;
    }
    // Trigram averages over <=3 letters are noise (two windows): short
    // tokens are correct only via the dictionary (the, ace, urn via
    // score), never via the character model alone.
    let letters = token.chars().filter(|ch| ch.is_ascii_alphabetic()).count();
    letters > 3 && english_trigram_plausible(token)
}

fn is_correct_arabic(token: &str) -> bool {
    if arabic_score(token) >= SOURCE_KEEP {
        return true;
    }
    // Same short-token rule: dictionary only (في/من/ما are listed);
    // a plausible-looking trigram average on 2-3 letters (اثق for "her")
    // must not protect keyboard gibberish from conversion.
    fold_arabic(token).chars().count() > 3 && arabic_trigram_plausible(token)
}

/// Correctness test for the explicit layout shortcut only (the user
/// selected this text and asked for layout conversion). A token whose
/// only evidence is presence in the large frequency lexicon, while its
/// spelling is strongly implausible Arabic (trigram average at or below
/// -3.2, well under the plausibility line), does not count as correct
/// here: frequency lists contain rare noise tokens (a name typed on the
/// Arabic layout, شلايخ for "abdo", is attested in CAMeL DA yet reads as
/// gibberish). The normal (non-explicit) paths keep the full dictionary
/// protection, so correct rare words in ordinary text are never touched
/// by this rule; the explicit candidate floors still apply on top.
fn is_correct_arabic_explicit(token: &str) -> bool {
    if !is_correct_arabic(token) {
        return false;
    }
    if arabic_score(token) >= SOURCE_KEEP
        && matches!(arabic_trigram_avg(token), Some(avg) if avg <= -3.2)
    {
        return false;
    }
    true
}

pub(crate) fn arabic_score(text: &str) -> i32 {
    let letters: String = text.chars().filter(|ch| is_arabic_letter(*ch)).collect();
    if letters.is_empty() {
        return 0;
    }

    let folded = fold_arabic(&letters);
    if folded.is_empty() {
        return 0;
    }
    if COMMON_ARABIC_WORDS.contains(folded.as_str()) {
        return 100;
    }

    let chars: Vec<char> = folded.chars().collect();
    let len = chars.len();
    let mut score = 0i32;

    if folded.starts_with("ال") && len >= 4 {
        score += 25;
    }
    if folded.ends_with('ه')
        || folded.ends_with("ون")
        || folded.ends_with("ين")
        || folded.ends_with("ات")
        || folded.ends_with("ها")
        || folded.ends_with("هم")
        || folded.ends_with("نا")
    {
        score += 8;
    }

    let longs = chars
        .iter()
        .filter(|ch| matches!(ch, 'ا' | 'و' | 'ي'))
        .count();
    if longs == 0 && len >= 3 {
        score -= 15;
    } else {
        score += (longs.min(3) as i32) * 3;
    }

    for pair in chars.windows(2) {
        if is_ar_bigram(pair[0], pair[1]) {
            score += 3;
        }
    }

    if let Some(first) = chars.first() {
        if matches!(*first, 'ث' | 'ذ' | 'ظ' | 'ض') && len >= 3 {
            score -= 5;
        }
    }

    if has_triple_repeat(&chars) {
        score -= 10;
    }

    score
}

fn has_triple_repeat(chars: &[char]) -> bool {
    chars
        .windows(3)
        .any(|window| window[0] == window[1] && window[1] == window[2])
}

fn is_en_bigram(a: char, b: char) -> bool {
    matches!(
        (a, b),
        ('t', 'h')
            | ('h', 'e')
            | ('i', 'n')
            | ('e', 'r')
            | ('a', 'n')
            | ('r', 'e')
            | ('o', 'n')
            | ('a', 't')
            | ('e', 'n')
            | ('n', 'd')
            | ('t', 'i')
            | ('e', 's')
            | ('o', 'r')
            | ('t', 'e')
            | ('o', 'f')
            | ('e', 'd')
            | ('i', 's')
            | ('i', 't')
            | ('a', 'l')
            | ('a', 'r')
            | ('s', 't')
            | ('t', 'o')
            | ('n', 't')
            | ('n', 'g')
            | ('s', 'e')
            | ('h', 'a')
            | ('a', 's')
            | ('o', 'u')
            | ('i', 'o')
            | ('l', 'e')
            | ('v', 'e')
            | ('c', 'o')
            | ('m', 'e')
            | ('d', 'e')
            | ('h', 'i')
            | ('r', 'i')
            | ('r', 'o')
            | ('i', 'c')
            | ('n', 'e')
            | ('e', 'a')
            | ('r', 'a')
            | ('c', 'e')
            | ('l', 'i')
            | ('c', 'h')
            | ('l', 'l')
            | ('b', 'e')
            | ('m', 'a')
            | ('s', 'i')
            | ('o', 'm')
            | ('u', 'r')
            | ('f', 'o')
            | ('w', 'o')
            | ('l', 'd')
            | ('p', 'l')
            | ('p', 'r')
            | ('p', 'o')
            | ('s', 'o')
            | ('f', 't')
            | ('t', 'r')
            | ('a', 'c')
            | ('e', 'x')
            | ('a', 'm')
            | ('i', 'l')
            | ('f', 'i')
            | ('d', 'i')
            | ('g', 'h')
    )
}

fn is_ar_bigram(a: char, b: char) -> bool {
    matches!(
        (a, b),
        ('ا', 'ل')
            | ('ل', 'ا')
            | ('م', 'ن')
            | ('ف', 'ي')
            | ('ا', 'ن')
            | ('و', 'ن')
            | ('ا', 'ت')
            | ('ي', 'ه')
            | ('ه', 'ا')
            | ('ه', 'م')
            | ('ك', 'م')
            | ('ن', 'ا')
            | ('ب', 'ي')
            | ('م', 'ي')
            | ('ر', 'ي')
            | ('س', 'ي')
            | ('ت', 'ي')
            | ('ن', 'ي')
            | ('ل', 'ي')
            | ('د', 'ي')
            | ('ق', 'ي')
            | ('ك', 'ي')
            | ('ج', 'ي')
            | ('ح', 'ي')
            | ('خ', 'ي')
            | ('ش', 'ي')
            | ('ص', 'ي')
            | ('ض', 'ي')
            | ('ط', 'ي')
            | ('ع', 'ي')
            | ('غ', 'ي')
            | ('ي', 'ن')
            | ('ر', 'ا')
            | ('ر', 'ح')
            | ('ح', 'ب')
            | ('ب', 'ا')
            | ('ي', 'ا')
            | ('ه', 'و')
            | ('ه', 'ي')
            | ('م', 'ا')
            | ('م', 'ع')
            | ('ع', 'ل')
            | ('ق', 'د')
            | ('ك', 'ل')
            | ('ك', 'ن')
            | ('ن', 'ت')
            | ('س', 'ت')
            | ('س', 'ا')
            | ('س', 'ل')
            | ('ش', 'ا')
            | ('ي', 'د')
            | ('ي', 'ك')
            | ('ي', 'م')
            | ('ي', 'و')
            | ('و', 'ا')
            | ('ا', 'ي')
            | ('ا', 'و')
            | ('ت', 'م')
            | ('م', 'ش')
            | ('ع', 'م')
            | ('م', 'ر')
            | ('م', 'ح')
            | ('ح', 'م')
    )
}

/// Curated short words above, plus the 10,000 most frequent English words in
/// `data/english.txt` (derived from the MIT-licensed FrequencyWords list by
/// Hermit Dave, https://github.com/hermitdave/FrequencyWords). The larger
/// dictionary is what makes Arabic-layout English such as `صثمؤخةث`
/// (welcome) recognizable as English instead of gibberish.
/// Hand-picked trusted tier: common short words and project vocabulary.
/// Standalone conversion of short tokens is only trusted for this tier;
/// frequency-dictionary-only hits need line evidence (see `is_large_only_word`).
const EN_CURATED_WORDS: &[&str] = &[
        "a",
        "about",
        "above",
        "after",
        "again",
        "against",
        "all",
        "also",
        "am",
        "an",
        "and",
        "any",
        "api",
        "app",
        "are",
        "as",
        "ask",
        "at",
        "attention",
        "back",
        "bad",
        "be",
        "because",
        "been",
        "before",
        "being",
        "below",
        "best",
        "better",
        "between",
        "both",
        "browser",
        "build",
        "but",
        "by",
        "can",
        "change",
        "chat",
        "cli",
        "click",
        "clipboard",
        "close",
        "cloudflare",
        "code",
        "copy",
        "could",
        "css",
        "data",
        "day",
        "deep",
        "demo",
        "did",
        "do",
        "does",
        "done",
        "down",
        "download",
        "each",
        "edition",
        "engine",
        "english",
        "error",
        "even",
        "every",
        "example",
        "fast",
        "few",
        "file",
        "find",
        "first",
        "fix",
        "for",
        "found",
        "free",
        "from",
        "get",
        "git",
        "github",
        "give",
        "go",
        "good",
        "got",
        "gpt",
        "great",
        "had",
        "has",
        "have",
        "he",
        "hello",
        "help",
        "her",
        "here",
        "hey",
        "hi",
        "him",
        "his",
        "home",
        "how",
        "html",
        "http",
        "https",
        "i",
        "if",
        "in",
        "install",
        "into",
        "is",
        "it",
        "its",
        "javascript",
        "js",
        "json",
        "just",
        "keyboard",
        "know",
        "language",
        "last",
        "layout",
        "learn",
        "left",
        "less",
        "let",
        "letter",
        "light",
        "like",
        "line",
        "linux",
        "llm",
        "look",
        "love",
        "made",
        "make",
        "many",
        "may",
        "me",
        "might",
        "mixed",
        "model",
        "more",
        "most",
        "much",
        "must",
        "my",
        "name",
        "need",
        "new",
        "next",
        "nice",
        "no",
        "node",
        "not",
        "now",
        "npm",
        "number",
        "of",
        "offline",
        "ok",
        "okay",
        "old",
        "on",
        "once",
        "one",
        "only",
        "open",
        "or",
        "other",
        "our",
        "out",
        "over",
        "own",
        "page",
        "paragraph",
        "paste",
        "pdf",
        "please",
        "press",
        "prompt",
        "punctuation",
        "python",
        "react",
        "read",
        "ready",
        "release",
        "remove",
        "report",
        "result",
        "right",
        "run",
        "rust",
        "said",
        "same",
        "say",
        "see",
        "select",
        "sentence",
        "set",
        "settings",
        "she",
        "shortcut",
        "should",
        "show",
        "so",
        "softmax",
        "some",
        "sorry",
        "source",
        "space",
        "sql",
        "start",
        "stop",
        "such",
        "sure",
        "switch",
        "take",
        "tell",
        "test",
        "text",
        "than",
        "thank",
        "thanks",
        "that",
        "the",
        "their",
        "them",
        "then",
        "there",
        "these",
        "they",
        "thing",
        "think",
        "this",
        "those",
        "time",
        "to",
        "today",
        "token",
        "tool",
        "tray",
        "transformer",
        "try",
        "ts",
        "type",
        "under",
        "unicode",
        "update",
        "up",
        "url",
        "us",
        "use",
        "used",
        "user",
        "using",
        "vscode",
        "want",
        "was",
        "wasm",
        "way",
        "we",
        "website",
        "well",
        "were",
        "what",
        "when",
        "where",
        "which",
        "while",
        "who",
        "why",
        "will",
        "windows",
        "with",
        "without",
        "word",
        "work",
        "world",
        "would",
        "write",
        "xml",
        "yaml",
        "yes",
        "you",
        "your",
    ];

static EN_CURATED: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| EN_CURATED_WORDS.iter().copied().collect());

/// Curated tier plus the frequency dictionary. Used for scoring.
static EN_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    EN_CURATED
        .iter()
        .copied()
        .chain(
            include_str!("../data/english.txt")
                .lines()
                .map(str::trim)
                .filter(|word| !word.is_empty()),
        )
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fix;

    fn run(input: &str) -> String {
        fix(input, &FixOptions::default())
            .expect("fix succeeds")
            .text
    }

    fn run_aggressive(input: &str) -> String {
        let options = FixOptions {
            strictness: Strictness::Aggressive,
            ..FixOptions::default()
        };
        fix(input, &options).expect("fix succeeds").text
    }

    #[test]
    fn repairs_arabic_typed_on_an_english_layout() {
        assert_eq!(run("lvpfh hguhgl"), "مرحبا العالم");
        assert_eq!(run("hkh fpf;"), "انا بحبك");
        assert_eq!(run("h.d;"), "ازيك");
    }

    #[test]
    fn repairs_english_typed_on_an_arabic_layout() {
        assert_eq!(run("اثممخ صخقمي"), "hello world");
        assert_eq!(run("صثمؤخةث"), "welcome");
        assert_eq!(run("ةخقىهىل"), "morning");
        assert_eq!(run("لخخيلاغث"), "goodbye");
        assert_eq!(run("ىهلاف"), "night");
        assert_eq!(run("لاقخعلاف"), "brought");
        assert_eq!(run("ىهلافؤمعلا"), "nightclub");
    }

    #[test]
    fn repairs_short_english_words_typed_on_an_arabic_layout() {
        // Every SAFE_SHORT_EN entry. "in" is excluded on purpose: its Arabic
        // form هي is a genuine common word (she), protected by SOURCE_KEEP.
        assert_eq!(run("ىخ"), "no");
        assert_eq!(run("خن"), "ok");
        assert_eq!(run("هس"), "is");
        assert_eq!(run("ةغ"), "my");
        assert_eq!(run("يخ"), "do");
        assert_eq!(run("لخ"), "go");
        assert_eq!(run("هف"), "it");
        assert_eq!(run("صث"), "we");
        assert_eq!(run("اث"), "he");
        assert_eq!(run("ةث"), "me");
        assert_eq!(run("عح"), "up");
        assert_eq!(run("عس"), "us");
        assert_eq!(run("خق"), "or");
        assert_eq!(run("خى"), "on");
        assert_eq!(run("سخ"), "so");
        // Not in the safe list: two-letter readings with no line evidence
        // stay untouched, as does هي ("in" would collide with it).
        assert_eq!(run("شف"), "شف");
        assert_eq!(run("هى"), "هى");
    }

    #[test]
    fn prefers_a_forward_english_word_over_its_reverse() {
        // Short frequency-only words need line evidence (see the gate in
        // push_candidate), so pin forward-over-reverse inside a hinted line.
        assert_eq!(run("اثممخ سشص"), "hello saw");
        assert_eq!(run("اثممخ حشقف"), "hello part");
        // Standalone, the same tokens are ambiguous with Arabic and stay put.
        assert_eq!(run("سشص"), "سشص");
        assert_eq!(run("حشقف"), "حشقف");
    }

    #[test]
    fn leaves_ambiguous_arabic_words_alone() {
        assert_eq!(run("لغة"), "لغة");
        // Regression: frequency-dictionary hits flipped these real Arabic
        // words to English (til/tag/owl/oak/sun/kid/sum).
        assert_eq!(run("فهم"), "فهم");
        assert_eq!(run("فشل"), "فشل");
        assert_eq!(run("خصم"), "خصم");
        assert_eq!(run("خشن"), "خشن");
        assert_eq!(run("سعى"), "سعى");
        assert_eq!(run("نهي"), "نهي");
        assert_eq!(run("سعة"), "سعة");
    }

    #[test]
    fn leaves_dictionary_english_alone_even_when_arabic_candidate_is_common() {
        // Trade-off of the frequency dictionary: leg/high are now strong
        // English hits, so their Arabic-layout readings (مثل/اهلا) no longer
        // repair. Intentional English must never flip to Arabic.
        assert_eq!(run("leg"), "leg");
        assert_eq!(run("high"), "high");
    }

    #[test]
    fn abbreviations_never_convert() {
        // Pattern rule (capitalized short form, dotted forms, short
        // lowercase forms), not a per-word list: Mr./Dr. at line end
        // previously converted to Arabic-key gibberish (زقة).
        assert_eq!(run("I met Mr. Smith yesterday"), "I met Mr. Smith yesterday");
        assert_eq!(run("She is Dr. House today"), "She is Dr. House today");
        assert_eq!(run("use e.g. this one here"), "use e.g. this one here");
        assert_eq!(run("and so on, etc. we left"), "and so on, etc. we left");
        let mixed = run("زارنا Mr. Smith امبارح");
        assert!(mixed.contains("Mr."), "abbreviation must survive mixed lines: {mixed}");
        // The pattern itself, both ways.
        assert!(is_abbreviation_token("Mr."));
        assert!(is_abbreviation_token("Prof."));
        assert!(is_abbreviation_token("e.g."));
        assert!(is_abbreviation_token("i.e."));
        assert!(is_abbreviation_token("etc."));
        assert!(is_abbreviation_token("vs."));
        assert!(!is_abbreviation_token("hello."));
        assert!(!is_abbreviation_token("lvpfh."));
        assert!(!is_abbreviation_token("Mr"));
    }

    #[test]
    fn layout_punctuation_stays_inside_tokens() {
        // Middle/edge layout keys are token characters (CLDR Arabic
        // 101 punctuation keys), so a wrong-layout token carrying
        // them converts whole instead of fragmenting at the key.
        assert_eq!(run("l'v,p fjpf"), "مطروح بتحب");
        assert_eq!(run("plt hguhgl."), "حمف العالمز");
        // Real punctuation in correct text is untouched.
        assert_eq!(run("hello, world."), "hello, world.");
        assert_eq!(run("one, two, three."), "one, two, three.");
        assert_eq!(run("مرحبا بالعالم."), "مرحبا بالعالم.");
    }

    #[test]
    fn latin_candidate_shape_is_strict() {
        assert!(!is_valid_latin_candidate("gy;m"));
        assert!(is_valid_latin_candidate("don't"));
        assert!(!is_valid_latin_candidate("gym'"));
        assert!(is_valid_latin_candidate("word."));
        assert!(!is_valid_latin_candidate(""));
        assert!(!is_valid_latin_candidate("[abc"));
    }

    #[test]
    fn repairs_both_layout_directions_in_one_line() {
        assert_eq!(run("lvpfh اثممخ"), "مرحبا hello");
        assert_eq!(run("hello lvpfh اثممخ"), "hello مرحبا hello");
    }

    #[test]
    fn repairs_reversed_wrong_layout_words() {
        assert_eq!(run("hfpvl خممثا"), "مرحبا hello");
    }

    #[test]
    fn repairs_a_reversed_line_after_layout_conversion() {
        assert_eq!(run_aggressive("hguhgl lvpfh"), "مرحبا العالم");
    }

    #[test]
    fn handles_letters_on_bracket_keys() {
        assert_eq!(run("[]h"), "جدا");
    }

    #[test]
    fn leaves_intentional_english_and_arabic_alone() {
        assert_eq!(run("hello world"), "hello world");
        assert_eq!(run("مرحبا بالعالم"), "مرحبا بالعالم");
        assert_eq!(run("OpenCode and BidiFix"), "OpenCode and BidiFix");
    }

    #[test]
    fn repairs_only_the_gibberish_part_of_a_mixed_line() {
        assert_eq!(run("hello lvpfh"), "hello مرحبا");
    }

    #[test]
    fn leaves_code_urls_and_emails_alone() {
        assert_eq!(run("const x = 'lvpfh';"), "const x = 'lvpfh';");
        assert_eq!(
            run("https://example.com/lvpfh"),
            "https://example.com/lvpfh"
        );
        assert_eq!(run("test@example.com"), "test@example.com");
    }

    #[test]
    fn layout_repair_is_idempotent() {
        let once = run("lvpfh hguhgl");
        assert_eq!(run(&once), once);
        let mixed = run("lvpfh اثممخ");
        assert_eq!(run(&mixed), mixed);
    }

    #[test]
    fn recognizes_aid_to_ay_lemma_for_same_script_reversal() {
        assert!(is_known_english_word("repaid"));
        assert!(is_known_english_word("repaid."));
        assert!(is_known_english_word("prepaid"));
        assert!(is_known_english_word("unpaid"));
        // `overpay` is absent from the lexicon, so the lemma stays narrow.
        assert!(!is_known_english_word("overpaid"));
        assert!(!is_known_english_word("olleh"));
        assert!(!is_known_english_word("hsilgne"));
    }

    #[test]
    fn does_not_reverse_known_english_with_aid_lemma() {
        // `repaid` -> `diaper` was the only full-sentence English FP in
        // the 2,734-case validation corpus (category
        // `correct_english_full`).
        assert_eq!(run("repaid"), "repaid");
        let sentence = "Charlotte assured her friend of her satisfaction in being useful, and that it amply repaid her for the little sacrifice of her time.";
        assert_eq!(run(sentence), sentence);
    }

    #[test]
    fn still_reverses_unknown_latin_visual_order_words() {
        // The guard is narrow: unknown letter-reversed words still convert.
        assert_eq!(run("olleh"), "hello");
        assert_eq!(run("hsilgne"), "english");
    }
}
