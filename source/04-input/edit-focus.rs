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
}

/// What the main loop sees at a look: the player's key pressed since the last look, Esc pressed on the sheet, the
/// window in front, and whether the mode can stand (the game's picture known, the overlay over it drawing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub key: bool,
    pub esc: bool,
    pub front: Front,
    pub can: bool,
}

/// What a look did: the mode began (the sheet is to be shown and given the focus), the sheet took the focus, it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Stay,
    Begin,
    Taken,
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

    /// The mode after a look at the moment `now` (s). It begins only on the key pressed with the game in front and the
    /// overlay over it; outside it the overlay takes nothing.
    pub fn look(&mut self, now: f64, l: Look) -> Step {
        let (phase, step) = match self.phase {
            Phase::Off if l.key && l.can && l.front == Front::Game => (Phase::Taking(now), Step::Begin),
            Phase::Off => (Phase::Off, Step::Stay),
            _ if !l.can => (Phase::Off, Step::End(End::Gone)),
            _ if l.key => (Phase::Off, Step::End(End::Key)),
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

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: Look = Look { key: false, esc: false, front: Front::Game, can: true };

    /// The mode begins only on the key with the game in front and the overlay over it, takes the focus, and ends on the
    /// key again, Esc, the focus gone elsewhere, Windows not giving the focus, or the game's picture gone.
    #[test]
    fn the_modes_states() {
        let key = Look { key: true, ..GAME };
        let mut m = Mode::default();
        // (not with another program in front, nor with the overlay not over the game)
        assert_eq!(m.look(0.0, Look { front: Front::Other, ..key }), Step::Stay);
        assert_eq!(m.look(0.0, Look { can: false, ..key }), Step::Stay);
        assert_eq!(m.look(0.0, GAME), Step::Stay);
        assert!(!m.on());
        assert_eq!(m.look(1.0, key), Step::Begin);
        assert!(m.on());
        // (the game still in front a moment after: waited for)
        assert_eq!(m.look(1.3, GAME), Step::Stay);
        assert_eq!(m.look(1.4, Look { front: Front::Sheet, ..GAME }), Step::Taken);
        let sheet = Look { front: Front::Sheet, ..GAME };
        assert_eq!(m.look(5.0, sheet), Step::Stay);
        assert_eq!(m.look(5.1, Look { key: true, ..sheet }), Step::End(End::Key));
        assert!(!m.on());
        // Esc; the focus gone to another window; the game back in front (the mode's own end gives it back, any other way
        // ends it too); the picture gone
        for (after, end) in [
            (Look { esc: true, ..sheet }, End::Esc),
            (Look { front: Front::Other, ..sheet }, End::Left),
            (Look { front: Front::Game, ..sheet }, End::Left),
            (Look { can: false, ..sheet }, End::Gone),
        ] {
            let mut m = Mode::default();
            m.look(0.0, key);
            m.look(0.1, sheet);
            assert_eq!(m.look(0.2, after), Step::End(end), "{after:?}");
            assert!(!m.on());
        }
        // Windows did not give the sheet the focus: the game in front past `TAKE_S`
        let mut m = Mode::default();
        m.look(0.0, key);
        assert_eq!(m.look(TAKE_S + 0.01, GAME), Step::End(End::NotTaken));
        assert!(End::Esc.back_to_game() && End::Key.back_to_game() && !End::Left.back_to_game() && !End::NotTaken.back_to_game());
    }
}
