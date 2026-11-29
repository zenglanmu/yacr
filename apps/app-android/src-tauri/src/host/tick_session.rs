//! Binding the Android render session to a presenter generation.

use std::sync::{Arc, Mutex};

use cad_ui_core::shell::{bind_allowed, clear_host_error, note_host_error, HostErrorKind};

use super::{lock, Shared, CAD};

/// Bind the render session to `generation` (once per presenter generation).
///
/// Bound generation, not `cad_ready`: `cad_ready` means "the session has been
/// bound at least once" (it gates input admission), while a surface that was
/// destroyed and re-created gets a **new** presenter generation with no device
/// attached. Comparing the generation is what re-attaches the same session after
/// a rotation/backgrounding instead of waiting forever for a bind that never runs.
pub(super) fn bind(shared: &Arc<Mutex<Shared>>, cad_mode: bool, generation: u64) {
    if !cad_mode || crate::surface::bound_generation() == Some(generation) {
        return;
    }
    let render = CAD.with(|cell| cell.borrow().as_ref().map(|s| s.render_session()));
    let Some(render) = render else {
        return;
    };
    let failed_generation = lock(shared).shell.cad_bind_failed_generation;
    if !bind_allowed(false, failed_generation, generation) {
        return;
    }
    match crate::surface::bind_session(&render) {
        Ok(bound) => {
            let mut state = lock(shared);
            state.shell.cad_ready = true;
            state.shell.cad_bind_failed_generation = None;
            clear_host_error(&mut state.shell, HostErrorKind::Bind);
            log::info!("[probe] cad render session bound (generation {bound})");
        }
        Err(error) => {
            let mut state = lock(shared);
            state.shell.cad_bind_failed_generation = Some(generation);
            note_host_error(
                &mut state.shell,
                HostErrorKind::Bind,
                format!("cad bind failed: {error}"),
            );
            log::error!(
                "[probe] cad bind FAILED (generation {generation}); fail-stop until a \
                 new generation: {error}"
            );
        }
    }
}
