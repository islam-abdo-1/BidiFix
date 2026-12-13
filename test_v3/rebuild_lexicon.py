"""Exclude test/val-only EDC words from the shipped Arabic lexicon.

Provenance by line range in data/arabic.txt (verified against the
build scripts' recorded counts): lines 1-50000 = FrequencyWords
top-25k + CAMeL DA top-25k (external, kept as-is); lines 50001+ =
user real-dialect lists + colloquial tokens (23205 + 3038), which
include EDC-derived vocabulary. A folded word that occurs in the
EDC test or validation split but never in the train split, and is
not in the external range or the curated script.rs list, is removed.
Original untouched; candidate written to test_v3/output/ with a log.
"""
import hashlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from split_common import REPO, curated_arabic_folded, edc_split, fold_ar  # noqa: E402

OUT = Path(__file__).resolve().parent / "output"
SRC = REPO / "crates/bidifix-core/data/arabic.txt"
AR_TOKEN = re.compile(r"^[\u0621-\u064A\u066E-\u06D3]+$")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def tokens_of(lines):
    out = set()
    for line in lines:
        for tok in line.split():
            t = tok.strip(".,!?;:\"'()[]{}؟،؛")
            if AR_TOKEN.match(t):
                f = fold_ar(t)
                if f:
                    out.add(f)
    return out


def main():
    OUT.mkdir(exist_ok=True)
    train, val, test = edc_split()
    train_toks = tokens_of(train)
    heldout_toks = tokens_of(val) | tokens_of(test)

    src_lines = [l.rstrip("\n") for l in SRC.read_text(encoding="utf-8").splitlines()]
    assert len(src_lines) == 76243, f"unexpected arabic.txt size {len(src_lines)}; provenance ranges changed"
    external_folded = {fold_ar(w.strip()) for w in src_lines[:50000] if w.strip()}
    curated = curated_arabic_folded()

    exclude = heldout_toks - train_toks - external_folded - curated
    kept, removed = [], []
    for i, w in enumerate(src_lines):
        if w.strip() and fold_ar(w.strip()) in exclude and i >= 50000:
            removed.append(w)
        else:
            kept.append(w)
    out_path = OUT / "arabic.txt"
    out_path.write_text("\n".join(kept) + "\n", encoding="utf-8", newline="\n")

    log = {
        "script": "rebuild_lexicon.py",
        "train_lines": len(train), "val_lines": len(val), "test_lines": len(test),
        "train_token_types": len(train_toks),
        "heldout_token_types": len(heldout_toks),
        "excluded_word_types": len(exclude),
        "input_file": str(SRC), "input_sha256": sha(SRC), "input_lines": len(src_lines),
        "output_file": str(out_path), "output_sha256": sha(out_path), "output_lines": len(kept),
        "removed_lines": len(removed),
        "removed_sample": removed[:20],
    }
    (OUT / "rebuild_lexicon.log.json").write_text(json.dumps(log, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(log, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
