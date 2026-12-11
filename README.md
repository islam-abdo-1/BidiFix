<p align="center">
  <img src="assets/branding/renders/logo-128.png" width="96" height="96" alt="BidiFix logo">
</p>

<h1 align="center">BidiFix</h1>

<p align="center"><strong>Fix broken Arabic + English text with one shortcut.</strong></p>

<p align="center">
  <a href="https://github.com/islam-abdo-1/BidiFix/releases/latest/download/BidiFix-setup.exe"><strong>Download for Windows</strong></a>
  · <a href="https://bidifix.pages.dev/#try">Try it in your browser</a>
  · <a href="README.ar.md">العربية</a>
</p>

<p align="center">
  <img src="assets/docs/how-it-works.svg" alt="Select broken text, press Ctrl+Alt+F, and it is fixed in place. Your clipboard is restored afterwards.">
</p>

Select messy text in any Windows app, press `Ctrl+Alt+F`, and BidiFix repairs it **in place** — then restores your clipboard exactly as it was, images and files included.

Everything runs locally. No AI, no API keys, no account, no telemetry, no internet.

## Download

- **Installer (recommended):** [BidiFix-setup.exe](https://github.com/islam-abdo-1/BidiFix/releases/latest/download/BidiFix-setup.exe)
- **Portable (no install):** [BidiFix-portable.exe](https://github.com/islam-abdo-1/BidiFix/releases/latest/download/BidiFix-portable.exe)
- **MSI installer:** [BidiFix.msi](https://github.com/islam-abdo-1/BidiFix/releases/latest/download/BidiFix.msi)
- **Terminal (PowerShell):**

```powershell
irm https://bidifix.pages.dev/install.ps1 | iex
```

Windows 10/11. Free and open source (MIT).

**Code signing policy:** [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [Privacy policy](PRIVACY.md)

## What it fixes

| Problem | Before | After |
|---|---|---|
| Arabic typed on an English keyboard | `hguhgl lvpfh` | `مرحبا العالم` |
| English typed on an Arabic keyboard | `اثممخ صخقمي` | `hello world` |
| Both mistakes in the same sentence | `lvpfh اثممخ` | `مرحبا hello` |
| Words also copied backwards | `hfpvl خممثا` | `مرحبا hello` |
| Arabic copied from a PDF (visual order) | `ملاعلاب ابحرم` | `مرحبا بالعالم` |
| Broken spacing and punctuation | `مرحبا  ,العالم!كيف حالك؟` | `مرحبا, العالم! كيف حالك؟` |

Correct English and Arabic text is left alone. URLs, emails, file paths, code and formulas are never rewritten — spacing and direction are fixed *around* them.

Mixed AI answers also work: inline English terms and formulas keep their order while each line gets the right base direction.

## How to use

1. Select the broken text (any app).
2. Press `Ctrl+Alt+F` (changeable in Settings).
3. Done — the fix is pasted back where the selection was, and your original clipboard is restored.

If an app blocks pasting (for example an elevated window), a second shortcut (`Ctrl+Alt+Shift+F`) opens a small fallback window: paste, fix, copy — no upload, ever.

## Features

- Global shortcut fixes the selection in any Windows app.
- Tray app with a settings window and a manual text-fixer window.
- Clipboard save/restore covers text, images, files and rich formats.
- Wrong-keyboard repair in both directions at once, including reversed words.
- Visual-order (backwards PDF) Arabic repair, punctuation spacing and paragraph direction.
- Optional start-with-Windows and a short summary notification after each fix.
- English/Arabic UI with full RTL. There is nothing to configure to get started: the full fix is the default.

## Privacy

BidiFix works fully offline. It collects nothing, sends nothing and contains no network code in the fixing engine.

## Build from source

The engine is a pure Rust crate with no OS dependencies, shared by the desktop app and the website demo:

```bash
cargo test -p bidifix-core
```

The desktop app is a Tauri 2 shell in `apps/desktop`. The website demo in `apps/playground` runs the same engine compiled to WebAssembly.

## License

MIT. See [LICENSE](LICENSE).
