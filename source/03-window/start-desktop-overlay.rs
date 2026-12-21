// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

fn start(live: &Arc<live_service::Live>) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let live = live.clone();
    // the journal, while the overlay's settings ask for it, beside the live mode's own files (the live service saves
    // it on the desktop for sending)
    let journal = Some(live.data().to_path_buf());
    // the same requests the page's overlay made at `http://live.localhost/api/live/…`, answered here; none while off
    let answer: wt_overlay::service::Answer =
        Arc::new(move |method: &str, path: &str, body: &[u8]| {
            if off().load(Ordering::Acquire) {
                return None;
            }
            let reply = live.answer(method, path, body);
            (reply.status == 200).then_some(reply.body)
        });
    std::thread::spawn(move || {
        let rank = wt_overlay::precedence::Rank::Replays;
        let (off, hidden) = (off().clone(), hidden().clone());
        let options = wt_overlay::Options {
            journal,
            rank,
            off,
            hidden,
            ..Default::default()
        };
        let _ = wt_overlay::run(wt_overlay::service::Service::Local(answer), options);
    });
}
