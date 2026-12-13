# Experiments log

One change at a time, measured before/after. Dev sets (battery v1 in
`tools/accuracy-battery.mjs`, battery v2 in `tools/heldout-battery.mjs`)
may be re-run freely; the sealed test set in `test_v3/` is run **once**
per report. Numbers below state which set they came from. Retrospective
entries (marked R) are reconstructed from prior commit/report history;
new entries are measured at the time of writing.

Terminology (playbook section 2): **REV / wrong-layout** = text typed
with the wrong keyboard layout active (Arabic keys while meaning
English, or vice versa). **Visual-order** = text already reversed for
display (PDF/legacy copies). The two are different failure modes and
are reported separately; battery v2's "REV" category is visual-order.

Cost model (playbook section 1): changing correct text (false
positive) costs ~10x missing a conversion. Thresholds are chosen from
the false-positive budget on validation data, not from a balanced
accuracy point. Pre-declared publish gates for the v3 report:
false-positive upper 95% CI bound <= 0.5% on correct sentences, and
wrong-layout recall >= 95% on full and partial conversions per
direction. Missing either gate means the recommendation is
"do not publish" for that change.

## R1 — Line completion without token-count gates (dev v1)

- Hypothesis: per-token gates reject short/inflected words at the end
  of wrong-layout lines; aggregate line evidence (hint) is the right
  signal, then every incorrect token in that script converts.
- Numbers (dev v1, 145 cases): 129/145 (89.0%) -> 143/145 (98.6%) on
  build 315b2d5. Dev set: cases were inspected during fixing, so this
  number is optimistically biased and is not a generalization claim.
- Decision: kept. v1 frozen as dev set from 2026-12-13.

## R2 — Lexicon expansion from frequency lists (dev v1/v2)

- Change: Arabic lexicon 667 curated + FrequencyWords top-25k +
  CAMeL DA top-25k + user real-dialect lists (~76k types); English
  10k -> 22k. Fabricated conjugations excluded (9-24% attested).
- Side effect found by CI: short junk tokens from the merged lists
  (e.g. folded 2-letter Arabic, `hd`) acted as dictionary words and
  blocked legitimate conversions. Fix: external merges require
  folded length >= 3; English additions require a vowel/y or len>=3.
- Numbers: CI red on 46db974/d954f37 era, then green after cleanup
  except R3. Battery v2 false positives stayed 0/40.
- Decision: kept, with the short-token cleanup. Lexicon provenance in
  DATA_SOURCES.md; per-source attribution moves to ATTRIBUTION.md.

## R3 — Hint-opposite name tier (dev v1 test)

- Hypothesis: in a line whose hint points ToLatin, a 5+-key Arabic
  token whose Latin reading is a plausible vowel-bearing name
  converts even when the token itself is in the Arabic frequency
  lexicon (scores across lexicons are not comparable).
- Result: the line case passed; the standalone case
  (`شلايخ` alone, layout-only preset) still failed because the
  explicit-layout pass treats any dictionary word as correct.
  CI run 49157402947 failed that single test. Standalone token is
  attested in CAMeL DA (rank 27368, freq 20149) but its Arabic
  trigram average is -3.61 (implausible spelling).
- Follow-up change (f75fa97): in the explicit pass only, a token
  whose only evidence is dictionary presence while trigram average
  <= -3.2 does not count as correct. Normal paths unchanged.
  Status: pushed, CI pending at time of writing — not yet measured.
- Decision: pending CI + dev batteries on the new WASM.

## R4 — Visual-order diagnosis, battery v2 REV 0/4 (dev v2)

- Diagnosis (python trigram replica on the shipped lexicon):
  reversed tokens in the 4 visual-order sentences score implausible
  (-2.69..-4.66; 17 of 20 tokens below -2.73) while the expected
  tokens are mostly dictionary words or plausible. The per-word
  trigram veto is therefore not the blocker; the blocker is stage
  interaction (layout flips individual tokens before the visual
  span sees the original order). Code already defers same-script
  layout flips on multi-word Arabic lines when the visual stage
  will run (`allow_same_script` in layout.rs).
- Status: re-measure battery v2 on the first green WASM from R3.
  v2 is a dev set; its REV category is visual-order, not
  wrong-layout recall (see terminology note above).

## R5 — Phrases from the Egyptian sentences file (dev v2)

- Change: 245 folded bigrams (freq >= 20) extracted from all 11,736
  EDC lines into `data/arabic_phrases.txt`, used by the visual stage.
- Problem (contamination): bigrams were extracted from the full
  file, including lines that will now be sealed in test v3.
- Decision: rebuild phrases from the train split only (see
  test_v3/rebuild_phrases.py) before any v3 measurement; the old
  file is superseded, not edited by hand.

## New entries append below this line.
