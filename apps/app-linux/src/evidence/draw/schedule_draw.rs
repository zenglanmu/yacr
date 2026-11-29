#![allow(unused_imports, unused_macros)]
use super::*;

/// Sleep until `seconds` after `start`, run `action`, and log the dispatch
/// result under the draw evidence prefix. Only the **dispatch** is reported
/// here; the observable outcome comes from the `cad_status` reads.
pub(crate) fn schedule_draw(
    start: &Instant,
    seconds: u64,
    label: &str,
    action: impl FnOnce() -> tauri::Result<()>,
) {
    let target = Duration::from_secs(seconds);
    let elapsed = start.elapsed();
    if target > elapsed {
        std::thread::sleep(target - elapsed);
    }
    match action() {
        Ok(()) => eprintln!("[probe] draw evidence step: {label} -> dispatched"),
        Err(error) => eprintln!("[probe] draw evidence step: {label} -> dispatch error: {error}"),
    }
}
/// Millisecond-resolution variant of [`schedule_draw`], shared with
/// [`super::super::draw_edit`].
///
/// The P4 edit-command phases use a sub-second step so the whole pass fits inside
/// the bounded evidence timeout; the dispatch semantics (sleep to the target,
/// run, log under the draw prefix) are identical to [`schedule_draw`]. Only the
/// **dispatch** is reported here; the observable outcome comes from the
/// `cad_status` reads.
pub(crate) fn schedule_draw_ms(
    start: &Instant,
    millis: u64,
    label: &str,
    action: impl FnOnce() -> tauri::Result<()>,
) {
    let target = Duration::from_millis(millis);
    let elapsed = start.elapsed();
    if target > elapsed {
        std::thread::sleep(target - elapsed);
    }
    match action() {
        Ok(()) => eprintln!("[probe] draw evidence step: {label} -> dispatched"),
        Err(error) => eprintln!("[probe] draw evidence step: {label} -> dispatch error: {error}"),
    }
}
