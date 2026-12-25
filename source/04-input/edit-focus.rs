// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// How long the sheet may wait for the focus after the key: the game left in front this long means Windows did not
/// give it (the mode ends; the game still had the mouse).
pub const TAKE_S: f64 = 0.6;

/// The window in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    Game,
    Sheet,
    Other,
}

/// Why the mode ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The player's key again.
    Key,
    Esc,
    /// The focus went to another window (Alt+Tab, a program of its own).
    Left,
    /// Windows did not give the sheet the focus.
    NotTaken,
    /// The game's picture, the overlay or its place over the game went (the game closed, the overlay hidden, turned off,
    /// yielding to another program's).
    Gone,
}

impl End {
    /// Whether the game gets its focus back: the player ended the mode over it.
    pub fn back_to_game(self) -> bool {
        matches!(self, End::Key | End::Esc)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Off,
    /// The sheet shown and given the focus at this moment (s), not yet in front.
    Taking(f64),
    On,
    /// Esc ended it, and the key is still down: the sheet keeps the focus till it is let go.
    Leaving,
}

/// What the main loop sees at a look: the player's key pressed since the last look, Esc pressed on the sheet, whether a
/// key that closes the sheet (Esc, the F4 of Alt+F4) is down, the window in front, and whether the mode can stand (the game's picture known, the overlay over it drawing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub key: bool,
    pub esc: bool,
    pub held: bool,
    pub front: Front,
    pub can: bool,
}

/// What a look did: the mode began (the sheet is to be shown and given the focus), the sheet took the focus, Esc ended
/// the moving of the parts (`Phase::Leaving`), the mode ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Stay,
    Begin,
    Taken,
    Leave,
    End(End),
}

/// The edit mode's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    phase: Phase,
}

impl Default for Mode {
    fn default() -> Self {
        Mode { phase: Phase::Off }
    }
}

impl Mode {
    /// The sheet is shown (the mode began and has not ended).
    pub fn on(&self) -> bool {
        self.phase != Phase::Off
    }

    /// The parts may be moved: the mode is on and Esc has not ended it.
    pub fn moves(&self) -> bool {
        self.on() && self.phase != Phase::Leaving
    }

    /// The mode after a look at the moment `now` (s). It begins only on the key pressed with the game in front and the
    /// overlay over it; outside it the overlay takes nothing. Ended by Esc, it gives the focus back once the key is let
    /// go: Windows sends a held key's repeats to the window in front, and the game takes the first it hears for a press
    /// (EXACT_DAGOR, `hid_keyboard/kbd_device_win.cpp`, `kbd_device_common.cpp` `onKeyDown`) and opens its menu.
    pub fn look(&mut self, now: f64, l: Look) -> Step {
        let (phase, step) = match self.phase {
            Phase::Off if l.key && l.can && l.front == Front::Game => (Phase::Taking(now), Step::Begin),
            Phase::Off => (Phase::Off, Step::Stay),
            _ if !l.can => (Phase::Off, Step::End(End::Gone)),
            _ if l.key => (Phase::Off, Step::End(End::Key)),
            Phase::Leaving if l.front == Front::Sheet && l.held => (Phase::Leaving, Step::Stay),
            Phase::Leaving if l.front == Front::Sheet => (Phase::Off, Step::End(End::Esc)),
            _ if l.esc && l.held => (Phase::Leaving, Step::Leave),
            _ if l.esc => (Phase::Off, Step::End(End::Esc)),
            Phase::Taking(_) if l.front == Front::Sheet => (Phase::On, Step::Taken),
            Phase::Taking(since) if l.front == Front::Game && now - since < TAKE_S => (self.phase, Step::Stay),
            Phase::Taking(_) if l.front == Front::Game => (Phase::Off, Step::End(End::NotTaken)),
            Phase::On if l.front == Front::Sheet => (Phase::On, Step::Stay),
            _ => (Phase::Off, Step::End(End::Left)),
        };
        self.phase = phase;
        step
    }
}
