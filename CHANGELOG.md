# Changelog

All notable changes to this project will be documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial Rust workspace and the pure `bidifix-core` engine.
- Unicode normalization, stray bidi-control removal and spacing rules.
- Conservative visual-order repair for PDF-style Arabic, including Lam-Alef ligatures.
- Per-paragraph direction stabilization with protected URLs, emails and code spans.
- Wrong-keyboard repair for Arabic typed on an English layout and English typed on an Arabic layout, using the Windows Arabic 101 mapping.
- Offline WASM playground with English/Arabic UI and shared design tokens.
- Shared JSON test corpus with idempotence checks.
- GitHub Actions CI for the engine and the WASM package.

## [0.1.0] - TBD

First public development milestone.
