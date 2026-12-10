use bidifix_core::{fix, FixOptions, Strictness};
use wasm_bindgen::prelude::*;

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

    let options = FixOptions {
        strictness,
        ..FixOptions::default()
    };

    match fix(input, &options) {
        Ok(result) => serde_json::to_string(&result)
            .map_err(|error| JsValue::from_str(&error.to_string())),
        Err(error) => Err(JsValue::from_str(&error.to_string())),
    }
}
