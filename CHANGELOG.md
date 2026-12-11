# Changelog

All notable changes to this project will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
