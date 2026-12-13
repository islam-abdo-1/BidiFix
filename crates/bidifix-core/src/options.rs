use serde::{Deserialize, Serialize};

use crate::MAX_INPUT_CHARS;

/// How much the engine is allowed to change.
///
/// The apps do not expose this choice: they always use `Normal`, which is the
/// full safe fix. The variants exist for library callers that need a gentler
/// pass or the extra aggressive cleanups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Strictness {
    /// Safe cleanups only: no direction marks, no reordering and no
    /// keyboard-layout repair.
    Light,
    /// The full fix: cleanups, keyboard-layout repair (including words that
    /// are reversed as well as typed on the wrong layout), visual-order
    /// repair and direction stabilization. The default.
    #[default]
    Normal,
    /// Normal plus tatweel removal. Can change text that was intentional.
    Aggressive,
}

/// The paragraph direction to assume. `Auto` uses the dominant strong direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum BaseDirection {
    #[default]
    Auto,
    Ltr,
    Rtl,
}

/// Options for one fix pass.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FixOptions {
    pub strictness: Strictness,
    pub base_direction: BaseDirection,
    /// Maximum number of Unicode scalar values accepted. Default: 200,000.
    pub max_chars: usize,
    /// Repair text typed with the wrong keyboard layout (stage 2).
    /// Default: `true`.
    pub fix_layout: bool,
    /// Reverse high-confidence visual-order Arabic runs (stage 3).
    /// Default: `true`.
    pub fix_visual_order: bool,
    /// The caller is an explicit user request (selected text + shortcut),
    /// not the automatic pipeline. Visual-span ties then break by
    /// structural priority instead of failing safe. Automatic mode
    /// (the default) leaves tied spans unchanged unless the full
    /// reverse's structural evidence is decisive.
    /// Default: `false`; the mixed-direction preset enables it.
    pub explicit_visual: bool,
    /// Stabilize paragraph direction for mixed text (stage 5).
    /// Default: `true`.
    pub fix_direction: bool,
    /// Wrap bracketed segments whose direction opposes the paragraph in
    /// directional isolates (stage 5), so their brackets and trailing
    /// punctuation stay attached to the segment in any paragraph.
    /// Default: `false`; the desktop presets below enable it.
    pub isolate_bracketed_segments: bool,
    /// Swap reversed bracket pairs (`)...(` copied from a visual-order
    /// source) back to logical order (`(...)`) before spacing runs, so
    /// spaces around them survive and the pair renders correctly.
    /// Default: `true`.
    pub fix_reversed_brackets: bool,
}

impl Default for FixOptions {
    fn default() -> Self {
        Self {
            strictness: Strictness::default(),
            base_direction: BaseDirection::default(),
            max_chars: MAX_INPUT_CHARS,
            fix_layout: true,
            fix_visual_order: true,
            explicit_visual: false,
            fix_direction: true,
            isolate_bracketed_segments: false,
            fix_reversed_brackets: true,
        }
    }
}

impl FixOptions {
    /// Only the keyboard-layout repair: Arabic typed on an English layout
    /// and English typed on an Arabic layout are converted back, in both
    /// directions within one line. Visual order and paragraph direction
    /// are left alone, so correctly typed mixed text is untouched.
    pub fn layout_only() -> Self {
        Self {
            fix_visual_order: false,
            fix_direction: false,
            isolate_bracketed_segments: true,
            ..Self::default()
        }
    }

    /// Only the mixed-direction repairs: visual-order Arabic runs are
    /// reversed back and a paragraph direction mark is added where the
    /// first strong character disagrees with the dominant direction.
    /// Keyboard-layout conversion is left alone, so text that was typed
    /// on the wrong layout stays as-is for the layout shortcut to fix.
    ///
    /// Normalization and spacing always run. Light strictness also
    /// disables the visual-order and direction stages regardless of
    /// these flags.
    pub fn mixed_direction_only() -> Self {
        Self {
            fix_layout: false,
            explicit_visual: true,
            isolate_bracketed_segments: true,
            ..Self::default()
        }
    }
}

/// Errors returned by [`crate::fix`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "code")]
pub enum FixError {
    /// The input is larger than `options.max_chars`.
    TooLong { limit: usize, actual: usize },
}

impl std::fmt::Display for FixError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLong { limit, actual } => {
                write!(f, "text is too long: {actual} characters (limit {limit})")
            }
        }
    }
}

impl std::error::Error for FixError {}

#[cfg(test)]
mod tests {
    use super::FixOptions;

    #[test]
    fn default_options_are_automatic_not_explicit() {
        let automatic = FixOptions::default();
        assert!(automatic.fix_layout);
        assert!(automatic.fix_visual_order);
        assert!(!automatic.explicit_visual);

        let mixed = FixOptions::mixed_direction_only();
        assert!(!mixed.fix_layout);
        assert!(mixed.explicit_visual);

        assert!(!FixOptions::layout_only().explicit_visual);
        // The decision point itself is pinned in visual.rs:
        // span_tie_auto_fails_safe_without_structural_evidence and
        // span_tie_explicit_uses_structural_priority.
    }
}
