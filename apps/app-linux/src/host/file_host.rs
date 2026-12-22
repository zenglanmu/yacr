//! The Linux host's local file-picker seam (`cad_pick_file`).
//!
//! Naming a local file (XREF Attach Browse) is only meaningful on a carrier
//! that can read one. `native-below` owns the local document and the local
//! filesystem; `dom-canvas` hands the document to the wasm session in the
//! WebView and has no local file at all, so the chrome disables Browse and the
//! wasm adapters refuse by name.
//!
//! This module therefore installs the XDG-portal picker **only** on
//! `native-below`. Every other path leaves
//! [`Shared::file_picker`](cad_desktop_shell::state::Shared::file_picker) as
//! `None`, and `cad_pick_file` answers the stable `unsupported-runtime: pick_file`
//! marker instead of a `null` the dialog would read as a cancellation.
//!
//! The chooser itself runs on [`FilePicker`]'s worker thread; the owner tick
//! drains the pending slot (`state::drain_file_pick`), so an open portal dialog
//! never blocks the frame loop.

use std::sync::{Arc, Mutex};

use cad_desktop_shell::file_pick::{FilePickChooser, FilePicker};
use cad_desktop_shell::state::Shared;

/// Install the portal file picker when this process runs the native carrier.
pub(crate) fn register(shared: &Arc<Mutex<Shared>>) {
    if crate::backend::surface_mode() != crate::backend::SurfaceMode::NativeBelow {
        return;
    }
    let chooser: FilePickChooser = Arc::new(crate::platform::portal_pick_file);
    cad_desktop_shell::state::configure_file_picker(shared, FilePicker::new(chooser));
}
