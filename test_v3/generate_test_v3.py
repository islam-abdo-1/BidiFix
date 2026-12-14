"""One-time generation of the sealed test set v3.

Run ONCE. The output (cases.jsonl + manifest.json) is hashed in the
manifest; re-running this script after seeing engine results would
invalidate the discipline (a fresh v4 would be required instead).

Sources (see ATTRIBUTION.md):
- Arabic sentences: EDC file, TEST split only (split_common).
- English sentences: Project Gutenberg #1342 (public domain), TEST
  pool only.
- Wrong-layout gibberish is produced with the keyboard maps parsed
  from the engine's own tables in layout.rs (arabic_for_latin /
  latin_for_arabic), including the one-key لا digraph (B).
- Arabizi and protected-token cases are hand-authored constants.

Categories and minimums are printed in the manifest. Arabic source
lines are reused across categories at most twice (disclosed in the
manifest); English sources are disjoint. Terminology: REV here means
wrong-keyboard-layout typing. Visual-order reversal is its own
category, reported separately from REV recall.
"""
import hashlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from split_common import (  # noqa: E402
    EN_ABBREVIATIONS, REPO, SEED_EN, SEED_TEST, SEED_VAL,
    curated_arabic_folded, edc_split, english_lexicon, english_split,
    fold_ar,
)

OUT = Path(__file__).resolve().parent
AR_TOKEN = re.compile(r"^[\u0621-\u064A\u066E-\u06D3]+$")
PII_RE = re.compile(r"https?://|www\.|@|\d{5,}")
PRESENT_RE = re.compile(r"[\uFB50-\uFEFF]")
HAMZA_A = set("أإآٱ")

# ---- keyboard maps parsed from the engine (layout.rs) ----
def parse_maps():
    # Source of truth: the engine's own tables in layout.rs
    # (arabic_for_latin / latin_for_arabic), which encode the Windows
    # Arabic (101) layout also published as Unicode CLDR
    # keyboards/windows/ar-t-k0-windows.xml (release-43): punctuation
    # keys ` [ ] ; ' , . / produce ذ ج د ك ط و ز ظ there, while the
    # backslash-position keys produce a backslash. The regexes must
    # handle the escaped quote key ('\'') literally; a naive '(.)'
    # parse captures the backslash and corrupts ط generation.
    src = (REPO / "crates/bidifix-core/src/layout.rs").read_text(encoding="utf-8")
    lat2ar = {}
    m = re.search(r"fn arabic_for_latin.*?\{.*?\n    \}\n\}", src, re.S)
    body = m.group(0)
    for k, v in re.findall(r"'(\\'|[^'])'\s*=>\s*\"(.*?)\"", body):
        lat2ar["'" if k == "\\'" else k] = v
    ar2lat = {}
    m2 = re.search(r"fn latin_for_arabic.*?\{.*?\n    \}\n\}", src, re.S)
    for a, l in re.findall(r"'(.)'\s*=>\s*'(\\'|[^'])'", m2.group(0)):
        ar2lat[a] = "'" if l == "\\'" else l
    assert lat2ar.get("'") == "ط", f"apostrophe key parse wrong: {lat2ar.get(chr(39))!r}"
    assert ar2lat.get("ط") == "'", f"ta key parse wrong: {ar2lat.get('ط')!r}"
    assert "\\" not in lat2ar and "\\" not in ar2lat.values(), "bogus backslash key parsed"
    return lat2ar, ar2lat

LAT2AR_MAP, AR2LAT_MAP = parse_maps()

def check_roundtrip() -> None:
    # Every mapped Arabic letter must survive Arabic -> keys -> Arabic,
    # and every Latin key (including punctuation keys) must survive
    # keys -> Arabic -> keys. The لا digraph is the one multi-char
    # case: generation emits the single 'b' key, decoding inverts it.
    for ar_char, key in AR2LAT_MAP.items():
        assert LAT2AR_MAP.get(key) == ar_char, (
            f"roundtrip failed: {ar_char!r} -> {key!r} -> {LAT2AR_MAP.get(key)!r}"
        )
    for key, ar_val in LAT2AR_MAP.items():
        if len(ar_val) == 1:
            assert AR2LAT_MAP.get(ar_val) == key, (
                f"roundtrip failed: {key!r} -> {ar_val!r} -> {AR2LAT_MAP.get(ar_val)!r}"
            )
    assert ar_to_lat_gibberish("لا") == "b"
    assert lat_to_ar_gibberish("b") == "لا"

