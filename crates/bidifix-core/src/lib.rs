//! BidiFix core: a pure, rule-based text fixing engine.
//!
//! The crate has no OS dependencies. It is used by the Tauri app, the WASM
//! package and the browser demo, so all three run the same rules.
//!
//! The pipeline is deliberately conservative:
//!
//! 1. normalize line endings, Unicode compatibility forms and stray bidi controls;
//! 2. swap reversed bracket pairs (`)...(`) back to logical order and repair
//!    text typed with the wrong keyboard layout, including lines that
//!    contain errors in both directions and words that were also reversed;
//! 3. reverse high-confidence visual-order Arabic runs;
//! 4. fix spacing around punctuation while protecting URLs, emails and code;
//! 5. stabilize the paragraph direction for mixed text.
//!
//! Every stage is deterministic and idempotent. Callers can show the report to
//! explain what changed.

#![forbid(unsafe_code)]

mod direction;
mod layout;
mod normalize;
mod options;
mod protect;
mod report;
mod script;
mod spacing;
mod visual;

pub use options::{BaseDirection, FixError, FixOptions, Strictness};
pub use report::{Change, ChangeKind, FixReport};

use serde::{Deserialize, Serialize};

/// Hard upper bound used by the default options.
///
/// The desktop app reads the same limit before it touches the clipboard, so a
/// huge selection is rejected before any fix work starts.
pub const MAX_INPUT_CHARS: usize = 200_000;

/// The result of one fix pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixResult {
    /// The repaired text. It may contain a leading LRM/RLM when the input is mixed.
    pub text: String,
    /// True when the output differs from the input.
    pub changed: bool,
    /// A machine-readable summary of the stages that changed something.
    pub report: FixReport,
}

