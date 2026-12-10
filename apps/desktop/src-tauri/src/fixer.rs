//! The in-place fix: copy the selection, repair it, paste it back and restore
//! the user's clipboard afterwards.

use std::sync::atomic::Ordering;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bidifix_core::fix;
use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_V};

use crate::input::{foreground_pid, own_window_active, send_ctrl, wait_for_release};
use crate::{clipboard, settings, tray, AppState};

struct BusyGuard<'a>(&'a AppState);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::SeqCst);
    }
}

pub fn run_fix(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let _guard = BusyGuard(state.inner());

    let config = state.snapshot();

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

    let options = settings::fix_options(&config);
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
