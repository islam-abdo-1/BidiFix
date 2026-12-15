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

## E6 — Validation threshold analysis (python replica, no test data)

- Method: validation split only (1,056 EDC lines; 1,597 OOV tokens
  with >3 folded letters). Arabic trigram replica over the candidate
  lexicon (curated + rebuilt arabic.txt). 4-gram scored identically.
- Arabic trigram at the current -2.73 line: 40.5% of correct
  validation OOV tokens score at/below the line (trigram alone would
  leave them unprotected); 7.1% of reversed tokens score above it.
  Reaching a 0.5% correct-unprotected proxy would require thr -4.47,
  where 90.5% of reversed tokens are (wrongly) protected. The
  trigram threshold therefore cannot meet both sides on its own —
  consistent with the real-data charts (35% correct lexicon words
  below the line, protected only by dictionary membership).
- 4-gram vs 3-gram at matched 0.5% correct-unprotected proxy:
  reversed-protected 95.4% (4-gram) vs 90.5% (3-gram) — no gain;
  at every swept threshold the two curves track within ~10-25
  points with no consistent winner. Decision: do not add a 4-gram;
  the character model stays a veto signal, not the decision.
- English trigram at -4.0: correct OOV unprotected 0.31% (978
  validation tokens), reversed-protected 76.3%. English threshold
  is not the binding constraint; short-token collisions are.
- Cost model FP:FN = 10:1. Decision: keep ARABIC_TRIGRAM_THRESHOLD
  at -2.73 for now; move the decision to sentence level (span
  evidence over consecutive tokens, Viterbi-style segmentation)
  instead of moving this line. Threshold ablation at the engine
  level (dev batteries) is still owed before the sealed run.

## E7 — Dev batteries on f75fa97 WASM (before rebuild/DP changes)

- verify-fix: 22/22. Dev v1: 143/145 (98.6%, biased dev number).
  Dev v2: FP 0/40 (0%, 95% upper bound ~7.5% by rule of three),
  CONV 11/12, visual-order 0/4.
- Visual-order failures decoded: REV2 token انزعاج is OOV in both
  orientations (tie between full-reverse and per-word candidates,
  wrong tie-break wins); REV3 candidate score 40 vs original 30
  fails the strict `> orig + 10` gate and the structural
  full-reverse gate because the tie winner is not the full reverse.
- Decision: fix visual candidate tie-breaking (prefer the
  full grapheme reverse on ties) as the next single change;
  remove the temporary diagnostic test in the same commit after
  reading its output (per playbook: diagnostics do not enter the
  regression suite).
- Amendment (diagnostic budget): three temporary-diagnostic CI
  cycles were spent on compile errors in the diagnostic test
  itself (missing imports, format placeholder, &String/&str types)
  and produced no data. Per instructions, diagnostic cycles stop
  here; the remaining question (one token in REV1) is settled by
  ordinary regression tests on `corrected_span` instead.
- Root cause confirmed by replica + membership checks: ties are
  real and frequent. Example: هيإ folds to هيا (both readings are
  dictionary words), so full-reverse and per-word-reversed score
  identically (60:60) and the later candidate wins. Same shape in
  REV2 (انزعاج/جاعزنا both OOV) and REV3 (40:40, then the strict
  `> orig + 10` gate and the full-reverse structural gate both
  depend on the tie winner being the full reverse).
- Rule implemented (general, no per-word exceptions): epsilon = 4
  (scores are 10/word and 25/phrase; <5 is below half a word of
  evidence). Ties within epsilon: full reverse wins when its
  structural span evidence holds (Arabic-score gain >= 60) in both
  modes; explicit mode then breaks remaining ties by structural
  priority (full > per-word-reversed > word-order > per-word);
  automatic mode without structural evidence fails safe (no change).
  Decision logic extracted to the pure function
  `select_span_candidate` with unit tests.
- Validation before (200 visual-order sentences from the EDC
  validation split, f75fa97 WASM): 11/200 = 5.5% [3.1, 9.6] Wilson.
  After: measurement pending on the fix build (same 200 sentences,
  same script). Decision pending that number.

## E8 — Local toolchain (attempts exhausted, CI fallback)

- Attempt 1: `rustup default stable` (ok, toolchain already present)
  + target wasm32-unknown-unknown (already up to date). `cargo test`
  then fails at link: `error: linker \`link.exe\` not found` (no VS
  Build Tools C++ option on this machine; no link.exe anywhere under
  Program Files VS paths).
- Attempt 2: rust-lld as linker. With `-C link-self-contained=yes`:
  `error: option \`-C link-self-contained\` is not supported on this
  target`. Without it, rust-lld runs but fails: `rust-lld: error:
  could not open 'kernel32.lib'` (no Windows SDK import libs).
- `cargo clippy` blocked separately by Smart App Control:
  `An Application Control policy has blocked this file. (os error
  4551)` on clippy-driver.exe. `cargo check` (native and wasm32)
  fails for the same root cause: dependency build scripts
  (proc-macro2/serde/quote) must be linked host executables.
- A winget MinGW-w64 install (~250MB) was started and stopped on
  instruction before completion; nothing was installed from it and
  the gnu toolchain was never installed. Nothing in this repo has
  been built with a gnu toolchain.
