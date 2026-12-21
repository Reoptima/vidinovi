// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// The hot key's number of the edit's key (`WM_HOTKEY`'s `wParam`).
pub const EDIT_HOTKEY: i32 = 0x710;

/// The player's key of the edit held as a hot key of this thread (`RegisterHotKey`: the press comes to the overlay
/// and not to the game, and Windows lets the overlay take the focus on it) while `want` names it — the game or the
/// sheet in front —, given back otherwise; `held` is the key held now. Whether Windows refused it (another program
/// has the key).
pub fn hotkey(want: Option<u16>, held: &mut Option<u16>) -> bool {
    if *held == want {
        return false;
    }
    // SAFETY: a hot key of this thread's own, with its own number; none for a window.
    unsafe {
        if held.take().is_some() {
            let _ = UnregisterHotKey(None, EDIT_HOTKEY);
        }
        if let Some(vk) = want {
            if RegisterHotKey(None, EDIT_HOTKEY, MOD_NOREPEAT, u32::from(vk)).is_err() {
                *held = Some(vk);
                return true;
            }
            *held = Some(vk);
        }
    }
    false
}

// From the overlay's main loop: the hot key arrives as a message of the overlay's own thread.
// the windows' own messages, and the player's key of the edit (a hot key: a message of this thread)
let mut edit_key = false;
unsafe {
    let mut msg = MSG::default();
    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
        if msg.hwnd.is_invalid() && msg.message == WM_HOTKEY && msg.wParam.0 == native::EDIT_HOTKEY as usize {
            edit_key = true;
            continue;
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

let foreground = unsafe { GetForegroundWindow() };
let front = match (game, sheet.as_ref()) {
    (Some(g), _) if g == foreground => edit::Front::Game,
    (_, Some(s)) if s.hwnd() == foreground => edit::Front::Sheet,
    _ => edit::Front::Other,
};
let want = b.edit.filter(|_| !o.preview && !off && sheet.is_some() && (in_front || mode.on()));
if native::hotkey(want, &mut hot_held) && hot_refused != want {
    hot_refused = want;
    journal.write(now, "edit: Windows refused the player's key (another program holds it)");
}
