#![allow(unused_imports, unused_macros)]
use super::*;

/// Publish the new session as the one live session.
///
/// Called only after the geometry loaded, the upload committed and the first frame
/// was presented, so the registry can never hold a refused, failed or partially
/// uploaded open.
pub(crate) fn install_live(session: Session) {
    STATE.with(|cell| {
        if let Ok(mut state) = cell.try_borrow_mut() {
            *state = State::Live(Box::new(session));
        }
    });
}
/// Publish one completed import measurement (see `last_import_ms_impl`).
pub(crate) fn record_import(import_ms: f64) {
    LAST_IMPORT_MS.with(|cell| cell.set(import_ms));
}
/// The last recorded import duration, or [`NO_MEASUREMENT`].
pub(crate) fn last_import_ms() -> f64 {
    LAST_IMPORT_MS.with(Cell::get)
}
/// Run `action` on the live session, translating its failure into the exported
/// error shape while keeping the session alive.
pub(crate) fn with_live<T>(
    action: impl FnOnce(&mut Session) -> Result<T, Failure>,
) -> Result<T, JsValue> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut state) => match &mut *state {
            State::Live(session) => match action(session) {
                Ok(value) => Ok(value),
                Err(failure) => {
                    // A failed frame or navigation step is retryable: keep the
                    // session and let `status()` keep reporting the failure.
                    let step = failure.step;
                    let message = failure.message.clone();
                    session.last_error = Some(failure);
                    Err(rejection(step, &message))
                }
            },
            State::Idle => Err(rejection(
                STEP_STATE,
                "the canvas session has not started; call start() first",
            )),
            State::Starting => Err(rejection(
                STEP_STATE,
                "the canvas session is starting or being replaced; await that call first",
            )),
            State::Failed(_) => Err(rejection(
                STEP_STATE,
                "the canvas session failed to start; see status()",
            )),
        },
        Err(_) => Err(rejection(
            STEP_STATE,
            "the session state is already borrowed",
        )),
    })
}
