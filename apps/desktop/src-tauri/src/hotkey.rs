//! Shortcut parsing and registration helpers.
//!
//! The UI captures a key combination and stores a canonical string such as
//! `Ctrl+Alt+F`. We parse that string ourselves instead of relying on the
//! plugin's string format so the stored settings stay readable and stable.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

use std::sync::atomic::Ordering;

/// A parsed, canonical shortcut.
#[derive(Debug, Clone)]
pub struct Hotkey {
    /// Canonical text, for example `Ctrl+Alt+Shift+F`.
    pub text: String,
    /// Ready-to-register shortcut.
    pub shortcut: Shortcut,
}

/// Parse a shortcut string. Only one non-modifier key is allowed.
pub fn parse(input: &str) -> Result<Hotkey, String> {
    let mut modifiers = Modifiers::empty();
    let mut key: Option<Code> = None;

    for raw in input.split('+') {
        let token = raw.trim();
        if token.is_empty() {
            continue;
        }

        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "win" | "super" | "meta" | "cmd" => modifiers |= Modifiers::SUPER,
            _ => {
                if key.is_some() {
                    return Err("Use only one key besides the modifiers.".into());
                }
                key = Some(key_from_token(token)?);
            }
        }
    }

    let key = key.ok_or_else(|| "Add a key to the shortcut.".to_string())?;

    // A bare letter would fire while typing, so it needs a real modifier.
    // Function keys are the exception: F8 alone is a common choice for a
    // one-key shortcut and cannot be typed into text.
    let needs_modifier = !is_function_key(key);
    if needs_modifier && (modifiers.is_empty() || modifiers == Modifiers::SHIFT) {
        return Err("Include Ctrl, Alt or Win in the shortcut.".into());
    }

    let mut parts = Vec::new();
    if modifiers.contains(Modifiers::CONTROL) {
        parts.push("Ctrl");
    }
    if modifiers.contains(Modifiers::ALT) {
        parts.push("Alt");
    }
    if modifiers.contains(Modifiers::SHIFT) {
        parts.push("Shift");
    }
    if modifiers.contains(Modifiers::SUPER) {
        parts.push("Win");
    }
    parts.push(display_key(key));

    Ok(Hotkey {
        text: parts.join("+"),
        shortcut: Shortcut::new(Some(modifiers), key),
    })
}

/// Register both shortcuts. Returns warnings for the ones Windows rejected.
pub fn bind_all(app: &AppHandle, main: &str, fallback: &str) -> Vec<String> {
    let _ = app.global_shortcut().unregister_all();

    let mut warnings = Vec::new();
    let mut bound_main = None;
    let mut bound_fallback = None;

    match bind_one(app, main, false) {
        Ok(canonical) => bound_main = Some(canonical),
        Err(err) => warnings.push(format!("{main}: {err}")),
    }

    match bind_one(app, fallback, true) {
        Ok(canonical) => bound_fallback = Some(canonical),
        Err(err) => warnings.push(format!("{fallback}: {err}")),
    }

    app.state::<crate::AppState>()
        .set_bound(bound_main, bound_fallback);

    warnings
}

fn bind_one(app: &AppHandle, text: &str, is_fallback: bool) -> Result<String, String> {
    let hotkey = parse(text)?;
    let canonical = hotkey.text.clone();
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(hotkey.shortcut, move |_app, _shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            if _app
                .state::<crate::AppState>()
                .capturing
                .load(Ordering::SeqCst)
            {
                return;
            }
            // Never fire while BidiFix's own windows are in front: their
            // Ctrl+S already means Save, and simulating copy/paste against
            // our own WebView is never what the user wants.
            if crate::input::own_window_active() {
                return;
            }
            let handle = handle.clone();
            std::thread::spawn(move || {
                if is_fallback {
                    crate::fixer::capture_and_open_mixed(&handle);
                } else {
                    crate::fixer::run_layout_fix(&handle);
                }
            });
        })
        .map_err(|err| err.to_string())?;
    Ok(canonical)
}

