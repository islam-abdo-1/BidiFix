"""Data-cleaning audit (playbook section 14, step 1: measure, delete nothing).

Reads the two sentence corpora under evaluation and the shipped lexicon
files, and reports exact counts for: total lines, exact-unique lines,
normalized-unique lines (fold_arabic + whitespace collapse + repeated
letters compressed to at most two), near-duplicate line pairs
(word-set Jaccard > 0.9, candidates via MinHash LSH bands), and the
noise categories listed in the playbook. Writes data_audit.json plus
two manual-review samples (100 kept / 100 excluded-candidate lines,
seed fixed). The originals are never modified.
"""
import hashlib
import json
import random
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

SEED = 20261213
EDC = Path(r"C:\Users\islam\Downloads\egyptian_sentences_clean.txt")
GUT = Path(r"C:\Users\islam\AppData\Local\Temp\opencode\pride-and-prejudice.txt")
REPO = Path(__file__).resolve().parent.parent
OUT = Path(__file__).resolve().parent


def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def fold_ar(word: str) -> str:
    out = []
    for ch in word:
        o = ord(ch)
        if ch == "ـ" or (0x064B <= o <= 0x065F) or (0x0610 <= o <= 0x061A) or o == 0x0670 or (0x06D6 <= o <= 0x06ED) or (0x08D3 <= o <= 0x08FF):
            continue
        ch = {"أ": "ا", "إ": "ا", "آ": "ا", "ٱ": "ا", "ى": "ي", "ة": "ه", "ؤ": "و", "ئ": "ي"}.get(ch, ch)
        out.append(ch)
    return "".join(out)


def compress_repeats(word: str) -> str:
    out = []
    run = 0
    prev = None
    for ch in word:
        if ch == prev:
            run += 1
        else:
            run = 1
            prev = ch
        if run <= 2:
            out.append(ch)
    return "".join(out)


def norm_line(line: str) -> str:
    toks = [compress_repeats(fold_ar(t.strip(".,!?;:\"'()[]{}؟،؛"))) for t in line.split()]
    return " ".join(t for t in toks if t)


AR_RE = re.compile(r"[\u0621-\u064A\u066E-\u06D3]")
LAT_RE = re.compile(r"[A-Za-z]")
DIGIT_RE = re.compile(r"\d")
URL_RE = re.compile(r"(https?://|www\.)", re.I)
EMAIL_RE = re.compile(r"[^@\s]+@[^@\s]+\.[^@\s]+")
REPEAT_WORD_RE = re.compile(r"\b(\S+)(\s+\1\b)+", re.I)


def noise_counts(lines):
    c = Counter()
    examples = defaultdict(list)
    for line in lines:
        toks = line.split()
        if not line.strip():
            c["empty_lines"] += 1
            continue
        if len(toks) < 3:
            c["lines_lt_3_words"] += 1
        if not AR_RE.search(line) and not LAT_RE.search(line):
            c["no_letter_lines"] += 1
            if len(examples["no_letter_lines"]) < 3:
                examples["no_letter_lines"].append(line)
        if REPEAT_WORD_RE.search(line):
            c["lines_with_consecutive_repeated_word"] += 1
        for tok in toks:
            if URL_RE.search(tok):
                c["url_tokens"] += 1
            if EMAIL_RE.search(tok):
                c["email_tokens"] += 1
            if tok.startswith("@"):
                c["mention_tokens"] += 1
            if PHONE_RE.search(tok):
                c["phone_like_tokens"] += 1
            if AR_RE.search(tok) and LAT_RE.search(tok):
                c["mixed_script_tokens"] += 1
                if len(examples["mixed_script_tokens"]) < 5:
                    examples["mixed_script_tokens"].append(tok)
            if LAT_RE.search(tok) and DIGIT_RE.search(tok):
                c["arabizi_like_tokens"] += 1
                if len(examples["arabizi_like_tokens"]) < 5:
                    examples["arabizi_like_tokens"].append(tok)
            if re.search(r"(.)\1\1", tok):
                c["tokens_repeated_letter_ge3"] += 1
            if AR_RE.search(tok) and not LAT_RE.search(tok):
                c["arabic_tokens"] += 1
            elif LAT_RE.search(tok) and not AR_RE.search(tok):
                c["latin_tokens"] += 1
    return c, examples


PHONE_RE = re.compile(r"^[+\d][\d\- ]{6,}\d$|^\d{7,}$")


