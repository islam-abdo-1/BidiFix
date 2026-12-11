# Code signing policy

## Signing statements

Free code signing provided by [SignPath.io](https://about.signpath.io/),
certificate by [SignPath Foundation](https://signpath.org/).

BidiFix Windows releases are built from tagged commits by the public
GitHub Actions workflow in this repository on GitHub-hosted Windows
runners. When SignPath signing is configured for a release, the workflow
signs two project-owned artifacts with Authenticode (SHA-256):

- `BidiFix.exe` — the portable app executable (`BidiFix-portable.exe` in a
  release), signed first and then embedded into the installer;
- `BidiFix-setup.exe` — the NSIS installer, signed after it has been built
  around the signed app executable.

Signing is submitted through the SignPath GitHub trusted build system, so
SignPath can verify that each artifact is the output of the public workflow
for the tagged source commit. Every release signing request requires manual
approval by the maintainer in SignPath before the signed files are
downloaded and published. Locally built binaries are never submitted for
release signing.

Releases built before this integration is configured, or in an environment
without the SignPath configuration, are unsigned. You can tell which files
are signed by checking a downloaded file, for example in PowerShell:

```powershell
Get-AuthenticodeSignature .\BidiFix-setup.exe
Get-AuthenticodeSignature .\BidiFix-portable.exe
```

Release checksums in `SHA256SUMS.txt` are always published alongside the
downloads and are computed after signing.

Only artifacts built from this repository's source code are signed with the
project certificate. Windows system libraries and the WebView2 Runtime are
provided by Microsoft and are not signed with the project certificate.

## Team roles

BidiFix is currently maintained by a single maintainer:

- **Author / committer / reviewer:** Islam Abdo
  ([`islam-abdo-1`](https://github.com/islam-abdo-1)) — sole maintainer.
  External pull requests are reviewed by the maintainer before merging.
- **Approver:** Islam Abdo — approves every SignPath release-signing
  request.
- **Submitters:** the maintainer and the dedicated SignPath CI user used by
  the GitHub Actions release workflow.

Everyone with signing access must use multi-factor authentication on both
GitHub and SignPath.

## Privacy

See the [privacy policy](PRIVACY.md). In short: this program will not
transfer any information to other networked systems unless specifically
requested by the user or the person installing or operating it. The desktop
app and its fixing engine work fully offline, with no telemetry or account.

## Reporting a problem

If you believe a signed BidiFix release violates this policy, please open
an issue in this repository (or report it to SignPath Foundation at
<support@signpath.io>). The maintainer will investigate and cooperate with
SignPath Foundation.
