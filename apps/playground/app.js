const I18N = {
  en: {
    navDemo: "Live demo",
    navHow: "How it works",
    eyebrow: "Windows tray app · offline · free",
    titleA: "Fix mixed Arabic and English",
    titleB: "with one shortcut.",
    lede: "Paste messy text below. The same rule-based Rust engine that powers the Windows app runs here, in your browser. No AI, no account, no upload.",
    metaOffline: "Works offline",
    metaLocal: "Runs locally",
    metaFree: "Free and open source",
    demoKicker: "Live demo",
    demoTitle: "Paste it. Fix it. Copy it.",
    demoNote: "Nothing leaves this page. The engine is compiled to WebAssembly.",
    strictness: "Strictness",
    strictLight: "Light",
    strictNormal: "Normal",
    strictAggressive: "Aggressive",
    engineMissing: "The WASM engine is not built yet. Run the demo build step first.",
    engineReady: "Engine ready",
    before: "Before",
    after: "After",
    fix: "Fix text",
    copy: "Copy result",
    clear: "Clear",
    try: "Try an example:",
    examplePdf: "PDF",
    exampleChat: "Chat",
    exampleCode: "Code",
    exampleMixed: "Mixed",
    exampleVisual: "Visual order",
    exampleLayoutAr: "AR on EN",
    exampleLayoutEn: "EN on AR",
    exampleAi: "AI answer",
    inputPlaceholder: "مرحبا  ,العالم",
    outputPlaceholder: "The fixed text appears here",
    inputAria: "Text to fix",
    outputAria: "Fixed text",
    howKicker: "Under the hood",
    howTitle: "Rules, not models.",
    howLede: "Every change is deterministic. The engine explains which stage touched the text, so you can trust the result or undo it.",
    card1Title: "Repair",
    card1Body: "Clean invisible bidi controls, unify Unicode forms, repair broken spacing and convert text typed with the wrong keyboard layout.",
    card2Title: "Protect",
    card2Body: "URLs, emails, file names, Windows paths and code spans are never rewritten by the spacing rules.",
    card3Title: "Stabilize",
    card3Body: "Give each mixed paragraph the right base direction. Aggressive mode can also repair visual-order Arabic from PDFs.",
    footerBuilt: "Built in the open. MIT licensed.",
    footerRepo: "View the source",
    switchToArabic: "Switch to Arabic",
    switchToEnglish: "Switch to English",
    empty: "Paste some text first.",
    fixed: "Fixed. Copy it anywhere.",
    alreadyClean: "This text is already clean.",
    copied: "Copied to the clipboard.",
    copyFailed: "The browser blocked clipboard access. Select the result and press Ctrl+C.",
    changeUnicode: "Unicode normalized",
    changeControls: "Invisible controls removed",
    changeWhitespace: "Spacing cleaned",
    changePunctuation: "Punctuation fixed",
    changeLayout: "Keyboard layout fixed",
    changeDirection: "Direction mark added",
    changeVisual: "Visual order repaired",
    changeUnknown: "Text changed",
  },
  ar: {
    navDemo: "جرّب الآن",
    navHow: "كيف يعمل",
    eyebrow: "تطبيق Windows · أوفلاين · مجاني",
    titleA: "صلّح النص العربي والإنجليزي المخلوط",
    titleB: "باختصار واحد.",
    lede: "الصق النص المخلوط تحت. نفس المحرك المكتوب بـ Rust والذي يشغّل تطبيق Windows يعمل هنا في متصفحك. بدون AI، بدون حساب، وبدون رفع النص.",
    metaOffline: "يعمل أوفلاين",
    metaLocal: "يعمل محليًا",
    metaFree: "مجاني ومفتوح المصدر",
    demoKicker: "تجربة مباشرة",
    demoTitle: "الصق. صلّح. انسخ.",
    demoNote: "كل حاجة بتتم هنا. المحرك مترجّم إلى WebAssembly.",
    strictness: "درجة التصليح",
    strictLight: "خفيف",
    strictNormal: "عادي",
    strictAggressive: "قوي",
    engineMissing: "محرك WASM لسه مش متبني. شغّل خطوة بناء الديمو الأول.",
    engineReady: "المحرك جاهز",
    before: "قبل",
    after: "بعد",
    fix: "صلّح النص",
    copy: "انسخ النتيجة",
    clear: "مسح",
    try: "جرّب مثالًا:",
    examplePdf: "PDF",
    exampleChat: "شات",
    exampleCode: "كود",
    exampleMixed: "مختلط",
    exampleVisual: "ترتيب بصري",
    exampleLayoutAr: "عربي على إنجليزي",
    exampleLayoutEn: "إنجليزي على عربي",
    exampleAi: "إجابة AI",
    inputPlaceholder: "مرحبا  ,العالم",
    outputPlaceholder: "النتيجة تظهر هنا",
    inputAria: "النص المطلوب تصليحه",
    outputAria: "النص بعد التصليح",
    howKicker: "تحت الغطاء",
    howTitle: "قواعد، مش نماذج.",
    howLede: "كل تغيير محسوب ومتكرر بنفس النتيجة. المحرك يقولك أنهي مرحلة عدّلت النص، فتقدر تثق في النتيجة أو تتراجع.",
    card1Title: "تصليح",
    card1Body: "إزالة علامات الاتجاه الخفية، توحيد أشكال Unicode، إصلاح المسافات، وتحويل النص المكتوب بلغة كيبورد غلط.",
    card2Title: "حماية",
    card2Body: "الروابط والإيميلات وأسماء الملفات ومسارات Windows وأكواد البرمجة لا تلمسها قواعد المسافات.",
    card3Title: "تثبيت الاتجاه",
    card3Body: "إعطاء كل فقرة مختلطة اتجاهًا أساسيًا صحيحًا. الوضع القوي يصلّح كمان النص العربي المقلوب من PDF.",
    footerBuilt: "مبني في العلن. رخصة MIT.",
    footerRepo: "شوف الكود",
    switchToArabic: "التبديل إلى العربية",
    switchToEnglish: "Switch to English",
    empty: "الصق نصًا أولًا.",
    fixed: "تم التصليح. انسخه في أي مكان.",
    alreadyClean: "النص سليم بالفعل.",
    copied: "تم النسخ.",
    copyFailed: "المتصفح منع الوصول للـ clipboard. حدّد النتيجة واضغط Ctrl+C.",
    changeUnicode: "توحيد Unicode",
    changeControls: "إزالة علامات خفية",
    changeWhitespace: "تنظيف المسافات",
    changePunctuation: "تصليح علامات الترقيم",
    changeLayout: "تم تصليح لغة الكيبورد",
    changeDirection: "إضافة علامة اتجاه",
    changeVisual: "تصليح الترتيب البصري",
    changeUnknown: "تم تغيير النص",
  },
};

