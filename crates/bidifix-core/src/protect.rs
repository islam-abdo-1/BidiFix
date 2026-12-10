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

    mask
}
