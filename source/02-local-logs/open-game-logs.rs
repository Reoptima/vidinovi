// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

// From the overlay's log reader: the file is opened for reading only, from the place it was read up to.
let read = File::open(&*path).and_then(|mut f| {
    f.seek(SeekFrom::Start(*offset))?;
    f.read_exact(&mut bytes)
});
