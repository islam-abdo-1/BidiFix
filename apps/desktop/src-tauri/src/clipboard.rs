//! Raw Win32 clipboard snapshot and restore.
//!
//! A Ctrl+C replaces the whole clipboard, including images, files and rich
//! text. Before simulating the copy we save every global-memory format, then
//! put the user's clipboard back after the simulated paste.

use std::thread::sleep;
use std::time::Duration;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    GetClipboardSequenceNumber, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

// `GlobalFree` is missing from the windows-sys 0.59 bindings, so declare the
// kernel32 entry point directly. It is only called on handles we allocated
// ourselves and only when ownership did not transfer to the clipboard.
#[link(name = "kernel32")]
extern "system" {
    fn GlobalFree(hmem: HANDLE) -> HANDLE;
}

const MAX_FORMAT_BYTES: usize = 64 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 192 * 1024 * 1024;
const OPEN_ATTEMPTS: u32 = 12;
const OPEN_DELAY_MS: u64 = 35;

#[derive(Debug, Clone)]
struct SavedFormat {
    format: u32,
    bytes: Vec<u8>,
}

/// A copy of the clipboard taken before the simulated Ctrl+C.
#[derive(Debug, Clone)]
pub struct Snapshot {
    formats: Vec<SavedFormat>,
}

impl Snapshot {
    /// True when at least one clipboard format was saved.
    pub fn is_empty(&self) -> bool {
        self.formats.is_empty()
    }
}

/// The clipboard sequence number. It changes whenever an app writes the
/// clipboard, which is how we wait for the simulated copy to land.
pub fn sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Save every format that lives in global memory.
///
/// GDI handles such as `CF_BITMAP` are skipped; apps that publish images
/// normally publish `CF_DIB` alongside them, and that format is preserved.
pub fn snapshot() -> Option<Snapshot> {
    with_clipboard(|| {
        let mut formats = Vec::new();
        let mut total = 0usize;
        let mut format = 0u32;

        loop {
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                break;
            }

            let handle = unsafe { GetClipboardData(format) };
            if handle.is_null() {
                continue;
            }

            let size = unsafe { GlobalSize(handle) };
            if size == 0 || size > MAX_FORMAT_BYTES || total + size > MAX_TOTAL_BYTES {
                continue;
            }

            let pointer = unsafe { GlobalLock(handle) };
            if pointer.is_null() {
                continue;
            }

            let bytes = unsafe { std::slice::from_raw_parts(pointer as *const u8, size) }.to_vec();
            let _ = unsafe { GlobalUnlock(handle) };

            total += bytes.len();
            formats.push(SavedFormat { format, bytes });
        }

        if formats.is_empty() {
            None
        } else {
            Some(Snapshot { formats })
        }
    })
    .flatten()
}

/// Put a snapshot back. Returns false when the clipboard stayed locked.
pub fn restore(snapshot: &Snapshot) -> bool {
    if snapshot.is_empty() {
        return true;
    }

    with_clipboard(|| {
        if unsafe { EmptyClipboard() } == 0 {
            return false;
        }

        for saved in &snapshot.formats {
            if saved.bytes.is_empty() {
                continue;
            }
            if let Some(handle) = alloc_bytes(&saved.bytes) {
                if unsafe { SetClipboardData(saved.format, handle) }.is_null() {
                    let _ = unsafe { GlobalFree(handle) };
                }
            }
        }

        true
    })
    .unwrap_or(false)
}

/// Read plain text from the clipboard, if any.
pub fn read_text() -> Option<String> {
    with_clipboard(|| {
        let handle = unsafe { GetClipboardData(CF_UNICODETEXT as u32) };
        if handle.is_null() {
            return None;
        }

        let size = unsafe { GlobalSize(handle) };
        if !(2..=MAX_FORMAT_BYTES).contains(&size) {
            return None;
        }

        let pointer = unsafe { GlobalLock(handle) };
        if pointer.is_null() {
            return None;
        }

        let units = unsafe { std::slice::from_raw_parts(pointer as *const u16, size / 2) };
        let end = units.iter().position(|&unit| unit == 0).unwrap_or(units.len());
        let text = String::from_utf16_lossy(&units[..end]);
        let _ = unsafe { GlobalUnlock(handle) };

        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    })
    .flatten()
}

/// Replace the clipboard with plain Unicode text.
pub fn write_text(text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0u16)).collect();
    let bytes = wide.len() * std::mem::size_of::<u16>();

    with_clipboard(|| {
        if unsafe { EmptyClipboard() } == 0 {
            return false;
        }

        let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) };
        if handle.is_null() {
            return false;
        }

        let pointer = unsafe { GlobalLock(handle) };
        if pointer.is_null() {
            let _ = unsafe { GlobalFree(handle) };
            return false;
        }

        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, pointer as *mut u8, bytes);
        }
        let _ = unsafe { GlobalUnlock(handle) };

        if unsafe { SetClipboardData(CF_UNICODETEXT as u32, handle) }.is_null() {
            let _ = unsafe { GlobalFree(handle) };
            return false;
        }

        true
    })
    .unwrap_or(false)
}

struct ClipboardGuard;

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}

fn with_clipboard<T>(action: impl FnOnce() -> T) -> Option<T> {
    for _ in 0..OPEN_ATTEMPTS {
        let opened = unsafe { OpenClipboard(std::ptr::null_mut()) };
        if opened != 0 {
            let _guard = ClipboardGuard;
            return Some(action());
        }
        sleep(Duration::from_millis(OPEN_DELAY_MS));
    }
    None
}

fn alloc_bytes(bytes: &[u8]) -> Option<HANDLE> {
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
        if handle.is_null() {
            return None;
        }

        let pointer = GlobalLock(handle);
        if pointer.is_null() {
            let _ = GlobalFree(handle);
            return None;
        }

        std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer as *mut u8, bytes.len());
        let _ = GlobalUnlock(handle);

        Some(handle)
    }
}