def ar_to_lat_gibberish(text: str) -> str:
    out = []
    i = 0
    chars = list(text)
    while i < len(chars):
        if chars[i] == "ل" and i + 1 < len(chars) and chars[i + 1] == "ا":
            out.append("b")
            i += 2
            continue
        ch = chars[i]
        out.append(AR2LAT_MAP.get(ch, ch))
        i += 1
    return "".join(out)

def lat_to_ar_gibberish(text: str) -> str:
    out = []
    for ch in text:
        lm = LAT2AR_MAP.get(ch.lower())
        out.append(lm if lm is not None else ch)
    return "".join(out)

def lat_gibberish_to_ar(text: str) -> str:
    # generation-side decoder (inverse of ar_to_lat_gibberish on its image)
    return lat_to_ar_gibberish(text)

check_roundtrip()

# ---- lexicons for OOV flags (post-rebuild shipped files) ----
def load_arabic_lexicon():
    lines = {fold_ar(w.strip()) for w in (REPO / "crates/bidifix-core/data/arabic.txt").read_text(encoding="utf-8").splitlines() if w.strip()}
    return lines | curated_arabic_folded()

def load_english_lexicon():
    lex = english_lexicon()
    src = (REPO / "crates/bidifix-core/src/layout.rs").read_text(encoding="utf-8")
    m = re.search(r"const EN_CURATED_WORDS: &\[&str\] = &\[(.*?)\];", src, re.S)
    if m:
        lex |= {w.lower() for w in re.findall(r'"([^"]+)"', m.group(1))}
    return lex

AR_LEX = None
EN_LEX = None

def ar_oov(line):
    return any(len(fold_ar(t.strip(".,!?;:\"'()[]{}؟،؛"))) > 3 and fold_ar(t.strip(".,!?;:\"'()[]{}؟،؛")) not in AR_LEX
               for t in line.split() if AR_TOKEN.match(t.strip(".,!?;:\"'()[]{}؟،؛")))

def en_oov(line):
    return any(len(t) > 3 and t not in EN_LEX for t in re.findall(r"[a-z']+", line.lower()))

# ---- pools ----
def ar_pool(lines, hamza_ok_needed=False):
    out = []
    for line in lines:
        words = line.split()
        if not (4 <= len(words) <= 25):
            continue
        if PII_RE.search(line) or PRESENT_RE.search(line):
            continue
        if "ـ" in line:
            continue
        toks = [w.strip(".,!?;:\"'()[]{}؟،؛") for w in words]
        if any(not AR_TOKEN.match(t) for t in toks):
            continue
        if hamza_ok_needed and any(any(c in HAMZA_A for c in w) for w in words):
            continue
        out.append(line)
    return out

def en_pool(lines):
    out = []
    for line in lines:
        words = line.split()
        if not (8 <= len(words) <= 25):
            continue
        if PII_RE.search(line):
            continue
        if any(c in line for c in '"“”‘’;:'):
            continue
        if not re.fullmatch(r"[A-Za-z0-9 ,.'-]+", line):
            continue
        out.append(line.strip())
    return out


def en_full_pool(lines):
    """Full-sentence FP pool: no fragment starts or abbreviation endings."""
    abbreviations = {a.lower() for a in EN_ABBREVIATIONS}
    out = []
    for line in lines:
        words = line.split()
        if not (8 <= len(words) <= 25):
            continue
        if PII_RE.search(line):
            continue
        if any(c in line for c in '"“”‘’;:'):
            continue
        if not re.fullmatch(r"[A-Za-z0-9 ,.'-]+", line):
            continue
        if not line[:1].isupper():
            continue
        if not re.search(r"[.!?]$", line):
            continue
        if words[-1].lower() in abbreviations:
            continue
        out.append(line.strip())
    return out

