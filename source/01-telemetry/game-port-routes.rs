// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// How often each answer of the game is asked (ms) while a battle or a flight goes on, and while neither does (the
/// hangar, the game's menus, the game closed): out of play the frame is the same second after second (2026-10-19, the
/// owner's word to draw and ask only what changes; DECISIONS §224).
const SOURCES: [(&str, &str, u64, u64); 5] = [
    ("state", "/state", 250, 1000),
    ("indicators", "/indicators", 250, 1000),
    ("mapInfo", "/map_info.json", 500, 1000),
    ("mapObjects", "/map_obj.json", 250, 1000),
    ("mission", "/mission.json", 500, 2000),
];
/// The game's lists, asked for their new lines only (`Feed`): the key, the full answer's path, the arrays of lines in
/// it (none: the answer is the array), the pace in play and out of it.
const FEEDS: [(&str, &str, &[&str], u64, u64); 2] = [
    ("chat", "/gamechat?lastId=-1", &[], 1000, 2000),
    (
        "hud",
        "/hudmsg?lastEvt=-1&lastDmg=-1",
        &["events", "damage"],
        500,
        2000,
    ),
];
