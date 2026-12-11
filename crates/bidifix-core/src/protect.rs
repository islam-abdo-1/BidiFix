use regex::Regex;
use std::sync::LazyLock;

static FENCED_CODE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)```.*?```").expect("fenced-code regex is valid")
});
static FENCED_TILDE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)~~~.*?~~~").expect("tilde-fenced-code regex is valid")
});
static INDENTED_CODE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^(?: {4}|\t).*$").expect("indented-code regex is valid")
});
static INLINE_CODE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"`[^`\n]*`").expect("inline-code regex is valid"));
static URL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b(?:https?://|www\.)[^\s<>"']+"#).expect("URL regex is valid")
});
static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[A-Z0-9._%+\-]+@[A-Z0-9.\-]+\.[A-Z]{2,}\b").expect("email regex is valid")
});
static WINDOWS_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\b[A-Z]:\\[^\s<>"']+"#).expect("Windows path regex is valid")
});
static UNC_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\\\\[^\s<>"']+"#).expect("UNC path regex is valid")
});

/// Return a byte mask where `true` means "do not rewrite this byte".
///
/// URLs, emails and code spans are protected so spacing rules cannot damage
/// them. The mask is length `input.len()`; callers that iterate `char_indices`
/// read the flag of each character's first byte.
pub(crate) fn protected_mask(input: &str) -> Vec<bool> {
    let mut mask = vec![false; input.len()];

    for re in [
        &*FENCED_CODE_RE,
        &*FENCED_TILDE_RE,
        &*INDENTED_CODE_RE,
        &*INLINE_CODE_RE,
        &*URL_RE,
        &*EMAIL_RE,
        &*WINDOWS_PATH_RE,
        &*UNC_PATH_RE,
    ] {
        for mat in re.find_iter(input) {
            for flag in &mut mask[mat.start()..mat.end()] {
                *flag = true;
            }
        }
    }

    // Explicit directional embeddings/overrides/isolates: mask everything
    // from an initiator through its matching terminator so no stage
    // rewrites text whose display order is explicitly controlled.
    let mut stack: Vec<u8> = Vec::new(); // 0 = embedding, 1 = isolate
    let mut start: Option<usize> = None;
    for (index, ch) in input.char_indices() {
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
                            for flag in &mut mask[s..index + ch.len_utf8()] {
                                *flag = true;
                            }
                        }
                    }
                }
            }
            '\u{2069}' => {
                if let Some(pos) = stack.iter().rposition(|kind| *kind == 1) {
                    stack.remove(pos);
                    if stack.is_empty() {
                        if let Some(s) = start.take() {
                            for flag in &mut mask[s..index + ch.len_utf8()] {
                                *flag = true;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        for flag in &mut mask[s..] {
            *flag = true;
        }
    }

    mask
}
