/* Shared English/Arabic strings for both desktop windows. */
(() => {
  const STRINGS = {
    en: {
      language: "Language",
      close: "Close",
      eyebrow: "Windows tray app · offline · free",
      heroA: "Fix mixed Arabic and English",
      heroB: "with one shortcut.",
      lede: "Select text anywhere — Word, Chrome, VS Code, WhatsApp Web — and press the shortcut. BidiFix repairs keyboard layout, punctuation and direction in place, then restores your clipboard exactly as it was.",
      fixNow: "Fix selection now",
      openFixer: "Open the text fixer",
      hint: "The shortcut works in any app. The button above hides this window first.",
      attention: "Needs attention",
      settingsTitle: "Preferences",
      unsaved: "Unsaved changes",
      shortcut: "Fix shortcut",
      shortcutHint: "Click the box, then press any keys you want. Esc cancels. F-keys work on their own.",
      fallbackShortcut: "Fallback shortcut",
      fallbackHint: "Click the box, then press any keys. Opens the fixer when an app blocks paste.",
      strictness: "Strictness",
      strictLight: "Light",
      strictNormal: "Normal",
      strictAggressive: "Aggressive",
      strictLightDesc: "Only invisible bidi marks, whitespace and punctuation. Never reorders text.",
      strictNormalDesc: "Everything in Light, plus a direction mark that keeps mixed paragraphs flowing correctly.",
      strictAggressiveDesc: "Everything in Normal, plus visual-order text and wrong keyboard layouts. Can change correct text.",
      direction: "Paragraph direction",
      directionHint: "Auto follows the dominant script in the text.",
      dirAuto: "Auto",
      dirLtr: "LTR",
      dirRtl: "RTL",
      autostart: "Start with Windows",
      autostartHint: "Runs hidden in the tray when you sign in.",
      notifications: "Desktop notifications",
      notificationsHint: "A short summary after each fix. Failures always appear.",
      offlineNote: "100% local. No AI, no account, no telemetry, and no text ever leaves this PC.",
      reset: "Reset",
      save: "Save changes",
      saving: "Saving…",
      saved: "Saved.",
      savedWarning: "Saved, but Windows reported a problem.",
      saveFailed: "Couldn't save:",
      shortcutTaken: "That shortcut is unavailable:",
      connectFailed: "Couldn't reach the BidiFix service.",
      quit: "Quit BidiFix",
      noTelemetry: "No telemetry",
      active: "Active",
      inactive: "Not active",
      activeAfterSave: "Save to activate",
      capturePrompt: "Press the keys…",
      captureCancel: "Esc cancels",
      modifierRequired: "Include Ctrl, Alt or Win — or use an F-key on its own.",
      scClose: "Close window",
      scSave: "Save settings",
      openSettings: "Settings",
      warn: {
        "shortcut-failed": "Windows could not register this shortcut:",
        "shortcut-invalid": "An invalid shortcut was reset to the default.",
        "settings-corrupt": "The settings file was unreadable, so defaults were loaded.",
        "config-path": "The settings folder is unavailable. Changes will not persist.",
        "autostart-failed": "Windows could not update the startup entry:"
      },
      fixerEyebrow: "Manual fixer",
      fixerTitle: "Paste text. Fix it. Copy it.",
      fixerLede: "A quiet fallback for apps that block Ctrl+V. The same offline engine, with nothing uploaded.",
      before: "Before",
      after: "After",
      paste: "Paste",
      clear: "Clear",
      fix: "Fix text",
      fixing: "Fixing…",
      copy: "Copy result",
      copied: "Copied to the clipboard.",
      emptyInput: "Paste or type some text first.",
      noChanges: "No changes needed.",
      changed: "Fixed. Copy the result or paste it yourself.",
      copyFailed: "Couldn't copy. Try again.",
      fixerHint: "Ctrl+Enter to fix · Esc to close",
      chars: "characters",
      localNote: "Runs entirely on this PC. Nothing is uploaded.",
      report: "What changed",
      textToFix: "Text to fix",
      fixedText: "Fixed text",
      kind: {
        unicodeNormalized: "letter forms",
        bidiControlsRemoved: "hidden marks",
        whitespace: "spacing",
        punctuation: "punctuation",
        layout: "keyboard layout",
        directionMark: "paragraph direction",
        visualOrder: "word order"
      }
    },
    ar: {
      language: "اللغة",
      close: "إغلاق",
      eyebrow: "تطبيق في شريط المهام · دون اتصال · مجاني",
      heroA: "أصلح النص العربي والإنجليزي المختلط",
      heroB: "باختصار واحد.",
      lede: "حدّد النص في أي تطبيق — Word أو Chrome أو VS Code أو WhatsApp Web — ثم اضغط الاختصار. يُصلح BidiFix تخطيط لوحة المفاتيح وعلامات الترقيم والاتجاه في مكانه، ثم يعيد الحافظة كما كانت تمامًا.",
      fixNow: "أصلح التحديد الآن",
      openFixer: "افتح محرر النص",
      hint: "الاختصار يعمل في أي تطبيق. الزر أعلاه يخفي هذه النافذة أولًا.",
      attention: "يحتاج انتباهًا",
      settingsTitle: "التفضيلات",
      unsaved: "تغييرات غير محفوظة",
      shortcut: "اختصار الإصلاح",
      shortcutHint: "اضغط على الخانة ثم اضغط أي مفاتيح تعجبك. Esc للإلغاء. ومفاتيح F بتشتغل لوحدها.",
      fallbackShortcut: "اختصار احتياطي",
      fallbackHint: "اضغط على الخانة ثم اضغط أي مفاتيح. بيفتح المحرر عندما يمنع تطبيق ما اللصق.",
      strictness: "مستوى الإصلاح",
      strictLight: "خفيف",
      strictNormal: "عادي",
      strictAggressive: "قوي",
      strictLightDesc: "رموز الاتجاه المخفية والمسافات وعلامات الترقيم فقط. لا يعيد ترتيب النص.",
      strictNormalDesc: "كل ما في الخفيف، مع علامة اتجاه تحافظ على تدفق الفقرات المختلطة.",
      strictAggressiveDesc: "كل ما في العادي، مع النص المعكوس بصريًا وتخطيط لوحة المفاتيح الخاطئ. قد يغيّر نصًا سليمًا.",
      direction: "اتجاه الفقرة",
      directionHint: "تلقائي يتبع اللغة الغالبة في النص.",
      dirAuto: "تلقائي",
      dirLtr: "LTR",
      dirRtl: "RTL",
      autostart: "التشغيل مع Windows",
      autostartHint: "يعمل مخفيًا في شريط المهام عند تسجيل الدخول.",
      notifications: "إشعارات سطح المكتب",
      notificationsHint: "ملخص قصير بعد كل إصلاح. تظهر الأخطاء دائمًا.",
      offlineNote: "محلي بالكامل. لا ذكاء اصطناعي، لا حساب، لا تتبع، ولا يغادر أي نص هذا الجهاز.",
      reset: "استعادة الافتراضي",
      save: "حفظ التغييرات",
      saving: "جارٍ الحفظ…",
      saved: "تم الحفظ.",
      savedWarning: "تم الحفظ، لكن Windows أبلغ عن مشكلة.",
      saveFailed: "تعذّر الحفظ:",
      shortcutTaken: "هذا الاختصار غير متاح:",
      connectFailed: "تعذّر الاتصال بخدمة BidiFix.",
      quit: "خروج من BidiFix",
      noTelemetry: "دون تتبع",
      active: "نشط",
      inactive: "غير نشط",
      activeAfterSave: "احفظ للتفعيل",
      capturePrompt: "اضغط المفاتيح…",
      captureCancel: "Esc للإلغاء",
      modifierRequired: "أضف Ctrl أو Alt أو Win — أو استخدم مفتاح F لوحده.",
      scClose: "إغلاق النافذة",
      scSave: "حفظ الإعدادات",
      openSettings: "الإعدادات",
      warn: {
        "shortcut-failed": "لم يستطع Windows تسجيل هذا الاختصار:",
        "shortcut-invalid": "تمت استعادة اختصار غير صالح إلى الافتراضي.",
        "settings-corrupt": "تعذّرت قراءة ملف الإعدادات، فتم تحميل الإعدادات الافتراضية.",
        "config-path": "مجلد الإعدادات غير متاح. لن تُحفظ التغييرات.",
        "autostart-failed": "لم يستطع Windows تحديث إدخال بدء التشغيل:"
      },
      fixerEyebrow: "محرر يدوي",
      fixerTitle: "الصق النص. أصلحه. انسخه.",
      fixerLede: "بديل هادئ للتطبيقات التي تمنع Ctrl+V. المحرك نفسه يعمل محليًا دون رفع أي نص.",
      before: "قبل",
      after: "بعد",
      paste: "لصق",
      clear: "مسح",
      fix: "أصلح النص",
      fixing: "جارٍ الإصلاح…",
      copy: "انسخ النتيجة",
      copied: "تم النسخ إلى الحافظة.",
      emptyInput: "الصق أو اكتب نصًا أولًا.",
      noChanges: "لا حاجة لأي تغيير.",
      changed: "تم الإصلاح. انسخ النتيجة أو الصقها بنفسك.",
      copyFailed: "تعذّر النسخ. حاول مرة أخرى.",
      fixerHint: "Ctrl+Enter للإصلاح · Esc للإغلاق",
      chars: "حرفًا",
      localNote: "يعمل بالكامل على هذا الجهاز. لا يُرفع أي نص.",
      report: "ما الذي تغيّر",
      textToFix: "النص المراد إصلاحه",
      fixedText: "النص المُصلَح",
      kind: {
        unicodeNormalized: "توحيد الحروف",
        bidiControlsRemoved: "رموز اتجاه مخفية",
        whitespace: "المسافات",
        punctuation: "علامات الترقيم",
        layout: "تخطيط لوحة المفاتيح",
        directionMark: "اتجاه الفقرة",
        visualOrder: "ترتيب الكلمات"
      }
    }
  };

  let language = "en";

  function setLang(next) {
    language = next === "ar" ? "ar" : "en";
    document.documentElement.lang = language;
    document.documentElement.dir = language === "ar" ? "rtl" : "ltr";
  }

  function tr(key, vars) {
    const table = STRINGS[language] || STRINGS.en;
    let text = table[key];
    if (text === undefined) text = STRINGS.en[key];
    if (text === undefined) return key;
    if (typeof text !== "string") return key;
    if (vars) {
      for (const [name, value] of Object.entries(vars)) {
        text = text.replaceAll(`{${name}}`, String(value));
      }
    }
    return text;
  }

  function applyStatic(root) {
    const scope = root || document;
    for (const el of scope.querySelectorAll("[data-i18n]")) {
      el.textContent = tr(el.dataset.i18n);
    }
    for (const el of scope.querySelectorAll("[data-i18n-aria]")) {
      el.setAttribute("aria-label", tr(el.dataset.i18nAria));
    }
    for (const el of scope.querySelectorAll("[data-i18n-placeholder]")) {
      el.placeholder = tr(el.dataset.i18nPlaceholder);
    }
  }

  function kindLabel(kind) {
    const table = STRINGS[language] || STRINGS.en;
    const label = table.kind?.[kind] || STRINGS.en.kind?.[kind];
    return label || kind;
  }

  window.BidiFixI18n = { setLang, tr, applyStatic, kindLabel };
})();
