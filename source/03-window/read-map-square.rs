// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// The window's next picture of the map's square in grey, and where it was found in the map's picture (or why not).
fn look(ask: &Ask, reference: &Reference, stream: &mut Option<Stream>, shot: &mut Bgra) -> Result<(Result<Located, String>, Gray), String> {
    // (the views tried: the window's, unless finer than the map's picture — nothing to find there —, then the whole map
    // at zoom 1 unless the window's is it; none, nothing taken)
    let pixels = reference.pixels(ask.guess.span);
    let guesses: Vec<&Shown> = [(&ask.guess, searchable_view(pixels)), (&ask.whole, ask.guess.zoom > 1.0 + 1e-9)]
        .into_iter()
        .filter_map(|(g, tried)| tried.then_some(g))
        .collect();
    if guesses.is_empty() {
        return Err(format!("the view is {pixels:.0} px of the map's picture, finer than it"));
    }
    if stream.as_ref().is_none_or(|s| s.window() != ask.window) {
        // (another window's pictures let go before this one's are asked for)
        *stream = None;
        *stream = Some(Stream::open(ask.window).map_err(|e| format!("the window's pictures: {e}"))?);
    }
    let s = stream.as_mut().ok_or("no window")?;
    match s.take(WAIT, ask.square, shot) {
        Ok(true) => {}
        Ok(false) => return Err("the window showed no picture of the square".into()),
        Err(e) => {
            *stream = None;
            return Err(format!("the window's picture: {e}"));
        }
    }
    let gray = Gray::from_bgra(&shot.px, shot.w, shot.h);
    let found = (guesses.iter().find_map(|g| locate(reference, &gray, g, ask.sized)))
        .ok_or_else(|| "not found: no outlines, or a weak or repeated match".to_string());
    Ok((found, gray))
}
