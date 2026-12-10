use std::collections::HashSet;
use std::sync::LazyLock;

use unicode_bidi::{bidi_class, BidiClass};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::report::{ChangeKind, FixReport};

/// Common Arabic words used only as a confidence signal.
///
/// Visual-order repair is deliberately aggressive: a wrong reversal is worse
/// than a missed fix, so the engine only reverses a run when its reversed word
/// order matches more known words than the original order.
static COMMON_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    const WORDS: &[&str] = &[
        "الله",
        "مرحبا",
        "بالعالم",
        "العالم",
        "السلام",
        "عليكم",
        "ورحمة",
        "بركاته",
        "صباح",
        "مساء",
        "الخير",
        "كيف",
        "حالك",
        "أخبارك",
        "شكرا",
        "من",
        "في",
        "على",
        "إلى",
        "عن",
        "أن",
        "إن",
        "هذا",
        "هذه",
        "الذي",
        "التي",
        "كان",
        "كانت",
        "لا",
        "ما",
        "مع",
        "بعد",
        "قبل",
        "بين",
        "كل",
        "حتى",
        "قد",
        "هو",
        "هي",
        "نحن",
        "أنت",
        "أنا",
        "يا",
        "العربي",
        "العربية",
        "اللغة",
        "النص",
        "نصوص",
        "تصحيح",
        "اتجاه",
        "مختلط",
        "إنجليزي",
        "عربي",
        "كود",
        "برمجة",
        "موقع",
        "تطبيق",
        "ويندوز",
        "اختصار",
        "نسخ",
        "لصق",
        "حفظ",
        "استعادة",
        "إعدادات",
        "مجاني",
        "مفتوح",
        "المصدر",
        "خصوصية",
        "محلي",
        "سريع",
        "بسيط",
        "آمن",
        "خطأ",
        "صحيح",
        "مشكلة",
        "حل",
        "تجربة",
        "اختبار",
        "إصدار",
        "نسخة",
        "تحديث",
        "تحميل",
        "تثبيت",
        "تشغيل",
        "إغلاق",
        "فتح",
        "نافذة",
        "أيقونة",
        "شريط",
        "النظام",
        "الجهاز",
        "الكمبيوتر",
        "ملف",
        "مجلد",
        "مسار",
        "رابط",
        "بريد",
        "إلكتروني",
        "صورة",
        "صور",
        "ملفات",
        "بيانات",
        "فقرة",
        "سطر",
        "جملة",
        "كلمة",
        "كلمات",
        "حرف",
        "حروف",
        "رقم",
        "أرقام",
        "علامة",
        "علامات",
        "مسافة",
        "مسافات",
        "ترتيب",
        "معكوس",
        "مقلوب",
        "متصل",
        "منفصل",
        "جاهز",
        "جديد",
        "قديم",
        "أفضل",
        "أحسن",
        "كبير",
        "صغير",
        "طويل",
        "قصير",
        "بطيء",
        "سهل",
        "صعب",
        "مهم",
        "ضروري",
        "ممكن",
        "مستحيل",
        "طبعا",
        "أكيد",
        "ربما",
        "أيضا",
        "لكن",
        "أو",
        "ثم",
        "لأن",
        "إذا",
        "عندما",
        "حيث",
        "هناك",
        "هنا",
        "الآن",
        "اليوم",
        "أمس",
        "غدا",
        "دائما",
        "أبدا",
        "جدا",
        "فقط",
        "أكثر",
        "أقل",
        "جميع",
        "بعض",
        "نفس",
        "أخرى",
        "آخر",
        "أول",
        "ثاني",
        "ثالث",
        "مليون",
        "ألف",
        "مئة",
        "واحد",
        "اثنان",
        "ثلاثة",
        "أربعة",
        "خمسة",
        "ستة",
        "سبعة",
        "ثمانية",
        "تسعة",
        "عشرة",
    ];
    WORDS.iter().map(|word| fold_arabic(word)).collect()
});

/// Reverse high-confidence visual-order Arabic runs.
///
/// PDF extractors and some legacy Windows apps store Arabic in visual order:
/// letters and words are already reversed for display. This pass normalizes the
/// run, compares it with its reverse against a small common-word list, and only
/// rewrites the run when the reversed form is clearly more likely.
pub(crate) fn repair(input: &str, report: &mut FixReport) -> String {
    if input.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(input.len());
    let mut reversed = 0usize;
    let mut in_fence = false;

    for (index, line) in input.split('\n').enumerate() {
        if index > 0 {
            out.push('\n');
        }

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

        let (repaired, count) = repair_line(line);
        reversed += count;
        out.push_str(&repaired);
    }

    report.add(ChangeKind::VisualOrder, reversed);
    out
}

