# Contributing to BidiFix

Thanks for helping. BidiFix is a free, offline, rule-based tool; please keep it that way.

## Ground rules

- No AI models, API keys, paid services or network calls in the product.
- No telemetry and no collection of user text.
- Every fix rule needs a test in `tests/corpus/`.
- Keep the core crate (`crates/bidifix-core`) free of OS dependencies.
- Never commit secrets, tokens or personal data.

## Development

The first milestone is the Rust engine. The desktop and website are added later.

```bash
cargo test -p bidifix-core
cargo clippy -p bidifix-core --all-targets -- -D warnings
```

If you add a fix rule, add a real-world sample to the corpus and make sure the fix is idempotent:

```rust
let once = fix(input, &options)?;
let twice = fix(&once.text, &options)?;
assert_eq!(once.text, twice.text);
```

## Pull requests

- Keep changes small and focused.
- Explain what was broken, what changed and how it was tested.
- Include the test output in the PR description.
- Do not claim something works unless you verified it.

## Commit style

Conventional Commits are welcome: `feat(core): ...`, `fix(core): ...`, `docs: ...`, `test: ...`, `chore: ...`.
