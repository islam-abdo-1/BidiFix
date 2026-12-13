// Held-out accuracy battery for the layout engine.
//
// Method (20/80 split): the engine is trained/calibrated ONLY on the
// lexicons shipped in the repo (crates/bidifix-core/src/script.rs and
// data/english.txt). Everything in this file is a held-out test sentence:
// none of these sentences are in the repo, and failing words must NOT be
// added to the lexicon to make a case pass (that would be leakage).
// Fixes for failures must be general rules (LM thresholds, candidate
// rules), after which the whole battery is re-run.
//
// Run (needs a current WASM build in packages/core/wasm, e.g. the
// bidifix-wasm artifact from the latest CI run):
//   node tools/accuracy-battery.mjs
import { readFileSync } from "node:fs";
import init, { fix_text } from "../packages/core/wasm/bidifix_wasm.js";

const wasm = readFileSync(new URL("../packages/core/wasm/bidifix_wasm_bg.wasm", import.meta.url));
await init(wasm);
const fix = (s) => JSON.parse(fix_text(s, "normal")).text;

// Keyboard tables (mirrors layout.rs arabic_for_latin / latin_for_arabic).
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

const toGibberishLatin = (arabic) =>
  [...arabic].map((ch) => ARABIC_TO_LATIN[ch] ?? ch).join("");
const toGibberishArabic = (latin) =>
  [...latin].map((ch) => LATIN_TO_ARABIC[ch.toLowerCase()] ?? ch).join("");
const reversed = (s) => [...s].reverse().join("");

// Categories: [name, cases] where a case is [input, expected, mode?]
// mode "visible" compares after stripping isolates/marks (equations).
const correctArabic = [
  "انا عايز اروح الشغل دلوقتي",
  "هي راحت السوق امبارح وجابت حاجات كتير",
  "هنتفسح بعد الغدا في النادي",
  "هتتعشى معانا النهاردة ولا لأ",
  "الكتاب الجديد على الطاولة الخشب",
  "الطلاب حضروا المحاضرة الصبح بدري",
  "المدرسة قريبة من البيت بتاعنا",
  "احمد بيشتغل في شركة كمبيوتر كبيرة",
  "الجو النهاردة حلو اوي للخروج",
  "استغفر الله واتوب اليه",
  "ازدهار المدينة ظهر في كل الشوارع",
  "انبهار الزوار بالمعرض كان واضحا",
  "يوسف ومريم حضروا الحفلة امبارح",
  "نورهان سافرت اسكندرية في الصيف",
  "عبد الرحمن بيذاكر كل يوم بالليل",
  "فاطمة الزهراء اسم جميل اوي",
  "خالد اشترى عربية جديدة من المعرض",
  "سارة بتحب القهوة الصبح بدري",
  "القهوة على النار جاهزة",
  "هتصالحنا بكرة ولا لسه زعلان",
  "متخافش من الامتحان سهل خالص",
  "المدير وافق على الاجازة بتاعتي",
  "كلمني لما توصل بالسلامة",
  "ربنا يخليكي ليا يا امي",
  "يسلمو ايدك على الاكل الحلو",
];

const correctEnglish = [
  "the quick brown fox jumps over the lazy dog",
  "sustainability report quarterly earnings",
  "zephyr winds swept over fjord",
  "syzygy of the sun and moon",
  "onomatopoeia examples like buzz and hiss",
  "xylophone practice in the jazz club",
  "photosynthesis converts sunlight into oxygen",
  "the librarian shelved the books by category",
  "kindergarten children painted bright rainbows",
  "electricity bills arrive every month",
  "the committee reached consensus after lunch",
  "questionnaire responses were anonymous",
  "kaleidoscope patterns amazed the children",
  "rhinoceros horn is made of keratin",
  "fluorescent lights flickered in the corridor",
  "privilege and occurrence are commonly misspelled",
  "embarrassment made him blush deeply",
  "serendipity brought them together",
  "quintessential example of modern architecture",
  "welcome wizard oxygen bottle",
];

const arabicTargets = [
  "المدرسة قريبة", "الكتاب على الطاولة", "انا عايز اروح الشغل", "الجامعة كبيرة اليوم",
  "سيارة جديدة في الشارع", "المكتبة مفتوحة الصبح", "المدينة جميلة في الليل", "هو بيحب القهوة جدا",
  "احنا هنسافر بكرة الصبح", "العربية واقفة قدام البيت", "الطلاب بيذاكروا كل يوم", "الشركة بتاعتنا كبيرة اوي",
  "الجو حلو النهاردة", "هي راحت السوق امبارح", "انا بحب المدرسة دي اوي", "الكتاب ده مفيد جدا",
  "الشمس طالعة من بدري", "القمر منور السماء الليلة", "البحر هادي النهاردة", "الاكل جاهز على السفرة",
];

