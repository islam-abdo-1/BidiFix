"""Shared deterministic splits for test v3 and the validation analysis.

Split discipline (one-time, sealed before any engine measurement):
- EDC sentences (user-provided `egyptian_sentences_clean.txt`, 11,736
  unique lines, 0 exact duplicates — see data_audit.json): shuffle
  with SEED_TEST, first 10% = test pool; shuffle the rest with
  SEED_VAL, first 10% of the rest = validation pool; remainder =
  train pool (used to rebuild phrases and to decide word exclusion).
- English sentences (Project Gutenberg #1342, public domain): same
  idea with SEED_EN; test pool and validation pool are disjoint.
  The English lexicon/trigram model is not trained on this text, so
  the remaining sentences are simply unused.

No engine code is run by this module. Every script that imports it
must produce identical splits from the same inputs.
"""
import random
import re
from pathlib import Path

SEED_TEST = 20261213
SEED_VAL = 20261214
SEED_EN = 20261215
SEED_EN_FP = 20261216

EDC_PATH = Path(r"C:\Users\islam\Downloads\egyptian_sentences_clean.txt")
GUT_PATH = Path(r"C:\Users\islam\AppData\Local\Temp\opencode\pride-and-prejudice.txt")
REPO = Path(__file__).resolve().parent.parent


def fold_ar(word: str) -> str:
    out = []
    for ch in word:
        o = ord(ch)
        if ch == "ـ" or (0x064B <= o <= 0x065F) or (0x0610 <= o <= 0x061A) or o == 0x0670 or (0x06D6 <= o <= 0x06ED) or (0x08D3 <= o <= 0x08FF):
            continue
        ch = {"أ": "ا", "إ": "ا", "آ": "ا", "ٱ": "ا", "ى": "ي", "ة": "ه", "ؤ": "و", "ئ": "ي"}.get(ch, ch)
        out.append(ch)
    return "".join(out)


def edc_lines():
    lines = [l.strip() for l in EDC_PATH.read_text(encoding="utf-8", errors="ignore").splitlines() if l.strip()]
    # exact-duplicate free (verified in audit); keep order-stable dedup anyway
    seen = set()
    out = []
    for l in lines:
        if l not in seen:
            seen.add(l)
            out.append(l)
    return out


def edc_split():
    lines = edc_lines()
    idx = list(range(len(lines)))
    random.Random(SEED_TEST).shuffle(idx)
    n_test = int(len(lines) * 0.10)
    test_idx = idx[:n_test]
    rest = idx[n_test:]
    random.Random(SEED_VAL).shuffle(rest)
    n_val = int(len(rest) * 0.10)
    val_idx = rest[:n_val]
    train_idx = rest[n_val:]
    pick = lambda ids: [lines[i] for i in ids]
    return pick(train_idx), pick(val_idx), pick(test_idx)


def english_sentences():
    text = GUT_PATH.read_text(encoding="utf-8", errors="ignore")
    start = text.find("It is a truth universally acknowledged")
    body = text[start:] if start > 0 else text
    end = body.find("End of the Project Gutenberg")
    if end > 0:
        body = body[:end]
    flat = " ".join(body.split())
    sents = []
    seen = set()
    for s in re.findall(r"[^.!?]{30,300}[.!?]", flat):
        s = s.strip()
        if s and s not in seen:
            seen.add(s)
            sents.append(s)
    return sents


def english_split():
    sents = english_sentences()
    idx = list(range(len(sents)))
    random.Random(SEED_EN).shuffle(idx)
    n_test = 1500
    n_val = 1000
    test_idx = idx[:n_test]
    val_idx = idx[n_test:n_test + n_val]
    pick = lambda ids: [sents[i] for i in ids]
    return pick(val_idx), pick(test_idx)


# Common abbreviations that end with a period. The old sentence regex
# split at these, turning "Mr. Darcy" into two entries and leaving
# fragments such as "and had Mr." in the English FP pool.
EN_ABBREVIATIONS = (
    "Mr.", "Mrs.", "Ms.", "Dr.", "St.", "Prof.", "Sr.", "Jr.",
    "etc.", "e.g.", "i.e.",
)


def english_full_sentences():
    """Extract sentences without splitting at abbreviations.

    Paragraphs are split first; known abbreviations are masked before
    the sentence boundary split, so a boundary only happens at terminal
    punctuation followed by a capital letter (or paragraph end).
    """
    text = GUT_PATH.read_text(encoding="utf-8", errors="ignore")
    start = text.find("It is a truth universally acknowledged")
    body = text[start:] if start > 0 else text
    end = body.find("End of the Project Gutenberg")
    if end > 0:
        body = body[:end]
    paras = [re.sub(r"\s+", " ", p).strip() for p in re.split(r"\n\s*\n", body) if p.strip()]
    out = []
    seen = set()
    for para in paras:
        masked = para
        for abbr in EN_ABBREVIATIONS:
            masked = masked.replace(abbr, abbr[:-1] + "\u0001")
        for sent in re.split(r"(?<=[.!?])\s+(?=[A-Z])", masked):
            sent = sent.replace("\u0001", ".").strip()
            if sent and sent not in seen:
                seen.add(sent)
                out.append(sent)
    return out


def english_fp_split(val_n=2000, test_n=1500):
    """Validation/test split for the full-sentence English FP pool.

    Separate seed and pool from english_split(): the REV lat->ar cases
    keep their original split, so only the FP pool changes.
    """
    sents = english_full_sentences()
    idx = list(range(len(sents)))
    random.Random(SEED_EN_FP).shuffle(idx)
    test_idx = idx[:test_n]
    val_idx = idx[test_n:test_n + val_n]
    pick = lambda ids: [sents[i] for i in ids]
    return pick(val_idx), pick(test_idx)


def curated_arabic_folded():
    src = (REPO / "crates/bidifix-core/src/script.rs").read_text(encoding="utf-8")
    m = re.search(r"const WORDS: &\[&str\] = &\[(.*?)\];", src, re.S)
    words = re.findall(r'"([^"]+)"', m.group(1)) if m else []
    return {fold_ar(w) for w in words if fold_ar(w)}


def arabic_lexicon_folded():
    p = REPO / "crates/bidifix-core/data/arabic.txt"
    return {fold_ar(w.strip()) for w in p.read_text(encoding="utf-8", errors="ignore").splitlines() if w.strip()}


def english_lexicon():
    p = REPO / "crates/bidifix-core/data/english.txt"
    return {w.strip().lower() for w in p.read_text(encoding="utf-8", errors="ignore").splitlines() if w.strip()}
