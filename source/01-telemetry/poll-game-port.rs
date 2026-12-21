// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

// From the body of the live mode's loop: one thread for each answer of the game, at its own pace.
let endpoints = Arc::new(Mutex::new(BTreeMap::<String, Value>::new()));
// a battle or a flight goes on: the sources' fast pace (`SOURCES`, `FEEDS`)
let playing = Arc::new(AtomicBool::new(false));
let pace = |playing: &AtomicBool, fast: u64, slow: u64| {
    Duration::from_millis(if playing.load(Ordering::Acquire) {
        fast
    } else {
        slow
    })
};
for (key, path, fast, slow) in SOURCES {
    let (address, endpoints, stop, playing) = (
        address.clone(),
        endpoints.clone(),
        stop.clone(),
        playing.clone(),
    );
    std::thread::spawn(move || {
        while !stop.load(Ordering::Acquire) {
            let start = Instant::now();
            let value = super::live::get(&address, path);
            if let Ok(mut cache) = endpoints.lock() {
                cache.insert(key.to_string(), value);
            }
            if let Some(wait) = pace(&playing, fast, slow).checked_sub(start.elapsed()) {
                std::thread::sleep(wait);
            }
        }
    });
}
