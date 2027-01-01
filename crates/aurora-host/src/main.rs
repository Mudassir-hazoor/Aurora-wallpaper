#![windows_subsystem = "windows"]

use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::Instant;

use aurora_core::CrashGuard;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleFileNameW(module: *mut core::ffi::c_void, filename: *mut u16, size: u32) -> u32;
}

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
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn appdata_aurora() -> Result<PathBuf, std::io::Error> {
    let appdata = env::var_os("APPDATA").ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "APPDATA environment variable is unavailable",
        )
    })?;
    Ok(PathBuf::from(appdata).join("Aurora"))
}

fn module_path() -> Result<PathBuf, std::io::Error> {
    let mut buffer = vec![0u16; 32_768];
    // SAFETY: buffer is writable for size 32768 and the returned length is bounded by that size.
    let length =
        unsafe { GetModuleFileNameW(ptr::null_mut(), buffer.as_mut_ptr(), buffer.len() as u32) };
    if length == 0 || length > buffer.len() as u32 {
        return Err(std::io::Error::other("could not read host executable path"));
    }
    buffer.truncate(length as usize);
    Ok(PathBuf::from(OsString::from_wide(&buffer)))
}

fn write_status(root: &Path) -> Result<(), std::io::Error> {
    fs::create_dir_all(root)?;
    let status = "Aurora host M2: safe host process started\r\n";
    fs::write(root.join("host-status.txt"), status)?;
    Ok(())
}

fn restore_path(root: &Path) -> PathBuf {
    root.join("desktop-restore.json")
}

fn backup_restore_record(root: &Path) -> Result<(), std::io::Error> {
    let path = restore_path(root);
    if path.exists() {
        return Ok(());
    }
    fs::write(
        path,
        r#"{"schema":1,"managed":false,"wallpaper":"","cursors":"","taskbar":""}"#,
    )
}

fn show_message(message: &str) {
    let text = utf16(message);
    let caption = utf16("Aurora M2");
    // SAFETY: both strings are nul terminated UTF-16 and the call is synchronous.
    unsafe {
        let _ = MessageBoxW(ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x00000040);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let root = appdata_aurora()?;
    write_status(&root)?;
    backup_restore_record(&root)?;
    let mut crash_guard = CrashGuard::default();
    crash_guard.record_crash(Instant::now());

    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--status") {
        show_message("Aurora host M2 is running in safe host mode.");
    } else if args.iter().any(|arg| arg == "--restore") {
        fs::write(
            restore_path(&root),
            r#"{"schema":1,"managed":false,"restored":true}"#,
        )?;
        show_message("Aurora restore state was written.");
    } else {
        let executable = module_path()?;
        show_message(&format!(
            "Aurora M2 host ready\nExecutable: {}",
            executable.display()
        ));
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        show_message(&format!("Aurora host could not start: {error}"));
    }
}
