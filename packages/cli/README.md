# bidifix

Download, verify and install **BidiFix** for Windows from npm:

```sh
npx bidifix
```

BidiFix is a free, offline Windows tray app that repairs mixed
Arabic/English bidi text and text typed on the wrong keyboard layout —
press one shortcut with text selected anywhere and it is fixed in place.
No account, no telemetry, no network in the app itself.

## What this package does

1. Downloads the latest `BidiFix-setup.exe` from
   [GitHub Releases](https://github.com/islam-abdo-1/BidiFix/releases).
2. Verifies its SHA-256 checksum against the published `SHA256SUMS.txt`.
   A mismatch aborts before anything is launched.
3. Launches the installer and hands over to the setup wizard.

That download is the only network step. The installed app never connects
anywhere.

## Options

```sh
npx bidifix --dry-run     # print URLs + expected checksum (downloads only the checksum file)
npx bidifix --no-launch   # download and verify only, do not launch
npx bidifix --version
npx bidifix --help
```

Windows only (Node.js >= 18 required for `npx`).

## SmartScreen note

BidiFix releases are currently unsigned, so Windows SmartScreen may warn
about an unknown publisher during setup. Choose **More info → Run anyway**,
or install the signed build from the Microsoft Store when available.
You can always verify the installer yourself first with `--dry-run` plus
PowerShell:

```powershell
Get-FileHash .\BidiFix-setup.exe -Algorithm SHA256
```

## Engine library

Want the fixing engine in your own app instead of the desktop app?
See [`bidifix-core`](https://www.npmjs.com/package/bidifix-core) — the same
rules as a WASM package for Node.js and browsers.

## License

MIT. Source: https://github.com/islam-abdo-1/BidiFix