const englishTargets = [
  "the library is open today", "school teacher morning", "garden window kitchen",
  "welcome to our school", "university computer science", "the window is open",
  "breakfast is ready now", "children love rhino stories", "yellow bicycle outside",
  "purple elephant dancing", "silver mountain river", "happy birthday dear friend",
  "thank you very much", "see you tomorrow morning", "please open the window",
  "the elephant is huge", "quick brown fox jumps", "jazz music tonight",
  "wizard oxygen bottle", "the garden needs water",
];

const reversedTargets = [
  "مرحبا بالعالم", "سلام عليكم", "صباح الخير", "شكرا جزيلا", "الحمد لله",
  "مساء النور", "كيف حالك", "السلام عليكم ورحمة الله", "انا بحب المدرسة", "الكتاب على الطاولة",
];

const mixedCorrect = [
  "انا بحب Netflix جدا", "hello مرحبا بالعالم", "الاجتماع بكرة الساعة تلاتة",
  "team meeting بكرة الصبح", "الـ software ده كويس اوي", "I love القاهرة في الشتاء",
  "الـ deadline يوم الخميس الجاي", "coffee الصبح بتساعدني", "الـ meeting اتأجل لبكرة",
  "happy birthday يا صديقي",
];

const equations = [
  "المعادلة: 5+234×3 (6345) (53)", "القيمة x = -5 و y = 7", "المعادلة: (5-3) × 2 = 4",
  "الحل e^(-x) + 1 = 0", "السعر 5-10 ريال", "النتيجة (123) صحيحة",
  "التكامل ∫₀¹ x² dx = 1/3 يعني المساحة", "المتباينة (-2, 5] صحيحة",
  "النسبة 33.3% من 80", "ax² + bx + c = 0 لها حلين",
];

const arabicNames = ["يوسف", "مريم", "نورهان", "سلمى", "بلال", "كريم", "ليلى", "حسن", "حسين", "خالد"];
const latinNames = ["Yusuf", "Mariam", "Nourhan", "Salma", "Bilal", "Karim", "Layla", "Hassan"];

const categories = [
  ["A correct Arabic (must stay)", correctArabic.map((s) => [s, s])],
  ["B correct English (must stay)", correctEnglish.map((s) => [s, s])],
  ["C Latin gibberish -> Arabic", arabicTargets.map((t) => [toGibberishLatin(t), t])],
  ["D Arabic gibberish -> English", englishTargets.map((t) => [toGibberishArabic(t), t])],
  ["E visual-order reversed Arabic", reversedTargets.map((t) => [reversed(t), t])],
  ["F mixed correct (must stay)", mixedCorrect.map((s) => [s, s, "visible"])],
  ["G equations/signs (visible text)", equations.map((s) => [s, s, "visible"])],
  ["H1 Arabic names (must stay)", arabicNames.map((s) => [s, s])],
  ["H2 Latin names (must stay)", latinNames.map((s) => [s, s])],
  ["H3 names wrong-layout -> Arabic", arabicNames.slice(0, 6).map((t) => [toGibberishLatin(t), t])],
  ["H4 names wrong-layout -> Latin", latinNames.slice(0, 6).map((t) => [toGibberishArabic(t.toLowerCase()), t.toLowerCase()])],
];

const stripMarks = (s) => s.replace(/[؀-ۿ]/g, "").replace(/[‎‏⁦-⁩‪-‮]/g, "");
let totalPass = 0;
let total = 0;
let idemFailures = 0;

for (const [name, cases] of categories) {
  let pass = 0;
  const failures = [];
  for (const [input, expected, mode] of cases) {
    const out = fix(input);
    const twice = fix(out);
    const idem = twice === out;
    if (!idem) idemFailures += 1;
    const ok = mode === "visible" ? stripMarks(out) === stripMarks(expected) : out === expected;
    if (ok && idem) {
      pass += 1;
    } else {
      failures.push({ input, expected, out: idem ? out : `${out} [not idempotent -> ${twice}]` });
    }
  }
  totalPass += pass;
  total += cases.length;
  console.log(`${name}: ${pass}/${cases.length}`);
  for (const f of failures.slice(0, 6)) {
    console.log(`  FAIL in=${JSON.stringify(f.input)} expected=${JSON.stringify(f.expected)} out=${JSON.stringify(f.out)}`);
  }
  if (failures.length > 6) console.log(`  ... +${failures.length - 6} more failures`);
}

console.log(`\nTOTAL: ${totalPass}/${total} = ${((totalPass / total) * 100).toFixed(1)}%  (idempotency failures: ${idemFailures})`);
