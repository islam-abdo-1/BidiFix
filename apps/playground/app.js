const INSTALL_COMMAND = "irm https://bidifix.pages.dev/install.ps1 | iex";

const I18N = {
  en: {
    navTry: "Try it",
    navHow: "How it works",
    navDownload: "Download",
    eyebrow: "Windows app · offline · free",
    titleA: "Fix broken Arabic and English text",
    titleB: "with one shortcut.",
    lede: "Typed Arabic on an English keyboard (or the reverse)? Words copied backwards? Select the text anywhere, press Ctrl+Alt+F, and BidiFix fixes it in place — then puts your clipboard back exactly as it was.",
    downloadWindows: "Download for Windows",
    tryInBrowser: "Try it in your browser",
    copyCommand: "Copy command",
    commandCopied: "Command copied. Paste it in PowerShell.",
    installNote: "Paste that in PowerShell to install — or download the installer above. Windows 10/11 · no account · MIT licensed.",
    allReleases: "All releases",
    metaOffline: "Works offline",
    metaLocal: "Nothing is uploaded",
    metaFree: "Free and open source",
    stepsTitle: "How you use it",
    step1Title: "Select the broken text",
    step1Body: "Anywhere: Word, Chrome, VS Code, WhatsApp Web, a PDF, an AI chat.",
    step2Title: "Press Ctrl+Alt+F",
    step2Body: "One shortcut. Change the key in Settings if you like.",
    step3Title: "Fixed, in place",
    step3Body: "No copy-paste dance. Your clipboard goes back to what it was.",
    clipboardRestored: "Clipboard restored — images and files included",
    demoKicker: "Try it now",
    demoTitle: "Paste it. Fix it. Copy it.",
    demoNote: "The same engine as the app, running in this tab. Nothing leaves your browser.",
    engineMissing: "The WASM engine is not built yet. Run the demo build step first.",
    engineReady: "Engine ready",
    before: "Before",
    after: "After",
    fix: "Fix text",
    copy: "Copy result",
    paste: "Paste",
    clear: "Clear",
    try: "Try an example:",
    useFixedText: "Use the fixed text as the new input",
    scFix: "Fix",
    scFixFocus: "Fix and focus the result",
    scCopy: "Copy the result",
    exampleBoth: "Wrong keyboard, both ways",
    exampleReversed: "Reversed words",
    exampleVisual: "From a PDF",
    exampleAi: "AI answer",
    exampleChat: "Chat",
    exampleCode: "Code stays safe",
    inputPlaceholder: "lvpfh اثممخ",
    outputPlaceholder: "The fixed text appears here",
    inputAria: "Text to fix",
    outputAria: "Fixed text",
    howKicker: "What it fixes",
    howTitle: "One fix handles the mess.",
    howLede: "Rules, not AI. Every change is deterministic, and the fixer tells you exactly what it changed.",
    card1Title: "Wrong keyboard — both ways at once",
    card1Body: "becomes مرحبا hello. English words in an Arabic sentence and Arabic words typed on an English layout are repaired in the same pass, even when the words are also reversed.",
    card2Title: "Reversed and visual-order text",
    card2Body: "Text copied from PDFs or old apps often arrives backwards. BidiFix puts the words and letters back in logical order — only when the result is clearly real text.",
    card3Title: "Safe around code and links",
    card3Body: "URLs, emails, file paths, code and formulas are never rewritten. Spacing and direction are fixed around them, not inside them.",
    downloadTitle: "Get the Windows app",
    downloadBody: "Free, offline, no account. The installer is about the size of a photo.",
    portable: "Portable version",
    footerBuilt: "Built in the open. MIT licensed.",
    codeSigningPolicy: "Code signing policy",
    footerRepo: "View the source",
    switchToArabic: "Switch to Arabic",
    switchToEnglish: "Switch to English",
    empty: "Paste some text first.",
    fixed: "Fixed. Copy it anywhere.",
    alreadyClean: "This text is already clean.",
    copied: "Copied to the clipboard.",
    copyFailed: "The browser blocked clipboard access. Select the result and press Ctrl+C.",
    pasted: "Pasted from your clipboard.",
    pasteFailed: "Couldn't read the clipboard. Press Ctrl+V in the box.",
    changeUnicode: "Unicode normalized",
    changeControls: "Invisible controls removed",
    changeWhitespace: "Spacing cleaned",
    changePunctuation: "Punctuation fixed",
    changeLayout: "Keyboard layout fixed",
    changeDirection: "Direction mark added",
    changeVisual: "Word order repaired",
    changeUnknown: "Text changed",
  },
  ar: {
    navTry: "جرّب بنفسك",
    navHow: "كيف يعمل",
    navDownload: "حمّل التطبيق",
    eyebrow: "تطبيق Windows · أوفلاين · مجاني",
    titleA: "صلّح النص العربي والإنجليزي المكسور",
    titleB: "باختصار واحد.",
    lede: "كتبت عربي بلوحة مفاتيح إنجليزية (أو العكس)؟ كلمات منسوخة بالعكس؟ حدّد النص في أي مكان، اضغط Ctrl+Alt+F، وBidiFix يصلّحه في مكانه — ثم يرجّع الحافظة زي ما كانت بالظبط.",
    downloadWindows: "حمّل لـ Windows",
    tryInBrowser: "جرّبه في المتصفح",
    copyCommand: "انسخ الأمر",
    commandCopied: "تم نسخ الأمر. الصقه في PowerShell.",
    installNote: "الصق الأمر ده في PowerShell للتثبيت — أو حمّل الـ installer من فوق. Windows 10/11 · من غير حساب · رخصة MIT.",
    allReleases: "كل الإصدارات",
    metaOffline: "يعمل أوفلاين",
    metaLocal: "مفيش حاجة بتترفع",
    metaFree: "مجاني ومفتوح المصدر",
    stepsTitle: "إزاي تستخدمه",
    step1Title: "حدّد النص المكسور",
    step1Body: "في أي مكان: Word أو Chrome أو VS Code أو WhatsApp Web أو PDF أو شات AI.",
    step2Title: "اضغط Ctrl+Alt+F",
    step2Body: "اختصار واحد. وتقدر تغيّر المفاتيح من الإعدادات لو حابب.",
    step3Title: "اتصلّح في مكانه",
    step3Body: "من غير لف ودوران في النسخ واللصق. الحافظة بترجع زي ما كانت.",
    clipboardRestored: "الحافظة رجعت زي ما كانت — بالصور والملفات",
    demoKicker: "جرّب دلوقتي",
    demoTitle: "الصق. صلّح. انسخ.",
    demoNote: "نفس محرك التطبيق شغال هنا في التاب ده. مفيش حاجة بتغادر المتصفح.",
    engineMissing: "محرك WASM لسه مش متبني. شغّل خطوة بناء الديمو الأول.",
    engineReady: "المحرك جاهز",
    before: "قبل",
    after: "بعد",
    fix: "صلّح النص",
    copy: "انسخ النتيجة",
    paste: "الصق",
    clear: "مسح",
    try: "جرّب مثالًا:",
    useFixedText: "استخدم النص المُصلَح كمدخل جديد",
    scFix: "إصلاح",
    scFixFocus: "إصلاح وتركيز على النتيجة",
    scCopy: "نسخ النتيجة",
    exampleBoth: "كيبورد غلط بالاتجاهين",
    exampleReversed: "كلمات معكوسة",
    exampleVisual: "من PDF",
    exampleAi: "إجابة AI",
    exampleChat: "شات",
    exampleCode: "الكود سليم",
    inputPlaceholder: "lvpfh اثممخ",
    outputPlaceholder: "النص المُصلَح يظهر هنا",
    inputAria: "النص المطلوب تصليحه",
    outputAria: "النص بعد التصليح",
    howKicker: "بيصلّح إيه",
    howTitle: "إصلاح واحد بيخلّص اللخبطة.",
    howLede: "قواعد مش ذكاء اصطناعي. كل تغيير محسوب، والمُصلِح بيقولك بالظبط إيه اللي اتغيّر.",
    card1Title: "كيبورد غلط — بالاتجاهين مع بعض",
    card1Body: "يبقى مرحبا hello. الكلمات الإنجليزية في جملة عربية والعربي المكتوب بلوحة إنجليزية بيتصلّحوا في نفس المرور، حتى لو الكلمات معكوسة كمان.",
    card2Title: "نص معكوس وترتيب بصري",
    card2Body: "النص المنسوخ من PDF أو تطبيقات قديمة بيوصل بالعكس غالبًا. BidiFix بيرجّع الكلمات والحروف للترتيب المنطقي — بس لما النتيجة تبقى نص حقيقي واضح.",
    card3Title: "آمن حوالين الكود والروابط",
    card3Body: "الروابط والإيميلات ومسارات الملفات والكود والمعادلات عمرها ما بتتعدّل. المسافات والاتجاه بتتظبط حواليها، مش جواها.",
    downloadTitle: "حمّل تطبيق Windows",
    downloadBody: "مجاني، أوفلاين، من غير حساب. الـ installer حجمه قد صورة تقريبًا.",
    portable: "النسخة المحمولة",
    footerBuilt: "مبني في العلن. رخصة MIT.",
    codeSigningPolicy: "سياسة توقيع الكود",
    footerRepo: "شوف الكود",
    switchToArabic: "التبديل إلى العربية",
    switchToEnglish: "Switch to English",
    empty: "الصق نصًا أولًا.",
    fixed: "تم التصليح. انسخه في أي مكان.",
    alreadyClean: "النص سليم بالفعل.",
    copied: "تم النسخ.",
    copyFailed: "المتصفح منع الوصول للـ clipboard. حدّد النتيجة واضغط Ctrl+C.",
    pasted: "اتلصق من الحافظة.",
    pasteFailed: "معرفتش أقرا الحافظة. اضغط Ctrl+V جوه الصندوق.",
    changeUnicode: "توحيد Unicode",
    changeControls: "إزالة علامات خفية",
    changeWhitespace: "تنظيف المسافات",
    changePunctuation: "تصليح علامات الترقيم",
    changeLayout: "تم تصليح لغة الكيبورد",
    changeDirection: "إضافة علامة اتجاه",
    changeVisual: "تصليح ترتيب الكلمات",
    changeUnknown: "تم تغيير النص",
  },
};

