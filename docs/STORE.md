# Microsoft Store submission

Publishing BidiFix on the Microsoft Store is the second distribution path
besides direct download. Store-delivered apps are trusted by Windows
Smart App Control, so users can install BidiFix without disabling any
protection — unlike the unsigned direct-download installer, which Smart
App Control blocks until the SignPath-signed release is published (see
[SIGNPATH.md](SIGNPATH.md)).

## What is already prepared

- `BidiFix.msi` is built by `.github/workflows/release.yml` on every tag
  and attached to the GitHub release next to the NSIS setup and portable
  builds. This WiX-built MSI is the package to upload as the Store's
  unpackaged desktop app installer.
- The app itself is documented for certification in
  [../README.md](../README.md) (functionality, offline behavior, privacy)
  and [../PRIVACY.md](../PRIVACY.md).

## Maintainer steps (account required)

1. Create a developer account in
   [Microsoft Partner Center](https://partner.microsoft.com/dashboard)
   (individual account, one-time registration fee).
2. Create a new app submission (Windows desktop app) and reserve the name
   **BidiFix**.
3. Upload `BidiFix.msi` from the latest GitHub release as the installer
   package. EXE/MSI submissions take a **versioned HTTPS package URL**, not
   a file upload, and the URL must serve the file **without redirecting**
   (GitHub release download URLs redirect to a CDN host and are rejected,
   as Partner Center shows). BidiFix therefore hosts the MSI on its own
   site instead, e.g.
   `https://bidifix.pages.dev/BidiFix-v0.1.3.msi`
   (the Cloudflare Pages build command downloads that release asset into
   the site output — keep the version in the build command and this URL in
   sync per release), with App type **MSI** and Architecture **x64**. Product types are not
   convertible: if a draft was created as "MSIX or PWA app" by mistake,
   delete the unpublished draft and re-reserve the name under
   "EXE or MSI app".
4. Fill the listing from the README: description, screenshots (use the
   website/demo visuals — real app screenshots after a manual test),
   privacy policy URL
   (`https://github.com/islam-abdo-1/BidiFix/blob/main/PRIVACY.md`), and
   code signing policy URL
   (`https://github.com/islam-abdo-1/BidiFix/blob/main/CODE_SIGNING_POLICY.md`).
5. In the certification notes, explain accurately:
   - a tray utility with a global fix shortcut (`Ctrl+Alt+F`, changeable);
   - it simulates copy/paste to fix the selection in place and restores the
     clipboard;
   - it starts with Windows **only** when the autostart preference is on
     (note: builds currently migrate existing installs to autostart-on —
     review this default against Store policy before submitting, and
     consider a Store-specific default if certification objects);
   - no network calls, accounts, telemetry, or data collection;
   - uninstall via Settings/Control Panel (MSI standard uninstaller).
6. Submit for certification and respond to any certification failures.

## Notes

- The MSI produced by Tauri/WiX installs per-machine and may prompt for
  elevation, unlike the per-user NSIS setup. That is normal for Store
  desktop submissions.
- A Store listing does not replace code signing for direct downloads:
  keep the SignPath track in `SIGNPATH.md` so GitHub-release downloads
  also pass Smart App Control once signed releases are published.
