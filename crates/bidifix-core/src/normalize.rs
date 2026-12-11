use crate::options::{FixOptions, Strictness};
use crate::report::{ChangeKind, FixReport};
use unicode_normalization::UnicodeNormalization;

/// Stage 1: clean invisible controls, normalize Unicode forms and trim line ends.
pub(crate) fn normalize(input: &str, options: &FixOptions, report: &mut FixReport) -> String {
    let mut control_count = 0usize;
    let mut filtered = String::with_capacity(input.len());

    for ch in input.chars() {
        if is_bidi_control(ch) || ch == '\u{FEFF}' || ch == '\u{200B}' {
            control_count += 1;
            continue;
        }
        filtered.push(ch);
    }

    if control_count > 0 {
        report.add(ChangeKind::BidiControlsRemoved, control_count);
    }

    let normalized_newlines = filtered.replace("\r\n", "\n").replace('\r', "\n");
    let before = normalized_newlines.clone();
    let mut normalized: String = normalized_newlines.nfkc().collect();

    if options.strictness == Strictness::Aggressive {
        normalized = normalized.replace('\u{0640}', "");
    }

    if normalized != before {
        report.add(ChangeKind::UnicodeNormalized, 1);
    }

    trim_line_ends(&normalized, report)
}

/// Bidi controls, BOM and zero-width spaces are invisible and rarely intentional
/// after copy/paste. ZWNJ (U+200C) and ZWJ (U+200D) are preserved because they
/// carry meaning in Persian, Arabic and emoji sequences.
fn is_bidi_control(ch: char) -> bool {
    // Explicit embeddings/overrides/isolates (U+202A..U+202E, U+2066..U+2069)
    // are preserved: the protected mask covers their spans so no stage
    // rewrites explicitly ordered text. Only stray marks are stripped.
    matches!(ch, '\u{200E}' | '\u{200F}' | '\u{061C}')
}

fn trim_line_ends(input: &str, report: &mut FixReport) -> String {
    let mut out = String::with_capacity(input.len());
    let mut changed = 0usize;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let trimmed = line.trim_end_matches([' ', '\t']);
        if trimmed.len() != line.len() {
            changed += 1;
        }
        out.push_str(trimmed);
    }

    if changed > 0 {
        report.add(ChangeKind::Whitespace, changed);
    }
    out
}