const EXAMPLES = {
  both: "lvpfh اثممخ",
  reversed: "hfpvl خممثا ملاعلاب ابحرم",
  visual: "ملاعلاب ابحرم",
  ai:
    "هذا شرح مبسط لآلية الانتباه (attention) في نموذج Transformer.\n" +
    "الفكرة أن كل كلمة تحصل على وزن importance مختلف حسب علاقتها بالكلمات الأخرى.\n" +
    "المعادلة: Attention(Q, K, V) = softmax(QK^T / √d) V",
  chat: "مرحبا ,العالم!كيف حالك؟أنا بخير",
  code: "استخدم  `npm install`  ,ثم افتح  https://example.com/docs",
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
  swapBtn: document.getElementById("swapBtn"),
  copyInstall: document.getElementById("copyInstall"),
  input: document.getElementById("input"),
  output: document.getElementById("output"),
  fix: document.getElementById("fix"),
  copy: document.getElementById("copy"),
  paste: document.getElementById("paste"),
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
  document.title = state.lang === "ar" ? "BidiFix — صلّح النص العربي والإنجليزي" : "BidiFix — fix mixed Arabic and English text";

  for (const node of document.querySelectorAll("[data-i18n]")) {
    const key = node.dataset.i18n;
    const value = t(key);
    if (value) {
      node.textContent = value;
    }
  }

  // The first card body starts with the wrong-keyboard example in code tags.
  const card1 = document.querySelector('[data-i18n="card1Body"]');
  if (card1) {
    card1.innerHTML =
      '<code dir="ltr">lvpfh اثممخ</code> ' + escapeHtml(t("card1Body"));
  }

  for (const node of document.querySelectorAll("[data-i18n-aria]")) {
    node.setAttribute("aria-label", t(node.dataset.i18nAria));
    node.title = t(node.dataset.i18nAria);
  }

  for (const button of document.querySelectorAll("[data-setlang]")) {
    button.setAttribute("aria-pressed", String(button.dataset.setlang === state.lang));
  }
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

function escapeHtml(text) {
  return String(text)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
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
  el.swapBtn.disabled = el.output.value.length === 0;
}

function useFixedText() {
  if (!el.output.value) {
    return;
  }
  el.input.value = el.output.value;
  updateCounts();
  runFix();
  el.input.focus();
  el.input.setSelectionRange(el.input.value.length, el.input.value.length);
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

  if (!input.trim()) {
    resetOutput();
    showStatus("empty");
    return;
  }

  if (!state.wasm) {
    showStatus("engineMissing");
    return;
  }

  try {
    const raw = state.wasm.fix_text(input, "normal");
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

async function writeClipboard(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // Fall through to the selection-based methods below.
  }

  const scratch = document.createElement("textarea");
  scratch.value = text;
  scratch.setAttribute("readonly", "");
  scratch.style.position = "fixed";
  scratch.style.opacity = "0";
  document.body.append(scratch);
  scratch.select();
  let ok = false;
  try {
    ok = document.execCommand("copy");
  } catch {
    ok = false;
  }
  scratch.remove();
  return ok;
}

async function copyResult() {
  const text = el.output.value;
  if (!text) {
    return;
  }
  const ok = await writeClipboard(text);
  showStatus(ok ? "copied" : "copyFailed", ok ? "ok" : "error");
}

async function pasteFromClipboard() {
  try {
    const text = await navigator.clipboard.readText();
    if (text) {
      el.input.value = text;
      resetOutput();
      updateCounts();
      scheduleFix();
      showStatus("pasted", "ok");
    } else {
      showStatus("pasteFailed", "error");
      el.input.focus();
    }
  } catch {
    showStatus("pasteFailed", "error");
    el.input.focus();
  }
}

async function copyInstallCommand() {
  const ok = await writeClipboard(INSTALL_COMMAND);
  showRawStatus(ok ? t("commandCopied") : INSTALL_COMMAND, ok ? "ok" : "");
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
  const text = EXAMPLES[name];
  if (!text) {
    return;
  }
  for (const button of document.querySelectorAll("[data-example]")) {
    button.setAttribute("aria-pressed", String(button.dataset.example === name));
  }
  el.input.value = text;
  updateCounts();
  runFix();
  el.input.focus();
}

function bind() {
  el.fix.addEventListener("click", runFix);
  el.copy.addEventListener("click", copyResult);
  el.paste.addEventListener("click", pasteFromClipboard);
  el.clear.addEventListener("click", clearAll);
  el.copyInstall.addEventListener("click", copyInstallCommand);
  el.swapBtn.addEventListener("click", useFixedText);
  for (const button of document.querySelectorAll("[data-setlang]")) {
    button.addEventListener("click", () => applyLanguage(button.dataset.setlang));
  }
  el.input.addEventListener("input", () => {
    for (const button of document.querySelectorAll("[data-example]")) {
      button.setAttribute("aria-pressed", "false");
    }
    updateCounts();
    scheduleFix();
  });
  el.input.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      runFix();
      el.output.focus();
      el.output.select();
    }
  });

  for (const button of document.querySelectorAll("[data-example]")) {
    button.addEventListener("click", () => applyExample(button.dataset.example));
  }

  document.addEventListener("keydown", (event) => {
    if (event.ctrlKey && event.altKey && !event.shiftKey && event.code === "KeyF") {
      event.preventDefault();
      runFix();
      return;
    }
    if (
      event.ctrlKey &&
      event.shiftKey &&
      event.code === "KeyC" &&
      el.output.value &&
      document.activeElement !== el.input
    ) {
      event.preventDefault();
      copyResult();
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
