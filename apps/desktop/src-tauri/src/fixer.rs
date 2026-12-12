//! The in-place fix: copy the selection, repair it, paste it back and restore
//! the user's clipboard afterwards.

use std::sync::atomic::Ordering;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bidifix_core::{fix, FixOptions};
use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_V};

use crate::input::{foreground_pid, own_window_active, send_ctrl, wait_for_release};
use crate::{clipboard, tray, AppState};

struct BusyGuard<'a>(&'a AppState);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

/// Keyboard-layout conversion only, in place: the main shortcut.
pub fn run_layout_fix(app: &AppHandle) {
    run_fix_with(app, FixOptions::layout_only());
}

/// Capture the current selection without pasting anything back, then open
/// the fixer window with the FULL fix (keyboard layout, visual order and
/// direction) so the user can read the before/after result in BidiFix and
/// copy it from there. This is the second shortcut: it serves read-only
/// surfaces like chat answers that cannot be edited in place. Running the
/// full fix here matters: selection text is very often Arabic typed on an
/// English keyboard, and a direction-only pass would leave it untouched.
pub fn capture_and_open_mixed(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let _guard = BusyGuard(state.inner());

    if own_window_active() {
        // Reset any stale pending mode: showing the window bare would keep
        // whatever mode a previous capture left behind.
        tray::open_fallback_with(app, None, "full");
        return;
    }

    let Some(origin) = foreground_pid() else {
        tray::notify(app, "no-selection", "");
        tray::open_fallback_with(app, None, "full");
        return;
    };

    let snapshot = clipboard::snapshot();
    let sequence = clipboard::sequence();

    wait_for_release(900);
    if foreground_pid() != Some(origin) {
        restore(&snapshot);
        tray::notify(app, "focus-changed", "");
        tray::open_fallback_with(app, None, "full");
        return;
    }

    let captured = if send_ctrl(VK_C) {
        wait_for_text(sequence, 1500)
    } else {
        None
    };
    restore(&snapshot);

    match captured {
        Some(text) => tray::open_fallback_with(app, Some(text), "full"),
        None => {
            tray::notify(app, "no-selection", "");
            tray::open_fallback_with(app, None, "full");
        }
    }
}

fn run_fix_with(app: &AppHandle, options: FixOptions) {
    let state = app.state::<AppState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let _guard = BusyGuard(state.inner());

    if own_window_active() {
        tray::notify(app, "own-window", "");
        return;
    }

    let Some(origin) = foreground_pid() else {
        tray::notify(app, "no-selection", "");
        return;
    };

    let snapshot = clipboard::snapshot();
    let sequence = clipboard::sequence();

    wait_for_release(900);
    if foreground_pid() != Some(origin) {
        restore(&snapshot);
        tray::notify(app, "focus-changed", "");
        return;
    }

    if !send_ctrl(VK_C) {
        restore(&snapshot);
        tray::notify(app, "blocked", "");
        return;
    }

    let Some(text) = wait_for_text(sequence, 1500) else {
        restore(&snapshot);
        tray::notify(app, "no-selection", "");
        return;
    };

    let result = match fix(&text, &options) {
        Ok(result) => result,
        Err(err) => {
            restore(&snapshot);
            tray::notify(app, "too-long", &err.to_string());
            return;
        }
    };

    if !result.changed {
        restore(&snapshot);
        tray::notify(app, "clean", "");
        return;
    }

    if !clipboard::write_text(&result.text) {
        restore(&snapshot);
        tray::notify(app, "clipboard-busy", "");
        return;
    }

    sleep(Duration::from_millis(60));
    if foreground_pid() != Some(origin) {
        restore(&snapshot);
        tray::notify(app, "focus-changed", "");
        return;
    }

    if !send_ctrl(VK_V) {
        restore(&snapshot);
        tray::notify(app, "blocked", "");
        return;
    }

    // Give the target app time to read the clipboard, then put the user's
    // original clipboard back.
    sleep(Duration::from_millis(420));
    restore(&snapshot);

    tray::notify_fixed(app, &result.report.changes);
}

fn wait_for_text(sequence: u32, timeout_ms: u64) -> Option<String> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(timeout_ms) {
        if clipboard::sequence() != sequence {
            if let Some(text) = clipboard::read_text() {
                if !text.trim().is_empty() {
                    return Some(text);
                }
            }
        }
        sleep(Duration::from_millis(35));
    }
    None
}

fn restore(snapshot: &Option<clipboard::Snapshot>) {
    if let Some(snapshot) = snapshot {
        let _ = clipboard::restore(snapshot);
    }
}
