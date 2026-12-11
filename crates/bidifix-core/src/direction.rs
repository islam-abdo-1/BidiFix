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
        if crate::script::looks_like_code_line(line) {
            out.push_str(line);
            continue;
        }

        let isolated;
        let isolated_mask;
        let (line, line_mask) = if options.isolate_bracketed_segments {
            isolated = isolate_bracket_segments(line, line_mask, &mut marks);
            isolated_mask = protect::protected_mask(&isolated);
            (isolated.as_str(), &isolated_mask[..])
        } else {
            (line, line_mask)
        };

        if options.fix_direction {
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
        if (rtl == 0 && ltr == 0) || rtl == ltr {
            continue;
        }
        let inner_rtl = rtl > ltr;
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

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}
