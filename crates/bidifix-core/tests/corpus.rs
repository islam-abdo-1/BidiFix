use std::fs;
use std::path::PathBuf;

use bidifix_core::{fix, BaseDirection, FixError, FixOptions, Strictness};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    name: String,
    input: String,
    expected: String,
    #[serde(default)]
    options: CaseOptions,
}

#[derive(Debug, Default, Deserialize)]
struct CaseOptions {
    strictness: Option<Strictness>,
    base_direction: Option<BaseDirection>,
}

fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus/basic.json")
}

#[test]
fn corpus_cases_are_fixed_and_idempotent() {
    let data = fs::read_to_string(corpus_path()).expect("read tests/corpus/basic.json");
    let corpus: Corpus = serde_json::from_str(&data).expect("parse corpus JSON");
    assert!(!corpus.cases.is_empty(), "corpus must not be empty");

    for case in corpus.cases {
        let mut options = FixOptions::default();
        if let Some(strictness) = case.options.strictness {
            options.strictness = strictness;
        }
        if let Some(direction) = case.options.base_direction {
            options.base_direction = direction;
        }

        let first = fix(&case.input, &options)
            .unwrap_or_else(|error| panic!("case '{}' failed: {error}", case.name));
        assert_eq!(
            first.text, case.expected,
            "case '{}' produced the wrong output",
            case.name
        );

        let second = fix(&first.text, &options)
            .unwrap_or_else(|error| panic!("case '{}' failed on second pass: {error}", case.name));
        assert_eq!(
            second.text, first.text,
            "case '{}' is not idempotent",
            case.name
        );
    }
}

#[test]
fn rejects_input_over_the_limit() {
    let options = FixOptions {
        max_chars: 3,
        ..FixOptions::default()
    };
    let error = fix("abcd", &options).expect_err("input must be rejected");
    assert_eq!(
        error,
        FixError::TooLong {
            limit: 3,
            actual: 4
        }
    );
}

#[test]
fn reports_that_text_changed() {
    let result = fix("مرحبا   بالعالم", &FixOptions::default()).expect("fix");
    assert!(result.changed);
    assert!(!result.report.changes.is_empty());
}

#[test]
fn light_mode_does_not_add_direction_marks() {
    let options = FixOptions {
        strictness: Strictness::Light,
        ..FixOptions::default()
    };
    let result = fix("hello مرحبا بالعالم", &options).expect("fix");
    assert_eq!(result.text, "hello مرحبا بالعالم");
}
