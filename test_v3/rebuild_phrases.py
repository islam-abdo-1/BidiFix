"""Rebuild arabic_phrases.txt from the TRAIN split only.

Playbook 14.5: separate script, new output file, original untouched,
log with in/out counts and hashes. Folded adjacent-token bigrams with
both tokens >= 2 folded letters; default threshold freq >= 20 (same
as the shipped file's rule, so the only change is decontamination;
threshold variants are counted in the log for a later ablation).
"""
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from split_common import REPO, edc_split, fold_ar  # noqa: E402

OUT = Path(__file__).resolve().parent / "output"
SRC = REPO / "crates/bidifix-core/data/arabic_phrases.txt"
THRESHOLD = 20
AR_TOKEN = re.compile(r"^[\u0621-\u064A\u066E-\u06D3]+$")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def main():
    OUT.mkdir(exist_ok=True)
    train, val, test = edc_split()
    counts = Counter()
    for line in train:
        toks = []
        for tok in line.split():
            t = tok.strip(".,!?;:\"'()[]{}؟،؛")
            if AR_TOKEN.match(t) and len(fold_ar(t)) >= 2:
                toks.append(fold_ar(t))
        for a, b in zip(toks, toks[1:]):
            counts[f"{a} {b}"] += 1
    by_thr = {str(t): sum(1 for c in counts.values() if c >= t) for t in (20, 15, 12, 10, 8, 5)}
    chosen = sorted([p for p, c in counts.items() if c >= THRESHOLD], key=lambda p: (-counts[p], p))
    out_path = OUT / "arabic_phrases.txt"
    out_path.write_text("\n".join(chosen) + "\n", encoding="utf-8", newline="\n")

    # contamination check: every emitted phrase must occur in train,
    # and no emitted phrase may be test-only (i.e. absent from train).
    phrase_lines = set(chosen)
    log = {
        "script": "rebuild_phrases.py",
        "train_lines": len(train),
        "val_lines": len(val),
        "test_lines": len(test),
        "distinct_train_bigrams": len(counts),
        "counts_by_threshold": by_thr,
        "chosen_threshold": THRESHOLD,
        "phrases_written": len(chosen),
        "input_file": str(SRC),
        "input_sha256": sha(SRC),
        "input_lines": len(SRC.read_text(encoding="utf-8").splitlines()),
        "output_file": str(out_path),
        "output_sha256": sha(out_path),
        "all_phrases_from_train": phrase_lines <= set(counts.keys()),
    }
    (OUT / "rebuild_phrases.log.json").write_text(json.dumps(log, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(log, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