- Disk vs budget: the 2GB figure is the agreed download budget for
  dev data/models, not a disk limit. C: is 952.56GB total,
  471.65GB free. Downloads used so far stay dominated by the two
  Whisper models in temp (487,601,967 + 264,464,607 bytes) and small
  corpora (~0.74MB Gutenberg). The aborted MinGW zip is partial in
  the winget cache and will not be resumed.
- Decision (per instruction): local test/clippy gate replaced by
  `cargo check` where possible — here also impossible — so CI is
  the test/clippy path. The manual_map lint at visual.rs:283 is
  fixed by hand with `.map(...)` as CI suggested; CI remains the
  verification. No push bypasses CI afterwards.

## E9 — Explicit-mode parameter (PLANNED, not implemented)

- Drafted locally (explicit `FixOptions.explicit_visual` field
  defaulting to automatic, exact-tie instead of epsilon,
  permutation-invariant selection, WASM `fix_text_preset`) and
  then reverted uncommitted on instruction: B and C measurements
  come first, because they decide whether the tie rule is even
  the root cause. No code from this entry is in the tree.
- Planned semantics when implemented: automatic ties without
  structural evidence fail safe; explicit ties break by structural
  priority full-reverse > per-word-reversed > word-order > per-word.
  Scores are sums of 10s and 25s (smallest nonzero difference 5),
  so epsilon=4 is exactly an equality test; the planned rename
  makes that explicit.

## E10 — Validation B/C on build 7d72724 (auto mode only)

Build: WASM artifact from CI run 49164386982 (HEAD 7d72724 =
a217db4 tie fix + clippy .map()). Manual mode: not measurable —
the WASM build has no preset export (fix_text_preset is part of
the deferred D). All sets are EDC/Gutenberg VAL splits; nothing
from test v3 (not generated) was run.

- visual-order (n=200): 190/200 = 95.0%, Wilson 95% CI [91.0, 97.3].
  Same construction pre-tie-fix was 11/200 = 5.5% [3.1, 9.6].
- FP correct sentences (auto): Arabic changed 14/748 = 1.87%
  [1.12, 3.12]; English changed 27/262 = 10.31% [7.18, 14.58] —
  all 27 end with the abbreviation fragment "Mr." (sentence-split
  artifact of the pool; excluding those, 0/235 changed); mixed
  changed 10/748 = 1.34% [0.73, 2.44]; combined changed
  51/1758 = 2.90% [2.21, 3.79]. All far above a 0.5% gate.
- Arabic FP root cause (replica-verified on the failing cases):
  13/14 outputs are the exact word-reverse of a correct sentence.
  Dictionary score is identical forwards and backwards (same
  words); the original has 0-1 known bigrams, the reversal has
  1-2 accidental known bigrams, and one accidental phrase (+25)
  beats the `> orig + 10` gate. Order evidence in span scoring is
  exactly the 320-phrase list, nothing else.
- Wrong-layout recall (auto): ar->lat full 131/200 = 65.5%
  [58.7, 71.7]; ar->lat partial 80/200 = 40.0% [33.5, 46.9];
  lat->ar full 83/200 = 41.5% [34.9, 48.4]; lat->ar partial
  30/62 = 48.4% [36.4, 60.6]. None approaches 95%.