def near_dup_pairs(lines, norms, threshold=0.9):
    # MinHash over word sets, 32 hashes, 8 bands of 4 rows (deterministic).
    rng = random.Random(SEED)
    coeffs = [(rng.randrange(1, 1 << 61), rng.randrange(0, 1 << 61)) for _ in range(32)]
    def h(word: str) -> int:
        return int.from_bytes(hashlib.md5(word.encode("utf-8")).digest()[:8], "little")

    word_hash = {}
    def wh(w):
        if w not in word_hash:
            word_hash[w] = h(w)
        return word_hash[w]

    buckets = defaultdict(list)
    word_sets = []
    for idx, norm in enumerate(norms):
        ws = set(norm.split())
        word_sets.append(ws)
        if not ws:
            continue
        sig = [min((a * wh(w) + b) % (1 << 61) for w in ws) for a, b in coeffs]
        for band in range(8):
            key = (band, tuple(sig[band * 4:(band + 1) * 4]))
            buckets[key].append(idx)
    pairs = set()
    for idxs in buckets.values():
        if len(idxs) < 2 or len(idxs) > 60:
            continue
        for i in range(len(idxs)):
            for j in range(i + 1, len(idxs)):
                a, b = word_sets[idxs[i]], word_sets[idxs[j]]
                if not a or not b:
                    continue
                jac = len(a & b) / len(a | b)
                if jac > threshold:
                    pairs.add((idxs[i], idxs[j], round(jac, 3)))
    return sorted(pairs)


def audit_corpus(name, lines):
    norms = [norm_line(l) for l in lines]
    exact_unique = len(set(lines))
    norm_unique = len(set(norms))
    noise, examples = noise_counts(lines)
    pairs = near_dup_pairs(lines, norms)
    report = {
        "name": name,
        "total_lines": len(lines),
        "exact_unique": exact_unique,
        "exact_duplicates": len(lines) - exact_unique,
        "normalized_unique": norm_unique,
        "normalized_duplicates": len(lines) - norm_unique,
        "near_duplicate_pairs_jaccard_gt_0.9": len(pairs),
        "near_duplicate_sample": pairs[:10],
        "noise": dict(noise),
        "noise_examples": dict(examples),
    }
    return report, pairs


def audit_wordlist(rel):
    p = REPO / rel
    lines = [l.strip() for l in p.read_text(encoding="utf-8", errors="ignore").splitlines() if l.strip()]
    folded = [fold_ar(l) for l in lines]
    return {
        "file": rel,
        "sha256": sha256(p),
        "total": len(lines),
        "exact_unique": len(set(lines)),
        "folded_unique": len(set(folded)),
        "folded_duplicates": len(lines) - len(set(folded)),
        "short_lt3_folded": sum(1 for f in folded if len(f) < 3),
    }


def main():
    edc_lines = [l.strip() for l in EDC.read_text(encoding="utf-8", errors="ignore").splitlines() if l.strip()]
    edc_report, edc_pairs = audit_corpus("egyptian_sentences_clean.txt (EDC)", edc_lines)
    edc_report["sha256"] = sha256(EDC)

    gut_text = GUT.read_text(encoding="utf-8", errors="ignore")
    start = gut_text.find("It is a truth universally acknowledged")
    body = gut_text[start:] if start > 0 else gut_text
    end = body.find("End of the Project Gutenberg")
    if end > 0:
        body = body[:end]
    flat = " ".join(body.split())
    gut_lines = [s.strip() for s in re.findall(r"[^.!?]{30,300}[.!?]", flat)]
    gut_report, _ = audit_corpus("pride-and-prejudice.txt (Gutenberg #1342)", gut_lines)
    gut_report["sha256"] = sha256(GUT)

    wordlists = [
        audit_wordlist("crates/bidifix-core/data/arabic.txt"),
        audit_wordlist("crates/bidifix-core/data/english.txt"),
        audit_wordlist("crates/bidifix-core/data/arabic_phrases.txt"),
    ]

    # Manual-review samples: 100 random kept lines + 100 random
    # excluded-candidate lines (PII-bearing, <3 words, or in a
    # near-duplicate pair), seed fixed.
    in_pair = set()
    for a, b, _ in edc_pairs:
        in_pair.add(a); in_pair.add(b)
    phone_or_pii = re.compile(r"https?://|www\.|@|\d{7,}")
    excluded_idx = [i for i, l in enumerate(edc_lines)
                    if i in in_pair or len(l.split()) < 3 or phone_or_pii.search(l)]
    kept_idx = [i for i in range(len(edc_lines)) if i not in set(excluded_idx)]
    rng = random.Random(SEED)
    kept_sample = rng.sample(kept_idx, min(100, len(kept_idx)))
    excl_sample = rng.sample(excluded_idx, min(100, len(excluded_idx)))
    (OUT / "manual_sample_kept.txt").write_text(
        "\n".join(edc_lines[i] for i in kept_sample) + "\n", encoding="utf-8")
    (OUT / "manual_sample_excluded.txt").write_text(
        "\n".join(edc_lines[i] for i in excl_sample) + "\n", encoding="utf-8")

    full = {
        "seed": SEED,
        "corpora": [edc_report, gut_report],
        "wordlists": wordlists,
        "excluded_candidate_lines": len(excluded_idx),
        "kept_lines": len(kept_idx),
    }
    (OUT / "data_audit.json").write_text(json.dumps(full, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(full, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
