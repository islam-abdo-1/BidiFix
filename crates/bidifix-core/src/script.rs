use std::collections::HashSet;
use std::sync::LazyLock;

use unicode_bidi::{bidi_class, BidiClass};
use unicode_normalization::UnicodeNormalization;

/// Common Arabic words used as a confidence signal by the visual-order and
/// keyboard-layout passes.
///
/// The list is intentionally a mix of Modern Standard Arabic and Egyptian
/// colloquial words, because the most common real-world input is chat text.
/// Words are folded before insertion, so hamza and teh-marbuta variants share
/// one entry.
pub(crate) static COMMON_ARABIC_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    const WORDS: &[&str] = &[
        "الله",
        "مرحبا",
        "بالعالم",
        "العالم",
        "السلام",
        "سلام",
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
        "يتم",
        "فهم",
        "فشل",
        "خصم",
        "خشن",
        "سعى",
        "نهي",
        "سعة",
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
        "لغة",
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
        // Chat and everyday Egyptian Arabic.
        "ازيك",
        "إزيك",
        "ايه",
        "إيه",
        "عامل",
        "عاملة",
        "بخير",
        "الحمد",
        "لله",
        "انا",
        "انت",
        "انتي",
        "بحبك",
        "وحشتني",
        "خلاص",
        "كده",
        "كدا",
        "عايز",
        "عاوز",
        "عايزة",
        "مش",
        "حاجة",
        "حاجه",
        "علشان",
        "عشان",
        "ليه",
        "ليش",
        "فين",
        "ممكن",
        "لازم",
        "بكره",
        "بكرة",
        "النهاردة",
        "النهارده",
        "دلوقتي",
        "كمان",
        "برضو",
        "برضه",
        "يعني",
        "زي",
        "أوي",
        "اوى",
        "قوي",
        "قوى",
        "خالص",
        "تمام",
        "ماشي",
        "طيب",
        "يلا",
        "آه",
        "ايوه",
        "أيوة",
        "معلش",
        "آسف",
        "اسف",
        "أهلا",
        "اهلا",
        "ازاي",
        "إزاي",
        "كام",
        "فكرة",
        "كلام",
        "مالك",
        "مصري",
        "مصر",
        "القاهرة",
        "اسكندرية",
        "الاسكندرية",
        "انجليزي",
        "عربية",
        "عرب",
        "تكنولوجيا",
        "كمبيوتر",
        "لابتوب",
        "موبايل",
        "تليفون",
        "نت",
        "انترنت",
        "صفحة",
        "برنامج",
        "فيديو",
        "رسالة",
        "ايميل",
        "باسورد",
        "حساب",
        "تسجيل",
        "دخول",
        "خروج",
        "جوجل",
        "جيميل",
        "واتساب",
        "فيسبوك",
        "يوتيوب",
        "تويتر",
        "انستجرام",
        "لينك",
        "كوبي",
        "بست",
        "صلح",
        "تصليح",
        "غلط",
        "صح",
        "تم",
        "لسه",
        "لسة",
        "عادي",
        "عادى",
        "بس",
        "بقى",
        "بقي",
        "ده",
        "دي",
        "دول",
        "هم",
        "احنا",
        "انتم",
        "هما",
        "اللي",
        "اللى",
        "عند",
        "عندي",
        "عندك",
        "معايا",
        "معاك",
        "ليا",
        "ليك",
        "عليا",
        "عليك",
        "مني",
        "منك",
        "فيه",
        "فيها",
        "فيهم",
        "امتى",
        "إمتى",
        "متى",
        "الوقت",
        "الساعة",
        "دقيقة",
        "ثانية",
        "ساعة",
        "يوم",
        "اسبوع",
        "أسبوع",
        "شهر",
        "سنة",
        "سنه",
        "سنتين",
        "امبارح",
        "غدا",
        "حالا",
        "فورا",
        "بسرعة",
        "شي",
        "شوية",
        "شويه",
        "كتير",
        "كثير",
        "قليل",
        "أي",
        "اي",
        "مثلا",
        "مثل",
        "أكبر",
        "أصغر",
        "اتنين",
        "تلاتة",
        "اربعة",
        "تمانية",
        "مية",
        "الف",
        "مليار",
        // Everyday nouns and names people actually type. Without these the
        // layout pass cannot tell اسلام (typed as hsghl) from gibberish:
        // heuristic scoring alone never reaches the conversion gate.
        "الكتاب",
        "كتاب",
        "المكتب",
        "مكتب",
        "المدرسة",
        "مدرسة",
        "الجامعة",
        "جامعة",
        "السيارة",
        "سيارة",
        "الحليب",
        "حليب",
        "صديقي",
        "صديق",
        "صديقة",
        "السوق",
        "سوق",
        "الجديد",
        "القديم",
        "الكبير",
        "الصغير",
        "طريق",
        "شارع",
        "محل",
        "مطعم",
        "قهوة",
        "شاي",
        "اكل",
        "غداء",
        "فطور",
        "عشاء",
        "فلوس",
        "سعر",
        "بيت",
        "بيتنا",
        "شغل",
        "عمل",
        "اجتماع",
        "موعد",
        "هاتف",
        "تليفون",
        "دلوقتي",
        "النهاردة",
        "بكره",
        "لسه",
        "عايز",
        "عايزة",
        "محتاج",
        "محتاجة",
        "لازم",
        "ينفع",
        "تعال",
        "اشتريت",
        "دفعت",
        "وصلت",
        "اسلام",
        "عبده",
        "محمد",
        "احمد",
        "محمود",
        "عمر",
        "خالد",
        "حسن",
        "حسين",
        "ابراهيم",
        "يوسف",
        "كريم",
        "سامي",
        "طارق",
        "هشام",
        "وليد",
        "سامح",
        "رامي",
        "فادي",
        "نادر",
        "ماجد",
        "عبدالله",
        "عبدالرحمن",
        "مصطفى",
        "سارة",
        "مريم",
        "فاطمة",
        "نور",
        "منى",
        "هدى",
        "رنا",
        "دينا",
        "هبة",
        "ياسمين",
        "نجلاء",
        "عبير",
    ];
    WORDS.iter().map(|word| fold_arabic(word)).collect()
});

