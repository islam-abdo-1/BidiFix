//! Localized notification text. Keeping it in Rust means the tray app can
//! explain failures without any UI being open.

use bidifix_core::{Change, ChangeKind};

use crate::settings::Language;

pub fn notification(language: Language, code: &str, detail: &str) -> (String, String) {
    let body = match (language, code) {
        (Language::En, "clean") => "Nothing to fix — the text already looks right.".to_string(),
        (Language::En, "no-selection") => {
            "No text was selected. Select the text, then press the shortcut again.".to_string()
        }
        (Language::En, "own-window") => {
            "Put the cursor in the text you want to fix, then press the shortcut.".to_string()
        }
        (Language::En, "too-long") => {
            "The selection is too long (limit 200,000 characters).".to_string()
        }
        (Language::En, "clipboard-busy") => {
            "Another app is holding the clipboard. Try again.".to_string()
        }
        (Language::En, "blocked") | (Language::En, "copy-failed") => {
            "Windows blocked the simulated keys. If the app runs as administrator, run BidiFix as administrator too.".to_string()
        }
        (Language::En, "focus-changed") => {
            "The active window changed, so nothing was pasted. Your clipboard was restored."
                .to_string()
        }
        (Language::En, "restore-failed") => {
            "The fix worked, but the previous clipboard could not be restored.".to_string()
        }

        (Language::Ar, "clean") => "لا حاجة لأي إصلاح — النص سليم بالفعل.".to_string(),
        (Language::Ar, "no-selection") => {
            "لم يتم تحديد نص. حدّد النص ثم اضغط الاختصار مرة أخرى.".to_string()
        }
        (Language::Ar, "own-window") => {
            "ضع المؤشر داخل النص الذي تريد إصلاحه، ثم اضغط الاختصار.".to_string()
        }
        (Language::Ar, "too-long") => "التحديد طويل جدًا (الحد 200,000 حرف).".to_string(),
        (Language::Ar, "clipboard-busy") => {
            "تطبيق آخر يستخدم الحافظة. حاول مرة أخرى.".to_string()
        }
        (Language::Ar, "blocked") | (Language::Ar, "copy-failed") => {
            "منع Windows المفاتيح المحاكاة. إذا كان التطبيق يعمل كمسؤول، شغّل BidiFix كمسؤول أيضًا.".to_string()
        }
        (Language::Ar, "focus-changed") => {
            "تغيّرت النافذة النشطة، لذلك لم يتم اللصق. تمت استعادة الحافظة.".to_string()
        }
        (Language::Ar, "restore-failed") => {
            "نجح الإصلاح، لكن تعذّرت استعادة الحافظة السابقة.".to_string()
        }

        _ => {
            if detail.is_empty() {
                "Something went wrong.".to_string()
            } else {
                detail.to_string()
            }
        }
    };

    ("BidiFix".to_string(), body)
}

pub fn fixed(language: Language, changes: &[Change]) -> (String, String) {
    if changes.is_empty() {
        return (
            "BidiFix".to_string(),
            match language {
                Language::En => "Text fixed.".to_string(),
                Language::Ar => "تم إصلاح النص.".to_string(),
            },
        );
    }

    let mut labels: Vec<&str> = changes
        .iter()
        .map(|change| kind_label(language, change.kind))
        .collect();
    labels.dedup();

    let list = labels.join(match language {
        Language::En => ", ",
        Language::Ar => "، ",
    });

    let body = match language {
        Language::En => format!("Fixed: {list}."),
        Language::Ar => format!("تم الإصلاح: {list}."),
    };

    ("BidiFix".to_string(), body)
}

fn kind_label(language: Language, kind: ChangeKind) -> &'static str {
    match (language, kind) {
        (Language::En, ChangeKind::UnicodeNormalized) => "letter forms",
        (Language::En, ChangeKind::BidiControlsRemoved) => "hidden direction marks",
        (Language::En, ChangeKind::Whitespace) => "spacing",
        (Language::En, ChangeKind::Punctuation) => "punctuation",
        (Language::En, ChangeKind::Layout) => "keyboard layout",
        (Language::En, ChangeKind::DirectionMark) => "paragraph direction",
        (Language::En, ChangeKind::VisualOrder) => "word order",
        (Language::En, ChangeKind::BracketsReversed) => "brackets",

        (Language::Ar, ChangeKind::UnicodeNormalized) => "توحيد الحروف",
        (Language::Ar, ChangeKind::BidiControlsRemoved) => "إزالة رموز الاتجاه",
        (Language::Ar, ChangeKind::Whitespace) => "المسافات",
        (Language::Ar, ChangeKind::Punctuation) => "علامات الترقيم",
        (Language::Ar, ChangeKind::Layout) => "تخطيط لوحة المفاتيح",
        (Language::Ar, ChangeKind::DirectionMark) => "اتجاه الفقرة",
        (Language::Ar, ChangeKind::VisualOrder) => "ترتيب الكلمات",
        (Language::Ar, ChangeKind::BracketsReversed) => "الأقواس",
    }
}
