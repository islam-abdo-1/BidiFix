# bidifix-core

WASM wrapper for the [BidiFix](https://github.com/islam-abdo-1/BidiFix) core
engine. It repairs mixed Arabic/English bidirectional text and text typed on
the wrong keyboard layout (Arabic typed on an English layout and vice versa),
plus reversed-order Arabic — deterministically, **fully offline**, with no
network calls, no telemetry, and no dependencies.

URLs, emails, file paths and code spans are protected and left untouched.

## Install

```sh
npm install bidifix-core
```

## Usage (Node.js)

```js
import fs from "node:fs";
import { initBidifix, fix } from "bidifix-core";

await initBidifix(
  fs.readFileSync(
    new URL("./node_modules/bidifix-core/wasm/bidifix_wasm_bg.wasm", import.meta.url),
  ),
);

const { text, report } = fix("اثممخ صخقمي — lvpfh hguhgl");
console.log(text); // "hello world — مرحبا العالم"
console.log(report.changes); // [{ kind: "layout", count: 4 }, ...]
```

## Usage (browser / bundler)

Serve (or copy through your bundler) both
`wasm/bidifix_wasm.js` and `wasm/bidifix_wasm_bg.wasm`, then:

```js
import { initBidifix, fix } from "bidifix-core";

await initBidifix(); // fetches bidifix_wasm_bg.wasm next to the module
const { text } = fix("اثممخ صخقمي");
```

## API

- `initBidifix(input?)` — initialize the engine once. In Node.js pass the
  `.wasm` bytes or a URL; in a browser omit the argument.
- `fix(text, strictness?)` — returns `{ text, report }` where `report.changes`
  lists what was repaired (`layout`, `visualOrder`, `directionMark`,
  `punctuation`, …) and how many times. `strictness` is `"light"`,
  `"normal"` (default, full fix) or `"aggressive"`.
- `fix_text(text, strictness)` — raw engine call returning a JSON string.

Fixing is idempotent: fixing already-fixed text returns it unchanged.

## Engine notes

The full rule set: normalization, wrong-keyboard-layout repair in both
directions within one line, visual-order reversal for PDF/legacy copies,
protected-span masking, whitespace/punctuation spacing, and bidi direction
stabilization with a single invisible mark when needed.

## License

MIT. Source: https://github.com/islam-abdo-1/BidiFix

## Publishing (maintainers)

The `wasm/` folder is a build artifact (gitignored). Build it before
packing or publishing:

```sh
wasm-pack build crates/bidifix-wasm --target web --release --out-dir ../../packages/core/wasm
npm publish --access public
```
