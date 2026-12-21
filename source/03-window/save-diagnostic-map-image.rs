// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// The pictures kept for the journal (the newest): each one not read, one read in `KEEP_EVERY` (the map looked at every
/// 2 s would write a picture each time).
const KEPT: usize = 40;
const KEEP_EVERY: Duration = Duration::from_secs(10);

// From the overlay's main loop: a path for the picture only while the player has the journal on.
let keep = (self.shots.as_ref().filter(|_| keep_pictures)).map(|d| d.join(format!("{unix_ms:.0}.pgm")));

// From the map check's thread: the picture of the map's square written with the journal.
if let (Some(path), Some(gray)) = (&ask.keep, gray) {
    if found.is_err() || kept_at.is_none_or(|t| t.elapsed() >= KEEP_EVERY) {
        keep(path, &gray);
        kept_at = Some(Instant::now());
    }
}

/// A picture kept for the journal (grey, a portable grey map — `picture::gray` reads it back), the oldest of its folder
/// beyond `KEPT` let go.
fn keep(path: &Path, gray: &Gray) {
    let small = gray.at_most(768);
    let Some(folder) = path.parent() else { return };
    if std::fs::create_dir_all(folder).is_err() {
        return;
    }
    let mut bytes = format!("P5\n{} {}\n255\n", small.w, small.h).into_bytes();
    bytes.extend_from_slice(&small.px);
    let _ = std::fs::write(path, bytes);
    let mut kept: Vec<_> = (std::fs::read_dir(folder).into_iter().flatten().flatten())
        .filter(|e| e.path().extension().is_some_and(|x| x == "pgm"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    kept.sort();
    for (_, old) in kept.iter().take(kept.len().saturating_sub(KEPT)) {
        let _ = std::fs::remove_file(old);
    }
}
