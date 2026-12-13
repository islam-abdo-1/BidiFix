// Held-out evaluation battery (v2).
//
// Split discipline: every target word below was verified (2026-12-13) to be
// ABSENT from the shipped lexicons (script.rs WORDS + data/arabic.txt +
// data/english.txt + curated lists) AND from the user-provided Egyptian
// sentences file used for phrase extraction. Fixing a failure here by
// adding that exact word to a lexicon is leakage and is not allowed;
// failures must be fixed with general rules only, then this whole file
// is re-run.
//
// Pre-declared gate: false-positive rate (correct text changed) must be
// <= 2% across the FP suites. Ambiguous single tokens are excluded by
// design (fail-safe = leave unchanged).
//
// Run (needs a current WASM build in packages/core/wasm):
//   node tools/heldout-battery.mjs
import { readFileSync } from "node:fs";
import init, { fix_text } from "../packages/core/wasm/bidifix_wasm.js";

const wasm = readFileSync(new URL("../packages/core/wasm/bidifix_wasm_bg.wasm", import.meta.url));
await init(wasm);
const fix = (s) => JSON.parse(fix_text(s, "normal")).text;

const LATIN_TO_ARABIC = {
  q: "ض", w: "ص", e: "ث", r: "ق", t: "ف", y: "غ", u: "ع", i: "ه", o: "خ", p: "ح",
  "[": "ج", "]": "د", a: "ش", s: "س", d: "ي", f: "ب", g: "ل", h: "ا", j: "ت", k: "ن",
  l: "م", ";": "ك", "'": "ط", z: "ئ", x: "ء", c: "ؤ", v: "ر", b: "لا", n: "ى", m: "ة",
  ",": "و", ".": "ز", "/": "ظ", "`": "ذ",
};
const ARABIC_TO_LATIN = {};
for (const [lat, ar] of Object.entries(LATIN_TO_ARABIC)) {
  if (ar.length === 1 && !(ar in ARABIC_TO_LATIN)) ARABIC_TO_LATIN[ar] = lat;
}
ARABIC_TO_LATIN["ا"] = "h";

const toGibberishLatin = (arabic) => [...arabic].map((ch) => ARABIC_TO_LATIN[ch] ?? ch).join("");
const toGibberishArabic = (latin) => [...latin].map((ch) => LATIN_TO_ARABIC[ch.toLowerCase()] ?? ch).join("");
const reversed = (s) => [...s].reverse().join("");

// FP suite: correct text that must stay byte-identical. Every sentence
// contains at least one verified OOV word (see header).
const fpArabic = [
  "عنده استحسان كبير للفكرة دي",
  "حصل اضمحلال واضح في السوق",
  "الاستكبار مش طبع كويس خالص",
  "فيه انزعاج واضح من القرار الجديد",
  "فيه استياء عام من الاسعار",
  "انبعاث الغازات زاد السنة دي",
  "حصل ارتطام قوي بين العربيتين",
  "حصل ارتباك غريب في الجلسة",
  "بيتكلم بازدراء عن الناس",
  "الافتراق صعب على الولاد",
  "عنده استحياء طبيعي في الكلام",
  "حصل ارتجاف بسيط في ايده",
  "هتفسح بكرة في النادي مع صحابك",
  "هتتعشى ايه النهاردة يا ماما",
  "اوعى هتخانق مع اخوك تاني",
  "امتى هتصالح اختك على اللي حصل",
  "لو هتفق معايا هنبدأ بكرة",
  "هو بيتعشى دلوقتي في المطبخ",
  "وهتيجي معانا بكرة النادي",
  "هنتعشى بدري قبل المسلسل",
  "لو اتأخرت هنتخانق تاني",
  "هنتصالح بعد العشا على طول",
];

