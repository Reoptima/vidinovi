// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// The journal of `data` saved on the desktop as `Vidinovi-overlay-journal-<date>-<time>.txt`: its name, its folder
/// and its size; refused when the journal is empty or the desktop is not found.
pub fn save(data: &Path) -> Result<Value, String> {
    let text = journal_text(data);
    if text.trim().is_empty() {
        return Err("live-service-journal-the-log-is-empty-turn".into());
    }
    let desktop = desktop().ok_or("live-service-journal-desktop-folder-not-found")?;
    let (date, time) = local_now();
    let name = format!(
        "Vidinovi-overlay-journal-{date}-{}.txt",
        time.replace(':', "-")
    );
    let whole = format!("Vidinovi — журнал оверлея (overlay journal), {date} {time}\r\n\r\n{text}");
    fs::write(desktop.join(&name), whole.as_bytes())
        .map_err(|e| said("live-service-journal-log-not-saved-error", &[("error", &e)]))?;
    Ok(json!({ "file": name, "folder": desktop.to_string_lossy(), "bytes": whole.len() }))
}
