# Changelog

All notable changes to this project will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.14] - 2026-12-13

### Fixed

- Multi-source Arabic frequency data embedded (FrequencyWords/OpenSubtitles 2018 and CAMeL dialect frequency lists, both CC BY-SA 4.0 — see DATA_SOURCES.md): the built-in Arabic lexicon grows from ~667 to ~8,600 words, covering Egyptian dialect vocabulary, and the trigram model retrains on the union at runtime.
- Conversion is now a deterministic keyboard reversal (direct key mapping, لا→b digraph rule) instead of transliteration guessing: the letter-name readings for punctuation-mapped letters were removed, reversed readings require dictionary support plus a clear margin, and candidates must meet plausibility floors.
- Standalone tokens convert through the explicit/window paths without any letter-count or majority condition: a lone name (`k,vihk` → نورهان), a lone letter (`h` → ا), and short layout-punctuation tokens (`i,`, `]i`, `[hi.`) all convert, while correct words in the line (dictionary or trigram-plausible, including rare English like zephyr/fjord and Egyptian verbs like بيشتغل) stay untouched.
- Visual-order repair gained a structural full-reverse gate (dictionary score ≥20 and Arabic-score gain ≥60) and per-word orientation by dictionary/trigram evidence, so partially flipped spans (ملاعلاب مرحبا) still repair to logical order (مرحبا بالعالم) without flipping correct mixed text.
- Held-out battery (tools/accuracy-battery.mjs, 145 unseen cases): 98.6% exact, 100% idempotent.

## [0.1.13] - 2026-12-13

### Fixed

