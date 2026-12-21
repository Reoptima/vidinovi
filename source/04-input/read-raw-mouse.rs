// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// A mouse event the drag is followed by (`moves`): the right button down or up, or a move; where the cursor was, and
/// when (s, the window's own clock of the events).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub kind: MoveKind,
    pub at: (i32, i32),
    pub t: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    RightDown,
    RightUp,
    Moved,
}

// The window class name is replaced with a neutral one.
// ---------------------------------------------------------------------------------------------------------------------
// The wheel, as Windows hands the mouse's input to any program that asks for it (`RIDEV_INPUTSINK`: also while another
// program is in front), not taken from the game: each event of the wheel with the cursor where it was.

static WHEEL: Mutex<Vec<(bool, (i32, i32))>> = Mutex::new(Vec::new());
/// A mouse button pressed, each time — which, and the cursor where it was (the owner's flight of 2026-11-08: looking at
/// the left button every 30 ms let the press that set the point of interest pass unseen, and the owner sets it with the
/// wheel's button: a player binds it to any).
static CLICKS: Mutex<Vec<(&'static str, (i32, i32))>> = Mutex::new(Vec::new());
/// The right button down and up and the mouse's moves, each with the cursor and its time (`Drag`).
static MOVES: Mutex<Vec<Move>> = Mutex::new(Vec::new());
/// The clock of the mouse's events (s).
static EVENTS_FROM: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
/// The buttons a press of which is taken, with their names for the journal (`RI_MOUSE_*_BUTTON_DOWN`).
const PRESSES: [(u32, &str); 5] = [
    (RI_MOUSE_LEFT_BUTTON_DOWN, "left"),
    (RI_MOUSE_RIGHT_BUTTON_DOWN, "right"),
    (RI_MOUSE_MIDDLE_BUTTON_DOWN, "middle"),
    (RI_MOUSE_BUTTON_4_DOWN, "4"),
    (RI_MOUSE_BUTTON_5_DOWN, "5"),
];

unsafe extern "system" fn heard(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == WM_INPUT {
        let mut data = RAWINPUT::default();
        let mut size = std::mem::size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(
            HRAWINPUT(l.0 as *mut _),
            RID_INPUT,
            Some(&mut data as *mut RAWINPUT as *mut _),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32,
        );
        if got != u32::MAX && data.header.dwType == RIM_TYPEMOUSE.0 {
            let buttons = data.data.mouse.Anonymous.Anonymous;
            // (the drag's events: the right button's, and the moves while it may be down)
            let flags = buttons.usButtonFlags as u32;
            let moved = data.data.mouse.lLastX != 0 || data.data.mouse.lLastY != 0;
            let kinds = [
                (flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0, MoveKind::RightDown),
                (moved, MoveKind::Moved),
                (flags & RI_MOUSE_RIGHT_BUTTON_UP != 0, MoveKind::RightUp),
            ];
            if kinds.iter().any(|(on, _)| *on) {
                let mut at = POINT::default();
                let _ = GetCursorPos(&mut at);
                let t = EVENTS_FROM.get_or_init(std::time::Instant::now).elapsed().as_secs_f64();
                if let Ok(mut moves) = MOVES.lock() {
                    for (_, kind) in kinds.iter().filter(|(on, _)| *on) {
                        if moves.len() < 4096 {
                            moves.push(Move { kind: *kind, at: (at.x, at.y), t });
                        }
                    }
                }
            }
            for (_, button) in PRESSES.iter().filter(|(flag, _)| buttons.usButtonFlags as u32 & flag != 0) {
                let mut at = POINT::default();
                let _ = GetCursorPos(&mut at);
                if let Ok(mut clicks) = CLICKS.lock() {
                    if clicks.len() < 64 {
                        clicks.push((button, (at.x, at.y)));
                    }
                }
            }
            if buttons.usButtonFlags as u32 & RI_MOUSE_WHEEL != 0 {
                let delta = buttons.usButtonData as i16;
                let mut at = POINT::default();
                let _ = GetCursorPos(&mut at);
                if delta != 0 {
                    if let Ok(mut wheel) = WHEEL.lock() {
                        if wheel.len() < 256 {
                            wheel.push((delta > 0, (at.x, at.y)));
                        }
                    }
                }
            }
        }
    }
    DefWindowProcW(window, message, w, l)
}

/// A window of messages alone that hears the mouse's input. Dropped, Windows is told to hand it no more, and what was
/// heard and not taken is let go (DECISIONS §768: the mouse is heard only while there are marks).
pub struct Mouse(HWND);

/// Asks Windows for the mouse's input; none when it refuses (no marks follow the map then).
pub fn listen() -> Option<Mouse> {
    // SAFETY: a window class, a window and a device of this thread, their names and structures alive for the calls.
    unsafe {
        let name = windows::core::w!("MapInputWindowClass");
        let class = WNDCLASSW {
            lpfnWndProc: Some(heard),
            lpszClassName: name,
            ..Default::default()
        };
        RegisterClassW(&class);
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            name,
            name,
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
        .ok()?;
        let mouse = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: window,
        };
        let heard = Mouse(window);
        RegisterRawInputDevices(&[mouse], std::mem::size_of::<RAWINPUTDEVICE>() as u32).ok()?;
        Some(heard)
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        let none = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_REMOVE, hwndTarget: HWND::default() };
        // SAFETY: takes back this program's own asking for the mouse, then this thread's own window.
        unsafe {
            let _ = RegisterRawInputDevices(&[none], std::mem::size_of::<RAWINPUTDEVICE>() as u32);
            let _ = DestroyWindow(self.0);
        }
        wheel();
        moves();
        clicks();
    }
}

