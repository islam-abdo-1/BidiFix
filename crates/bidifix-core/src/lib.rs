//! BidiFix core: a pure, rule-based text fixing engine.
//!
//! The crate has no OS dependencies. It is used by the Tauri app, the WASM
//! package and the browser demo, so all three run the same rules.
//!
//! The pipeline is deliberately conservative:
//!
//! 1. normalize line endings, Unicode compatibility forms and stray bidi controls;
//! 2. repair text typed with the wrong keyboard layout, including lines that
//!    contain errors in both directions and words that were also reversed;
//! 3. reverse high-confidence visual-order Arabic runs;
//! 4. fix spacing around punctuation while protecting URLs, emails and code;
//! 5. stabilize the paragraph direction for mixed text.
//!
//! Every stage is deterministic and idempotent. Callers can show the report to
//! explain what changed.

#![forbid(unsafe_code)]

mod direction;
mod layout;
mod normalize;
mod options;
mod protect;
mod report;
mod script;
mod spacing;
mod visual;

pub use options::{BaseDirection, FixError, FixOptions, Strictness};
pub use report::{Change, ChangeKind, FixReport};

use serde::{Deserialize, Serialize};

/// Hard upper bound used by the default options.
///
/// The desktop app reads the same limit before it touches the clipboard, so a
/// huge selection is rejected before any fix work starts.
pub const MAX_INPUT_CHARS: usize = 200_000;

/// The result of one fix pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixResult {
    /// The repaired text. It may contain a leading LRM/RLM when the input is mixed.
    pub text: String,
    /// True when the output differs from the input.
    pub changed: bool,
    /// A machine-readable summary of the stages that changed something.
    pub report: FixReport,
}

/// Fix one block of text.
///
/// Returns [`FixError::TooLong`] when the input exceeds `options.max_chars`.
/// The function never panics on user input.
pub fn fix(input: &str, options: &FixOptions) -> Result<FixResult, FixError> {
    let actual = input.chars().count();
    if actual > options.max_chars {
        return Err(FixError::TooLong {
            limit: options.max_chars,
            actual,
        });
    }

    let mut report = FixReport::default();
    let mut text = normalize::normalize(input, options, &mut report);
    text = layout::repair(&text, options, &mut report);
    if options.strictness != Strictness::Light {
        text = visual::repair(&text, &mut report);
    }
    text = spacing::fix_spacing(&text, options, &mut report);
    text = direction::stabilize(&text, options, &mut report);

    let changed = text != input;
    Ok(FixResult {
        text,
        changed,
        report,
    })
}
