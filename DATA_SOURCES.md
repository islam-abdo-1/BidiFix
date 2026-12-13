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
