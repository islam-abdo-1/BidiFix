use crate::options::{BaseDirection, FixOptions, Strictness};
use crate::protect;
use crate::report::{ChangeKind, FixReport};
use unicode_bidi::{bidi_class, BidiClass};

const LRM: char = '\u{200E}';
const RLM: char = '\u{200F}';

/// Stage 5: give each mixed paragraph a stable base direction.
///
/// A pasted paragraph can land in an app with the wrong base direction. When the
/// first strong character and the dominant direction of a line disagree, a single
/// invisible LRM/RLM at the start tells the renderer what to do. Pure lines and
/// code blocks are left alone. Light mode skips this stage entirely.
///
/// URLs, emails and code spans are ignored when counting, so a long link does
/// not make an Arabic paragraph look like an English one.
pub(crate) fn stabilize(input: &str, options: &FixOptions, report: &mut FixReport) -> String {
    if options.strictness == Strictness::Light {
        return input.to_string();
    }

    let mask = protect::protected_mask(input);
    let mut out = String::with_capacity(input.len() + 8);
    let mut marks = 0usize;
    let mut in_fence = false;
    let mut line_start = 0usize;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }

        let line_end = line_start + line.len();
        let line_mask = &mask[line_start..line_end];
        line_start = line_end + 1;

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
        let code_like = crate::script::looks_like_code_line(line);
        // Prose lines that merely contain an equation (`المعادلة: x = 5`)
        // are classified code-like solely because of the `=`. Their
        // brackets and signs still strand and reorder in RTL surfaces, so
        // isolation may run on them when the line opens with Arabic —
        // but they never receive a direction mark, and real code lines
        // (which open with Latin/code) are still skipped entirely.
        let prose_equation = options.isolate_bracketed_segments
            && !in_fence
            && first_strong_is_rtl(line, line_mask);
        if code_like && !prose_equation {
            out.push_str(line);
            continue;
        }

        let isolated;
        let isolated_mask;
        let (line, line_mask) = if options.isolate_bracketed_segments {
            let bracketed = isolate_bracket_segments(line, line_mask, &mut marks);
            let bracketed_mask = protect::protected_mask(&bracketed);
            isolated = isolate_ltr_runs_in_rtl(&bracketed, &bracketed_mask, &mut marks);
            isolated_mask = protect::protected_mask(&isolated);
            (isolated.as_str(), &isolated_mask[..])
        } else {
            (line, line_mask)
        };

        if options.fix_direction && !code_like {
            if let Some(mark) = line_mark(line, line_mask, options) {
                out.push(mark);
                marks += 1;
            }
        }
        out.push_str(line);
    }

    report.add(ChangeKind::DirectionMark, marks);
    out
}

fn first_strong_is_rtl(line: &str, mask: &[bool]) -> bool {
    for (index, ch) in line.char_indices() {
        if mask.get(index).copied().unwrap_or(false) {
            continue;
        }
        match bidi_class(ch) {
            BidiClass::R | BidiClass::AL => return true,
            BidiClass::L => return false,
            _ => {}
        }
    }
    false
}

fn line_mark(line: &str, mask: &[bool], options: &FixOptions) -> Option<char> {
    let mut rtl = 0usize;
    let mut ltr = 0usize;
    let mut first_rtl: Option<bool> = None;
    let mut first_index: Option<usize> = None;

    for (index, ch) in line.char_indices() {
        if mask.get(index).copied().unwrap_or(false) {
            continue;
        }

        match bidi_class(ch) {
            BidiClass::R | BidiClass::AL => {
                rtl += 1;
                if first_rtl.is_none() {
                    first_rtl = Some(true);
                    first_index = Some(index);
                }
            }
            BidiClass::L => {
                ltr += 1;
                if first_rtl.is_none() {
                    first_rtl = Some(false);
                    first_index = Some(index);
                }
            }
            _ => {}
        }
    }

    if rtl == 0 || ltr == 0 {
        return None;
    }

    // Only mark lines that start with a strong character. Lines opening
    // with digits, punctuation or symbols (numbered items, code) keep
    // their exact start; a mark there would sit in the wrong place.
    if first_index != Some(0) {
        return None;
    }

    let dominant_rtl = match options.base_direction {
        BaseDirection::Ltr => false,
        BaseDirection::Rtl => true,
        BaseDirection::Auto => {
            if rtl == ltr {
                first_rtl.unwrap_or(false)
            } else {
                rtl > ltr
            }
        }
    };

    let first_is_rtl = first_rtl?;
    if first_is_rtl == dominant_rtl {
        return None;
    }

    Some(if dominant_rtl { RLM } else { LRM })
}

