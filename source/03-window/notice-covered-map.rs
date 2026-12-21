// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

// The capture itself (`Stream`, `Bgra`, `Asks`) is in copy-map-pixels.rs.
use crate::capture::{Asks, Bgra, Next, Stream};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;
use windows::Win32::Foundation::HWND;

/// How often the corner is taken while the choice is shown, s.
pub const EVERY_S: f64 = 0.25;
/// The window's pictures are let go this long after the last ask.
const IDLE: Duration = Duration::from_secs(20);
/// How long a look waits for the window's next picture.
const WAIT: Duration = Duration::from_millis(150);
/// The corner taken, in the picture's heights: its left and top edge and its side — the choice's first mission lines
/// (the game's screenshot of 2026-12-20, 2000 × 1125: the mode and map, the weather, the time left, from 10 px left and
/// 14 px down, 61 px tall).
const CORNER: (f64, f64, f64) = (0.008, 0.010, 0.058);
/// The corner's sharpness of the open choice below which none is judged (grey levels a pixel): no text there to judge.
const LEAST: f64 = 4.0;
/// The share of the open choice's sharpness under which a window is over it, and over which it is gone again.
const BLURRED: f64 = 0.4;
const CLEAR: f64 = 0.7;

/// The corner of the game's picture `(x, y, w, h)` on the screen the look takes: left, top, side.
pub fn corner((x, y, _, h): (i32, i32, i32, i32)) -> (i32, i32, i32) {
    let at = |share: f64| (f64::from(h) * share).round() as i32;
    (x + at(CORNER.0), y + at(CORNER.1), at(CORNER.2).max(8))
}

/// How sharp a picture is: the mean difference of grey between neighbouring pixels, across and down.
pub fn sharpness(p: &Bgra) -> f64 {
    if p.w < 2 || p.h < 2 || p.px.len() < p.w * p.h * 4 {
        return 0.0;
    }
    let grey = |i: usize| {
        let q = &p.px[i * 4..i * 4 + 3];
        (114 * u32::from(q[0]) + 587 * u32::from(q[1]) + 299 * u32::from(q[2])) as f64 / 1000.0
    };
    let (mut sum, mut n) = (0.0, 0_usize);
    for y in 0..p.h - 1 {
        for x in 0..p.w - 1 {
            let here = grey(y * p.w + x);
            sum += (grey(y * p.w + x + 1) - here).abs() + (grey((y + 1) * p.w + x) - here).abs();
            n += 2;
        }
    }
    sum / n as f64
}

/// The rule over the looks of one stay on the choice: the corner's sharpness while nothing stood over it, and whether a
/// window stands there now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Watch {
    sharpest: f64,
    pub covered: bool,
}

impl Watch {
    /// One look's sharpness taken in; whether a window stands over the choice.
    pub fn feed(&mut self, sharp: f64) -> bool {
        if !self.covered {
            self.sharpest = self.sharpest.max(sharp);
        }
        if self.sharpest >= LEAST {
            if sharp < self.sharpest * BLURRED {
                self.covered = true;
            } else if sharp >= self.sharpest * CLEAR {
                self.covered = false;
            }
        }
        self.covered
    }
}

/// A look asked for: the game's window and the corner on the screen.
#[derive(Clone, Copy, Debug)]
struct Ask {
    window: HWND,
    square: (i32, i32, i32),
}

// SAFETY: a window's handle is a number the system gives any thread; the look only passes it back to the system.
unsafe impl Send for Ask {}

/// The thread that looks, and its answers (the corner's sharpness, none when the window showed nothing new). Dropped, the
/// thread ends and the window's pictures with it.
pub struct Cover {
    asks: Arc<Asks<Ask>>,
    answers: Receiver<Option<f64>>,
}

impl Cover {
    pub fn start() -> Cover {
        let asks = Asks::new();
        let (tell, answers) = channel();
        let theirs = asks.clone();
        let _ = std::thread::Builder::new()
            .name("choice cover".into())
            .spawn(move || work(&theirs, &tell));
        Cover { asks, answers }
    }