/// Common two-word phrases used when deciding whether a run was copied in
/// visual order. Word order is a strong signal: `مرحبا بالعالم` is a phrase,
/// while `بالعالم مرحبا` is the same words in the wrong order.
pub(crate) static COMMON_ARABIC_PHRASES: LazyLock<HashSet<String>> = LazyLock::new(|| {
    const PHRASES: &[&str] = &[
        "مرحبا بالعالم",
        "مرحبا العالم",
        "السلام عليكم",
        "سلام عليكم",
        "عليكم ورحمة",
        "ورحمة الله",
        "الله وبركاته",
        "صباح الخير",
        "مساء الخير",
        "صباح النور",
        "مساء النور",
        "كيف حالك",
        "كيف الحال",
        "كيف اخبارك",
        "اخبارك ايه",
        "عامل ايه",
        "ايه الاخبار",
        "شكرا جزيلا",
        "شكرا لك",
        "من فضلك",
        "لو سمحت",
        "على فكرة",
        "في الحقيقة",
        "انا بخير",
        "الحمد لله",
        "ان شاء الله",
        "ما شاء الله",
        "بسم الله",
        "الرحمن الرحيم",
        "كل عام",
        "عام وانتم",
        "وانتم بخير",
        "رمضان كريم",
        "عيد مبارك",
        "اهلا وسهلا",
        "مع السلامة",
        "الى اللقاء",
        "تصبح على خير",
        "ليلة سعيدة",
        "طاب يومك",
        "يسعد صباحك",
        "وحشتني كتير",
        "تمام التمام",
        "ربنا يكرمك",
        "جزاك الله",
        "الله خيرا",
        "بارك الله",
        "الله فيك",
        "لا اله",
        "اله الا",
        "الا الله",
        "محمد رسول",
        "رسول الله",
        "صلى الله",
        "الله عليه",
        "عليه وسلم",
        "انا اسف",
        "كنت عايز",
        "كنت عاوز",
        "الله اكبر",
        "كل سنة",
        "سنة وانتم",
        "وانتم طيبين",
        "عقبال عندك",
        "الف مبروك",
        "مبروك عليك",
        "سلامتك",
        "شفاك الله",
        "رحمه الله",
        "الله يرحمه",
        "الله يرحمها",
        "البقاء لله",
        "انا لله",
        "وانا اليه",
        "اليه راجعون",
    ];
    PHRASES.iter().map(|phrase| fold_arabic(phrase)).collect()
});

/// Fold Arabic orthographic variants to one canonical form.
///
/// This is only used for lexicon lookups and confidence scoring; the visible
/// text is never folded.
pub(crate) fn fold_arabic(word: &str) -> String {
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

/// Heuristic: does this line look like code rather than prose?
///
/// Shared by the layout, spacing and direction stages so none of them
/// rewrite code (variable names, dotted calls, ranges, braces) even when
/// the line contains Arabic text, e.g. inside a PowerShell string literal.
pub(crate) fn looks_like_code_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    if let Some(first) = trimmed.split_whitespace().next() {
        if matches!(
            first,
            "const"
                | "let"
                | "var"
                | "function"
                | "class"
                | "def"
                | "fn"
                | "import"
                | "from"
                | "return"
                | "if"
                | "for"
                | "while"
                | "package"
                | "public"
                | "private"
                | "static"
                | "void"
                | "int"
                | "use"
                | "SELECT"
                | "INSERT"
                | "UPDATE"
                | "DELETE"
        ) {
            return true;
        }
    }

    if line.contains('$') {
        return true;
    }

    let has_arabic = line.chars().any(is_arabic_letter);
    if !has_arabic {
        return line.contains('=')
            || line.contains('{')
            || line.contains('}')
            || line.contains("</")
            || line.contains("/>");
    }

    // Arabic-containing lines: ASCII code punctuation signals code, not
    // prose. Arabic punctuation (، ؛ ؟) is deliberately not included.
    let first_token = trimmed.split_whitespace().next().unwrap_or("");
    let command_like = first_token.len() >= 3
        && first_token
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '-')
        && line.contains('"');
    line.contains('=')
        || line.contains(';')
        || line.contains('{')
        || line.contains('}')
        || line.contains("://")
        || (line.contains('(') && (line.contains('"') || line.contains('\'')))
        || command_like
}

pub(crate) fn is_arabic_letter(ch: char) -> bool {
    is_arabic_range(ch) && matches!(bidi_class(ch), BidiClass::AL)
}

pub(crate) fn is_arabicish(ch: char) -> bool {
    is_arabic_letter(ch) || is_arabic_mark(ch) || ch == '\u{0640}'
}

pub(crate) fn is_arabic_range(ch: char) -> bool {
    matches!(
        ch,
        '\u{0600}'..='\u{06FF}'
            | '\u{0750}'..='\u{077F}'
            | '\u{08A0}'..='\u{08FF}'
            | '\u{FB50}'..='\u{FDFF}'
            | '\u{FE70}'..='\u{FEFF}'
    )
}

pub(crate) fn is_arabic_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0610}'..='\u{061A}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{06D6}'..='\u{06ED}'
            | '\u{08D3}'..='\u{08FF}'
    )
}