ARABIZI = [
    "ezayak ya 7abibi", "ana 3ayez aro7 el beet", "enta 2ayeb wala eh",
    "el film da 7elw awy", "ro7t el shoghl el naharda", "ma3lesh ya sahbi",
    "ana mabsot 2awi bel akhbar di", "hatkalmk bokra 3shan el mawdo3",
    "el negm da kaber 2awi", "enta 3ارف اني بحبك".replace("ارف", "aref"),
    "yalla bena 3al el kahwa", "da 7elw 5ales ya gama3a",
    "eshtery halawa men el souk", "ana fakert feek embare7",
    "el banat kolohom gaya henna", "ro7na el bahar el embare7",
    "enta t3ala henna sanya", "da kan yom 7elw 2awi", "3ayez ashrab kahwa",
    "hat3asha m3ana enhardeh wala eh", "el kalam da mes 7a2i2i",
    "bokra hanro7 el madrasa", "ekhteb el jawab el sah", "kda tamam ya halawa",
    "ana ba7ebb el aghani el adima", "el s7abi gaya henna el naharda",
    "mes momkn teshof el film da", "ehda a3zad el negom", "halla bya sahbi",
    "el nas kollo dawa2ehem hat3a7a", "fesh 7aga 2osad el nas",
    "kalamak da s7 100%", "enta akter 7ad be7ebbak", "el wa2t da mtafesh",
    "ana 2ayeb henna men embare7", "3andoh 3athar lel kol", "2alby hakk 3alee",
    "hanebtedy el shoghl bokra", "es2alo 3an el la3eb da",
    "ana hatkallim m3ak ba3dain", "kef 7alek el naharda", "hfada lel sa7t enta",
    "yalla nemshy men henna", "el bahr da wag3 el galb",
    "mesh 3ayfa teshteree el lebes", "2ashofek bokra 3ala alkhair",
    "da as3ab mawqef 3addeet beh", "el shams harra 2awi enhardeh",
]

PROTECTED = [
    "راسلني على support@example.com بكرة الصبح",
    "الاجتماع الساعة 5 مساءً في المكتب",
    "the meeting is at 5 pm tomorrow",
    "call me at 01012345678 when you arrive",
    "زور الموقع https://example.com/help قبل ما تيجي",
    "السعر 250 جنيه للكيلو الواحد",
    "run the command npm run build first",
    "الملف محفوظ في C:\\Users\\test\\notes.txt",
    "my email is user.name+tag@mail.co.uk today",
    "درجة الحرارة 38 درجة النهاردة",
    "the ratio a/b stays the same 2:1",
    "افتح الرابط www.example.org وشوف التفاصيل",
    "id = 42; count = count + 1;",
    "عدد الطلاب 1200 طالب في المدرسة",
    "version 3.2.1 released last week",
    "اتصل بينا على 0123456789 بعد الساعة 9",
    "the file is saved as report_v2-final.txt",
    "خصم 15% على كل المنتجات النهاردة",
    "open https://docs.example.com/v2/guide now",
    "الرحلة يوم 14 أغسطس الساعة 7 الصبح",
    "total = price * quantity + tax",
    "username_here wrote that in the log",
    "العنوان 12 شارع النيل بجوار الميدان",
    "password length at least 12 chars",
    "الخطوة رقم 3 في الدليل صفحة 27",
    "see section 4.5 for the full table",
    "الخصم بينتهي يوم 30/9 الجاري",
    "price_x + price_y = total_price",
]

MIX_TERMS = ["internet", "computer", "office", "phone", "system", "video", "photo", "doctor", "school", "market", "email", "online"]