- Layout conversion now uses local character-trigram language models (Arabic and English, trained at runtime on this repo's own lexicons — no network, no API keys): a word that is correct and understandable in its own script (dictionary or plausible spelling, including rare English like zephyr/fjord and unseen Egyptian words) is left alone, and only implausible keyboard gibberish converts, by direct key mapping. Egyptian/MSA lexicon expanded with ~230 additional everyday words and names.
- Same-script letter reversal no longer flips correct Arabic words whose reverse is a dictionary word (مالك no longer becomes كلام): reversal now requires the source to be implausible under the trigram model, and reversed readings of any token need dictionary support plus a clear margin over the direct reading.
- Names typed letter-by-letter across layouts convert correctly (ةشمثك → malek via the ك→k reading; the layout reading ك→; remains preferred on ties).
- The explicit layout shortcut converts even a single incorrect letter (`h` → ا) when no word in the line already reads correctly; filenames and dot-leading tokens (`.lnk`) are protected.
- Visual-order repair gained per-word orientation candidates, so phrases partially flipped by the layout stage (ملاعلاب مرحبا) still repair to the correct logical order (مرحبا بالعالم).

## [0.1.12] - 2026-12-13

### Fixed

- Removed the token-count and majority conditions from wrong-layout line completion: once the line direction is established by aggregate score evidence, every remaining low-confidence word follows — sentences where only half the words converted confidently (e.g. a greeting typed entirely on the wrong layout) now convert completely instead of staying half-gibberish. Two-key tokens (`gh` → لا) also vote and convert toward Arabic; the two-key guard remains only for Arabic→Latin flips, where short fragments collide with short English words.

## [0.1.11] - 2026-12-12

### Fixed

- Bracket/sign isolation is now general: any digit-bearing left-to-right run with brackets, arithmetic signs, a range, or an assignment/comparison inside an Arabic-dominant line is wrapped in a directional isolate as one unit (e.g. `(5-3) × 2 = 4`, `x = -5`, `5-10`, `(6345) (53)`, `e^(-x) + 1 = 0`). Arabic prose lines containing `=` are no longer skipped as code lines for isolation (they still never receive direction marks, and real code lines are still skipped). A lone bracketed number (`النتيجة (123) صحيحة`) and single bare numbers remain untouched.
- Short dictionary false-friend tokens at the head of an established wrong-layout line (e.g. `agh` → شلا) now convert with the rest of the line instead of staying Latin and forcing a direction mark.

## [0.1.10] - 2026-12-12

### Fixed

- Wrong-layout sentences now convert completely instead of leaving short or inflected words behind: once a strict majority of a line's eligible words have converted in one direction, the remaining low-confidence words follow the line direction (line completion). Real English/Arabic words that already read correctly are never eligible.
- Equations inside Arabic lines stay one left-to-right unit: digit/operator/bracket runs (e.g. `5+234×3 (6345) (53)`) are wrapped in a directional isolate in RTL-dominant lines instead of being reordered into floating number chunks; a single bare number is still left alone.
- Reversed bracket pairs around numbers and equations (`)53(`, `)3+432+5(`) are now swapped back: digits count as direction evidence when detecting a mirrored pair.
- Desktop: the capture shortcut's fixer window now runs the full fix (layout, visual order and direction) on the captured selection; manual edits always disable any stale capture mode, and the mode is applied even when a pending item carries no text.
- Desktop: the legacy Ctrl+D/Ctrl+S shortcut pair migrates to the safe defaults even if the one-time migration flag was already consumed; a pair deliberately saved in Settings is kept.
- Store/app icons: the white logo card now fills its canvas (no baked black background in the box art/poster, which were mostly near-black), and MSIX tiles use a white background so the card blends seamlessly instead of showing a dark frame.

## [0.1.9] - 2026-12-12

### Fixed

- Unicode normalization is now selective: compatibility decomposition (NFKC) applies only to Arabic presentation forms, and the rest of the text gets NFC. Mathematical superscripts/subscripts are no longer flattened (², ³, ₀, ₁, ᵢ, ∫₀¹ keep their code points), which previously changed meaning (b² became a variable named b2, ∫₀¹ became an integral from 01).
- Bracket isolation now tie-breaks fully mixed bracket contents by their first strong character instead of skipping them, so segments like `(hello مرحبا)` in an Arabic paragraph are wrapped as a left-to-right unit.

## [0.1.8] - 2026-12-12

### Fixed

- Names transliterated from the wrong layout now convert whole: a hint-backed name tier (5+-key token, low Arabic score, plausible vowel-bearing Latin candidate) converts tokens such as عبده → abdo (previously left behind after islam converted), with a small penalty for the `gh` reading of `لا` so `b` wins (abdo, not aghdo). Standalone tokens and listed correct Arabic words are unchanged.
- Reversed-bracket repair now also runs after layout conversion, so bracket pairs hidden inside wrong-layout tokens (`]`, `[` are layout keys) are found and swapped; a reversed pair ending with the closer itself is balanced too.
- Settings window no longer freezes on a one-off connection failure at startup: loading retries with backoff and again on window focus, the connection error stays visible while disconnected, shortcut capture gives feedback instead of silently returning, capture keys work even when the button lacks focus, and the version chip no longer falls back to a stale hardcoded version.
- Legacy default shortcuts Ctrl+D/Ctrl+S (colliding with browser bookmark/save) migrate once to Ctrl+Alt+F/Ctrl+Alt+Shift+F with a visible warning; shortcut binding failures are now written to `bidifix.log`.
- The packaged (Store) build no longer rewrites the shared per-user Run autostart entry.
- Website: no horizontal scroll on small screens, and a whitespace-only input now reports as empty instead of "fixed".
- Installer script no longer advises turning off Smart App Control (which cannot be re-enabled without resetting Windows); it directs those PCs to the signed Store build.

## [0.1.7] - 2026-12-11

### Fixed

- Reversed bracket pairs copied from visual-order sources (`)...(`) are swapped back to logical order before spacing, so brackets render correctly and surrounding spaces are no longer eaten; the WASM package now also isolates opposite-direction bracketed segments like the desktop presets.
- Arabic typed on an English keyboard layout now converts reliably beyond a small word list: people names and everyday words (اسلام، الكتاب، المدرسة، صديقي…) were added to the Arabic vocabulary, the line-level direction hint now relaxes the conversion gate for the remaining words, and vowel-less Latin runs vote for the hint. Spacing no longer splits wrong-layout tokens at their layout commas (`hgs,r`).
- Desktop: fixed a heap-corruption crash (0xc0000374) caused by round-tripping non-HGLOBAL clipboard formats (CF_BITMAP and other GDI handles) through the snapshot/restore path. The clipboard now snapshots only global-memory formats; images/files still survive via CF_DIB/CF_DIBV5/CF_HDROP.
- Desktop: tray creation failure no longer aborts startup, panics and startup failures are recorded in `bidifix.log` beside the settings file, hotkeys no longer fire while BidiFix's own windows are focused (Ctrl+S in Settings now only saves), the autostart entry path is repaired on every launch, double-clicking the tray icon opens Settings, and the manual fixer no longer loses captured text or clears manual input on an empty pending item. The fixer window now states when it is in mixed-direction-only mode.

## [0.1.6] - 2026-12-11

### Fixed

- Mixed Arabic/English regressions: tatweel-bearing and three-letter Arabic words are no longer falsely reversed (الـ, إنه), direction marks are no longer injected before numbered or code lines, spacing no longer splits code tokens such as `).CreateShortcut` or ranges such as `1..5000`, and explicit bidi overrides/isolates (U+202A–U+202E, U+2066–U+2069) are preserved and their contents left untouched.

## [0.1.5] - 2026-12-11

### Added

- Two distinct shortcuts: the main shortcut now converts keyboard-layout mistakes (Arabic/English) in place, and the second shortcut captures the selection and opens the fixer window with a before/after mixed-direction fix — nothing is pasted back into read-only surfaces like chat answers. The manual tray window keeps the full fix.

### Fixed

- npm `bidifix-core` TypeScript types now declare the named `initBidifix` export used in the README examples, and the CLI installer validates unknown flags.

## [0.1.4] - 2026-12-11

### Added

- Common English typed on an Arabic keyboard layout is now recognized with a 10,000-word frequency dictionary (welcome, morning, goodbye, night, brought, nightclub), including the ambiguous Lam-Alef sequence (`b` key vs `g`+`h` keys). Short dictionary-only words require evidence from the rest of the line, so real Arabic words such as فهم (`til`), فشل (`tag`) and لغة (`gym`) are no longer flipped to English.
- npm packages scaffolded under `packages/`: `bidifix-core` (the engine as WASM for Node.js and browsers) and `bidifix` (`npx bidifix` downloads the latest Windows installer, verifies its SHA-256 checksum, and launches it).
- MSI bundle (`BidiFix.msi`) attached to every release, ready for Microsoft Store submission (see `docs/STORE.md`). Store delivery is trusted by Smart App Control without disabling protection.

- Initial Rust workspace and the pure `bidifix-core` engine.
- Unicode normalization, stray bidi-control removal and spacing rules.
- Conservative visual-order repair for PDF-style Arabic, including Lam-Alef ligatures.
- Per-paragraph direction stabilization with protected URLs, emails and code spans.
- Wrong-keyboard repair for Arabic typed on an English layout and English typed on an Arabic layout, using the Windows Arabic 101 mapping — including both directions in the same line and words that are also reversed.
- Offline WASM playground with English/Arabic UI and shared design tokens.
- Shared JSON test corpus with idempotence checks.
- GitHub Actions CI for the engine, the WASM package and the Windows desktop build.
- Tauri 2 tray app: global fix shortcut with clipboard save/restore, fallback fixer window, settings (shortcuts, autostart, notifications, language), NSIS installer and portable build.
- Download-first website with a one-line PowerShell installer.
- SignPath Foundation preparation: code signing and privacy policies, SignPath artifact configurations for the app and NSIS installer, and an opt-in signed path in the release workflow (unsigned builds remain the fallback until the maintainer configures SignPath).

## [0.1.2] - 2026-12-11

### Added

- The fix shortcut can be any combination you like (click the box, press the keys): F-keys work on their own and numpad keys are supported. Shortcut hints are shown in the settings window and as accelerators in the tray menu.
- BidiFix starts with Windows by default; older installs are migrated once, and turning it off still sticks.
- One-click switching between the settings and text-fixer windows, a language switch in both windows, and icons on the main actions. The website gained a language switcher, a use-the-result swap button, example highlighting and keyboard shortcuts (Ctrl+Enter, Ctrl+Shift+C).

## [0.1.1] - 2026-12-11

### Fixed

- Settings window showed no text: `i18n.js` was not loaded on that page. Both desktop windows now load it, with a defensive fallback.
- Window background could show the desktop through it; the window surface is now fully opaque.

## [0.1.0] - TBD

First public development milestone.
