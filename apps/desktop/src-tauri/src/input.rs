//! Simulated keyboard input and foreground-window helpers.

use std::thread::sleep;
use std::time::{Duration, Instant};

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

const KEYUP: u32 = KEYEVENTF_KEYUP;

/// Send Ctrl plus one virtual key to the foreground window.
pub fn send_ctrl(vk: u16) -> bool {
    let inputs = [
        key_event(VK_CONTROL, false),
        key_event(vk, false),
        key_event(vk, true),
        key_event(VK_CONTROL, true),
    ];

    let sent = unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    sent == inputs.len() as u32
}

/// True when no modifier key is physically held.
pub fn modifiers_released() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        .all(|vk| !is_down(vk))
}

/// Wait until the user releases the shortcut keys, so the simulated
/// Ctrl+C/Ctrl+V does not inherit a held Shift or Alt. Gives up after the
/// timeout instead of hanging.
pub fn wait_for_release(timeout_ms: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(timeout_ms) {
        if modifiers_released() {
            return;
        }
        sleep(Duration::from_millis(20));
    }
}

/// Process id of the current foreground window.
pub fn foreground_pid() -> Option<u32> {
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, &mut pid);
        if pid == 0 {
            None
        } else {
            Some(pid)
        }
    }
}

/// True when BidiFix itself owns the foreground window.
pub fn own_window_active() -> bool {
    foreground_pid() == Some(std::process::id())
}

fn is_down(vk: u16) -> bool {
    let state = unsafe { GetAsyncKeyState(vk as i32) };
    (state as u16 & 0x8000) != 0
}

fn key_event(vk: u16, key_up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
