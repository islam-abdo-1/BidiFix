use serde::{Deserialize, Serialize};

use crate::MAX_INPUT_CHARS;

/// How much the engine is allowed to change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Strictness {
    /// Safe cleanups only: no direction marks and no reordering.
    Light,
    /// Safe cleanups plus direction stabilization. The default.
    #[default]
    Normal,
    /// Also repairs high-confidence visual-order text. Can change correct text.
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
}

impl Default for FixOptions {
    fn default() -> Self {
        Self {
            strictness: Strictness::default(),
            base_direction: BaseDirection::default(),
            max_chars: MAX_INPUT_CHARS,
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