const LRI: char = '\u{2066}';
const RLI: char = '\u{2067}';
const PDI: char = '\u{2069}';

fn strong_counts(chars: &[(usize, char, bool)]) -> (usize, usize) {
    let mut rtl = 0usize;
    let mut ltr = 0usize;
    for (_, ch, protected) in chars {
        if *protected {
            continue;
        }
        match bidi_class(*ch) {
            BidiClass::R | BidiClass::AL => rtl += 1,
            BidiClass::L => ltr += 1,
            _ => {}
        }
    }
    (rtl, ltr)
}

/// Wrap the contents of balanced bracket pairs whose dominant direction
/// opposes the line's dominant direction in directional isolates, so the
/// segment (and its trailing punctuation) keeps its place in any
/// paragraph. Bracket codepoints themselves are never swapped, protected
/// spans are skipped, unbalanced brackets are left alone, and an
/// already-isolated segment is not isolated again.
fn isolate_bracket_segments(
    line: &str,
    mask: &[bool],
    marks: &mut usize,
) -> String {
    let chars: Vec<(usize, char, bool)> = line
        .char_indices()
        .map(|(index, ch)| (index, ch, mask.get(index).copied().unwrap_or(false)))
        .collect();

    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (pos, (_, ch, protected)) in chars.iter().enumerate() {
        if *protected {
            continue;
        }
        match ch {
            '(' | '[' | '{' => stack.push((pos, *ch)),
            ')' => {
                if matches!(stack.last(), Some((_, '('))) {
                    let (open, _) = stack.pop().unwrap_or((pos, '('));
                    pairs.push((open, pos));
                }
            }
            ']' => {
                if matches!(stack.last(), Some((_, '['))) {
                    let (open, _) = stack.pop().unwrap_or((pos, '['));
                    pairs.push((open, pos));
                }
            }
            '}' => {
                if matches!(stack.last(), Some((_, '{'))) {
                    let (open, _) = stack.pop().unwrap_or((pos, '{'));
                    pairs.push((open, pos));
                }
            }
            _ => {}
        }
    }
    if pairs.is_empty() {
        return line.to_string();
    }

    let (line_rtl, line_ltr) = strong_counts(&chars);
    if line_rtl == 0 || line_ltr == 0 {
        return line.to_string();
    }
    let first_rtl = chars
        .iter()
        .filter(|(_, _, protected)| !protected)
        .find_map(|(_, ch, _)| match bidi_class(*ch) {
            BidiClass::R | BidiClass::AL => Some(true),
            BidiClass::L => Some(false),
            _ => None,
        });
    let dominant_rtl = if line_rtl > line_ltr {
        true
    } else if line_ltr > line_rtl {
        false
    } else {
        first_rtl.unwrap_or(false)
    };

    pairs.sort_unstable();
    let mut result = String::with_capacity(line.len() + 16);
    let mut cursor = 0usize;
    let mut last_end: Option<usize> = None;
    for (open, close) in pairs {
        if last_end.is_some_and(|end| open < end) {
            continue;
        }
        let (rtl, ltr) = strong_counts(&chars[open + 1..close]);
        if rtl == 0 && ltr == 0 {
            continue;
        }
        // Mixed contents with no majority take their direction from the
        // first strong character inside, matching how the renderer would
        // read the segment standalone; only then compare with the line.
        let inner_rtl = if rtl > ltr {
            true
        } else if ltr > rtl {
            false
        } else {
            chars[open + 1..close]
                .iter()
                .filter(|(_, _, protected)| !protected)
                .find_map(|(_, ch, _)| match bidi_class(*ch) {
                    BidiClass::R | BidiClass::AL => Some(true),
                    BidiClass::L => Some(false),
                    _ => None,
                })
                .unwrap_or(dominant_rtl)
        };
        if inner_rtl == dominant_rtl {
            continue;
        }
        for (_, ch, _) in &chars[cursor..=open] {
            result.push(*ch);
        }
        result.push(if inner_rtl { RLI } else { LRI });
        for (_, ch, _) in &chars[open + 1..close] {
            result.push(*ch);
        }
        result.push(PDI);
        cursor = close;
        last_end = Some(close);
        *marks += 1;
    }
    for (_, ch, _) in &chars[cursor..] {
        result.push(*ch);
    }
    result
}

