// Sealed test-set v3 measurement. RUN ONCE per report.
//
// Discipline (see test_v3/manifest.json and accuracy_report_v3.md):
// - This script refuses to run twice: test_v3/run_count.txt is created
//   on the first run and a second invocation exits with an error
//   unless --allow-rerun is passed (which is recorded in the output
//   and invalidates the "measured once" claim for that report).
// - Two modes are measured per case, reported separately:
//   auto   = full default pipeline (fix_text "normal"), FP gate applies
//   manual = layout_only preset via fix_text_preset (explicit selection
//            + shortcut; bolder conversion is acceptable there)
//   If the WASM build lacks fix_text_preset, manual columns are null.
//
// Usage: node tools/measure-test-v3.mjs [--allow-rerun]
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import init, { fix_text, fix_text_preset } from "../packages/core/wasm/bidifix_wasm.js";

const allowRerun = process.argv.includes("--allow-rerun");
const countPath = new URL("../test_v3/run_count.txt", import.meta.url);
let runs = 0;
if (existsSync(countPath)) {
  runs = Number(readFileSync(countPath, "utf8").trim() || "0");
  if (runs >= 1 && !allowRerun) {
    console.error(`REFUSING: test v3 already measured ${runs} time(s). ` +
      `A second run requires --allow-rerun and must be disclosed; tuning on it is forbidden.`);
    process.exit(2);
  }
}

const cases = readFileSync(new URL("../test_v3/cases.jsonl", import.meta.url), "utf8")
  .split("\n").filter(Boolean).map((l) => JSON.parse(l));
const casesHash = createHash("sha256").update(readFileSync(new URL("../test_v3/cases.jsonl", import.meta.url))).digest("hex");

const wasm = readFileSync(new URL("../packages/core/wasm/bidifix_wasm_bg.wasm", import.meta.url));
await init(wasm);
const fixAuto = (s) => JSON.parse(fix_text(s, "normal")).text;
const fixManual = typeof fix_text_preset === "function"
  ? (s) => JSON.parse(fix_text_preset(s, "layout")).text
  : null;

function wilson(pass, n) {
  if (n === 0) return [0, 0];
  const z = 1.96;
  const p = pass / n;
  const den = 1 + (z * z) / n;
  const cen = (p + (z * z) / (2 * n)) / den;
  const half = (z * Math.sqrt((p * (1 - p) + (z * z) / (4 * n)) / n)) / den;
  return [Math.max(0, cen - half), Math.min(1, cen + half)];
}

const FP_CATS = new Set(["correct_arabic", "correct_english", "mixed_correct", "arabizi_correct", "protected_correct", "short_correct_standalone", "short_standalone_failsafe"]);
const REV_CATS = new Set(["rev_full", "rev_partial"]);

const rows = [];
for (const c of cases) {
  const outAuto = fixAuto(c.input);
  const idem = fixAuto(outAuto) === outAuto;
  const outManual = fixManual ? fixManual(c.input) : null;
  rows.push({
    ...c,
    out_auto: outAuto,
    pass_auto: outAuto === c.expected && idem,
    idempotent: idem,
    out_manual: outManual,
    pass_manual: outManual === null ? null : outManual === c.expected,
  });
}

runs += 1;
writeFileSync(countPath, String(runs) + "\n");

function agg(list, key) {
  const n = list.length;
  const pass = list.filter((r) => r[key] === true).length;
  const [lo, hi] = wilson(pass, n);
  return { n, pass, rate: n ? pass / n : 0, ci95: [lo, hi] };
}

const groups = {};
for (const r of rows) {
  const gk = `${r.category}|${r.direction}`;
  (groups[gk] ||= []).push(r);
}
const summary = {};
for (const [gk, list] of Object.entries(groups)) {
  summary[gk] = {
    auto: agg(list, "pass_auto"),
    manual: fixManual ? agg(list, "pass_manual") : null,
    oov_n: list.filter((r) => r.oov).length,
    oov_auto: agg(list.filter((r) => r.oov), "pass_auto"),
  };
}

const fpRows = rows.filter((r) => FP_CATS.has(r.category));
const fpAuto = agg(fpRows, "pass_auto");
const fpSentenceRows = rows.filter((r) => ["correct_arabic", "correct_english", "mixed_correct"].includes(r.category));
const fpSentences = agg(fpSentenceRows, "pass_auto");
const fpCount = fpSentenceRows.length - fpSentences.pass;

const revSummary = {};
for (const dir of ["ar_to_lat", "lat_to_ar"]) {
  for (const cat of ["rev_full", "rev_partial"]) {
    revSummary[`${cat}|${dir}`] = summary[`${cat}|${dir}`]?.auto ?? null;
  }
}

const failures = rows.filter((r) => !r.pass_auto).map((r) => ({
  id: r.id, category: r.category, direction: r.direction, oov: r.oov,
  input: r.input, expected: r.expected, out_auto: r.out_auto,
  pass_manual: r.pass_manual,
}));

const report = {
  cases_sha256: casesHash,
  runs_on_this_test_set: runs,
  rerun_disclosed: runs > 1,
  manual_mode_available: !!fixManual,
  total_cases: rows.length,
  groups: summary,
  fp_all_correct_categories_auto: fpAuto,
  fp_correct_sentences_auto: { ...fpSentences, changed: fpCount },
  rev_auto: revSummary,
  failures_auto: failures,
};
writeFileSync(new URL("../test_v3/measurement.json", import.meta.url), JSON.stringify(report, null, 1));

// console tables
for (const [gk, s] of Object.entries(summary)) {
  const a = s.auto;
  console.log(`${gk}: auto ${a.pass}/${a.n} = ${(a.rate * 100).toFixed(1)}% [${(a.ci95[0] * 100).toFixed(2)}, ${(a.ci95[1] * 100).toFixed(2)}] (OOV n=${s.oov_n})`);
}
console.log(`\nFP (correct sentences, auto): changed ${fpCount}/${fpSentenceRows.length}, upper95=${(fpSentences.ci95[1] * 100).toFixed(3)}% (gate: <=0.500%)`);
for (const [k, v] of Object.entries(revSummary)) {
  console.log(`REV ${k}: ${v ? `${v.pass}/${v.n} = ${(v.rate * 100).toFixed(1)}% [${(v.ci95[0] * 100).toFixed(1)}, ${(v.ci95[1] * 100).toFixed(1)}]` : "missing"}`);
}
console.log(`\nFailures (auto): ${failures.length}. Full table in test_v3/measurement.json`);