const EXAMPLES = {
  pdf: {
    text: "ﻣﺮﺣﺒﺎ  ,  ﺑﺎﻟﻌﺎﻟﻢ\nﻫﺬﺍ  ﻧﺺ  ﻣﻦ  PDF",
    strictness: "normal",
  },
  chat: {
    text: "مرحبا ,العالم!كيف حالك؟أنا بخير",
    strictness: "normal",
  },
  code: {
    text: "استخدم  `npm install`  ,ثم افتح  https://example.com/docs",
    strictness: "normal",
  },
  mixed: {
    text: "hello مرحبا بالعالم",
    strictness: "normal",
  },
  visual: {
    text: "ملاعلاب ابحرم",
    strictness: "aggressive",
  },
  layoutAr: {
    text: "lvpfh hguhgl",
    strictness: "normal",
  },
  layoutEn: {
    text: "اثممخ صخقمي",
    strictness: "normal",
  },
  ai: {
    text:
      "هذا شرح مبسط لآلية الانتباه (attention) في نموذج Transformer.\n" +
      "الفكرة أن كل كلمة تحصل على وزن importance مختلف حسب علاقتها بالكلمات الأخرى.\n" +
      "المعادلة: Attention(Q, K, V) = softmax(QK^T / √d) V",
    strictness: "normal",
  },
};

const CHANGE_LABELS = {
  unicodeNormalized: "changeUnicode",
  bidiControlsRemoved: "changeControls",
  whitespace: "changeWhitespace",
  punctuation: "changePunctuation",
  layout: "changeLayout",
  directionMark: "changeDirection",
  visualOrder: "changeVisual",
};

const state = {
  lang: "en",
  wasm: null,
  lastChanges: [],
  statusKey: null,
  statusKind: "",
  timer: null,
};

const el = {
  lang: document.getElementById("lang"),
  strictness: document.getElementById("strictness"),
  input: document.getElementById("input"),
  output: document.getElementById("output"),
  fix: document.getElementById("fix"),
  copy: document.getElementById("copy"),
  clear: document.getElementById("clear"),
  status: document.getElementById("status"),
  report: document.getElementById("report"),
  engineNotice: document.getElementById("engineNotice"),
  beforeCount: document.getElementById("beforeCount"),
  afterCount: document.getElementById("afterCount"),
};

function t(key) {
  return I18N[state.lang][key] || I18N.en[key] || key;
}

function applyLanguage(lang) {
  state.lang = lang === "ar" ? "ar" : "en";
  document.documentElement.lang = state.lang;
  document.documentElement.dir = state.lang === "ar" ? "rtl" : "ltr";
  document.title = state.lang === "ar" ? "BidiFix — تجربة مباشرة" : "BidiFix — live demo";

  for (const node of document.querySelectorAll("[data-i18n]")) {
    const key = node.dataset.i18n;
    const value = t(key);
    if (value) {
      node.textContent = value;
    }
  }

  el.lang.textContent = state.lang === "ar" ? "English" : "العربية";
  el.lang.setAttribute(
    "aria-label",
    state.lang === "ar" ? t("switchToEnglish") : t("switchToArabic"),
  );
  el.input.placeholder = t("inputPlaceholder");
  el.output.placeholder = t("outputPlaceholder");
  el.input.setAttribute("aria-label", t("inputAria"));
  el.output.setAttribute("aria-label", t("outputAria"));

  renderReport(state.lastChanges);
  if (state.statusKey) {
    showStatus(state.statusKey, state.statusKind);
  }

  try {
    localStorage.setItem("bidifix.lang", state.lang);
  } catch {
    // Storage can be disabled; the language still works for this page load.
  }
}

