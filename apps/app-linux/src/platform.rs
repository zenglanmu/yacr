//! Linux host platform contracts.
//!
//! Concrete `cad-platform` implementations for the Linux desktop host,
//! decoupled from the Tauri/GTK wiring and from any specific UI toolkit:
//!
//! * [`ReactFiles`] — [`PlatformFiles`]: native open **and** save-target choosers
//!   via the XDG desktop portal (`ashpd`) on a worker thread, the
//!   `--open`/fixture target read, and the real atomic save write. It never
//!   fabricates a success: a cancelled chooser is a [`FileEvent::Cancelled`], a
//!   missing/unreadable file or a failed portal call is an explicit
//!   [`FileEvent::Failed`], and open/save share one single-flight admission
//!   (bounded, capacity-1 terminal) — a second interaction is refused while one
//!   is pending. The save write is temp file → `sync_all` → rename → best-effort
//!   parent-directory fsync, so a partial file is never left in place.
//! * [`ReactSurface`] — [`SurfaceSource`]: the CAD content rectangle and scale
//!   reported by the frontend DOM, shared through an `Rc<Cell<..>>`.
//! * [`directory`] — the Options > Files folder chooser: a blocking XDG-portal
//!   single-directory pick that `cad-desktop-shell::directory::DirectoryPicker`
//!   runs on its worker thread (no frame-loop blocking).
//! * [`file_pick`] — the local file chooser (`cad_pick_file`, XREF Attach
//!   Browse): a blocking XDG-portal single-file pick with an optional title and
//!   extension filter that `cad-desktop-shell::file_pick::FilePicker` runs on its
//!   worker thread.
//! * [`ReactConfigStore`] — [`ConfigStore`]: std-fs config/preference loading
//!   (`Absent` vs `Unreadable` distinguished) and atomic preference persistence,
//!   or an explicit `Unsupported` when no durable path is configured.
//!
//! User-visible dialog strings come from the single UI i18n catalogue
//! (`crates/cad-ui-core/i18n/*.json`), selected by locale through
//! `cad_ui_core::i18n` — no host-side hardcoded UI text.
//!
//! Resource resolution (`cad_host::DesktopResources`) and the `HostPlatform`
//! composition are built by the caller; this module only supplies the contracts.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cad_domain::{CadError, CadResult};
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FilePurpose, FileTarget, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};
use cad_ui_core::i18n::MessageSource;

#[path = "platform/directory.rs"]
pub mod directory;
#[path = "platform/file_pick.rs"]
pub mod file_pick;

#[path = "platform/save.rs"]
mod save;

pub use directory::portal_pick_directory;
pub use file_pick::portal_pick_file;
pub use save::{SaveChooser, UseSaveDialogLabels};

mod backend_preference_from_json;
/// The extensions the open chooser accepts, in display order.
///
/// `.rfa`/`.rft` are here **on purpose**: a family file cannot produce geometry,
/// but the RVT adapter refuses it with a precise `import.rvt.family_no_geometry`
/// diagnostic, which is far more useful than the file being unselectable and the
/// user only seeing a generic "not a drawing". They are deliberately *not* in any
/// "supported formats" copy (see `README.md` / the i18n filter labels).
/// `.skp` is the SketchUp preview lane (triangles only, never a measurement
/// source; an edge-only model is refused by name, not by the picker).
const OPEN_EXTENSIONS: &[&str] = &[
    // `ymodel` is the native document: it is routed to the archive decoder
    // before the importer sees it (`cad-host`), and a build without an archive
    // adapter refuses it by name instead of trying to import it.
    "ymodel", "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "gltf", "glb", "step", "stp", "ifc",
    "rvt", "rte", "rfa", "rft", "skp", "dgn",
];
mod key_picker_title;
#[cfg(test)]
#[path = "platform/tests.rs"]
mod tests;
pub(crate) use backend_preference_from_json::{
    atomic_replace, backend_preference_from_json, backup_previous, case_insensitive_glob,
    load_file, portal_choose, read_failure, recent_directory, trim_free_heap, write_then_rename,
    TEMP_SEQUENCE,
};
pub use key_picker_title::{
    wgpu_backend_preference, FileChooser, FileChooserOutcome, ReactConfigStore, ReactFiles,
    ReactSurface, UseOpenDialogLabels, WGPU_BACKEND_KEY,
};
pub(crate) use key_picker_title::{
    FileState, KEY_OPEN_PATH, KEY_PICKER_EMPTY, KEY_PICKER_FAILED, KEY_PICKER_FILTER,
    KEY_PICKER_LOCAL, KEY_PICKER_TITLE,
};
