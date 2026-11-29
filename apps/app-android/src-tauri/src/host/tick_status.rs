//! Status/settings/layer/font mirrors for the Android owner tick.

use std::sync::{Arc, Mutex};

use cad_ui_core::session::CadStatus;

use super::{lock, Shared, CAD};

/// Publish the saturated snapshot plus the owner-thread mirrors the IPC reads use.
pub(super) fn publish(shared: &Arc<Mutex<Shared>>, snapshot: Option<CadStatus>) {
    // Owner-thread mirrors for the IPC reads: settings + runtime aliases.
    let settings = CAD.with(|c| c.borrow().as_ref().map(|session| session.owner_mirror()));
    let layers = CAD.with(|cell| cell.borrow().as_ref().map(|session| session.layers()));
    let fonts = CAD.with(|cell| cell.borrow().as_ref().map(|session| session.fonts()));
    // `None` = no session yet (`cad_waiting`); a snapshot with no document is
    // `Some(..)` and answers `{"document": null}`.
    let api_snapshot =
        CAD.with(|cell| cell.borrow().as_ref().map(|session| session.api_snapshot()));
    let mut state = lock(shared);
    if let Some(snapshot) = &snapshot {
        state.shell.cad_status = Some(snapshot.clone());
    }
    if let Some((settings, command_aliases)) = settings {
        state.cad_settings = Some(settings);
        state.shell.command_aliases = command_aliases;
    }
    if let Some(layers) = layers {
        // A projection error is mirrored as the error itself, never replaced by
        // stale rows.
        state.cad_layers = Some(layers);
    }
    if let Some(fonts) = fonts {
        // The read-only Font Manager's mirror: the session's real report,
        // never an invented row.
        state.cad_fonts = Some(fonts);
    }
    state.cad_api_snapshot = api_snapshot;
}
