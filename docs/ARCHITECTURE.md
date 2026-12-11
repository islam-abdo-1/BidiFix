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
    desktop/            Tauri 2 shell + static HTML/CSS/JS UI (no bundler)
    playground/         static landing page + live WASM demo (the website)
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

The core, WASM wrapper, desktop shell and website demo all exist. The desktop app is its own Cargo workspace so the root workspace stays OS-free.

## Core pipeline

1. **Normalize.** Normalize line endings, remove BOM, zero-width spaces and stray bidi controls, apply NFKC (which maps Arabic presentation forms from PDFs to base letters), and remove tatweel in aggressive mode.
2. **Keyboard layout.** Repair text typed with the wrong layout. Each token is scored on its own (common words, vowels, common letter pairs), so a single line can contain Arabic typed on an English layout *and* English typed on an Arabic layout and both are fixed in the same pass. Reversed variants of each token are also tried, which covers words that are both backwards and on the wrong layout. Words that already look correct in their own script, URLs, emails, paths and code are left alone. Light mode skips this.
3. **Visual order.** Detect high-confidence visual-order Arabic runs, such as text extracted from a PDF or a legacy Windows control. A run is reversed only when the reversed form scores clearly higher against the common-word and common-phrase lists than the original. Light mode skips this.
4. **Protect + spacing.** Build a byte mask for URLs, emails, inline code and fenced code, then collapse whitespace, remove spaces before punctuation, add a space after sentence punctuation, and respect decimals, times, URLs and code.
5. **Direction.** Count strong RTL/LTR characters while ignoring protected ranges, so a long URL or code span cannot flip an Arabic paragraph. If the first strong character disagrees with the dominant direction, prepend one invisible LRM/RLM so the pasted text keeps its base direction in any app. Light mode skips this.

Every stage is deterministic. The public `fix` function is idempotent: fixing already-fixed text returns the same text.

## Strictness

The enum exists for library callers. The apps do not expose it: they always run the full default fix, so there is nothing to configure before the first use.

- **Light**: safe cleanups only; no invisible marks, no reordering, no keyboard-layout transliteration.
- **Normal** (default, used by the apps): the full fix — cleanups, keyboard-layout repair, visual-order repair and direction stabilization.
- **Aggressive**: normal plus tatweel removal. Can change intentional text.

## Desktop shell

Tauri 2 handles the tray, global shortcuts, autostart and notifications. The windows are plain static HTML/CSS/JS (`withGlobalTauri`, no bundler) with English/Arabic strings. The clipboard flow uses Win32 APIs rather than a text-only clipboard library:

- snapshot every clipboard format before the operation;
- send `Ctrl+C`, wait for the selection text;
- fix it with the core crate;
- set the fixed text and send `Ctrl+V`;
- restore the snapshot only if the clipboard still contains our fixed text.

The flow detects elevated target windows (UIPI) and apps that block simulated input, then falls back to the tray window with the fixed text instead of failing silently.

## Distribution

- GitHub Releases: `BidiFix-setup.exe` (NSIS installer), `BidiFix-portable.exe` and SHA-256 checksums. The stable `/releases/latest/download/…` URLs are what the website and README link to. When SignPath is configured, the release workflow signs the app and installer through SignPath Foundation before checksums are generated (see `docs/SIGNPATH.md`); until then releases are unsigned.
- Cloudflare Pages: static English/Arabic site (`apps/playground`) with a WASM demo and `install.ps1`.
- npm: `npx bidifix` downloads the latest Windows installer, verifies its checksum, and launches it. `bidifix-core` exposes the engine.

## Privacy

The core has no network code. The website makes no requests except its own static assets and the optional WASM module. There is no analytics and no telemetry.
