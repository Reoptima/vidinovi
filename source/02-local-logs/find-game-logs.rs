// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

// The live mode: the newest log in the game's folder.
fn newest_log(game: &Path) -> Result<Option<PathBuf>, String> {
    let dir = game.join(".game_logs");
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut newest = None;
    for (index, entry) in entries.enumerate() {
        if index >= 4096 {
            return Err("game log directory exceeds 4096 entries".into());
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("clog"))
        {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    let key = (metadata.modified().unwrap_or(UNIX_EPOCH), path);
                    if newest.as_ref().is_none_or(|old| &key > old) {
                        newest = Some(key);
                    }
                }
            }
        }
    }
    Ok(newest.map(|(_, path)| path))
}

// The overlay: the log folder of the game's window, and the newest log in it.
/// The game's log folder, `.game_logs` beside the game's own `win64` folder, by the program its window belongs to.
pub fn logs_of(window: HWND) -> Option<PathBuf> {
    let exe = image_of(window)?;
    let folder = exe.parent()?.parent()?.join(".game_logs");
    folder.is_dir().then_some(folder)
}

/// The game's newest log (`.clog`) in its folder.
pub fn newest_log(folder: &Path) -> Option<PathBuf> {
    (fs::read_dir(folder).ok()?)
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "clog"))
        .filter_map(|p| Some((fs::metadata(&p).ok()?.modified().ok()?, p)))
        .max_by_key(|(at, _)| *at)
        .map(|(_, p)| p)
}