function showStatus(key, kind = "") {
  state.statusKey = key;
  state.statusKind = kind;
  el.status.textContent = t(key);
  el.status.className = `status ${kind}`.trim();
}

function showRawStatus(text, kind = "error") {
  state.statusKey = null;
  state.statusKind = kind;
  el.status.textContent = text;
  el.status.className = `status ${kind}`.trim();
}

function updateCounts() {
  el.beforeCount.textContent = String(Array.from(el.input.value).length);
  el.afterCount.textContent = String(Array.from(el.output.value).length);
  el.copy.disabled = el.output.value.length === 0;
}

function resetOutput() {
  state.lastChanges = [];
  el.output.value = "";
  el.report.replaceChildren();
  updateCounts();
}

function renderReport(changes) {
  state.lastChanges = Array.isArray(changes) ? changes : [];
  el.report.replaceChildren();

  for (const change of state.lastChanges) {
    const badge = document.createElement("span");
    badge.className = "badge";

    const label = document.createElement("span");
    label.textContent = t(CHANGE_LABELS[change.kind] || "changeUnknown");

    const count = document.createElement("strong");
    count.textContent = String(change.count);

    badge.append(label, count);
    el.report.append(badge);
  }
}

function runFix() {
  const input = el.input.value;
  updateCounts();

  if (!input) {
    resetOutput();
    showStatus("empty");
    return;
  }

  if (!state.wasm) {
    showStatus("engineMissing");
    return;
  }

  try {
    const raw = state.wasm.fix_text(input, el.strictness.value);
    const result = JSON.parse(raw);
    el.output.value = result.text;
    state.lastChanges = result.report?.changes || [];
    renderReport(state.lastChanges);
    updateCounts();
    showStatus(result.changed ? "fixed" : "alreadyClean", result.changed ? "ok" : "");
  } catch (error) {
    const message = typeof error === "string" ? error : error?.message || String(error);
    showRawStatus(message);
    resetOutput();
  }
}

function scheduleFix() {
  clearTimeout(state.timer);
  if (!el.input.value) {
    resetOutput();
    return;
  }
  if (!state.wasm) {
    return;
  }
  if (Array.from(el.input.value).length > 20000) {
    return;
  }
  state.timer = setTimeout(runFix, 160);
}

async function copyResult() {
  const text = el.output.value;
  if (!text) {
    return;
  }

  try {
    await navigator.clipboard.writeText(text);
    showStatus("copied", "ok");
    return;
  } catch {
    // Fall through to the selection-based fallback.
  }

  try {
    el.output.focus();
    el.output.select();
    const ok = document.execCommand("copy");
    showStatus(ok ? "copied" : "copyFailed", ok ? "ok" : "error");
  } catch {
    showStatus("copyFailed");
  }
}

function clearAll() {
  clearTimeout(state.timer);
  el.input.value = "";
  resetOutput();
  state.statusKey = null;
  el.status.textContent = "";
  el.status.className = "status";
  el.input.focus();
}

function applyExample(name) {
  const example = EXAMPLES[name];
  if (!example) {
    return;
  }
  el.input.value = example.text;
  if (example.strictness) {
    el.strictness.value = example.strictness;
  }
  updateCounts();
  runFix();
  el.input.focus();
}

function bind() {
  el.fix.addEventListener("click", runFix);
  el.copy.addEventListener("click", copyResult);
  el.clear.addEventListener("click", clearAll);
  el.lang.addEventListener("click", () => {
    applyLanguage(state.lang === "ar" ? "en" : "ar");
  });
  el.strictness.addEventListener("change", () => {
    if (el.input.value) {
      runFix();
    }
  });
  el.input.addEventListener("input", () => {
    updateCounts();
    scheduleFix();
  });

  for (const button of document.querySelectorAll("[data-example]")) {
    button.addEventListener("click", () => applyExample(button.dataset.example));
  }

  document.addEventListener("keydown", (event) => {
    if (event.ctrlKey && event.altKey && !event.shiftKey && event.code === "KeyF") {
      event.preventDefault();
      runFix();
    }
  });
}

async function boot() {
  bind();

  let savedLang = "en";
  try {
    savedLang = localStorage.getItem("bidifix.lang") || "en";
  } catch {
    // Keep the default.
  }
  applyLanguage(savedLang);
  updateCounts();

  try {
    const module = await import("./pkg/bidifix_wasm.js");
    await module.default();
    state.wasm = module;
    el.engineNotice.hidden = true;
    showStatus("engineReady", "ok");
  } catch (error) {
    console.error("BidiFix WASM failed to load", error);
    state.wasm = null;
    el.engineNotice.hidden = false;
    showStatus("engineMissing");
  }
}

boot();
