# Data sources

BidiFix is fully offline at runtime. All language data below is baked into
the binary as word lists; no network calls are made by the app, and no
external service is contacted while correcting text.

## Arabic word lists (`crates/bidifix-core/data/arabic.txt`)

Built 2026-12-13 from two permissively licensed frequency sources,
processed offline (folded/deduplicated against the curated list already
in `script.rs`, Arabic-script tokens only, top-N by frequency):

1. **FrequencyWords (OpenSubtitles 2018)**
   - Source: https://github.com/hermitdave/FrequencyWords
     (`content/2018/ar/ar_50k.txt`, word-frequency pairs from
     OpenSubtitles2018 via OPUS)
   - License: **CC BY-SA 4.0** for the content (MIT for the generator code)
   - Attribution: hermitdave/FrequencyWords contributors; OpenSubtitles
     corpus via OPUS (opus.nlpl.eu)

2. **CAMeL Arabic Frequency Lists — Dialectal Arabic (DA)**
   - Source: https://github.com/CAMeL-Lab/Camel_Arabic_Frequency_Lists
     (release v1.0, `DA_freq_lists.tsv.zip`)
   - License: **CC BY-SA 4.0**
   - Citation: Go Inoue, Bashar Alhafni, Nurpeiis Baimukan, Houda Bouamor,
     and Nizar Habash. 2021. The Interplay of Variant, Size, and Task Type
     in Arabic Pre-trained Language Models. In Proceedings of the Sixth
     Arabic Natural Language Processing Workshop, pages 92–104, Kyiv,
     Ukraine. Association for Computational Linguistics.

The curated lists embedded in `crates/bidifix-core/src/script.rs`
(`COMMON_ARABIC_WORDS`, `COMMON_ARABIC_PHRASES`) and the English lists in
`layout.rs` (`EN_CURATED_WORDS`) were already in this repository and are
combined with the downloaded words at build time (folded, deduplicated).

## English word list (`crates/bidifix-core/data/english.txt`)

Pre-existing in this repository (10,000-word frequency list). Not
downloaded as part of the 2026-12-13 Arabic data update.

## Processing

- Retrieval: 2026-12-13, direct download of the pinned files above.
- Filtering: Arabic-script tokens only, folded with the same
  `fold_arabic` rules the engine uses (hamza/taa-marbuta normalization,
  diacritic stripping), deduplicated against the curated lexicon,
  top-N per source by corpus frequency.
- The character-trigram models in `layout.rs` are trained at runtime
  from these lists; no model files are downloaded.

## User-provided real dialect lists (2026-12-13)

Provided by the project owner in chat (permission granted for use as
training vocabulary), processed the same way (folded, deduplicated
against everything above):

- Egyptian Arabic word lists aggregated from real sources:
  Egyptian Dialect Corpus material (real Egyptian Arabic sentences/words
  from social media text with natural spelling variation), an Egyptian
  stopword list, and LDNOOBW / censor-text profanity vocabularies
  (LDNOOBW: CC BY 4.0; censor-text: public domain). The EDC material has
  no explicit license in the file as provided; the corpus authors
  request citation of their corpus paper.
- English slang/colloquial lists (Urban Dictionary-derived vocabulary;
  user-generated-content origin — review licensing before any commercial
  redistribution beyond factual word lists).
- Vocabulary patterns from the owner's own chat messages (Egyptian
  dialect phrasing), extracted as word types only — no chat transcripts
  are stored in this repository.

An earlier generated candidate list (machine-conjugated forms) was
measured against the real Egyptian data (only ~9–24% attested) and was
**not** merged: only attested vocabulary from the real lists above is
included.

## Voice (dictation) data — not shipped yet

No voice model is bundled in the app today. For a future offline
dictation feature the evaluated options are: pretrained Whisper.cpp
models (MIT) downloaded once into app data with explicit user consent,
then optionally fine-tuned. Datasets marked non-commercial (e.g. QASR
CC BY-NC, Casablanca CC BY-NC-ND for evaluation only) must not be used
for training a shipped model; Egyptian transcribed corpora total only
~43 hours (ArzEn, CALLHOME, MGB-3, MagicData) with licenses to verify
per source before any use. See the project owner's
`voice_training_data_sources.md` survey (2026-12-13) for the full table.
