#![windows_subsystem = "windows"]

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(
        hwnd: *mut core::ffi::c_void,
        text: *const u16,
        caption: *const u16,
        flags: u32,
    ) -> i32;
}

fn utf16(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(core::iter::once(0)).collect()
}

fn main() {
    let text = utf16("Aurora M0 test executable\n\nIt started successfully.");
    let caption = utf16("Aurora M0");

    // SAFETY: UTF-16 strings are nul terminated and the call is synchronous.
    unsafe {
        let _ = MessageBoxW(
            core::ptr::null_mut(),
            text.as_ptr(),
            caption.as_ptr(),
            0x00000040,
        );
    }
}
