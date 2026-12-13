// Verification script for the reported screenshot bugs and their guards.
//
// Run after building the WASM package (packages/core/wasm must exist and be
// current, e.g. downloaded from CI):
//
//   node tools/verify-fix.mjs
//
// Exits non-zero if any case fails. Cases encode user-visible expectations:
// wrong-layout sentences must convert completely, equations must stay one
// LTR unit inside Arabic lines, and correct text must not change.
import { readFileSync } from "node:fs";
import init, { fix_text } from "../packages/core/wasm/bidifix_wasm.js";

const wasm = readFileSync(new URL("../packages/core/wasm/bidifix_wasm_bg.wasm", import.meta.url));
await init(wasm);
const fix = (s) => JSON.parse(fix_text(s, "normal")).text;

const LRI = "\u2066";
const PDI = "\u2069";

const cases = [
  // Screenshot: Arabic typed on the English layout must convert fully,
  // including short/inflected tokens judged by line completion.
  [
    "wrong-layout sentence",
    "gh lh hkjd 'gujdi hgwfo [vfdi , hkh luh",
    "لا ما انتي طلعتيه الصبخ جربيه و انا معا",
  ],
  // Screenshot: an LTR equation tail inside an Arabic line stays one unit.
  [
    "equation tail isolated",
    "المعادلة: 5+234×3 (6345) (53)",
    `المعادلة: ${LRI}5+234×3 (6345) (53)${PDI}`,
  ],
  // Screenshot: brackets copied mirrored around numbers swap back, then
  // the whole equation tail is isolated as above.
  [
    "reversed brackets around numbers",
    "المعادلة: )53( 6345 )3+432+5(",
    `المعادلة: ${LRI}(53) 6345 (3+432+5)${PDI}`,
  ],
  // No space after the colon: isolate inserts it once (idempotent), and a
  // Latin x between digit groups counts as a times sign.
  [
    "equation no-space idempotent",
    "المعادلة:5+234×3 (6345) (53)",
    `المعادلة: ${LRI}5+234×3 (6345) (53)${PDI}`,
  ],
  [
    "equation latin x factor",
    "المعادلة: 5+234x3 (53)",
    `المعادلة: ${LRI}5+234x3 (53)${PDI}`,
  ],
  ["greeting half converts then completes", "hgsghl ugd;l , vpli hggl , fvh;hji dh;vhl", "السلام عليكم و رحمه اللم و براكاته ياكرام"],
  ["correct name not reversed", "اسلام ثم مالك", "اسلام ثم مالك"],
  ["transliterated name converts", "هسمشة ةشمثك", "islam malek"],
  // Guards: correct text does not change.
  ["math preserved", "ax² + bx + c = 0 لها حلّين هما x = (-b ± √(b² - 4ac)) / 2a.", "ax² + bx + c = 0 لها حلّين هما x = (-b ± √(b² - 4ac)) / 2a."],
  ["integral assignment isolated", "التكامل ∫₀¹ x² dx = 1/3 يعني المساحة تحت المنحنى y = x² هي 33.3%.", `التكامل ∫${LRI}₀¹ x² dx = 1/3${PDI} يعني المساحة تحت المنحنى ${LRI}y = x²${PDI} هي 33.3%.`],
  ["exp with bracketed exponent", "الحل e^(-x) + 1 = 0", `الحل e^(${LRI}-x${PDI}${LRI}) + 1 = 0${PDI}`],
  ["short dict token at line head", "agh lh hkjd 'gujdi hgwfo [vfdi , hkh luh", "شلا ما انتي طلعتيه الصبخ جربيه و انا معا"],
  ["bracketed minus equation", "المعادلة: (5-3) × 2 = 4", `المعادلة: ${LRI}(5-3) × 2 = 4${PDI}`],
  ["negative assignments", "القيمة x = -5 و y = 7", `القيمة ${LRI}x = -5${PDI} و ${LRI}y = 7${PDI}`],
  ["two bracketed numbers", "المعادلة: (6345) (53)", `المعادلة: ${LRI}(6345) (53)${PDI}`],
  ["numeric range", "السعر 5-10 ريال", `السعر ${LRI}5-10${PDI} ريال`],
  ["single numbers untouched", "عندي 5 كتب و 12 قلم", "عندي 5 كتب و 12 قلم"],
  ["correct english term kept", "انا بحب Netflix جدا", "انا بحب Netflix جدا"],
  // Previously fixed behaviours.
  ["arabic name to latin", "هسمشة شلايخ", "islam abdo"],
  ["reversed brackets", ")اسلام عبده(", "(اسلام عبده)"],
  ["both layout directions", "lvpfh اثممخ", "مرحبا hello"],
  ["one mistake in english", "hello world lvpfh today", "hello world مرحبا today"],
];

let failures = 0;
for (const [name, input, expected] of cases) {
  const out = fix(input);
  const twice = fix(out);
  const ok = out === expected;
  const idem = twice === out;
  if (!ok || !idem) failures += 1;
  console.log(`${ok && idem ? "PASS" : "FAIL"} ${name}`);
  if (!ok) {
    console.log(`  in:       ${JSON.stringify(input)}`);
    console.log(`  expected: ${JSON.stringify(expected)}`);
    console.log(`  actual:   ${JSON.stringify(out)}`);
  }
  if (!idem) {
    console.log(`  idempotency: fix(fix(x)) = ${JSON.stringify(twice)}`);
  }
}

console.log(`\n${cases.length - failures}/${cases.length} passed`);
process.exit(failures === 0 ? 0 : 1);