/// Fix one block of text.
///
/// Returns [`FixError::TooLong`] when the input exceeds `options.max_chars`.
/// The function never panics on user input.
pub fn fix(input: &str, options: &FixOptions) -> Result<FixResult, FixError> {
    let actual = input.chars().count();
    if actual > options.max_chars {
        return Err(FixError::TooLong {
            limit: options.max_chars,
            actual,
        });
    }

    let mut report = FixReport::default();
    let mut text = normalize::normalize(input, options, &mut report);
    if options.fix_reversed_brackets && options.strictness != Strictness::Light {
        text = direction::fix_reversed_brackets(&text, &mut report);
    }
    if options.fix_layout {
        text = layout::repair(&text, options, &mut report);
        // Wrong-layout text can hide a bracket inside a token (`]` and `[`
        // are layout keys), which blocks the pre-layout bracket scan. Once
        // layout has converted those keys to letters, scan once more; for
        // already-logical pairs this second pass changes nothing.
        if options.fix_reversed_brackets && options.strictness != Strictness::Light {
            text = direction::fix_reversed_brackets(&text, &mut report);
        }
    }
    if options.fix_visual_order && options.strictness != Strictness::Light {
        // Explicit visual repair = the mixed-direction preset (layout
        // stage off): the user pressed the bidi shortcut on a selection,
        // so span ties break by structural priority instead of failing
        // safe. The default pipeline is automatic.
        let explicit_visual = !options.fix_layout;
        text = visual::repair(&text, &mut report, explicit_visual);
    }
    text = spacing::fix_spacing(&text, options, &mut report);
    if options.fix_direction || options.isolate_bracketed_segments {
        text = direction::stabilize(&text, options, &mut report);
    }

    let changed = text != input;
    Ok(FixResult {
        text,
        changed,
        report,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_with(input: &str, options: &FixOptions) -> String {
        fix(input, options).expect("fix succeeds").text
    }

    #[test]
    fn layout_only_converts_both_keyboard_directions() {
        let options = FixOptions::layout_only();
        assert_eq!(run_with("lvpfh hguhgl", &options), "مرحبا العالم");
        assert_eq!(run_with("اثممخ صخقمي", &options), "hello world");
        assert_eq!(run_with("lvpfh اثممخ", &options), "مرحبا hello");
    }

    #[test]
    fn layout_only_leaves_mixed_direction_alone() {
        let options = FixOptions::layout_only();
        // Already-correct mixed text: no direction mark is added.
        assert_eq!(
            run_with("hello مرحبا بالعالم", &options),
            "hello مرحبا بالعالم"
        );
        // Word order of a visual-order copy is not repaired here. Each
        // token's letters are reversed back only when the token itself is
        // implausible Arabic as-is (trigram veto): ابحرم flips, while
        // ملاعلاب — whose trigrams look like real Arabic — is left for
        // the visual-order stage, which the mixed preset above applies.
        assert_eq!(run_with("ملاعلاب ابحرم", &options), "ملاعلاب مرحبا");
    }

    #[test]
    fn mixed_direction_only_fixes_order_and_direction() {
        let options = FixOptions::mixed_direction_only();
        assert_eq!(run_with("ملاعلاب ابحرم", &options), "مرحبا بالعالم");
        assert_eq!(
            run_with("hello مرحبا بالعالم", &options),
            "\u{200F}hello مرحبا بالعالم"
        );
    }

    #[test]
    fn mixed_direction_only_leaves_keyboard_layout_alone() {
        let options = FixOptions::mixed_direction_only();
        assert_eq!(run_with("lvpfh اثممخ", &options), "lvpfh اثممخ");
        assert_eq!(run_with("lvpfh hguhgl", &options), "lvpfh hguhgl");
    }

    #[test]
    fn presets_are_idempotent() {
        for options in [
            FixOptions::layout_only(),
            FixOptions::mixed_direction_only(),
        ] {
            for input in [
                "lvpfh hguhgl",
                "اثممخ صخقمي",
                "ملاعلاب ابحرم",
                "hello مرحبا بالعالم",
            ] {
                let once = run_with(input, &options);
                assert_eq!(
                    run_with(&once, &options),
                    once,
                    "not idempotent for {input:?}"
                );
            }
        }
    }

    #[test]
    fn tatweel_and_short_arabic_words_are_not_reversed() {
        let options = FixOptions::default();
        for input in [
            "الـ",
            "الــ",
            "ا\u{0640}ل",
            "إن\u{0640}ه",
            "إنه",
            "إنه كتاب جديد",
            "قال الـ كتاب اليوم",
        ] {
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
    }

    #[test]
    fn direction_mark_skips_numbered_and_code_lines() {
        let options = FixOptions::default();
        for input in [
            "1. hello مرحبا بالعالم اليوم",
            "$msg = \"مرحبا بالعالم\"",
            "Write-Host \"مرحبا بالعالم\"",
            "$x = 'hello مرحبا بالعالم'",
        ] {
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
    }

    #[test]
    fn spacing_leaves_code_tokens_alone() {
        let options = FixOptions::default();
        for input in [
            ").CreateShortcut",
            ".lnk",
            "$.lnk",
            "1..5000",
            "a..b",
            "if (x) { return; }",
            "const o = { };",
            "a { b } c",
            "$r = 1..5000",
            "const x={a:1,b:2};",
        ] {
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
        // Arabic sentence punctuation still gets its space.
        assert_eq!(run_with("مرحبا.بالعالم", &options), "مرحبا. بالعالم");
    }

    #[test]
    fn explicit_overrides_are_preserved() {
        let options = FixOptions::default();
        for input in [
            "\u{202B}ابحرم\u{202C}",
            "\u{202E}ابحرم\u{202C}",
            "\u{2066}ابحرم\u{2069}",
            "\u{2068}olleh\u{2069}",
            "قال \u{202B}ابحرم\u{202C} اليوم",
        ] {
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
        // Outside overrides the same words still repair normally.
        assert_eq!(run_with("ابحرم", &options), "مرحبا");
    }

    #[test]
    fn bracketed_opposite_direction_segments_are_isolated_in_presets() {
        for options in [
            FixOptions::layout_only(),
            FixOptions::mixed_direction_only(),
        ] {
            let latin_in_arabic = run_with("مرحبا بالعالم (hello world) اليوم", &options);
            assert_eq!(
                latin_in_arabic,
                "مرحبا بالعالم (\u{2066}hello world\u{2069}) اليوم"
            );
            assert_eq!(
                run_with(&latin_in_arabic, &options),
                latin_in_arabic,
                "isolation must be idempotent"
            );
            assert_eq!(
                run_with("hello world today (مرحبا بالعالم) ok", &options),
                "hello world today (\u{2067}مرحبا بالعالم\u{2069}) ok"
            );
            // Same-direction brackets, digits, and already-isolated
            // segments stay exactly as they are.
            for input in [
                "قال (مرحبا بالعالم) اليوم",
                "النتيجة (123) صحيحة",
                "مرحبا بالعالم (\u{2066}hello world\u{2069}) اليوم",
            ] {
                assert_eq!(run_with(input, &options), input, "changed: {input:?}");
            }
            // An unbalanced bracket is never isolated (spacing may still
            // apply its usual after-'(' rule).
            let unbalanced = run_with("افتح القوس ( ثم اكتب هنا", &options);
            assert!(
                !unbalanced.contains('\u{2066}'),
                "isolated unbalanced: {unbalanced:?}"
            );
            assert_eq!(unbalanced, "افتح القوس (ثم اكتب هنا");
        }
    }

    #[test]
    fn bracket_isolation_is_off_by_default() {
        let options = FixOptions::default();
        let input = "مرحبا بالعالم (hello world) اليوم";
        assert_eq!(run_with(input, &options), input);
    }

    #[test]
    fn reversed_brackets_are_swapped_to_logical_order() {
        let options = FixOptions::default();
        assert_eq!(run_with(")اسلام عبده(", &options), "(اسلام عبده)");
        assert_eq!(
            run_with("مرحبا بالعالم )hello world( اليوم", &options),
            "مرحبا بالعالم (hello world) اليوم"
        );
        // Logical pairs and emoticons are untouched.
        for input in ["(اسلام عبده)", ":) مرحبا اليوم"] {
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
    }

    #[test]
    fn reversed_brackets_are_swapped_then_isolated_in_presets() {
        for options in [
            FixOptions::layout_only(),
            FixOptions::mixed_direction_only(),
        ] {
            assert_eq!(
                run_with("مرحبا بالعالم )hello world( اليوم", &options),
                "مرحبا بالعالم (\u{2066}hello world\u{2069}) اليوم"
            );
        }
    }

    #[test]
    fn layout_converts_arabic_names_and_daily_words() {
        let options = FixOptions::layout_only();
        assert_eq!(run_with("hsghl uf]i", &options), "اسلام عبده");
        assert_eq!(
            run_with("hg;jhf hg[]d] ugn hgl;jf hgd,l", &options),
            "الكتاب الجديد على المكتب اليوم"
        );
    }

    #[test]
    fn spacing_does_not_split_wrong_layout_tokens() {
        let options = FixOptions::default();
        // A comma after a normal word still gets its space.
        assert_eq!(run_with("hello,world", &options), "hello, world");
        // A comma inside a vowel-less wrong-layout run is a layout key,
        // not punctuation: the token must not be split.
        assert_eq!(run_with("qwrk,zx", &options), "qwrk,zx");
    }

    #[test]
    fn layout_converts_hint_backed_names_on_arabic_layout() {
        let options = FixOptions::layout_only();
        // "islam abdo" typed with the Arabic layout active: the first
        // token is a dictionary word and hints the line ToLatin, the
        // name token only converts through the name tier.
        assert_eq!(run_with("هسمشة شلايخ", &options), "islam abdo");
        // Standalone, the same token is not a correct Arabic word, so the
        // explicit layout shortcut converts it even without a line hint.
        assert_eq!(run_with("شلايخ", &options), "abdo");
        // Correct Arabic next to a converted name is protected by the
        // common-word list and never flips.
        assert_eq!(run_with("هسمشة مرحبا", &options), "islam مرحبا");
        assert_eq!(run_with("مشابه", &options), "مشابه");
    }

    #[test]
    fn reversed_brackets_survive_wrong_layout_tokens() {
        let options = FixOptions::default();
        // `]` inside the last token is a layout key (د), not a bracket:
        // the pair only becomes visible to the bracket scan after layout.
        assert_eq!(
            run_with(")hgsghl ugd;l dh hsghl uf]i)", &options),
            "(السلام عليكم يا اسلام عبده)"
        );
        assert_eq!(
            run_with(")hgsghl ugd;l dh hsghl uf]i(", &options),
            "(السلام عليكم يا اسلام عبده)"
        );
    }

    #[test]
    fn math_scripts_are_preserved() {
        // Compatibility normalization must never flatten superscripts or
        // subscripts: b² is b-squared, not a variable named b2, and
        // ∫₀¹ is an integral from 0 to 1, not from 01.
        let inputs = [
            "b² - 4ac = 0",
            "x₁ = 1 و x₂ = 0.5",
            "التكامل ∫₀¹ x² dx = 1/3",
            "yᵢ - ŷᵢ و m/s² و a² + b² = c²",
            "x³ + 2x و f'(x) = 3x² + 2",
        ];
        // Default options change nothing at all. The desktop presets may
        // add invisible directional isolates around digit-bearing runs in
        // RTL-dominant lines, but the visible code points — superscripts
        // included — must survive exactly.
        for input in inputs {
            assert_eq!(
                run_with(input, &FixOptions::default()),
                input,
                "changed: {input:?}"
            );
            for preset in [FixOptions::layout_only(), FixOptions::mixed_direction_only()] {
                let out = run_with(input, &preset);
                let visible: String = out
                    .chars()
                    .filter(|ch| !matches!(ch, '\u{2066}'..='\u{2069}'))
                    .collect();
                assert_eq!(visible, input, "visible changed: {input:?} -> {out:?}");
            }
        }
    }

    #[test]
    fn arabic_presentation_forms_still_fold() {
        // U+FE8D/U+FE8E are isolated/final presentation forms of ا: the
        // selective compatibility pass still folds exactly these.
        let options = FixOptions::default();
        assert_eq!(run_with("\u{FE8D}\u{FE8E}", &options), "اا");
    }

    #[test]
    fn mixed_bracket_contents_follow_first_strong_character() {
        for options in [
            FixOptions::layout_only(),
            FixOptions::mixed_direction_only(),
        ] {
            // Tie inside the brackets, Latin first, Arabic paragraph:
            // the segment is isolated so it keeps reading left-to-right.
            assert_eq!(
                run_with("مرحبا بالعالم (hello مرحبا) اليوم", &options),
                "مرحبا بالعالم (\u{2066}hello مرحبا\u{2069}) اليوم"
            );
            // Arabic first in an Arabic paragraph: reads naturally, no wrap.
            let input = "مرحبا بالعالم (مرحبا hello) اليوم";
            assert_eq!(run_with(input, &options), input, "changed: {input:?}");
        }
    }

    #[test]
    fn wrong_layout_sentence_converts_completely() {
        // Real-world sentence typed entirely on the English layout. The
        // short/inflected tokens (`'gujdi`, `[vfdi`, `luh`) score too low
        // individually, but the line direction is established by the rest,
        // so line completion converts them too instead of leaving a
        // half-Arabic, half-gibberish result behind.
        let input = "gh lh hkjd 'gujdi hgwfo [vfdi , hkh luh";
        assert_eq!(
            run_with(input, &FixOptions::default()),
            "لا ما انتي طلعتيه الصبخ جربيه و انا معا"
        );
        // The layout preset (in-place shortcut) completes it as well.
        assert_eq!(
            run_with(input, &FixOptions::layout_only()),
            "لا ما انتي طلعتيه الصبخ جربيه و انا معا"
        );
    }

    #[test]
    fn line_completion_keeps_confident_english() {
        // One wrong-layout word inside correct English: only that word
        // converts; the completion pass must not flip the English around it.
        assert_eq!(
            run_with("hello world lvpfh today", &FixOptions::default()),
            "hello world مرحبا today"
        );
        // Correct Arabic with a deliberate English term stays untouched.
        let input = "انا بحب Netflix جدا";
        assert_eq!(run_with(input, &FixOptions::default()), input);
    }

    #[test]
    fn equation_run_is_isolated_inside_arabic_line() {
        // An LTR equation tail inside an Arabic sentence: without an
        // isolate, RTL surfaces reorder the number chunks and mirror the
        // brackets. The desktop presets (isolate on) wrap the whole tail;
        // a single bare number is not wrapped.
        assert_eq!(
            run_with("المعادلة: 5+234×3 (6345) (53)", &FixOptions::layout_only()),
            "المعادلة: \u{2066}5+234×3 (6345) (53)\u{2069}"
        );
        // No space after the colon: the isolate pass inserts it once, so a
        // second pass changes nothing (spacing alone would not be stable).
        let nospace = "المعادلة:5+234×3 (6345) (53)";
        let once = run_with(nospace, &FixOptions::layout_only());
        assert_eq!(
            once,
            "المعادلة: \u{2066}5+234×3 (6345) (53)\u{2069}"
        );
        assert_eq!(run_with(&once, &FixOptions::layout_only()), once);
        // A Latin `x` between digit groups is a times sign, not a variable.
        assert_eq!(
            run_with("المعادلة: 5+234x3 (53)", &FixOptions::layout_only()),
            "المعادلة: \u{2066}5+234x3 (53)\u{2069}"
        );
        let input = "عندي 5 كتب و 12 قلم";
        assert_eq!(run_with(input, &FixOptions::layout_only()), input);
    }

    #[test]
    fn reversed_brackets_around_numbers_are_swapped() {
        // Visual-order copies of equations arrive with mirrored brackets
        // around digit-only contents; digits count as direction evidence.
        assert_eq!(
            run_with("المعادلة: )53( 6345 )3+432+5(", &FixOptions::default()),
            "المعادلة: (53) 6345 (3+432+5)"
        );
    }

    #[test]
    fn signs_and_brackets_in_arabic_lines_are_isolated() {
        // General rule: any digit-bearing LTR run with signs, brackets or
        // an assignment inside an RTL-dominant line is isolated as one
        // unit, so operators and brackets cannot strand or reorder.
        let options = FixOptions::layout_only();
        assert_eq!(
            run_with("المعادلة: (5-3) × 2 = 4", &options),
            "المعادلة: \u{2066}(5-3) × 2 = 4\u{2069}"
        );
        assert_eq!(
            run_with("القيمة x = -5 و y = 7", &options),
            "القيمة \u{2066}x = -5\u{2069} و \u{2066}y = 7\u{2069}"
        );
        assert_eq!(
            run_with("المعادلة: (6345) (53)", &options),
            "المعادلة: \u{2066}(6345) (53)\u{2069}"
        );
        assert_eq!(
            run_with("السعر 5-10 ريال", &options),
            "السعر \u{2066}5-10\u{2069} ريال"
        );
        // Idempotent: isolating the output again changes nothing.
        let once = run_with("المعادلة: (5-3) × 2 = 4", &options);
        assert_eq!(run_with(&once, &options), once);
    }

    #[test]
    fn greeting_sentence_converts_completely() {
        // Only half of the eligible tokens convert confidently on their
        // own (السلام / عليكم / الله); the rest are inflected forms whose
        // individual scores are too low. No token-count or majority rule
        // gates completion — the established line hint is enough.
        assert_eq!(
            run_with(
                "hgsghl ugd;l , vpli hggl , fvh;hji dh;vhl",
                &FixOptions::default()
            ),
            "السلام عليكم و رحمه اللم و براكاته ياكرام"
        );
    }

    #[test]
    fn two_key_tokens_convert_without_any_count_rule() {
        // A line of nothing but two-key tokens: each votes on aggregate
        // score evidence and converts; no minimum letter/token count.
        assert_eq!(run_with("gh lh", &FixOptions::default()), "لا ما");
    }

    #[test]
    fn correct_arabic_names_are_not_reversed() {
        // مالك is a correct Arabic word; its reverse كلام is in the
        // dictionary while مالك itself is not, which used to flip it.
        // Pure same-script reversal is not judged per token anymore.
        for input in ["مالك", "اسلام ثم مالك", "islam ثم malek", "بيشتغل", "كتاب جديد على الطاولة"] {
            assert_eq!(run_with(input, &FixOptions::default()), input, "changed: {input:?}");
        }
    }

    #[test]
    fn arabic_name_tokens_convert_by_keyboard_reading() {
        // لاهمشم is "bilal" typed on an Arabic layout (b key = لا): the
        // deterministic لا→b keyboard reading wins over the gh reading.
        assert_eq!(run_with("لاهمشم", &FixOptions::default()), "bilal");
    }

    #[test]
    fn rare_correct_english_stays_in_hinted_lines() {
        // Rare but real English words must not flip just because the line
        // hint points ToArabic: their Arabic keyboard readings are
        // implausible, and plausible spellings keep dict_only protection.
        assert_eq!(
            run_with("lvpfh rhythm", &FixOptions::default()),
            "\u{200e}مرحبا rhythm"
        );
        assert_eq!(
            run_with("lvpfh zephyr", &FixOptions::default()),
            "\u{200e}مرحبا zephyr"
        );
        // Direct reading wins over a reversed one without lexicon support.
        assert_eq!(run_with("hv,p", &FixOptions::layout_only()), "اروح");
    }

    #[test]
    fn layout_punct_tokens_and_standalone_names_convert() {
        // Short tokens carrying layout punctuation are keyboard-shaped:
        // the comma/brackets are Arabic keys (و/د/ج), not punctuation.
        assert_eq!(
            run_with("i, fdpf hgri,m []h", &FixOptions::default()),
            "هو بيحب القهوة جدا"
        );
        // A lone gibberish name token converts even without line context
        // when its Arabic reading is plausible and its English reading
        // is not a correct word.
        assert_eq!(run_with("k,vihk", &FixOptions::default()), "نورهان");
    }

    #[test]
    fn explicit_layout_shortcut_converts_single_letter() {
        // The layout shortcut is an explicit request: a lone `h` is not a
        // correct English word, so it converts to the Arabic letter on
        // its key (ا). A correct English word still stays untouched.
        assert_eq!(run_with("h", &FixOptions::layout_only()), "ا");
        assert_eq!(run_with("hello", &FixOptions::layout_only()), "hello");
    }

    #[test]
    fn short_dictionary_tokens_convert_at_line_completion() {
        // `agh` is a frequency-list English interjection, but at the head
        // of an established wrong-layout line it is Arabic keys (شلا), not
        // English. The whole line converts; nothing Latin is left behind.
        assert_eq!(
            run_with(
                "agh lh hkjd 'gujdi hgwfo [vfdi , hkh luh",
                &FixOptions::default()
            ),
            "شلا ما انتي طلعتيه الصبخ جربيه و انا معا"
        );
    }
}
