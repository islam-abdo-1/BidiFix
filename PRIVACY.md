# Privacy policy

_Last updated: 2026-12-11_

BidiFix is an offline Windows utility. This policy describes the desktop app,
the one-line PowerShell installer, and the browser demo on
<https://bidifix.pages.dev>.

## Desktop app

- **No data collection.** The app contains no analytics, advertising,
  telemetry, crash reporting, accounts, or network calls in the fixing
  engine.
- **Your text stays on your PC.** Text you select, paste into the manual
  fixer, or copy is processed locally by the built-in rule-based engine and
  is not uploaded or transferred to other networked systems.
- **Clipboard handling.** To fix a selection in place, the app temporarily
  snapshots the clipboard in memory, copies the selection, pastes the fixed
  text, and then restores the previous clipboard contents (including images
  and files) when it is unchanged by another app.
- **Settings stay local.** Preferences are stored only in the Tauri app
  configuration directory (`settings.json`, typically
  `%APPDATA%\com.islamabdo.bidifix\settings.json`). The optional
  "start with Windows" preference creates a standard per-user autostart
  entry so Windows can launch the app at sign-in.
- **System changes are user-controlled.** The app changes your system only
  through actions you choose: installing/uninstalling it, enabling or
  disabling autostart, setting global shortcuts, and pasting fixed text
  where you invoked it. An uninstaller is included with the installer.
  Settings are not automatically deleted by uninstalling; delete the
  settings file above if you want them gone too.

## Browser demo

The demo on the website runs the same fixing engine compiled to
WebAssembly **in your browser tab**. Text entered there is processed
locally and is not sent to the website server by the demo code.

As with any website, the hosting/CDN and download providers (for example
Cloudflare Pages and GitHub) may process ordinary request data such as IP
address, user agent, and timestamps to deliver pages and files, under their
own privacy policies.

## Downloads and the install script

The PowerShell install command downloads `BidiFix-setup.exe` and
`SHA256SUMS.txt` from GitHub Releases and verifies the SHA-256 checksum
before launching the installer. GitHub processes the download request under
its own privacy policy.

## Third-party components

BidiFix is built from open-source components listed in `Cargo.toml` /
`Cargo.lock`. System components such as the Microsoft WebView2 Runtime are
provided by Microsoft/Windows and are governed by their own policies. The
fixing engine itself makes no network requests.

## Changes

Material changes to this policy will be documented in this repository
before they take effect for a release.