const fpEnglish = [
  "the labyrinth of narrow streets confused us",
  "chrysanthemum petals fell on the table",
  "phenomenology describes lived experience",
  "his idiosyncrasy made him famous",
  "meticulous notes filled every page",
  "verbose instructions bored the readers",
  "ubiquitous phones changed daily life",
  "ephemeral beauty of cherry blossom",
  "mellifluous voice filled the hall",
  "petrichor rose after the summer rain",
  "ineffable joy washed over her",
  "limerence kept him awake all night",
  "susurrus of leaves in the garden",
  "vellichor haunted the old library",
  "perspicacious teacher noticed everything",
  "scintillating performance thrilled the crowd",
  "sesquipedalian words confuse beginners",
  "the ubiquitous smell of fresh bread",
];

const convArabicTargets = [
  "عنده استحسان كبير للفكرة",
  "حصل اضمحلال في السوق",
  "فيه انزعاج واضح من القرار",
  "هنتعشى بدري قبل المسلسل",
  "وهتيجي معانا بكرة النادي",
  "الاستكبار مش طبع كويس",
];

const convEnglishTargets = [
  "ephemeral beauty fades quickly",
  "labyrinth walls confused travelers",
  "meticulous work takes time",
  "ubiquitous phones everywhere today",
  "petrichor smell after rain",
  "ineffable joy filled her heart",
];

const reversedTargets = [
  "عنده استحسان كبير للفكرة دي",
  "فيه انزعاج واضح من القرار الجديد",
  "هتتعشى ايه النهاردة يا ماما",
  "هنتصالح بعد العشا على طول",
];

const categories = [
  ["FP correct Arabic (must stay)", fpArabic.map((s) => [s, s]), true],
  ["FP correct English (must stay)", fpEnglish.map((s) => [s, s]), true],
  ["CONV Latin gibberish -> Arabic (OOV targets)", convArabicTargets.map((t) => [toGibberishLatin(t), t]), false],
  ["CONV Arabic gibberish -> English (OOV targets)", convEnglishTargets.map((t) => [toGibberishArabic(t), t]), false],
  ["REV visual-order Arabic (OOV words)", reversedTargets.map((t) => [reversed(t), t]), false],
];

const FP_LIMIT = 0.02;
let totalPass = 0;
let total = 0;
let fpTotal = 0;
let fpChanged = 0;
let idemFailures = 0;

for (const [name, cases, isFp] of categories) {
  let pass = 0;
  const failures = [];
  for (const [input, expected] of cases) {
    const out = fix(input);
    const twice = fix(out);
    const idem = twice === out;
    if (!idem) idemFailures += 1;
    const ok = out === expected && idem;
    if (isFp) {
      fpTotal += 1;
      if (out !== expected) fpChanged += 1;
    }
    if (ok) {
      pass += 1;
    } else {
      failures.push({ input, expected, out: idem ? out : `${out} [not idempotent -> ${twice}]` });
    }
  }
  totalPass += pass;
  total += cases.length;
  console.log(`${name}: ${pass}/${cases.length}`);
  for (const f of failures.slice(0, 8)) {
    console.log(`  FAIL in=${JSON.stringify(f.input)} expected=${JSON.stringify(f.expected)} out=${JSON.stringify(f.out)}`);
  }
  if (failures.length > 8) console.log(`  ... +${failures.length - 8} more failures`);
}

const fpRate = fpTotal > 0 ? fpChanged / fpTotal : 0;
console.log(`\nTOTAL: ${totalPass}/${total} = ${((totalPass / total) * 100).toFixed(1)}%  (idempotency failures: ${idemFailures})`);
console.log(`FALSE-POSITIVE RATE: ${fpChanged}/${fpTotal} = ${(fpRate * 100).toFixed(1)}%  (gate: <= ${(FP_LIMIT * 100).toFixed(0)}% -> ${fpRate <= FP_LIMIT ? "PASS" : "FAIL"})`);
process.exit(fpRate <= FP_LIMIT ? 0 : 1);