/// The wheel's events since the last call: up or down, the cursor on the screen.
pub fn wheel() -> Vec<(bool, (i32, i32))> {
    WHEEL.lock().map(|mut w| std::mem::take(&mut *w)).unwrap_or_default()
}

/// The drag's mouse events since the last call (`Drag::feed`).
pub fn moves() -> Vec<Move> {
    MOVES.lock().map(|mut m| std::mem::take(&mut *m)).unwrap_or_default()
}

/// The mouse's button presses since the last call: which button, the cursor on the screen at each.
pub fn clicks() -> Vec<(&'static str, (i32, i32))> {
    CLICKS.lock().map(|mut c| std::mem::take(&mut *c)).unwrap_or_default()
}

// From the overlay: the mouse is asked for with the first marks and given back with the last.
/// What the targets' marks take of Windows: the mouse's input, a look at the choice of a vehicle's corner (`cover`), a
/// look at the game's map (`mapscreen`). Taken only while there are marks to draw — none in a simulator battle, with
/// the part or the overlay switched off, or with nothing to mark — and given back with the last of them (DECISIONS §768).
#[derive(Default)]
struct Taking {
    /// The mouse's input asked for: heard, or refused by Windows.
    mouse: Option<Option<mapmarks::Mouse>>,
    cover: Option<cover::Cover>,
    checker: Option<mapscreen::Checker>,
}

impl Taking {
    /// Begun and ended with the marks; the journal's line of a change.
    fn follow(&mut self, marks: bool) -> Option<&'static str> {
        match (marks, &self.mouse) {
            (true, None) => {
                let heard = mapmarks::listen();
                let said = if heard.is_some() { "map: the mouse heard while there are marks" } else { "map: the mouse's input not heard (the targets' marks do not follow the game's map)" };
                self.mouse = Some(heard);
                Some(said)
            }
            (false, Some(_)) => {
                *self = Taking::default();
                Some("map: no marks: the mouse no longer heard, no picture of the game taken")
            }
            _ => None,
        }
    }
}

// From its main loop.
self.marking = running && shared_map.lock().is_ok_and(|s| s.marks.marks.is_some());
if let Some(line) = self.begun_or_ended() {
    journal.write(now, line);
}

/// What the marks take of Windows begun or ended with them; what was followed by it starts anew: the looks, and a drag
/// of the map, whose button may be let go while nothing hears the mouse. The journal's line of a change.
fn begun_or_ended(&mut self) -> Option<&'static str> {
    let line = self.taking.follow(self.marking)?;
    (self.looks, self.looked) = (mapmatch::Looks::default(), None);
    (self.drag, self.map_dragging, self.dragged_px) = (mapmarks::Drag::default(), false, (0, 0));
    Some(line)
}
