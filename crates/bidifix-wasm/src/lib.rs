use bidifix_core::{fix, FixOptions, Strictness};
use wasm_bindgen::prelude::*;

fn run_with_options(input: &str, options: FixOptions) -> Result<String, JsValue> {
    match fix(input, &options) {
        Ok(result) => {
            serde_json::to_string(&result).map_err(|error| JsValue::from_str(&error.to_string()))
        }
        Err(error) => Err(JsValue::from_str(&error.to_string())),
    }
}

/// Fix text and return a JSON-encoded [`bidifix_core::FixResult`].
///
/// `strictness` is one of `"light"`, `"normal"` or `"aggressive"`.
#[wasm_bindgen]
pub fn fix_text(input: &str, strictness: &str) -> Result<String, JsValue> {
    let strictness = match strictness {
        "light" => Strictness::Light,
        "aggressive" => Strictness::Aggressive,
        _ => Strictness::Normal,
    };

    // The web demo and browser extension show the full fix, exactly like
    // the desktop manual window: bracketed segments are isolated too.
    let options = FixOptions {
        strictness,
        isolate_bracketed_segments: true,
        ..FixOptions::default()
    };

    run_with_options(input, options)
}

/// Fix text with a named preset and return a JSON-encoded
/// [`bidifix_core::FixResult`].
///
/// `preset` is `"layout"` (the manual layout shortcut), `"mixed"`
/// (the manual bidi shortcut), or anything else for the full
/// default pipeline. This only selects the existing presets; the
/// decision logic is identical to [`fix_text`]'s.
#[wasm_bindgen]
pub fn fix_text_preset(input: &str, preset: &str) -> Result<String, JsValue> {
    let options = match preset {
        "layout" => FixOptions::layout_only(),
        "mixed" => FixOptions {
            isolate_bracketed_segments: true,
            ..FixOptions::mixed_direction_only()
        },
        _ => FixOptions {
            isolate_bracketed_segments: true,
            ..FixOptions::default()
        },
    };

    run_with_options(input, options)
}