/// Wrap left-to-right runs — equations, digit groups with operators or
/// brackets, dates — in a directional isolate when they sit inside an
/// RTL-dominant line. Without the isolate the Unicode bidi algorithm
/// splits the run into level-2 chunks and reorders the chunks (and mirrors
/// the brackets), so `المعادلة: 5+234×3 (6345) (53)` displays as a garbled
/// sequence of floating number groups in RTL surfaces. A single bare
/// number is left alone: it already displays correctly via level runs, and
/// wrapping every quantity in Arabic prose would pepper it with marks.
fn isolate_ltr_runs_in_rtl(line: &str, mask: &[bool], marks: &mut usize) -> String {
    let chars: Vec<(usize, char, bool)> = line
        .char_indices()
        .map(|(index, ch)| (index, ch, mask.get(index).copied().unwrap_or(false)))
        .collect();

    let (rtl, ltr) = strong_counts(&chars);
    if rtl == 0 || rtl <= ltr {
        return line.to_string();
    }

    fn is_run_char(ch: char) -> bool {
        matches!(bidi_class(ch), BidiClass::EN | BidiClass::AN | BidiClass::L)
            || matches!(
                ch,
                '+' | '-'
                    | '\u{2212}'
                    | '×'
                    | '÷'
                    | '='
                    | '<'
                    | '>'
                    | '/'
                    | '.'
                    | ','
                    | ':'
                    | '%'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | ' '
            )
    }

    fn is_edge_char(ch: char) -> bool {
        matches!(bidi_class(ch), BidiClass::EN | BidiClass::AN | BidiClass::L)
            || matches!(ch, '(' | ')' | '[' | ']' | '{' | '}')
    }

    fn qualifies(slice: &[(usize, char, bool)]) -> bool {
        let is_digit = |ch: char| matches!(bidi_class(ch), BidiClass::EN | BidiClass::AN);
        // Digit groups: maximal consecutive-digit sequences.
        let mut digit_groups = 0usize;
        let mut in_group = false;
        let mut arithmetic_ops = 0usize;
        let mut has_assignment = false;
        for (idx, (_, ch, _)) in slice.iter().enumerate() {
            let digit = is_digit(*ch);
            if digit && !in_group {
                digit_groups += 1;
            }
            in_group = digit;
            // A Latin `x`/`X` between two digit groups is the-times sign
            // typed with a Latin letter (`234x3`), not a variable.
            let factor_x = matches!(*ch, 'x' | 'X')
                && idx > 0
                && idx + 1 < slice.len()
                && is_digit(slice[idx - 1].1)
                && is_digit(slice[idx + 1].1);
            if matches!(*ch, '+' | '-' | '\u{2212}' | '×' | '÷') || factor_x {
                arithmetic_ops += 1;
            }
            if matches!(*ch, '=' | '<' | '>') {
                has_assignment = true;
            }
        }
        if digit_groups == 0 {
            return false;
        }
        // Any digit-bearing run with an assignment/comparison (`x = -5`,
        // `dx = 1/3`, `e^(-x) + 1 = 0`) strands its signs in RTL surfaces.
        if has_assignment {
            return true;
        }
        // Multi-number arithmetic (`5+234×3`, range `5-10`, `1/2 + 3/4`).
        if digit_groups >= 2 && arithmetic_ops >= 1 {
            return true;
        }
        // A signed lone number (`-5`): the sign jumps to the wrong side of
        // the digits in RTL paragraphs when it is not isolated with them.
        if arithmetic_ops >= 1
            && digit_groups == 1
            && matches!(slice.first().map(|(_, ch, _)| *ch), Some('+' | '-' | '\u{2212}'))
        {
            return true;
        }
        // A bracketed segment with equation content inside (`(5+3)`), or
        // any bracketed number when the run has further digits outside the
        // brackets (`(6345) (53)`): brackets mirror and drift away from
        // the digits in an RTL paragraph. A lone bracketed number
        // (`النتيجة (123) صحيحة`) already displays correctly and stays put.
        let mut stack: Vec<(char, usize)> = Vec::new();
        for (pos, (_, ch, _)) in slice.iter().enumerate() {
            match ch {
                '(' | '[' | '{' => stack.push((*ch, pos)),
                ')' | ']' | '}' => {
                    if let Some((_, open_pos)) = stack.pop() {
                        let mut inner_groups = 0usize;
                        let mut inner_in_group = false;
                        let mut inner_ops = 0usize;
                        for (_, inner, _) in &slice[open_pos + 1..pos] {
                            let digit = is_digit(*inner);
                            if digit && !inner_in_group {
                                inner_groups += 1;
                            }
                            inner_in_group = digit;
                            if matches!(*inner, '+' | '-' | '\u{2212}' | '×' | '÷') {
                                inner_ops += 1;
                            }
                        }
                        if inner_groups >= 2
                            || inner_ops >= 1
                            || (inner_groups >= 1 && digit_groups >= 2)
                        {
                            return true;
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    let mut result = String::with_capacity(line.len() + 16);
    let mut cursor = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index].2 || !is_run_char(chars[index].1) {
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len() && !chars[index].2 && is_run_char(chars[index].1) {
            index += 1;
        }
        let (mut lo, mut hi) = (start, index);
        while lo < hi
            && !is_edge_char(chars[lo].1)
            && !(matches!(chars[lo].1, '+' | '-' | '\u{2212}')
                && lo + 1 < hi
                && matches!(
                    bidi_class(chars[lo + 1].1),
                    BidiClass::EN | BidiClass::AN
                ))
        {
            lo += 1;
        }
        while hi > lo && !is_edge_char(chars[hi - 1].1) {
            hi -= 1;
        }
        if lo >= hi || !qualifies(&chars[lo..hi]) {
            continue;
        }
        // Already isolated (e.g. by the bracket pass): leave it alone.
        let already = (lo > 0 && chars[lo - 1].1 == LRI) || (hi < chars.len() && chars[hi].1 == PDI);
        if already {
            continue;
        }
        for (_, ch, _) in &chars[cursor..lo] {
            result.push(*ch);
        }
        // Idempotency: spacing refuses to insert a space after `:` before
        // a digit, but would insert one before the LRI on a second pass.
        // Insert it here, once, so fix(fix(x)) == fix(x).
        if lo > 0 && chars[lo - 1].1 == ':' {
            result.push(' ');
        }
        result.push(LRI);
        for (_, ch, _) in &chars[lo..hi] {
            result.push(*ch);
        }
        result.push(PDI);
        cursor = hi;
        *marks += 1;
    }
    for (_, ch, _) in &chars[cursor..] {
        result.push(*ch);
    }
    result
}

/// Stage 1.5: swap reversed bracket pairs back to logical order.
///
/// Text copied from a visual-order source (a PDF, a screenshot OCR, some
/// chat exports) arrives with its brackets mirrored: `)...(` instead of
/// `(...)`. The pair is recognized structurally — a closing bracket with no
/// matching opener before it, a later opening bracket of the same kind, and
/// one clearly dominant direction in between — and the two codepoints are
/// swapped. This runs before spacing so the spaces around the pair survive,
/// and before isolation so the pair can be treated like any logical pair.
/// Logical pairs, emoticons (`:)`), code lines and protected spans are
/// never touched.
pub(crate) fn fix_reversed_brackets(input: &str, report: &mut FixReport) -> String {
    let mask = protect::protected_mask(input);
    let mut out = String::with_capacity(input.len());
    let mut swaps = 0usize;
    let mut in_fence = false;
    let mut line_start = 0usize;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let line_end = line_start + line.len();
        let line_mask = &mask[line_start..line_end];
        line_start = line_end + 1;

        let trimmed = line.trim_start();
        let is_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        if is_fence {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence || is_indented_code(line) || crate::script::looks_like_code_line(line) {
            out.push_str(line);
            continue;
        }
        out.push_str(&swap_reversed_pairs_in_line(line, line_mask, &mut swaps));
    }

    report.add(ChangeKind::BracketsReversed, swaps);
    out
}

fn mirror_open(closer: char) -> char {
    match closer {
        ')' => '(',
        ']' => '[',
        '}' => '{',
        other => other,
    }
}

fn mirror_close(opener: char) -> char {
    match opener {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        other => other,
    }
}

fn swap_reversed_pairs_in_line(line: &str, mask: &[bool], swaps: &mut usize) -> String {
    let mut chars: Vec<char> = line.chars().collect();
    let protected: Vec<bool> = line
        .char_indices()
        .map(|(index, _)| mask.get(index).copied().unwrap_or(false))
        .collect();

    let mut stack: Vec<char> = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        if protected[index] {
            index += 1;
            continue;
        }
        let ch = chars[index];
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' | ']' | '}' => {
                let opener = mirror_open(ch);
                if stack.last() == Some(&opener) {
                    stack.pop();
                } else if !stack.contains(&opener) {
                    if let Some(end) = reversed_pair_end(&chars, &protected, index, opener) {
                        chars[index] = opener;
                        chars[end] = ch;
                        *swaps += 1;
                        stack.push(opener);
                    }
                }
            }
            _ => {}
        }
        index += 1;
    }

    chars.into_iter().collect()
}

