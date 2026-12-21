// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

impl Journal {
    fn write(&mut self, now: f64, text: &str) {
        let Some(file) = &mut self.file else { return };
        let _ = writeln!(file, "{now:.3} {text}");
        if file.metadata().is_ok_and(|m| m.len() > JOURNAL_PART_BYTES) {
            let Some(path) = self.path.clone() else { return };
            self.file = None;
            let _ = std::fs::rename(&path, path.with_extension("log.1"));
            self.file = OpenOptions::new().create(true).append(true).open(&path).ok();
            self.head(now);
        }
    }

    fn keys(&mut self, now: f64, keys: Keys, chord: bool, front: bool, follow: &Follow) {
        if self.was != Some((keys, chord, front)) {
            self.was = Some((keys, chord, front));
            let k = |b: bool| u8::from(b);
            let text = format!(
                "keys table={} menu={} chat={} map={} multifunc={} enter_esc={} chord={} front={} | {}",
                k(keys.table),
                k(keys.menu),
                k(keys.chat),
                k(keys.map),
                k(keys.multifunc),
                k(keys.enter_esc),
                k(chord),
                k(front),
                follow.state()
            );
            self.write(now, &text);
        }
    }
}

// From the overlay's main loop: a left press over a window of the game, written while one stands over the choice.
if let Some((x, y, w, h)) = game.filter(|_| in_front).and_then(picture_of) {
    for (_, (cx, cy)) in self.clicked.iter().filter(|(button, _)| *button == "left") {
        // (written while a window of the game stands over the choice: `tab_trace` replays its closing)
        if follow.now().0 == "over" {
            journal.write(now, &format!("press {} {} {w} {h}", cx - x, cy - y));
        }
        follow.press(f64::from(cx - x), f64::from(cy - y), f64::from(w), f64::from(h));
    }
}
