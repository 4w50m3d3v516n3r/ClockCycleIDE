//! Another program's window on Windows.

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow,
};
use windows_sys::core::BOOL;

struct Search {
    process: u32,
    window: HWND,
}

unsafe extern "system" fn look(w: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` is the one from `show`, which waits for us.
    let s = unsafe { &mut *(search as *mut Search) };
    let mut process = 0;
    // SAFETY: plain questions about a window that exists.
    let main = unsafe {
        GetWindowThreadProcessId(w, &mut process);
        process == s.process && IsWindowVisible(w) != 0 && GetWindow(w, GW_OWNER).is_null()
    };
    if main {
        s.window = w;
    }
    !main as BOOL
}

/// Windows allows it because the person has just clicked in ours.
pub fn show(process: u32) {
    let mut s = Search { process, window: std::ptr::null_mut() };
    // SAFETY: `look` gets a pointer that lives until EnumWindows is done.
    unsafe {
        EnumWindows(Some(look), &raw mut s as LPARAM);
        if !s.window.is_null() {
            if IsIconic(s.window) != 0 {
                ShowWindow(s.window, SW_RESTORE);
            }
            SetForegroundWindow(s.window);
        }
    }
}