/// If the closing bracket at `start` is really a reversed opener, return
/// the position of its mirrored partner. The contents must be bracket-free
/// text with one dominant strong direction, and the mirrored opener must
/// sit at the end of the segment (not glued to a following word, which
/// would make it an ordinary opener instead).
fn reversed_pair_end(
    chars: &[char],
    protected: &[bool],
    start: usize,
    opener: char,
) -> Option<usize> {
    // A reversed opener sits at a boundary: line start, or after whitespace
    // or punctuation. Glued to a letter it is ordinary text, and after ':'
    // it is an emoticon.
    if start > 0 {
        let previous = chars[start - 1];
        if previous.is_alphanumeric() || previous == ':' {
            return None;
        }
    }

    let closer = mirror_close(opener);
    let mut rtl = 0usize;
    let mut ltr = 0usize;
    let mut index = start + 1;
    while index < chars.len() {
        if protected[index] {
            return None;
        }
        let ch = chars[index];
        // The mirrored opener normally ends the segment. Some visual-order
        // copies instead end with the closer itself (`)…)` typed by eye):
        // when that closer is the last non-space character of the line,
        // swapping the stray leading closer to an opener balances the pair.
        let trailing_closer_end = ch == closer
            && chars[index + 1..].iter().all(|next| next.is_whitespace());
        if ch == opener || trailing_closer_end {
            let next_is_word = chars
                .get(index + 1)
                .is_some_and(|next| next.is_alphanumeric());
            if next_is_word {
                return None;
            }
            let total = rtl + ltr;
            if total == 0 {
                return None;
            }
            // One dominant direction inside the pair (pure, or at least 60%).
            if rtl.max(ltr) * 5 < total * 3 {
                return None;
            }
            return Some(index);
        }
        if matches!(ch, '(' | ')' | '[' | ']' | '{' | '}') {
            return None;
        }
        match bidi_class(ch) {
            BidiClass::R | BidiClass::AL => rtl += 1,
            // Digits are direction evidence too: a reversed pair around a
            // number or equation (`)53(`, `)3+432+5(`) has no strong
            // letters, but its contents still read left-to-right.
            BidiClass::L | BidiClass::EN | BidiClass::AN => ltr += 1,
            _ => {}
        }
        index += 1;
    }
    None
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}