fn key_from_token(token: &str) -> Result<Code, String> {
    let upper = token.to_ascii_uppercase();

    if upper.len() == 1 {
        let ch = upper.chars().next().unwrap_or('A');
        if let Some(code) = letter_code(ch) {
            return Ok(code);
        }
        if let Some(digit) = ch.to_digit(10) {
            return Ok(digit_code(digit));
        }
    }

    if let Some(rest) = upper.strip_prefix('F') {
        if let Ok(number) = rest.parse::<u8>() {
            if let Some(code) = function_code(number) {
                return Ok(code);
            }
        }
    }

    if let Some(rest) = upper.strip_prefix("NUMPAD") {
        if let Ok(digit) = rest.parse::<u32>() {
            if digit <= 9 {
                return Ok(numpad_code(digit));
            }
        }
    }

    match upper.as_str() {
        "SPACE" => Ok(Code::Space),
        "ENTER" | "RETURN" => Ok(Code::Enter),
        "TAB" => Ok(Code::Tab),
        "BACKSPACE" => Ok(Code::Backspace),
        "DELETE" | "DEL" => Ok(Code::Delete),
        "INSERT" | "INS" => Ok(Code::Insert),
        "HOME" => Ok(Code::Home),
        "END" => Ok(Code::End),
        "PAGEUP" | "PGUP" => Ok(Code::PageUp),
        "PAGEDOWN" | "PGDN" => Ok(Code::PageDown),
        "UP" | "ARROWUP" => Ok(Code::ArrowUp),
        "DOWN" | "ARROWDOWN" => Ok(Code::ArrowDown),
        "LEFT" | "ARROWLEFT" => Ok(Code::ArrowLeft),
        "RIGHT" | "ARROWRIGHT" => Ok(Code::ArrowRight),
        "ESC" | "ESCAPE" => Ok(Code::Escape),
        "MINUS" => Ok(Code::Minus),
        "EQUAL" => Ok(Code::Equal),
        "COMMA" => Ok(Code::Comma),
        "PERIOD" => Ok(Code::Period),
        "SLASH" => Ok(Code::Slash),
        "SEMICOLON" => Ok(Code::Semicolon),
        "QUOTE" => Ok(Code::Quote),
        "BACKQUOTE" => Ok(Code::Backquote),
        "NUMPADADD" => Ok(Code::NumpadAdd),
        "NUMPADSUBTRACT" => Ok(Code::NumpadSubtract),
        "NUMPADMULTIPLY" => Ok(Code::NumpadMultiply),
        "NUMPADDIVIDE" => Ok(Code::NumpadDivide),
        "NUMPADDECIMAL" => Ok(Code::NumpadDecimal),
        "NUMPADENTER" => Ok(Code::NumpadEnter),
        _ => Err(format!("Unknown key: {token}")),
    }
}

fn display_key(code: Code) -> &'static str {
    match code {
        Code::KeyA => "A",
        Code::KeyB => "B",
        Code::KeyC => "C",
        Code::KeyD => "D",
        Code::KeyE => "E",
        Code::KeyF => "F",
        Code::KeyG => "G",
        Code::KeyH => "H",
        Code::KeyI => "I",
        Code::KeyJ => "J",
        Code::KeyK => "K",
        Code::KeyL => "L",
        Code::KeyM => "M",
        Code::KeyN => "N",
        Code::KeyO => "O",
        Code::KeyP => "P",
        Code::KeyQ => "Q",
        Code::KeyR => "R",
        Code::KeyS => "S",
        Code::KeyT => "T",
        Code::KeyU => "U",
        Code::KeyV => "V",
        Code::KeyW => "W",
        Code::KeyX => "X",
        Code::KeyY => "Y",
        Code::KeyZ => "Z",
        Code::Digit0 => "0",
        Code::Digit1 => "1",
        Code::Digit2 => "2",
        Code::Digit3 => "3",
        Code::Digit4 => "4",
        Code::Digit5 => "5",
        Code::Digit6 => "6",
        Code::Digit7 => "7",
        Code::Digit8 => "8",
        Code::Digit9 => "9",
        Code::F1 => "F1",
        Code::F2 => "F2",
        Code::F3 => "F3",
        Code::F4 => "F4",
        Code::F5 => "F5",
        Code::F6 => "F6",
        Code::F7 => "F7",
        Code::F8 => "F8",
        Code::F9 => "F9",
        Code::F10 => "F10",
        Code::F11 => "F11",
        Code::F12 => "F12",
        Code::F13 => "F13",
        Code::F14 => "F14",
        Code::F15 => "F15",
        Code::F16 => "F16",
        Code::F17 => "F17",
        Code::F18 => "F18",
        Code::F19 => "F19",
        Code::F20 => "F20",
        Code::F21 => "F21",
        Code::F22 => "F22",
        Code::F23 => "F23",
        Code::F24 => "F24",
        Code::Space => "Space",
        Code::Enter => "Enter",
        Code::Tab => "Tab",
        Code::Backspace => "Backspace",
        Code::Delete => "Delete",
        Code::Insert => "Insert",
        Code::Home => "Home",
        Code::End => "End",
        Code::PageUp => "PageUp",
        Code::PageDown => "PageDown",
        Code::ArrowUp => "Up",
        Code::ArrowDown => "Down",
        Code::ArrowLeft => "Left",
        Code::ArrowRight => "Right",
        Code::Escape => "Escape",
        Code::Minus => "Minus",
        Code::Equal => "Equal",
        Code::Comma => "Comma",
        Code::Period => "Period",
        Code::Slash => "Slash",
        Code::Semicolon => "Semicolon",
        Code::Quote => "Quote",
        Code::Backquote => "Backquote",
        Code::Numpad0 => "Numpad0",
        Code::Numpad1 => "Numpad1",
        Code::Numpad2 => "Numpad2",
        Code::Numpad3 => "Numpad3",
        Code::Numpad4 => "Numpad4",
        Code::Numpad5 => "Numpad5",
        Code::Numpad6 => "Numpad6",
        Code::Numpad7 => "Numpad7",
        Code::Numpad8 => "Numpad8",
        Code::Numpad9 => "Numpad9",
        Code::NumpadAdd => "NumpadAdd",
        Code::NumpadSubtract => "NumpadSubtract",
        Code::NumpadMultiply => "NumpadMultiply",
        Code::NumpadDivide => "NumpadDivide",
        Code::NumpadDecimal => "NumpadDecimal",
        Code::NumpadEnter => "NumpadEnter",
        _ => "Key",
    }
}

