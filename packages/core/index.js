import initWasm, { fix_text } from "./wasm/bidifix_wasm.js";

export { fix_text };

let ready = false;

/**
 * Initialize the WASM engine. Call once before {@link fix}.
 *
 * In Node.js pass the wasm bytes (or a URL/path the loader accepts), e.g.
 * `await initBidifix(fs.readFileSync(new URL("./wasm/bidifix_wasm_bg.wasm", import.meta.url)))`.
 * In a browser with the wasm asset served next to the module, call
 * `await initBidifix()` and the loader fetches it automatically.
 */
export async function initBidifix(input) {
  if (ready) {
    return;
  }
  if (input === undefined) {
    await initWasm();
  } else {
    await initWasm({ module_or_path: input });
  }
  ready = true;
}

/**
 * Fix text and return the parsed engine result:
 * `{ text, report: { changes: [{ kind, count }] } }`.
 *
 * `strictness` is one of `"light"`, `"normal"` (default) or `"aggressive"`.
 */
export function fix(text, strictness = "normal") {
  return JSON.parse(fix_text(text, strictness));
}

export default initBidifix;
