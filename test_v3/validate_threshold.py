"""Validation-only threshold analysis (never touches the test split).

Builds python replicas of the Arabic/English char-trigram scorers over
the candidate lexicon (curated + test_v3/output/arabic.txt for Arabic),
then measures on VALIDATION sentences:
- correct OOV tokens: fraction with avg <= thr (unprotected by the
  character model; the engine may still protect them via other gates,
  so this is an upper-bound proxy for false positives), and
- reversed OOV tokens: fraction with reversed avg > thr (wrongly
  protected), the recall-side proxy.
A 4-gram conditional model is scored the same way for comparison.
Costs: FP:FN = 10:1 (see EXPERIMENTS.md). Output: JSON + table.
"""
import json
import math
import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from split_common import REPO, curated_arabic_folded, edc_split, english_split, fold_ar  # noqa: E402

AR_TOKEN = re.compile(r"^[\u0621-\u064A\u066E-\u06D3]+$")
OUT = Path(__file__).resolve().parent


class NGram:
    def __init__(self, words, n):
        self.n = n
        self.counts = Counter()
        self.ctx = Counter()
        self.vocab = set()
        for w in words:
            chars = list(w)
            self.vocab.update(chars)
            padded = ["^"] * (n - 1) + chars
            for i in range(len(padded) - n + 1):
                self.counts[tuple(padded[i:i + n])] += 1
                self.ctx[tuple(padded[i:i + n - 1])] += 1
        self.V = max(len(self.vocab), 1)

    def avg(self, chars):
        if len(chars) < self.n:
            return None
        padded = ["^"] * (self.n - 1) + list(chars)
        s = 0.0
        for i in range(len(padded) - self.n + 1):
            key = tuple(padded[i:i + self.n])
            c = tuple(padded[i:i + self.n - 1])
            s += math.log((self.counts.get(key, 0) + 0.1) / (self.ctx.get(c, 0) + 0.1 * self.V))
        return s / len(chars)


def quantiles(scores):
    s = sorted(scores)
    def q(p):
        return s[min(len(s) - 1, max(0, int(p * len(s))))]
    return {str(p): round(q(p), 3) for p in (0.001, 0.005, 0.01, 0.05, 0.5)}


def frac_below(scores, thr):
    return sum(1 for x in scores if x <= thr) / len(scores) if scores else 0.0


def frac_above(scores, thr):
    return sum(1 for x in scores if x > thr) / len(scores) if scores else 0.0


def arabic_part():
    cand = REPO / "test_v3/output/arabic.txt"
    lex = {fold_ar(w.strip()) for w in cand.read_text(encoding="utf-8").splitlines() if w.strip()}
    lex |= curated_arabic_folded()
    lex.discard("")
    _, val, _ = edc_split()
    oov_tokens, in_tokens = [], []
    for line in val:
        for tok in line.split():
            t = tok.strip(".,!?;:\"'()[]{}؟،؛")
            if not AR_TOKEN.match(t):
                continue
            f = fold_ar(t)
            if len(f) <= 3:
                continue
            (in_tokens if f in lex else oov_tokens).append(f)
    res = {"lexicon_types": len(lex), "val_oov_tokens_len_gt3": len(oov_tokens), "val_inlex_tokens_len_gt3": len(in_tokens)}
    for n in (3, 4):
        model = NGram(sorted(lex), n)
        corr = [model.avg(list(t)) for t in oov_tokens]
        corr = [c for c in corr if c is not None]
        rev = [model.avg(list(t[::-1])) for t in oov_tokens]
        rev = [r for r in rev if r is not None]
        entry = {
            "correct_oov_quantiles": quantiles(corr),
            "sweep": [],
        }
        for ti in range(-45, -14, 2):
            thr = ti / 10.0
            entry["sweep"].append({
                "thr": thr,
                "correct_oov_unprotected_pct": round(100 * frac_below(corr, thr), 2),
                "reversed_protected_pct": round(100 * frac_above(rev, thr), 2),
            })
        # threshold where correct-OOV unprotected hits 0.5% (validation FP budget proxy)
        srt = sorted(corr)
        thr05 = srt[max(0, int(0.005 * len(srt)) - 1)] if srt else None
        entry["thr_at_0.5pct_correct_unprotected"] = thr05
        if thr05 is not None:
            entry["reversed_protected_pct_at_thr05"] = round(100 * frac_above(rev, thr05), 2)
        res[f"{n}gram"] = entry
    return res


def english_part():
    src = (REPO / "crates/bidifix-core/src/layout.rs").read_text(encoding="utf-8")
    m = re.search(r"const EN_CURATED_WORDS: &\[&str\] = &\[(.*?)\];", src, re.S)
    curated = {w.lower() for w in re.findall(r'"([^"]+)"', m.group(1))} if m else set()
    lex = {w.strip().lower() for w in (REPO / "crates/bidifix-core/data/english.txt").read_text(encoding="utf-8").splitlines() if w.strip()}
    lex |= curated
    corpus = sorted({w for w in lex if w})
    val, _ = english_split()
    oov = []
    for line in val:
        for tok in re.findall(r"[A-Za-z']+", line):
            t = tok.lower()
            if len(t) > 3 and t not in lex:
                oov.append(t)
    res = {"lexicon_types": len(lex), "val_oov_tokens_len_gt3": len(oov)}
    for n in (3, 4):
        model = NGram(corpus, n)
        corr = [model.avg(list(t)) for t in oov]
        corr = [c for c in corr if c is not None]
        rev = [model.avg(list(t[::-1])) for t in oov]
        rev = [r for r in rev if r is not None]
        entry = {"correct_oov_quantiles": quantiles(corr), "sweep": []}
        for ti in range(-50, -24, 2):
            thr = ti / 10.0
            entry["sweep"].append({
                "thr": thr,
                "correct_oov_unprotected_pct": round(100 * frac_below(corr, thr), 2),
                "reversed_protected_pct": round(100 * frac_above(rev, thr), 2),
            })
        srt = sorted(corr)
        thr05 = srt[max(0, int(0.005 * len(srt)) - 1)] if srt else None
        entry["thr_at_0.5pct_correct_unprotected"] = thr05
        if thr05 is not None:
            entry["reversed_protected_pct_at_thr05"] = round(100 * frac_above(rev, thr05), 2)
        res[f"{n}gram"] = entry
    return res


def main():
    out = {"arabic": arabic_part(), "english": english_part()}
    (OUT / "validation_thresholds.json").write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
    for lang in ("arabic", "english"):
        print(f"== {lang} ==")
        part = out[lang]
        print({k: v for k, v in part.items() if not k.endswith("gram")})
        for n in ("3gram", "4gram"):
            e = part[n]
            print(n, "quantiles:", e["correct_oov_quantiles"], "thr@0.5%:", e["thr_at_0.5pct_correct_unprotected"],
                  "rev_protected%@thr05:", e.get("reversed_protected_pct_at_thr05"))
            for row in e["sweep"]:
                print(f"  thr {row['thr']:+.1f}  correct_unprotected {row['correct_oov_unprotected_pct']:.2f}%  reversed_protected {row['reversed_protected_pct']:.2f}%")


if __name__ == "__main__":
    main()