- Visual failures (10/200) classified: normalization-only
  (presentation forms correctly NFKC'd, byte-fail) 2; punctuation
  token placement (·, quote boundary) 2; long-span partial accept
  2; no candidate accepted despite high replica scores 3;
  order fixed but both-readings-common tokens unflipped 1.
- Evidence sizes (python replica of the shipped sets):
  COMMON_ARABIC_WORDS = 76,910 folded types (706 curated entries
  + 76,243 arabic.txt lines); COMMON_ARABIC_PHRASES = 320 folded
  (75 curated + 245 file). score_sequence uses the full word
  lexicon but no LM term; order sensitivity comes only from the
  320 phrases.
- Conclusion for the D decision: the tie fix clearly works for
  visual-order (5.5% -> 95.0% on validation), but span scoring
  has a structural FP hole (accidental reversed phrase flips
  correct long sentences) and wrong-layout recall is far below
  gate. The binding constraint is evidence type (order-blind
  dict count + 320 phrases, no LM in span score), not lexicon
  size.

## E11 — REV failure classification (before fixes) + phrase-only gate

> Generator-affected (E15): these counts came from cases built
> with the old ar->lat parser that mapped ط to a backslash.
> Kept as history only; superseded by the clean E18
> classification.

Classification of the 338 validation REV failures from E10
(token-level buckets; a case can appear in several buckets):
layout-punctuation tokens 132, short tokens (<=3 letters) 236,
token-count changed 14, other mismatches 74, nothing converted
95 cases. By group: ar->lat full is punctuation-dominated
(67 tokens); lat->ar full is short-token-dominated (160);
ar->lat partial mostly converts nothing at all (95 cases);
lat->ar partial (n=62) is short-token-dominated (30).
Proper-name bucket: 0 by construction (expected English was
lowercased by the generator, so capitalized-name failures cannot
be separated by that heuristic).

Step-1 rule (this commit): a non-structural candidate needs
order evidence beyond the +10 score margin, in either of two
forms: (a) a strictly higher dictionary-word score than the
original, or (b) a net phrase gain of at least
ceil((words - 1) / 2). Rationale, stated from the scoring
structure rather than the failing cases: reversal is a claim
about word order, so it must make more words recognizable (a)
or match phrases at a rate chance cannot explain (b) — a span
offers (words - 1) adjacent pairs, so one accidental bigram in
a long span is expected under the null, while in a two-word
span the single pair is the whole order decision. (A first
draft requiring (a) alone broke two pre-existing tests where
layout had already fixed the letters and only word order was
wrong in a two-word span; form (b) keeps those while still
blocking the long-span accidental-phrase flips.) The structural
full-reverse path (whole-span Arabic-score gain >= 60) is
unchanged because its gain aggregates every word.
Tests: phrase-only gain rejected at n=6 in both modes and
accepted at n=2, dict-gain accepted, structural path preserved,
permutation invariance of the selected text, and the E10 FP
sentence ("انا توهت تاني من الحكاية اصلا") stays unchanged
end-to-end.

## E12 — Abbreviation pattern protection

Rule (pattern, not a word list): a token is an abbreviation when
it ends in `.` and its core is short alphabetic — capitalized
(<=5 letters: Mr./Mrs./Ms./Dr./Prof./St.), a dotted sequence of
alphabetic parts (e.g./i.e.), or the lowercase short forms
etc./vs. Applied in is_correct_english, convert_token,
completion_eligible (which otherwise bypasses via layout-punct),
and detect_direction voting. Trade-off accepted and documented
in code: a capitalized <=5-letter gibberish token ending in a
period is also protected; wrong-layout tokens are overwhelmingly
lowercase or Arabic-script, so the cost is a missed conversion
in a rare shape, never a wrong conversion.
Tests: Mr./Dr./e.g./etc. survive end-to-end, mixed-line survival,
pattern both ways (hello./lvpfh./bare Mr are not abbreviations).

## E13 — Step-1 eligibility condition (verbatim) + mini re-measure

Condition in `select_span_candidate` (after the scaling fix):
non-structural eligibility requires ALL of score >= 25,
score > original + 10, and (dict_score > original_dict_score
OR net phrase gain >= ceil((span_words - 1) / 2)). The
dictionary comparison is strict (>), never >=: a tied dictionary
score contributes no word evidence, so the phrase term must carry
the order claim at the scaled rate. The structural full-reverse
path (score >= 20 with whole-span Arabic gain >= 60) is separate
and unchanged.

Legitimate-reversal guard test:
`repairs_genuinely_reversed_known_sentences_in_auto` covers the
two shapes the phrase gate must not break — letters+order
reversed with dictionary gain (ملاعلاب ابحرم), and order-only
reversed two-word spans with tied dictionary and one net phrase
(العالم مرحبا).

Mini re-measure on the step-1 WASM build (b8f97b3, CI artifact),
validation only, automatic mode, Wilson 95%:
- visual-order n=200: 190/200 = 95.0% [91.04, 97.26] — unchanged
  from E10 (190/200). Not below the 90% stop line.
- FP correct Arabic n=748: changed 1/748 = 0.13% (changed-rate CI
  approx [0.02, 0.75]), down from 14/748 = 1.87% [1.12, 3.12].
  Stop conditions (visual < 90% or FP not improved) not triggered.

Provenance of the regression sentence in
`correct_sentence_with_accidental_reversed_phrase_stays`:
"انا توهت تاني من الحكاية اصلا" is an EDC validation-split line
(one of the 14 FP failures in E10, from the validation pool in
gen-b-cases). It is a dev regression case only. Validation and
test splits are disjoint by construction (split_common), so this
line cannot appear in a future sealed v3.

## E14 — Full B re-measure after steps 1+2 (build f278679)

Same validation cases as E10, automatic mode, Wilson 95%.
Step 2 (abbreviations) had already been pushed (d0fd05d) when
the step-1 verification was requested; f278679 adds only the
legitimate-reversal test, engine code identical to d0fd05d.

| group | before (E10) | after steps 1+2 |
|---|---|---|
| visual-order | 190/200 95.0% [91.0,97.3] | 190/200 95.0% [91.0,97.3] |
| FP Arabic changed | 14/748 1.87% [1.12,3.12] | 1/748 0.13% [0.02,0.75] |
| FP English changed | 27/262 10.31% [7.18,14.58] | 1/262 0.38% [0.07,2.13] |
| FP mixed changed | 10/748 1.34% [0.73,2.44] | 2/748 0.27% [0.07,0.97] |
| FP all correct changed | 51/1758 2.90% [2.21,3.79] | 4/1758 0.23% [0.09,0.58] |
| REV full ar->lat | 131/200 65.5% | 133/200 66.5% [59.7,72.7] |
| REV partial ar->lat | 80/200 40.0% | 81/200 40.5% [33.9,47.4] |
| REV full lat->ar | 83/200 41.5% | 83/200 41.5% [34.9,48.4] |
| REV partial lat->ar | 30/62 48.4% | 34/62 54.8% [42.5,66.6] |

> Generator-affected rows: the ar->lat REV numbers above were
> measured on cases built by the old parser (E15). They are
> historical and superseded by E18. The lat->ar REV rows and the
> FP rows are unaffected by the generator artifact.

Reading: the two FP mechanisms are closed (accidental reversed
phrase; abbreviation tokens). The combined FP point estimate is
now below 0.5% but its upper CI bound (0.58%) is still above it,
on n=1758 sentences of which the English pool is only 262 and
fragment-biased. Wrong-layout recall is essentially unchanged
and remains the dominant weakness (E11 buckets: layout-punct
tokens, short tokens, nothing-converted partials).

## E15 — Generator map artifact found in ar->lat REV failures

44 of 67 ar->lat full failures in E10/E14 contained a backslash
in the INPUT gibberish. Cause: the regex in
test_v3/generate_test_v3.py misparsed the escaped quote key in
layout.rs (`'\''`), mapping ط to a backslash instead of `'`.
The engine was never wrong on those tokens; the cases were.
Fixed parse (handles `\'`, asserts both directions, asserts no
bogus backslash key). Layout source for the tables: the engine's
own arabic_for_latin/latin_for_arabic, matching Unicode CLDR
keyboards/windows/ar-t-k0-windows.xml (Arabic 101, release-43):
punctuation keys ` [ ] ; ' , . / produce ذ ج د ك ط و ز ظ, and
the backslash-position keys produce a backslash itself — so no
letter mapping for backslash is invented. All REV numbers from
E10/E14 for ar->lat are therefore contaminated in that subset
and are re-measured on regenerated cases in the next steps.

## E16 — Tokenizer punctuation cohesion + direct corrected_span tests

> Status: the backslash-cohesion part is proposed for a targeted
> revert in E19 (zero validation cases contain a backslash; the
> change was outcome-neutral). The corrected_span tests stay.

Layout source: Unicode CLDR keyboards/windows/ar-t-k0-windows.xml
(Arabic 101, release-43). Punctuation keys producing Arabic
letters there: ` [ ] ; ' , . / — already token characters in the
engine. Backslash-position keys produce a backslash itself, so
backslash is added to is_token_char for cohesion only and stays
out of is_mapped_punctuation and the letter maps. Tests pin
middle punctuation (l'v,p), edge punctuation (trailing dot key
in gibberish), backslash cohesion (token_ranges), and untouched
real punctuation.

Clean REV baseline with the fixed generator on the pre-tokenizer
build (f278679 WASM): ar->lat full 164/200 = 82.0% [76.1, 86.7],
ar->lat partial 94/200 = 47.0% [40.2, 53.9] (vs 133/200 and
81/200 on the contaminated cases in E14). lat->ar unchanged
(83/200 full, 34/62 partial) — its generator direction was
already parsed correctly via the fallback entry.

Direct corrected_span tests on the three validation spans the
full pipeline left unchanged (E10): acceptance here with
rejection in run() would indict the layout stage; rejection
here indicts span scoring. Result: corrected_span itself
returned None (CI 49167940537, left: None) — cause is inside
span selection. Replica scoring shows why: per-word composites
outscore the full reverse by keeping reversed-letter tokens
that are dictionary words in both readings (150 vs 140 on the
longest span), and PerWord/PerWordReverse then tie at the top
with the full reverse outside the epsilon band, so automatic
mode failed safe to None. Fix (this commit): structural
precedence — an eligible full reverse with whole-span
Arabic-score gain wins outright, since it is the exact inverse
of visual-order copying; per-word candidates still decide when
the full reverse fails structurally (layout-poisoned spans).
Guarded by a pure-function test plus the three direct
corrected_span tests.

## E17 — Step-1 re-measure (tokenizer + structural precedence)

Fixed-generator cases, automatic mode, Wilson 95%:
visual-order 194/200 = 97.0% [93.6, 98.6] (was 190/200 on the
same cases before the precedence fix; the three direct
corrected_span spans now pass). REV unchanged vs the clean
baseline: ar->lat full 164/200, partial 94/200; lat->ar full
83/200, partial 34/62 — backslash cohesion alone changed no
case outcomes (genuine backslash tokens are absent from these
pools; the gains were the generator fix in E15).
FP combined changed 4/1758 = 0.23%, changed-rate Wilson upper
0.58% — under the 0.6% stop line by a narrow margin, reported
as borderline rather than safe.

Structural-precedence bound: an first version (unbounded)
broke per-token letter-reversal spans (ابحرم ملاعلاب ->
بالعالم مرحبا wrongly), caught by the legitimate-reversal
test in CI. Bounded to within one dictionary word (10 points)
of the best score; both shapes pass now.

## E18 — Generator round-trip test + clean REV baseline/classification

Generator check (`test_v3/generate_test_v3.py`): `check_roundtrip`
runs at import. Every one of the 33 Arabic->key entries survives
Arabic -> key -> Arabic, and every one of the 34 key->Arabic
entries survives key -> Arabic -> key, punctuation keys and the
apostrophe included. The لا digraph is asserted separately
(لا -> b -> لا). Run locally with Python; no linker needed.
v3 was never generated: `test_v3/cases.jsonl` and
`test_v3/manifest.json` do not exist on disk and have no git
history; `main()` has not run.

New baseline: B cases regenerated by the fixed generator
(2620 cases), HEAD 32de9a8 WASM, automatic mode, Wilson 95%.
HEAD includes the 1b tokenizer cohesion change; it changed none
of the REV outcomes below relative to the clean E15
measurement.

| group | E14 published | E18 clean baseline |
|---|---|---|
| REV full ar->lat | 133/200 66.5% [59.7,72.7] | 164/200 82.0% [76.1,86.7] |
| REV partial ar->lat | 81/200 40.5% [33.9,47.4] | 94/200 47.0% [40.2,53.9] |
| REV full lat->ar | 83/200 41.5% [34.9,48.4] | 83/200 41.5% [34.9,48.4] |
| REV partial lat->ar | 34/62 54.8% [42.5,66.6] | 34/62 54.8% [42.5,66.6] |
| visual-order (context) | 190/200 95.0% [91.0,97.3] | 194/200 97.0% [93.6,98.6] |
| FP all correct changed | 4/1758 0.23% [0.09,0.58] | 4/1758 0.23% [0.09,0.58] |

The E14 ar->lat rows are generator-affected (E15); the E18 rows
are the new reference. lat->ar was never affected.

Classification of the 287 REV failures on the clean baseline
(case-level, mutually exclusive; Wilson 95%):

| bucket | cases | share |
|---|---|---|
| short token (<=3 letters) | 145 | 50.5% [44.8,56.3] |
| nothing converted | 97 | 33.8% [28.6,39.5] |
| layout punctuation in token | 19 | 6.6% [4.3,10.1] |
| token count changed | 14 | 4.9% [2.9,8.0] |
| other token mismatch | 12 | 4.2% [2.4,7.2] |

By group: ar->lat full {layout 12, token-count 11, short 10,
other 3}; ar->lat partial {nothing 97, layout 7, token-count 2};
lat->ar full {short 110, other 6, token-count 1}; lat->ar
partial {short 25, other 3}.

Token-level buckets (overlapping): layout punctuation 51,
short 279, other 42; 14 cases changed token count; 97 cases
converted nothing at all.

Tokenizer decision: layout marks are a real but minority cause —
19/287 cases (6.6% [4.3,10.1]), all in ar->lat; lat->ar has
zero. No further tokenizer change is justified by this
classification. The already-pushed 1b change (backslash
cohesion) is outcome-neutral on this suite and is not evidence
for expanding the tokenizer. The dominant causes are short
tokens (145 cases) and partial spans converting nothing (97) —
scoring/evidence limits, not tokenization.

## E19 — 1b revert proposal, default-mode test, manual vs auto, full-sentence English FP

Status: local review branch only, not pushed. Measurements are
read-only on the HEAD 32de9a8 WASM, which still contains 1b.
The proposed revert is outcome-neutral by construction on this
suite: 0 of 2620 regenerated B cases contain a literal
backslash, so no measured case can change.

### 1b revert proposal

1b added `\` to `is_token_char` for token cohesion. No validation
case exercises it, and the CLDR source says the backslash-position
keys produce a backslash, not an Arabic letter, so there is no
measured benefit. Proposal, in a separate commit:

- remove `\` from `is_token_char` and restore the pre-1b block;
- remove the two backslash assertions from
  `layout_punctuation_stays_inside_tokens`, keeping the
  non-backslash punctuation assertions;
- keep `corrected_span_repairs_rejected_validation_spans` — it
  diagnosed the span-scoring bug, not 1b.

Awaiting approval; nothing pushed.

### Default-mode test

`options::tests::default_options_are_automatic_not_explicit`
asserts default has `fix_layout=true`, `fix_visual_order=true`,
`explicit_visual=false`; mixed has `fix_layout=false`,
`explicit_visual=true`; layout has `explicit_visual=false`.
The decision point is pinned in visual.rs by
`span_tie_auto_fails_safe_without_structural_evidence`
(explicit=false -> None) and
`span_tie_explicit_uses_structural_priority`
(explicit=true -> Some). Absence of the flag therefore cannot
enable manual tie-breaking.

### Manual measurement (read-only)

Manual is action-specific in the shipping app:

- layout = main in-place shortcut (`layout_only()`): fixes
  wrong-layout text, does no visual reversal;
- mixed = bidi preset (`mixed_direction_only()`,
  `explicit_visual=true`): fixes visual order, does no layout
  conversion;
- full window = `settings::fix_options` = `FixOptions::default()`
  (`explicit_visual=false`), so the full manual window currently
  equals automatic. No manual-full-explicit mode is wired.

Same B cases as E18, full selected sentence per case, Wilson 95%:

| group | auto | manual layout | manual mixed |
|---|---|---|---|
| visual-order | 194/200 97.0% [93.6,98.6] | 0/200 0.0% [0.0,1.9] | 194/200 97.0% [93.6,98.6] |
| REV full ar->lat | 164/200 82.0% [76.1,86.7] | 164/200 82.0% [76.1,86.7] | 0/200 0.0% [0.0,1.9] |
| REV partial ar->lat | 94/200 47.0% [40.2,53.9] | 94/200 47.0% [40.2,53.9] | 0/200 0.0% [0.0,1.9] |
| REV full lat->ar | 83/200 41.5% [34.9,48.4] | 83/200 41.5% [34.9,48.4] | 0/200 0.0% [0.0,1.9] |
| REV partial lat->ar | 34/62 54.8% [42.5,66.6] | 34/62 54.8% [42.5,66.6] | 0/62 0.0% [0.0,5.8] |
| FP all, E18 pool (n=1758) | 4 changed 0.23% [0.09,0.58] | 1 changed 0.06% [0.01,0.32] | 4 changed 0.23% [0.09,0.58] |
| FP English, full sentences (n=376) | 1 changed 0.27% [0.05,1.49] | 1 changed 0.27% [0.05,1.49] | 0 changed 0.00% [0.00,1.01] |
| FP all, full-sentence English (n=1872) | 4 changed 0.21% [0.08,0.55] | 1 changed 0.05% [0.01,0.30] | 3 changed 0.16% [0.05,0.47] |

Manual failures: 294 total = 287 REV (layout) + 6 visual (mixed)
+ 1 English FP (layout).

REV manual-layout failures are identical to automatic; the E18
case-level buckets repeat exactly: short token <=3 letters 145,
nothing converted 97, layout punctuation 19, token count changed
14, other 12. Manual layout changed no REV outcome.

Visual manual-mixed failures, 6 cases: 2 presentation-form
normalization (the expected/input use U+FB50–U+FEFF forms; the
output is ordinary Arabic letters, so it is byte-different but
not semantically wrong), 2 punctuation/quote placement (the `·`
or `"` ends up at the wrong edge), 2 partial reversals. None is
a tie case; the explicit tie-break changed 0 of the 200 visual
cases.

FP examples: manual layout's single FP is English
"repaid" -> "diaper" (auto and layout). Manual mixed's three FPs
are one correct Arabic sentence and two correct mixed sentences
that get reordered (for example the Arabic sentence beginning
"إنه حد لو مقابلتوش..." becomes "حضن ناقص تم..."). Automatic
has all four (the three mixed/Arabic flips plus the English word
FP). The full manual window currently inherits all four.

### English FP pool: fragments -> full sentences

The old `en_pool` came from a regex that split at every period,
including abbreviations; 262 cases included fragments such as
"and had Mr." Its one FP was a space inserted before `--`, a
punctuation artifact, not a word error.

New `english_full_sentences()` masks common abbreviations and
splits at paragraph boundaries before sentence boundaries;
`english_fp_split()` uses seed 20261216 (val 2000 / test 1500,
disjoint from the REV split); `en_full_pool()` keeps 8–25 word
sentences that start uppercase, end in terminal punctuation, and
do not end in an abbreviation. n=376 full sentences.

Result: the old fragment FP disappears, but a real word FP
appears — "repaid" -> "diaper" in auto/layout (mixed leaves it
unchanged). The old pool was both hiding a real FP and reporting
a punctuation artifact. This does not change the 0.5% gate:
combined automatic 4/1872 has upper bound 0.55%, still above
0.5%; layout 0.30% and mixed 0.47% are below, but layout cannot
fix visual and mixed can flip correct Arabic.

### Reading

Manual mode does not improve conversion accuracy on this
validation set. Layout fixes no visual case; mixed fixes no REV
case; mixed's explicit tie-break changes zero of the 200 visual
cases (194/200 either way). The remaining visual failures are
presentation-form normalization and punctuation/partial-reversal
cases, not ties. Layout is the safest manual action on FP
(1/1872) but cannot fix visual; mixed/full is the only manual
action that fixes visual but can flip correct Arabic (3/1872), a
high-cost FP. The full window is not bolder today because
`explicit_visual` is not wired into it; even if it were, the
explicit mixed preset already shows no visual gain.

## New entries append below this line.

## E20 — Visual non-structural veto + narrow -aid lemma

Status: implemented locally in two commits; not pushed. The pre-code
measurements below are on the same 2,734-case corpus and the `32de9a8`
WASM artifact; the visual numbers come from the exact Python replica
(validated 1,696/1,696). Post-implementation WASM measurement is
pending CI.

### Visual veto: measurements before code

Rule (automatic, and explicit because the numbers are identical): if
`structural_ok == false`, accept a candidate only when
`dict_score(candidate) - dict_score(original) >= 20` (two dictionary
words). Exception: a two-word span on a line with no Latin token, with a
dictionary tie and one net phrase.

Implementation note: the veto is applied to the selected candidate (a
post-selection guard), matching the measurement. The candidate-level
filter variant was also simulated and produced byte-identical output on
all 2,734 cases in both automatic and explicit modes, so the two forms
are equivalent on this corpus. The post-selection form keeps the
existing pure selector tests intact.

1(a) Exception exposure in the 1,496 correct Arabic + mixed cases:
- correct Arabic (748): 0 cases contain a two-word span; 0
  exception-eligible candidates; 0 flipped today; 0 after the rule.
- mixed (748): 747 cases contain a two-word Arabic span, but every one
  is on a line with a Latin token, so 0 are exception-eligible. The
  two weak two-word flips (the known FPs) are blocked by the rule.
- both: 0 exception-eligible candidates in 1,496 cases; 0 flipped
  today; 0 after. The exception has zero measured effect on this
  corpus.
- the three weak non-structural selected spans are exactly the three
  FPs (1 correct Arabic, 10 words, gain +10; 2 mixed, 2 words, gain 0);
  none is exception-eligible. There are no strong non-structural
  selected spans in the 1,496.

The exception is therefore a product decision to preserve the existing
two-word pure-Arabic phrase-order repair (`العالم مرحبا` ->
`مرحبا العالم`), not a measured FP fix. Accepted risk: a correct
standalone two-word Arabic line whose reversed bigram is a known phrase
can still flip (for example `من يوم` -> `يوم من`); this pattern is not
in the 1,496-case corpus, so the risk is latent, not measured. The
alternative (close every non-structural candidate in automatic mode)
gives the same corpus numbers (194/200 visual, 1,496/1,496
correct/mixed, REV unchanged) but removes that behavior and fails
`still_repairs_visual_order_phrases` and
`repairs_genuinely_reversed_known_sentences_in_auto`; it is not
adoptable without an explicit product decision to drop the behavior.

1(b) Visual successes:
- 194/200 pass; all 194 are `FullReverse` with `structural_ok=true`.
- 0/194 successes are non-FullReverse. The six failures are 4
  FullReverse + 2 PerWord, none of them a non-structural success.
- the veto's rejection set is disjoint from every visual win. The
  blanket close also loses none of the 194, but it breaks the
  two-word phrase-order pipeline tests above. Applied at the candidate
  level it would also reject the strong non-structural unit case at
  visual.rs:560 (+100 per-word gain); the `dict_gain >= 20` veto keeps
  that case eligible, and the exception keeps the two-word phrase-order
  case.
- expected after the veto alone: 194/200 visual, 1,496/1,496
  correct/mixed, REV 164/94/83/34, combined FP 1/1872 (only
  `repaid`).

### Lemma: A only (-aid -> -ay)

A is a narrow stabilization, not a general lexicon fix. Root cause:
the English lexicon is incomplete for inflected forms; `repaid` is
absent, `repay` is present, and `english_score("repaid") = 29`, so the
Latin same-script reversal gate accepts `diaper` (139) over it.

Rule (scoped to the Latin same-script reversal candidate only):
- lowercase the token; if it is in EN_WORDS, keep it;
- else if it ends with `-aid`, replace that suffix with `-ay`; keep it
  if the resulting stem is ASCII alphabetic, length >= 2, and in
  EN_WORDS.
No other inflection rules. No dictionary additions.

Implemented as `is_known_english_word` in `layout.rs`, guarding the
same-script reversal candidate before it is pushed. `repaid` stays;
`olleh` and `hsilgne` still reverse.

Measured: 0 false accepts in 2,000 reversed lexicon words (of which
1,972 are gate-reachable) and 0/2,000 gibberish; 0/662 REV cases
blocked; 1 English pool token protected (`repaid`). B/C were measured
and rejected: 3/2,000 and 10/2,000 reversed-lexicon false accepts with
no additional measured FP gain; C is at the 0.5% token level.

The general fix is lexicon expansion, not more suffix rules. Licensed
sources to evaluate (no implementation yet):
- FrequencyWords (Hermit Dave): the **content is CC BY-SA 4.0**; the
  MIT license covers the generator code only (see `DATA_SOURCES.md`).
  It is already the source of `data/arabic.txt`, not `data/english.txt`
  (the English list's upstream provenance is undocumented). Extending
  the English frequency tier from it inherits CC BY-SA 4.0 and the
  attribution/share-alike terms.
- SCOWL (Kevin Atkinson): the license text grants permission to use,
  copy, modify, distribute and sell the lists (permissive BSD-style),
  but it is not an SPDX-standard identifier; **SPDX label غير مؤكد**.
  Coverage without frequency; use to fill inflections, then filter,
  and keep the copyright notice.
- Leipzig Corpora Collection: **license غير مؤكد** — the word-list
  documentation says CC BY 3.0, while the distributed dataset/Hugging
  Face copy says CC BY-NC 4.0. Do not use until the exact file's terms
  are confirmed; if cleared, choose CC BY and attribute.
- Google Books Ngrams: CC BY 3.0 Unported (Google datasets page and
  the AWS Open Data registry); frequency; large, attribution required.
- dwyl/english-words: Unlicense/public domain per the repository
  LICENSE; broad coverage but noisy and unfiltered; candidate list only.
Avoid without a license review:
- SUBTLEX-US: **license غير مؤكد** — the original release says freely
  available for research, while the openlexicon redistribution says
  CC BY-SA; commercial-use terms are not clear.
- Wiktionary/Wiktextract data: CC BY-SA 4.0 (share-alike); the license
  is confirmed, but the share-alike obligation needs review.
- COCA/BNC: commercial/research terms; not permissive.

Expected after both changes: visual 194/200, correct/mixed
1,496/1,496, English full 376/376, REV 164/94/83/34, combined FP
0/1872 (0% [0, 0.205]). The post-implementation run must reproduce
these numbers on the CI WASM; any movement is a stop condition.

### Open items

1. **v3 vocabulary:** v3 must include a category of correct standalone
   two-word Arabic sentences. The current 1,496 correct/mixed cases
   contain zero exception-eligible spans (correct Arabic has no
   two-word spans; every mixed two-word span is on a line with a Latin
   token), so the exception's risk is latent, not measured. The category
   should vary phrase content (including `من يوم` -> `يوم من`) and line
   context.
2. **Product decision:** is the two-word phrase-order behavior worth its
   risk? All 194 measured visual successes are `FullReverse` with
   structural evidence; 0/194 are non-`FullReverse`. The exception keeps
   a behavior with no measured visual gain, and it can flip a correct
   standalone two-word line whose reversed bigram is a known phrase.
   Options: keep it (current), or drop it together with the two tests
   that pin it, as an explicit product decision. Do not decide by
   editing tests.

## E21 — Resultados بعد الدمج (Commit A + B على main)

تم دمج PR #2 (baseline) ثم PR #1 (الإصلاح) على `main` عبر merge commit عادي، بدون push مباشر إلى `main`، بدون تعديل على أي اختبار موجود (تمت إضافة اختبارات جديدة فقط).

### commit `d3de326` (سماح بـ dead_code على `corrected_span`)
أُضيف `#[allow(dead_code)]` לדווח `corrected_span` في `visual.rs` لأن الدالة أُصبحت غير مستخدمة في كود الإنتاج (الإنتاج يستدعي `corrected_span_in_line` مع `line_has_latin`)، وتبقى مخصصة لاختبارات الامتداد المباشرة فقط. بدون التعليق، يفشل `cargo clippy -p bidifix-core --all-targets -- -D warnings` على `dead_code` في بناء المكتبة غير التجريبي. هذا هو **التعديل الوحيد في الكودzeit الدمج** بخلاف Commit A و B.

### الأرقام المقاسة على WASM artifact الخاص بـ PR #1 (ضد main الجديد)

| الفئة | n | النجاح | النسبة | Wilson 95% | المتوقع | مطابقة؟ |
|---|---|---|---|---|---|---|
| ar→lat كامل (rev_full, ar_to_lat) | 200 | 164 | 82.0% | [76.1, 86.7]% | 164 | ✅ |
| ar→lat جزئي (rev_partial, ar_to_lat) | 200 | 94 | 47.0% | [40.2, 53.9]% | 94 | ✅ |
| lat→ar كامل (rev_full, lat_to_ar) | 200 | 83 | 41.5% | [34.9, 48.4]% | 83 | ✅ |
| lat→ar جزئي (rev_partial, lat_to_ar) | 62 | 34 | 54.8% | [42.5, 66.6]% | 34 | ✅ |
| **المجموع REV** | **662** | **375** | **56.6%** | **[52.8, 60.4]%** | **164/94/83/34** | ✅ |
| visual_order | 200 | 194 | 97.0% | — | 194/200 | ✅ |
| correct_arabic (بدون تغيير) | 748 | 748 | 100% | — | 748/748 | ✅ |
| mixed_correct (بدون تغيير) | 748 | 748 | 100% | — | 748/748 | ✅ |
| correct/mixed المجمّع | 1,496 | 1,496 | 100% | — | 1,496/1,496 | ✅ |
| correct_english_full (بدون تغيير) | 376 | 376 | 100% | — | 376/376 | ✅ |
| **combined FP (غير REV)** | **1,872** | **1,872** | **0%** | **[0, 0.205]%** | **0/1872** | ✅ |

لا انحراف في أي رقم (حتى حالة واحدة لم تتحرك). تم القياس على artefact WASM الفعلي من تشغيل CI لـ PR #1 ضد main الجديد، باستخدام `fix_text(input, "normal")` على مجموعة `b-cases-full-fp.json` (2,734 حالة).

### ملاحظة منهجية هامة (Dev وليس تعميم)

جميع أخطاء FP التي تم تشخيصها على مجموعة التحقق (validation) هي **نتائج تطوير (dev findings)**، وليست ادعاء بالتعميم على مجتمع غير مرئي. مجموعة التحقق نفسها مستخدمة لضبط العتبة (0.5% gate لا تُحسب على نفس مجموعة التحقق؛ يلزم مجموعة حجز Held-out بعيدة قبل الإعلان عن الحل). أي قراءة للأرقام على أنها "أداء نهائي على مجتمع-wide" هي قراءة خاطئة؛ الأرقام تُعبر عن توافق الكود المنفذ مع النموذج المُصادق عليه على نفس مجموعة التحقق التي بُنيت عليها القرارات.

### تحذير: الجداول المحلية "قبل/'après" غير معتمدة

أي جدول "قبل/'après" يُنتَج محلياً عبر النسخة البيانية (`visual_model.py`) هو **غير معتمد** وليس دليلاً، لأن النسخة البيانية ليست كود Rust الفعلي (لا مترابط محلياً، مرحلة الـ `layout` مضمّنة عبر `include_str!` وقت البناء). لا يُستشهد بهذه الأرقام كإثبات على سلوك الكود النهائي.

### إثبات عدم التقاطع (intersection proof) — مؤجل

الإثبات المطلوب هو: المعجم الجديد ∩ (EDC val + EDC test + pool الإنجليزي val/test + كلمات v1/v2) بعد normalization = 0، بأعداد.

ملف EDC الأصلي (`egyptian_sentences_clean.txt`) غير موجود محلياً تحت المسار المتوقع `C:\Users\islam\Downloads\egyptian_sentences_clean.txt` (تم التحقق: غير موجود). لذلك لا يمكن تشغيل `edc_split()` من `test_v3/split_common.py` لإعادة توليد تقسيم train/val/test محلياً.

**الإثبات مؤجل** حتى توفر ملف EDC الأصلي، أو إعادة توليد التقسيم من السجلات (`data/rebuild_lexicon.log.json` توثق `train_lines=9507, val_lines=1056, test_lines=1173` و `excluded_word_types=3320`)، أو حتى يحدد المستخدم مكان الملف الأصلي.

الدليل الوحيد المتاح حالياً هو التقاطع بين القديم (من HEAD عبر git) والجديد (working tree): `المحذوف ∩ الجديد = 0` (3,252 سطر حُذفت، 0 أضيفت). هذا الإثبات فارقي (فاضي بالتعريف بالنسبة للمحذوفين)، ولا يُعد إثباتاً نهائياً لعدم التقاطع معheldout.

### الحالة النهائية على main
- HEAD: `f4eb8da` (Merge PR #1)، precedes `a8fd21c` (Merge PR #2).
- CI على main: Core engine success، WASM build success، Desktop app success.
- لا v3، ولا segmentation، ولا manual-full، ولا تغيير على الحماية أو البوابة، ولا hard-coding.