fn repair_line(line: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut last = 0usize;
    let mut reversed = 0usize;

    for (start, end) in arabic_spans(line) {
        out.push_str(&line[last..start]);
        let span = &line[start..end];
        if should_reverse(span) {
            out.push_str(&reverse_graphemes(span));
            reversed += 1;
        } else {
            out.push_str(span);
        }
        last = end;
    }
    out.push_str(&line[last..]);

    (out, reversed)
}

fn is_indented_code(line: &str) -> bool {
    line.starts_with("    ") || line.starts_with('\t')
}

fn arabic_spans(input: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0usize;

    for (index, ch) in input.char_indices() {
        if is_arabicish(ch) || ch == ' ' || ch == '\t' {
            if start.is_none() {
                start = Some(index);
            }
            end = index + ch.len_utf8();
        } else if let Some(span_start) = start.take() {
            push_trimmed_span(input, span_start, end, &mut spans);
        }
    }

    if let Some(span_start) = start {
        push_trimmed_span(input, span_start, end, &mut spans);
    }

    spans
}

fn push_trimmed_span(input: &str, mut start: usize, mut end: usize, spans: &mut Vec<(usize, usize)>) {
    while start < end {
        let ch = input[start..].chars().next().expect("span start is a char boundary");
        if ch == ' ' || ch == '\t' {
            start += ch.len_utf8();
        } else {
            break;
        }
    }
    while end > start {
        let ch = input[..end]
            .chars()
            .next_back()
            .expect("span end is a char boundary");
        if ch == ' ' || ch == '\t' {
            end -= ch.len_utf8();
        } else {
            break;
        }
    }

    if end <= start {
        return;
    }

    let letters = input[start..end]
        .chars()
        .filter(|ch| is_arabic_letter(*ch))
        .count();
    if letters >= 2 {
        spans.push((start, end));
    }
}

fn should_reverse(span: &str) -> bool {
    let normalized: String = span.nfkc().collect();
    let words: Vec<&str> = normalized.split_whitespace().collect();
    if words.is_empty() {
        return false;
    }

    let original_score = score_words(words.iter().copied());
    if original_score == words.len() {
        return false;
    }

    let reversed_words: Vec<String> = words
        .iter()
        .rev()
        .map(|word| reverse_graphemes(word))
        .collect();
    let reversed_score = score_words(reversed_words.iter().map(String::as_str));

    reversed_score > original_score && reversed_score > 0
}

fn score_words<'a>(words: impl Iterator<Item = &'a str>) -> usize {
    words
        .filter(|word| {
            let folded = fold_arabic(word);
            !folded.is_empty() && COMMON_WORDS.contains(&folded)
        })
        .count()
}

fn fold_arabic(word: &str) -> String {
    let normalized: String = word.nfkc().collect();
    let mut folded = String::with_capacity(normalized.len());

    for ch in normalized.chars() {
        if is_arabic_mark(ch) || ch == '\u{0640}' {
            continue;
        }
        let mapped = match ch {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            'ئ' => 'ي',
            other => other,
        };
        folded.push(mapped);
    }

    folded
}

fn reverse_graphemes(text: &str) -> String {
    text.graphemes(true).rev().collect()
}

fn is_arabic_letter(ch: char) -> bool {
    is_arabic_range(ch) && matches!(bidi_class(ch), BidiClass::AL)
}

fn is_arabicish(ch: char) -> bool {
    is_arabic_letter(ch) || is_arabic_mark(ch) || ch == '\u{0640}'
}

fn is_arabic_range(ch: char) -> bool {
    matches!(
        ch,
        '\u{0600}'..='\u{06FF}'
            | '\u{0750}'..='\u{077F}'
            | '\u{08A0}'..='\u{08FF}'
            | '\u{FB50}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFF}'
    )
}

fn is_arabic_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0610}'..='\u{061A}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{06D6}'..='\u{06ED}'
            | '\u{08D3}'..='\u{08FF}'
    )
}