    /// A look asked for, in place of one not taken yet.
    pub fn ask(&self, window: HWND, square: (i32, i32, i32)) {
        self.asks.put(Ask { window, square });
    }

    /// The answers come since the last call.
    pub fn answers(&self) -> Vec<Option<f64>> {
        self.answers.try_iter().collect()
    }
}

impl Drop for Cover {
    fn drop(&mut self) {
        self.asks.end();
    }
}

fn work(asks: &Asks<Ask>, tell: &Sender<Option<f64>>) {
    let (mut stream, mut shot) = (None::<Stream>, Bgra::default());
    loop {
        let ask = match asks.next(IDLE) {
            Next::Look(ask) => ask,
            Next::LetGo => {
                stream = None;
                continue;
            }
            Next::End => return,
        };
        if stream.as_ref().is_none_or(|s| s.window() != ask.window) {
            // (another window's pictures let go before this one's are asked for)
            drop(stream.take());
            stream = Stream::open(ask.window).ok();
        }
        let sharp = match stream.as_mut().map(|s| s.take(WAIT, ask.square, &mut shot)) {
            Some(Ok(true)) => Some(sharpness(&shot)),
            Some(Err(_)) => {
                stream = None;
                None
            }
            _ => None,
        };
        if tell.send(sharp).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text's strokes on a dark ground, then the same softened as the game's blur does: a window comes over the choice
    /// and goes; a corner with no text judges nothing.
    #[test]
    fn a_window_over_the_choice_is_its_blur() {
        let picture = |soft: bool| {
            let (w, h) = (64, 64);
            let mut px = vec![0_u8; w * h * 4];
            for y in 0..h {
                for x in 0..w {
                    let stroke = (x % 6 < 2 && (y / 10) % 2 == 0) as u8;
                    let v = if soft {
                        30 + 10 * stroke
                    } else {
                        20 + 200 * stroke
                    };
                    px[(y * w + x) * 4..(y * w + x) * 4 + 3].fill(v);
                }
            }
            Bgra { w, h, px }
        };
        let (sharp, soft) = (sharpness(&picture(false)), sharpness(&picture(true)));
        let mut watch = Watch::default();
        assert!(!watch.feed(sharp) && !watch.feed(sharp * 0.9));
        assert!(watch.feed(soft) && watch.feed(sharp * 0.5));
        assert!(!watch.feed(sharp));
        let mut blank = Watch::default();
        assert!(!blank.feed(1.0) && !blank.feed(0.1));
    }
}

// From the overlay's main loop: while the choice of a vehicle shows the marks, the corner is asked for every `EVERY_S`; without marks
// (`Taking`, 04-input/read-raw-mouse.rs) none is.
let marks_on_choice = self.marking && shared_map.lock().is_ok_and(|s| s.marks.marks.as_ref().is_some_and(|m| m.frame_on("respawn").is_some()));
match game.filter(|_| in_front && marks_on_choice && follow.on_choice()) {
    Some(window) => {
        for sharp in self.taking.cover.iter().flat_map(cover::Cover::answers).flatten() {
            let was = self.cover_watch.covered;
            if self.cover_watch.feed(sharp) != was {
                journal.write(now, &format!("choice: a window of the game {} (the corner's sharpness {sharp:.1})", if was { "gone" } else { "over it" }));
            }
        }
        follow.blurred(self.cover_watch.covered);
        if let Some(place) = picture_of(window).filter(|_| now - self.cover_at >= cover::EVERY_S) {
            self.taking.cover.get_or_insert_with(cover::Cover::start).ask(window, cover::corner(place));
            self.cover_at = now;
        }
    }
    None => {
        if let Some(c) = &self.taking.cover {
            c.answers();
        }
        self.cover_watch = cover::Watch::default();
        follow.blurred(false);
    }
}
