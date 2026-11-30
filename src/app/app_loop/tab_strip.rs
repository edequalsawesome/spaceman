//! Non-activating indicator for the currently focused tabbed tile.
#[allow(
    unsafe_code,
    reason = "Synchronous main-thread AppKit adapter with a borrowed PID slice"
)]
pub(super) fn show(strip: Option<&(crate::Rect, Vec<i32>, usize, u32)>) {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn spaceman_tab_strip(
                x: i32,
                y: i32,
                width: i32,
                pids: *const i32,
                count: usize,
                active: usize,
                focused_window: u32,
            );
        }
        let (frame, pids, active, focused_window) = strip.map_or(
            (crate::Rect::default(), &[][..], 0, 0),
            |(frame, pids, active, window)| (*frame, pids.as_slice(), *active, *window),
        );
        // SAFETY: The main-thread panel copies the process IDs before the borrowed slice expires.
        unsafe {
            spaceman_tab_strip(
                frame.x,
                frame.y,
                frame.width,
                pids.as_ptr(),
                pids.len(),
                active,
                focused_window,
            );
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = strip;
}

#[allow(
    unsafe_code,
    reason = "Synchronous main-thread AppKit accessibility notification"
)]
pub(super) fn announce(message: &str) {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn spaceman_tab_announce(text: *const std::ffi::c_char);
        }
        if let Ok(text) = std::ffi::CString::new(message) {
            // SAFETY: AppKit copies the string before this call returns.
            unsafe { spaceman_tab_announce(text.as_ptr()) };
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = message;
}
