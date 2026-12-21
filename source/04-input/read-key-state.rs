// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

#[derive(Clone, Debug, PartialEq)]
pub struct Binding {
    pub keys: Vec<u16>,
    pub hold_s: f64,
    pub by_log: bool,
    pub screens: Option<Vec<String>>,
    pub menu: Vec<u16>,
    pub chat: Vec<u16>,
    pub map: Vec<u16>,
    pub multifunc: Vec<u16>,
    /// The player's own keys of «Спрятать оверлей» (pressed: the overlay hidden or shown again) and «Подписи в игре»
    /// (held: every part seen labelled), Windows virtual keys; none set: no key (the owner, 2026-11-29: no default, the
    /// player sets their own from the free ones of the game's controls, `wt-models live-keys --used`).
    pub hide: Option<u16>,
    pub labels: Option<u16>,
    /// «Правка над игрой» (DECISIONS §710): pressed with the game in front, the parts are moved right over it
    /// (`edit.rs`); none by default, as the two above.
    pub edit: Option<u16>,
    /// A part's first appearance labelled for 4 s, once (`legend.rs`; on by default).
    pub first_labels: bool,
}

impl Default for Binding {
    fn default() -> Self {
        Self {
            keys: vec![VK_TAB.0],
            hold_s: HOLD_S,
            by_log: false,
            screens: None,
            menu: vec![virtual_key(1).unwrap_or(VK_ESCAPE.0)],
            chat: vec![virtual_key(28).unwrap_or(VK_RETURN.0)],
            map: vec![virtual_key(50).unwrap_or(VK_M.0)],
            multifunc: vec![virtual_key(21).unwrap_or(VK_Y.0)],
            hide: None,
            labels: None,
            edit: None,
            first_labels: true,
        }
    }
}

/// The modifier (Alt, Ctrl, Win) a virtual key is, as the check of a chord names them.
pub fn modifier_of(vk: u16) -> Option<VIRTUAL_KEY> {
    match vk {
        0x12 | 0xA4 | 0xA5 => Some(VK_MENU),
        0x11 | 0xA2 | 0xA3 => Some(VK_CONTROL),
        0x5B => Some(VK_LWIN),
        0x5C => Some(VK_RWIN),
        _ => None,
    }
}

// From the overlay's main loop: which keys are down while the game is in front.
let down = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(key.0 as i32) } < 0;
let in_front = game.is_some_and(|g| unsafe { GetForegroundWindow() } == g);
let b = binding.lock().map(|b| b.clone()).unwrap_or_default();
// a modifier of the key itself (Alt+K) is no chord
let chord = [VK_MENU, VK_CONTROL, VK_LWIN, VK_RWIN].into_iter().filter(|m| !b.keys.iter().any(|k| modifier_of(*k) == Some(*m))).any(down);

let held = in_front && b.labels.is_some_and(|k| down(VIRTUAL_KEY(k)));
// the table's key: down now, or pressed and let go since the last look — a tap shorter than a look (30 ms), as
// Windows' «pressed since the last call» bit tells it (of the 71 tables the owner opened on 2026-10-19 two had
// no press seen); only between two looks with the game in front and no chord, so not the Tab of Alt+Tab (none
// where the game's settings open the table otherwise than by a press of keys: the log alone says it)
let states: Vec<i16> = b.keys.iter().map(|k| unsafe { GetAsyncKeyState(*k as i32) }).collect();
let key = !b.by_log && states.iter().all(|s| *s < 0);
let tapped = !b.by_log && steady && in_front && !chord && !key && states.iter().all(|s| *s < 0 || s & 1 != 0);
steady = in_front && !chord && !key;

let pressed = |keys: &[u16]| !keys.is_empty() && keys.iter().all(|k| down(VIRTUAL_KEY(*k)));
let keys = Keys {
    table: key,
    menu: pressed(&b.menu),
    chat: pressed(&b.chat),
    map: pressed(&b.map),
    multifunc: pressed(&b.multifunc),
    enter_esc: down(VK_RETURN) || down(VK_ESCAPE),
};
