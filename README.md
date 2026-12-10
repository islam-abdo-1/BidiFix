# BidiFix

**Fix messy Arabic + English text with one shortcut.**

BidiFix is a free, open-source Windows utility for mixed Arabic/English text. Select text in any app, press a global shortcut, and BidiFix repairs the direction, order, spacing and stray Unicode marks in place. Everything runs locally. No AI, no API keys, no telemetry, no internet.

> **Status: v0.1.0 in development.** The fixing engine is being built first. Installers, the website and the npm package are not published yet.

## The problem

Mixed Arabic/English text often breaks when it is copied from PDFs, old Word files, chat apps or AI tools:

- Arabic and English runs appear in the wrong order.
- Numbers and punctuation jump to the wrong side.
- Arabic letters arrive disconnected or reversed.
- Invisible direction marks and broken spacing pile up.

BidiFix fixes the text itself, so it stays correct when pasted anywhere.

### Before / after

```text
Before:  مرحبا  بالعالم ,أنا  أستخدم VS Code
After:   مرحبا بالعالم, أنا أستخدم VS Code
```

## What it will do

- Global shortcut (default `Ctrl+Alt+F`) fixes the current selection in any Windows app.
- Tray window for pasting text, previewing the fix and copying the result.
- Clipboard is saved and restored, including images and files.
- Wrong-keyboard repair: if Arabic was typed while the English layout was active (or the reverse), BidiFix transliterates the text back using the Windows Arabic 101 mapping.
- Mixed AI answers: inline English terms, code and formulas keep their order while each line gets the correct Arabic/English base direction.
- Settings: shortcut, start with Windows, strictness (light / normal / aggressive), English/Arabic UI with full RTL.
- Graceful fallback when an app blocks simulated input or runs elevated.

## Privacy

BidiFix works fully offline. It collects nothing and sends nothing. There is no account, no analytics and no network code in the fixing engine.

## Build from source

The engine is a pure Rust crate with no OS dependencies:

```bash
cargo test -p bidifix-core
```

The desktop app and website are added in later milestones. Until then, the repository contains the engine, its test corpus and CI.

## License

MIT. See [LICENSE](LICENSE).
