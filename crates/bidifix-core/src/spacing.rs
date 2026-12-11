use crate::options::FixOptions;
use crate::protect;
use crate::report::{ChangeKind, FixReport};

/// Stage 2: repair spaces around punctuation without touching URLs, emails or
/// inline/fenced code.
pub(crate) fn fix_spacing(input: &str, _options: &FixOptions, report: &mut FixReport) -> String {
    let mut mask = protect::protected_mask(input);
    // Code-looking lines keep their exact spacing: braces, ranges and
    // alignment are syntax there, not prose punctuation.
    let mut line_start = 0usize;
    for line in input.split('\n') {
        if crate::script::looks_like_code_line(line) {
            for flag in &mut mask[line_start..line_start + line.len()] {
                *flag = true;
            }
        }
        line_start += line.len() + 1;
    }
    let chars: Vec<(char, bool)> = input
        .char_indices()
        .map(|(index, ch)| (ch, mask[index]))
        .collect();

    let mut out = String::with_capacity(input.len());
    let mut changes = 0usize;
    let mut index = 0usize;

    while index < chars.len() {
        let (ch, protected) = chars[index];

        if protected {
            out.push(ch);
            index += 1;
            continue;
        }

        if ch == ' ' || ch == '\t' {
            let mut next_index = index + 1;
            while next_index < chars.len()
                && (chars[next_index].0 == ' ' || chars[next_index].0 == '\t')
                && !chars[next_index].1
            {
                next_index += 1;
            }

            let skipped = next_index - index;
            let next = chars.get(next_index).copied();
            let previous_is_open = out
                .chars()
                .rev()
                .find(|c| !c.is_whitespace())
                .map(is_open_bracket)
                .unwrap_or(false);
            let next_is_punctuation = next
                .map(|(next_ch, next_protected)| !next_protected && is_no_space_before(next_ch))
                .unwrap_or(false);
            let at_line_start = out.is_empty() || out.ends_with('\n');

            if next_is_punctuation || previous_is_open || at_line_start {
                changes += skipped;
                index = next_index;
                continue;
            }

            if out.ends_with(' ') {
                changes += skipped;
            } else {
                out.push(' ');
                changes += skipped - 1;
            }
            index = next_index;
            continue;
        }

        out.push(ch);

        if is_punctuation_needing_space_after(ch) {
            if let Some((next_ch, _)) = chars.get(index + 1).copied() {
                let before = &out[..out.len() - ch.len_utf8()];
                if needs_space_after(ch, before, next_ch) {
                    out.push(' ');
                    changes += 1;
                }
            }
        }

        index += 1;
    }

    if changes > 0 {
        report.add(ChangeKind::Punctuation, changes);
    }

    out
}

fn is_open_bracket(ch: char) -> bool {
    matches!(ch, '(' | '[' | '{')
}

fn is_punctuation_needing_space_after(ch: char) -> bool {
    matches!(ch, ',' | '.' | ';' | ':' | '!' | '?' | '،' | '؛' | '؟')
}

fn needs_space_after(punctuation: char, before: &str, next: char) -> bool {
    if next.is_whitespace() || is_no_space_after(next) || is_combining_mark(next) {
        return false;
    }
    let mut rev = before.chars().rev();
    let previous = rev.next();
    if is_decimal_pair(punctuation, previous, next) {
        return false;
    }

    // A comma or semicolon inside a vowel-less Latin run is a wrong-layout
    // key (Arabic و/ز/ك/... sit on those keys), not sentence punctuation:
    // never split such a token (`hgs,r` must not become `hgs, r`). A comma
    // after a normal vowel-ful word still gets its space (`hello,world`).
    if matches!(punctuation, ',' | ';') && next.is_ascii_alphabetic() {
        let mut run = before.chars().rev().take_while(|ch| ch.is_ascii_alphabetic());
        let mut run_len = 0usize;
        let mut run_has_vowel = false;
        for ch in &mut run {
            run_len += 1;
            if matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'A' | 'E' | 'I' | 'O' | 'U') {
                run_has_vowel = true;
            }
        }
        if run_len > 0 && !run_has_vowel {
            return false;
        }
    }

    // Do not split domains, file names, versions or `key:value` pairs, and
    // never insert after a dot that follows punctuation or a bracket
    // (member access like `).Create`, ranges like `1..5000`, leading
    // `.lnk`). A three-dot ellipsis before a word still ends the sentence
    // (انتظر...بعدين). Arabic text and sentence punctuation get the space.
    if matches!(punctuation, '.' | ':') {
        let previous2 = rev.next();
        let previous_is_word = previous
            .map(|ch| ch.is_ascii_alphanumeric() || crate::script::is_arabic_letter(ch))
            .unwrap_or(false);
        if previous_is_word {
            if next.is_ascii_alphanumeric() {
                return false;
            }
        } else if !(punctuation == '.'
            && previous == Some('.')
            && previous2 == Some('.')
            && (next.is_ascii_alphabetic() || crate::script::is_arabic_letter(next)))
        {
            return false;
        }
    }

    true
}

fn is_no_space_before(ch: char) -> bool {
    matches!(
        ch,
        ',' | '.'
            | ';'
            | ':'
            | '!'
            | '?'
            | '،'
            | '؛'
            | '؟'
            | ')'
            | ']'
            | '}'
            | '»'
            | '…'
    )
}

fn is_no_space_after(ch: char) -> bool {
    matches!(
        ch,
        ',' | '.'
            | ';'
            | ':'
            | '!'
            | '?'
            | '،'
            | '؛'
            | '؟'
            | ')'
            | ']'
            | '}'
            | '"'
            | '\''
            | '«'
            | '»'
            | '…'
    )
}

fn is_decimal_pair(punctuation: char, previous: Option<char>, next: char) -> bool {
    if !matches!(punctuation, '.' | ',' | ':') {
        return false;
    }
    previous.map(is_digit).unwrap_or(false) && is_digit(next)
}

fn is_digit(ch: char) -> bool {
    ch.is_ascii_digit()
        || ('\u{0660}'..='\u{0669}').contains(&ch)
        || ('\u{06F0}'..='\u{06F9}').contains(&ch)
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0300}'..='\u{036F}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06ED}'
    )
}
