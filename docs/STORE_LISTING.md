# Microsoft Store listing — copy/paste fields

Prepared for the Partner Center submission described in
[STORE.md](STORE.md). Package to upload: `BidiFix.msi` from the latest
GitHub release.

## App metadata

- **Name:** BidiFix
- **Category:** Utilities
- **Package URL (versioned, no redirect):**
  `https://bidifix.pages.dev/BidiFix-v0.1.3.msi`
  (App type: MSI, Architecture: x64 — update the version segment per release;
  GitHub release URLs redirect and are rejected by Partner Center)
- **Pricing:** Free
- **Store logo:** `assets/branding/renders/logo-300.png` (300 × 300 PNG)
- **Privacy policy URL:**
  `https://github.com/islam-abdo-1/BidiFix/blob/main/PRIVACY.md`
- **Code signing policy URL:**
  `https://github.com/islam-abdo-1/BidiFix/blob/main/CODE_SIGNING_POLICY.md`
- **Support / contact:** `https://github.com/islam-abdo-1/BidiFix/issues`
- **System requirements:** Windows 10 (version 1809+) or Windows 11, x64.
  Microsoft WebView2 Runtime is installed by the package bootstrapper when
  missing (internet needed only in that case).

## Description (English)

Fixes broken Arabic and English text with one shortcut.

BidiFix is a free, offline Windows tray app for mixed Arabic/English text.
Select broken text in any app — Word, Chrome, VS Code, WhatsApp Web, PDFs,
or AI chats — and press Ctrl+Alt+F. BidiFix repairs it in place and
restores your clipboard exactly as it was, images and files included.

What it fixes:

- Arabic typed on an English keyboard, and English typed on an Arabic
  keyboard — including both mistakes in the same sentence
- Words copied backwards, including visual-order Arabic from PDFs
- Words that are both reversed and typed on the wrong keyboard layout
- Broken spacing and punctuation around Arabic/English runs
- Paragraph direction for mixed Arabic/English paragraphs and AI answers
  with inline English terms and formulas

Safe by design: correct English and Arabic text is left alone. URLs,
emails, file paths, code, and formulas are never rewritten — spacing and
direction are fixed around them, not inside them.

100% local and private: no AI, no API keys, no account, no telemetry, and
no network calls in the fixing engine. Your text never leaves your PC.

The fix shortcut is changeable in Settings, the interface is available in
English and Arabic with full RTL, start-with-Windows is on by default and
can be turned off in Settings, and a settings window plus manual
text-fixer window are
available from the tray. If an app blocks pasting, a fallback shortcut
opens the manual fixer instead.

## الوصف (العربية)

صلّح النص العربي والإنجليزي المكسور باختصار واحد.

BidiFix تطبيق Windows مجاني يعمل في شريط المهام ويصلّح النص المختلط
عربي/إنجليزي محليًا بالكامل. حدّد أي نص مكسور في أي تطبيق — Word أو
Chrome أو VS Code أو WhatsApp Web أو PDF أو محادثات الذكاء الاصطناعي —
واضغط Ctrl+Alt+F، وسيصلحه BidiFix في مكانه ثم يرجّع الحافظة كما كانت
تمامًا، بالصور والملفات.

ما الذي يصلحه:

- العربي المكتوب بلوحة مفاتيح إنجليزية والإنجليزي المكتوب بلوحة عربية،
  بما في ذلك الغلطتان في الجملة نفسها
- الكلمات المنقولة بالعكس، بما فيها النص العربي المعكوس بصريًا من ملفات PDF
- الكلمات المعكوسة والمكتوبة بلوحة مفاتيح خاطئة في نفس الوقت
- المسافات وعلامات الترقيم المكسورة حول النصوص العربية والإنجليزية
- اتجاه الفقرات المختلطة وإجابات الذكاء الاصطناعي ذات المصطلحات
  الإنجليزية والمعادلات

آمن بالتصميم: النص العربي والإنجليزي السليم لا يتغير. الروابط
والإيميلات ومسارات الملفات والكود والمعادلات لا تُعاد كتابتها أبدًا —
تُصلح المسافات والاتجاه حولها لا داخلها.

خصوصية كاملة: لا ذكاء اصطناعي، لا مفاتيح API، لا حساب، لا تتبع، ولا
اتصالات شبكة في محرك التصليح. نصك لا يغادر جهازك أبدًا.

يمكنك تغيير اختصار الإصلاح من الإعدادات، والواجهة متاحة بالإنجليزية
والعربية مع دعم RTL كامل، والتشغيل مع Windows مفعّل افتراضيًا ويمكن
إيقافه من الإعدادات، وتتوفر نافذة إعدادات ونافذة إصلاح يدوي من شريط المهام. ولو
منع تطبيق ما اللصق، يفتح اختصار احتياطي نافذة الإصلاح اليدوي بدلًا من
ذلك.

## Screenshots (prepared)

Rendered from the actual desktop UI at 1366 × 768:

- `assets/store/screenshots/store-1-settings-en.png` — settings window (EN)
- `assets/store/screenshots/store-2-fixer.png` — manual fixer after fixing
  `lvpfh اثممخ` → `مرحبا hello`, with the change report
- `assets/store/screenshots/store-3-settings-ar.png` — settings window (AR, RTL)

Store logos:

- `assets/store/box-art-1080.png` — required 1:1 box art (1080 × 1080)
- `assets/store/poster-720x1080.png` — optional 2:3 poster art

## Age rating questionnaire (suggested answers)

- Violence, sexual content, profanity, gambling, controlled substances,
  horror: **None**
- User-generated content: **No** — the app only transforms text the user
  selects locally; it publishes and shares nothing online.
- Online interactions / chat / location sharing: **None** — the app makes
  no network calls.
- Personal information collection: **None** (see the privacy policy).
- Digital purchases: **None** — the app is free with no in-app purchases.

## Certification notes (paste into "Notes for certification")

BidiFix is a local tray utility. It registers a global shortcut
(Ctrl+Alt+F by default, changeable in Settings) and uses simulated
copy/paste to fix the user's current selection in place, restoring the
clipboard afterwards. It makes no network calls and collects no data.
The MSI includes a standard uninstaller (Settings > Apps). Autostart at
sign-in is enabled on first run and can be turned off in Settings; the
app never starts elevated, and no account or login is needed.

To test: open Notepad, type or paste `lvpfh اثممخ`, select it, and press
Ctrl+Alt+F — the selection should become `مرحبا hello` in place. The
manual fixer and settings windows open from the tray icon (right-click).
The MSI may install the Microsoft WebView2 Runtime via its bootstrapper
if it is missing.
