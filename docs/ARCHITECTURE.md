# Architecture

BidiFix is a Windows tray app, a static website and an npm installer built around one pure text engine.

## Why one engine, not two

The fixing rules must behave identically in the desktop app and in the browser demo. Writing them twice invites drift. The engine is therefore a pure Rust crate (`crates/bidifix-core`) with no OS dependencies, and a `wasm-bindgen` wrapper (`crates/bidifix-wasm`) exposes the same rules to JavaScript.

Tradeoff: the WASM pipeline adds a build step and a small binary. The benefit is one source of truth and native speed in the desktop app. The alternative, a TypeScript-only engine, would be easier to ship but would need a second implementation for the Rust shortcut path.

## Planned layout

```text
BidiFix/
  crates/
    bidifix-core/       pure Rust engine + tests
    bidifix-wasm/       wasm-bindgen wrapper
  apps/
    desktop/            Tauri 2 shell + small TypeScript UI
    website/            static landing page + live WASM demo
  packages/
    cli/                npm package `bidifix` (installer)
    core/               npm package `bidifix-core` (WASM wrapper)
  tests/
    corpus/             shared JSON fixtures used by Rust and JS
  assets/
    branding/           SVG source, ICO, PNG, OG image
  docs/
  .github/workflows/
```

Only the core and WASM crates exist at the first milestone. The desktop and website are added after the engine is stable.

## Core pipeline

1. **Visual order** (aggressive only). Detect high-confidence visual-order Arabic runs, such as text extracted from a PDF or a legacy Windows control, and reverse only the runs whose reversed form matches known words.
2. **Normalize.** Normalize line endings, remove BOM, zero-width spaces and stray bidi controls, apply NFKC (which maps Arabic presentation forms from PDFs to base letters), and optionally remove tatweel in aggressive mode.
3. **Keyboard layout.** Detect text typed with the wrong layout. It maps candidate words through the Windows Arabic 101 layout in both directions, scores the source and target with a small language model (common words, vowels, common letter pairs), and rewrites only when the evidence is one-sided. Correct English or Arabic words, URLs, emails, paths and code are left alone. Light mode skips this.
4. **Protect + spacing.** Build a byte mask for URLs, emails, inline code and fenced code, then collapse whitespace, remove spaces before punctuation, add a space after sentence punctuation, and respect decimals, times, URLs and code.
5. **Direction.** Count strong RTL/LTR characters while ignoring protected ranges, so a long URL or code span cannot flip an Arabic paragraph. If the first strong character disagrees with the dominant direction, prepend one invisible LRM/RLM so the pasted text keeps its base direction in any app. Light mode skips this.

Every stage is deterministic. The public `fix` function is idempotent: fixing already-fixed text returns the same text.

## Strictness

- **Light**: safe cleanups only; no invisible marks, no reordering, no keyboard-layout transliteration.
- **Normal** (default): light plus keyboard-layout repair and direction stabilization.
- **Aggressive**: normal plus high-confidence visual-order repair and tatweel removal. Can change correct text; the UI must warn and the user can undo.

## Desktop shell (planned)

Tauri 2 handles the tray, global shortcut, autostart and window. The clipboard flow uses Win32 APIs rather than a text-only clipboard library:

- snapshot every clipboard format before the operation;
- send `Ctrl+C`, wait for the selection text;
- fix it with the core crate;
- set the fixed text and send `Ctrl+V`;
- restore the snapshot only if the clipboard still contains our fixed text.

The flow detects elevated target windows (UIPI) and apps that block simulated input, then falls back to the tray window with the fixed text instead of failing silently.

## Distribution

- GitHub Releases: NSIS installer, optional MSI, portable zip, SHA-256 checksums.
- Cloudflare Pages: static English/Arabic site with a WASM demo.
- npm: `npx bidifix` downloads the latest Windows installer, verifies its checksum, and launches it. `bidifix-core` exposes the engine.

## Privacy

The core has no network code. The website makes no requests except its own static assets and the optional WASM module. There is no analytics and no telemetry.