fn letter_code(ch: char) -> Option<Code> {
    let code = match ch {
        'A' => Code::KeyA,
        'B' => Code::KeyB,
        'C' => Code::KeyC,
        'D' => Code::KeyD,
        'E' => Code::KeyE,
        'F' => Code::KeyF,
        'G' => Code::KeyG,
        'H' => Code::KeyH,
        'I' => Code::KeyI,
        'J' => Code::KeyJ,
        'K' => Code::KeyK,
        'L' => Code::KeyL,
        'M' => Code::KeyM,
        'N' => Code::KeyN,
        'O' => Code::KeyO,
        'P' => Code::KeyP,
        'Q' => Code::KeyQ,
        'R' => Code::KeyR,
        'S' => Code::KeyS,
        'T' => Code::KeyT,
        'U' => Code::KeyU,
        'V' => Code::KeyV,
        'W' => Code::KeyW,
        'X' => Code::KeyX,
        'Y' => Code::KeyY,
        'Z' => Code::KeyZ,
        _ => return None,
    };
    Some(code)
}

fn numpad_code(digit: u32) -> Code {
    match digit {
        1 => Code::Numpad1,
        2 => Code::Numpad2,
        3 => Code::Numpad3,
        4 => Code::Numpad4,
        5 => Code::Numpad5,
        6 => Code::Numpad6,
        7 => Code::Numpad7,
        8 => Code::Numpad8,
        9 => Code::Numpad9,
        _ => Code::Numpad0,
    }
}

fn is_function_key(code: Code) -> bool {
    matches!(
        code,
        Code::F1
            | Code::F2
            | Code::F3
            | Code::F4
            | Code::F5
            | Code::F6
            | Code::F7
            | Code::F8
            | Code::F9
            | Code::F10
            | Code::F11
            | Code::F12
            | Code::F13
            | Code::F14
            | Code::F15
            | Code::F16
            | Code::F17
            | Code::F18
            | Code::F19
            | Code::F20
            | Code::F21
            | Code::F22
            | Code::F23
            | Code::F24
    )
}

fn digit_code(digit: u32) -> Code {
    match digit {
        1 => Code::Digit1,
        2 => Code::Digit2,
        3 => Code::Digit3,
        4 => Code::Digit4,
        5 => Code::Digit5,
        6 => Code::Digit6,
        7 => Code::Digit7,
        8 => Code::Digit8,
        9 => Code::Digit9,
        _ => Code::Digit0,
    }
}

fn function_code(number: u8) -> Option<Code> {
    let code = match number {
        1 => Code::F1,
        2 => Code::F2,
        3 => Code::F3,
        4 => Code::F4,
        5 => Code::F5,
        6 => Code::F6,
        7 => Code::F7,
        8 => Code::F8,
        9 => Code::F9,
        10 => Code::F10,
        11 => Code::F11,
        12 => Code::F12,
        13 => Code::F13,
        14 => Code::F14,
        15 => Code::F15,
        16 => Code::F16,
        17 => Code::F17,
        18 => Code::F18,
        19 => Code::F19,
        20 => Code::F20,
        21 => Code::F21,
        22 => Code::F22,
        23 => Code::F23,
        24 => Code::F24,
        _ => return None,
    };
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_defaults() {
        let main = parse("Ctrl+Alt+F").expect("main");
        assert_eq!(main.text, "Ctrl+Alt+F");
        let fallback = parse("ctrl + alt + shift + f").expect("fallback");
        assert_eq!(fallback.text, "Ctrl+Alt+Shift+F");
    }

    #[test]
    fn rejects_unsafe_combinations() {
        assert!(parse("F").is_err());
        assert!(parse("Shift+F").is_err());
        assert!(parse("Ctrl+Alt").is_err());
        assert!(parse("Ctrl+Alt+F+G").is_err());
    }

    #[test]
    fn supports_function_and_named_keys() {
        assert_eq!(parse("Ctrl+F8").unwrap().text, "Ctrl+F8");
        assert_eq!(parse("Ctrl+Alt+Space").unwrap().text, "Ctrl+Alt+Space");
        assert_eq!(
            parse("Win+Shift+Left").unwrap().text,
            "Shift+Win+Left"
        );
    }

    #[test]
    fn allows_a_bare_function_key() {
        assert_eq!(parse("F8").unwrap().text, "F8");
        assert_eq!(parse("F24").unwrap().text, "F24");
        assert_eq!(parse("Shift+F8").unwrap().text, "Shift+F8");
    }

    #[test]
    fn supports_numpad_keys() {
        assert_eq!(parse("Ctrl+Alt+Numpad3").unwrap().text, "Ctrl+Alt+Numpad3");
        assert_eq!(parse("Ctrl+NumpadAdd").unwrap().text, "Ctrl+NumpadAdd");
    }
}
