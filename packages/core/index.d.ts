export type Strictness = "light" | "normal" | "aggressive";

export interface Change {
  kind: string;
  count: number;
}

export interface FixResult {
  text: string;
  report: {
    changes: Change[];
  };
}

/** Raw engine call. Returns a JSON-encoded FixResult string. Initialize first. */
export function fix_text(input: string, strictness: string): string;

/** Fix text and return the parsed result. Initialize with initBidifix first. */
export function fix(text: string, strictness?: Strictness): FixResult;

/**
 * Initialize the WASM engine. In Node.js pass the wasm bytes or URL; in a
 * browser serving the wasm asset next to the module, omit the argument.
 */
export function initBidifix(
  input?: BufferSource | URL | RequestInfo | Response,
): Promise<void>;

export default initBidifix;
