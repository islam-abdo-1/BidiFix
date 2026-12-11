use serde::{Deserialize, Serialize};

/// A stage that changed the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeKind {
    /// NFC/NFKC normalization changed at least one character.
    UnicodeNormalized,
    /// Invisible bidi controls, BOM or zero-width spaces were removed.
    BidiControlsRemoved,
    /// Multiple spaces or trailing spaces were collapsed.
    Whitespace,
    /// Spacing around punctuation was repaired.
    Punctuation,
    /// Text typed with the wrong keyboard layout was transliterated back.
    Layout,
    /// A leading LRM/RLM was inserted to stabilize a mixed paragraph.
    DirectionMark,
    /// A high-confidence visual-order Arabic run was reversed.
    VisualOrder,
    /// Reversed bracket pairs (`)...(`) were swapped to logical order.
    BracketsReversed,
}

/// One report entry. Counts are best-effort, not exact edit distances.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub kind: ChangeKind,
    pub count: usize,
}

/// Machine-readable summary of one fix pass.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixReport {
    pub changes: Vec<Change>,
}

impl FixReport {
    /// Add a change, merging it with an existing entry of the same kind.
    pub fn add(&mut self, kind: ChangeKind, count: usize) {
        if count == 0 {
            return;
        }
        if let Some(existing) = self.changes.iter_mut().find(|change| change.kind == kind) {
            existing.count += count;
        } else {
            self.changes.push(Change { kind, count });
        }
    }
}