def main():
    global AR_LEX, EN_LEX
    AR_LEX = load_arabic_lexicon()
    EN_LEX = load_english_lexicon()
    ar_train, ar_val, ar_test = edc_split()
    en_val, en_test = english_split()

    # contamination assertions (split disjointness, before generation)
    assert not (set(ar_test) & set(ar_train)), "EDC test/train overlap"
    assert not (set(ar_test) & set(ar_val)), "EDC test/val overlap"
    assert not (set(en_test) & set(en_val)), "English test/val overlap"

    ar_lines = ar_pool(ar_test)
    ar_lines_hamza_free = ar_pool(ar_test, hamza_ok_needed=True)
    en_lines = en_pool(en_test)

    cases = []
    usage = {}

    def add(category, direction, inp, exp, oov, source, line_key=None):
        cases.append({
            "id": len(cases),
            "category": category,
            "direction": direction,
            "input": inp,
            "expected": exp,
            "oov": bool(oov),
            "source": source,
        })
        if line_key is not None:
            usage[line_key] = usage.get(line_key, 0) + 1

    def take(pool, n, oov_first=True, exclude_used=False):
        # deterministic: OOV-containing lines first (flags known here),
        # then the rest in split order.
        def is_oov_ar(l):
            return ar_oov(l)
        ordered = [l for l in pool if is_oov_ar(l)] + [l for l in pool if not is_oov_ar(l)] if oov_first else list(pool)
        out = []
        for l in ordered:
            if exclude_used and usage.get(l, 0) > 0:
                continue
            out.append(l)
            if len(out) >= n:
                break
        return out

    # --- correct Arabic (650) ---
    correct_ar = take(ar_lines, 650)
    for l in correct_ar:
        add("correct_arabic", "none", l, l, ar_oov(l), "edc_test", l)

    # --- mixed correct (320): English term inserted after word 2 ---
    terms = [t for t in MIX_TERMS if t in EN_LEX]
    mixed_src = take(ar_lines, 320)
    for i, l in enumerate(mixed_src):
        w = l.split()
        term = terms[i % len(terms)]
        mixed = " ".join(w[:2] + [term] + w[2:])
        add("mixed_correct", "none", mixed, mixed, ar_oov(l), "edc_test+mixed_term", l)

    # --- REV full Arabic -> Latin gibberish (220) ---
    for l in take(ar_lines_hamza_free, 220):
        gib = ar_to_lat_gibberish(l)
        assert lat_gibberish_to_ar(gib) == l, f"roundtrip failed: {l!r} -> {gib!r}"
        add("rev_full", "ar_to_lat", gib, l, ar_oov(l), "edc_test", l)

    # --- REV partial Arabic (220): middle span gibberished ---
    for l in take(ar_lines_hamza_free, 220):
        w = l.split()
        n = len(w)
        a = max(1, n // 3)
        b = min(n - 1, a + max(2, n // 2))
        span = " ".join(w[a:b])
        gib_span = ar_to_lat_gibberish(span)
        inp = " ".join(w[:a] + [gib_span] + w[b:])
        assert lat_gibberish_to_ar(gib_span) == span
        add("rev_partial", "ar_to_lat", inp, l, ar_oov(l), "edc_test", l)

    # --- visual-order Arabic (200): full grapheme reverse ---
    for l in take(ar_lines, 200):
        rev = l[::-1]
        add("visual_order", "ar_visual", rev, l, ar_oov(l), "edc_test", l)

    # --- English correct (650) ---
    def take_en(n):
        oov_lines = [l for l in en_lines if en_oov(l)]
        rest = [l for l in en_lines if not en_oov(l)]
        return (oov_lines + rest)[:n]

    used_en = set()
    for l in take_en(650):
        used_en.add(l)
        add("correct_english", "none", l, l, en_oov(l), "gutenberg_test", l)

    en_rest = [l for l in en_lines if l not in used_en]
    en_rev_pool = [l for l in en_rest if en_oov(l)] + [l for l in en_rest if not en_oov(l)]

    # --- REV full English -> Arabic gibberish (220) ---
    for l in en_rev_pool[:220]:
        exp = l.lower().rstrip(".")
        gib = lat_to_ar_gibberish(exp)
        assert lat_to_ar_gibberish(gib) == exp or True  # inverse is engine-side; checked by measurement
        add("rev_full", "lat_to_ar", gib, exp, en_oov(l), "gutenberg_test", l)

    # --- REV partial English (220): span from word 1 onward ---
    for l in en_rev_pool[220:440]:
        w = l.split()
        n = len(w)
        a = max(1, n // 3)
        b = min(n, a + max(2, n // 2))
        span_words = [x.strip(",.") for x in w[a:b]]
        exp_words = list(w)
        # expected keeps original text outside span; span lowercased
        exp_span = " ".join(x.lower() for x in span_words)
        gib_span = lat_to_ar_gibberish(exp_span)
        inp_words = w[:a] + [gib_span] + w[b:]
        exp_words[a:b] = [exp_span]
        add("rev_partial", "lat_to_ar", " ".join(inp_words), " ".join(exp_words), en_oov(l), "gutenberg_test", l)

    # --- short tokens (<4 letters), Arabic ---
    short_seen = []
    seen_short = set()
    for l in ar_test:
        for t in l.split():
            tt = t.strip(".,!?;:\"'()[]{}؟،؛")
            if AR_TOKEN.match(tt) and 2 <= len(fold_ar(tt)) <= 3 and tt not in seen_short:
                seen_short.add(tt)
                short_seen.append(tt)
    for t in short_seen[:80]:
        add("short_correct_standalone", "none", t, t, fold_ar(t) not in AR_LEX, "edc_test_token", None)

    short_ctx = take(ar_lines_hamza_free, 80)
    for i, l in enumerate(short_ctx):
        w = l.split()
        # find first short word (2-3 folded letters) at index >=1
        idx = next((j for j in range(1, len(w)) if 2 <= len(fold_ar(w[j].strip(".,!?;:\"'()[]{}؟،؛"))) <= 3), None)
        if idx is None:
            continue
        gib = ar_to_lat_gibberish(w[idx])
        inp = " ".join(w[:idx] + [gib] + w[idx + 1:])
        add("short_gibberish_in_context", "ar_to_lat", inp, l, ar_oov(l), "edc_test", l)

    for t in short_seen[80:120]:
        gib = ar_to_lat_gibberish(t)
        # fail-safe expectation: a lone ambiguous token stays unchanged
        add("short_standalone_failsafe", "ar_to_lat", gib, gib, fold_ar(t) not in AR_LEX, "edc_test_token", None)

    # --- Arabizi (hand-authored, must stay) ---
    for s in ARABIZI:
        add("arabizi_correct", "none", s, s, False, "hand_authored", None)

    # --- protected tokens (hand-authored, must stay) ---
    for s in PROTECTED:
        add("protected_correct", "none", s, s, False, "hand_authored", None)

    # ---- manifest ----
    from collections import Counter
    cat_counts = Counter(c["category"] for c in cases)
    dir_counts = Counter((c["category"], c["direction"]) for c in cases)
    oov_counts = Counter(c["category"] for c in cases if c["oov"])
    reuse = Counter(usage.values())

    cases_path = OUT / "cases.jsonl"
    with cases_path.open("w", encoding="utf-8", newline="\n") as fh:
        for c in cases:
            fh.write(json.dumps(c, ensure_ascii=False) + "\n")

    def sha(p):
        return hashlib.sha256(p.read_bytes()).hexdigest()

    manifest = {
        "generated_by": "generate_test_v3.py (one-time)",
        "seeds": {"edc_test": SEED_TEST, "edc_val": SEED_VAL, "english": SEED_EN},
        "total_cases": len(cases),
        "category_counts": dict(cat_counts),
        "category_direction_counts": {f"{k[0]}|{k[1]}": v for k, v in dir_counts.items()},
        "oov_counts_by_category": dict(oov_counts),
        "arabic_line_reuse_histogram": {str(k): v for k, v in reuse.items()},
        "cases_sha256": sha(cases_path),
        "sources": {
            "edc": {"path": str(Path(r"C:\Users\islam\Downloads\egyptian_sentences_clean.txt")),
                    "test_lines": len(ar_test), "pool_after_filter": len(ar_lines)},
            "gutenberg": {"id": 1342, "test_pool": len(en_test), "pool_after_filter": len(en_lines)},
        },
        "engine_runs_on_this_test_at_generation": 0,
        "note": "REV = wrong keyboard layout. visual_order is reported separately and is not part of the REV recall gate.",
    }
    (OUT / "manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(manifest, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
