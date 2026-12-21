// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

use std::path::{Path, PathBuf};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

/// The program a window belongs to (its image's path).
fn image_of(window: HWND) -> Option<PathBuf> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut name = [0u16; 1024];
        let mut size = name.len() as u32;
        let named = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(process);
        named.then(|| PathBuf::from(String::from_utf16_lossy(&name[..size as usize])))
    }
}

/// Whether a program is the game's own (`win64/aces.exe`, or `aces-min-cpu.exe` for older processors): a window of
/// another titled «War Thunder» — a folder of the game open in the Explorer, the Steam's page — is no game's (its Tab
/// drew the table's bands over it while the game was not running; DECISIONS §315).
pub fn is_game_program(exe: &Path) -> bool {
    let name = exe.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    name.starts_with("aces") && name.ends_with(".exe")
}

/// Whether a window is the game's: its program is, or — a program that cannot be named — its class is the Dagor
/// engine's.
pub fn is_game_window(window: HWND, class: &str) -> bool {
    match image_of(window) {
        Some(exe) => is_game_program(&exe),
        None => class.contains("Dagor"),
    }
}
