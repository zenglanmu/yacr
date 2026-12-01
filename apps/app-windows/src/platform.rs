//! Windows host platform contracts.
//!
//! Concrete `cad-platform` implementations for the Windows desktop host,
//! decoupled from the Tauri/WebView2 wiring:
//!
//! * [`ReactFiles`] — [`PlatformFiles`]: native open **and** save-target choosers
//!   via COM `IFileOpenDialog`/`IFileSaveDialog` on a worker thread
//!   (`platform/native.rs`), the `--open`/fixture target read, and the real
//!   atomic save write. It never fabricates a success: a cancelled chooser is a
//!   [`FileEvent::Cancelled`], a missing/unreadable file or a failed dialog is an
//!   explicit [`FileEvent::Failed`], and open/save share one single-flight
//!   admission (bounded, capacity-1 terminal). The save write is temp file →
//!   `sync_all` → `.bak` of the previous file → replace → best-effort
//!   directory fsync, so a partial file is never left in the target's place.
//! * [`ReactSurface`] — [`SurfaceSource`]: the CAD content rectangle and scale
//!   reported by the frontend DOM, shared through an `Rc<Cell<..>>`.
//! * [`ReactConfigStore`] — [`ConfigStore`]: std-fs config/preference loading
//!   (`Absent` vs `Unreadable` distinguished) and atomic preference persistence
//!   under `%APPDATA%\yacr`, or an explicit `Unsupported` when no durable path is
//!   configured.
//!
//! User-visible dialog strings come from the single UI i18n catalogue
//! (`crates/cad-ui-core/i18n/*.json`), selected by locale through
//! `cad_ui_core::i18n` — no host-side hardcoded UI text. Windows owns its own
//! `windows.picker_*` keys so a future platform label change cannot leak across
//! hosts; the save titles/filters reuse the shipped shared wording until
//! `windows.save_*` entries exist (see `platform/save.rs`).
//!
//! The module is target-independent: everything except the COM choosers is
//! plain std-fs/trait code, so the save/backup/config contracts are unit-tested
//! on any host. Only `platform/native.rs` needs the real Windows target to
//! type-check.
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

#[cfg(target_os = "windows")]
#[path = "platform/native.rs"]
pub mod native;

#[path = "platform/save.rs"]
mod save;

pub use save::{
    save_default_extension, save_filter_spec, SaveChooser, WindowsSaveDialogLabels,
    EXPORT_FILTER_SPEC, PLOT_FILTER_SPEC, YMODEL_FILTER_SPEC,
};

#[cfg(test)]
#[path = "platform/tests.rs"]
mod tests;

mod key_picker_title;
/// The extensions the open dialog accepts, in display order.
///
/// `.rfa`/`.rft` are listed **on purpose**: the RVT adapter refuses a family file
/// with a precise `import.rvt.family_no_geometry` diagnostic, which is more
/// useful than the file being unselectable. They are deliberately *not* in any
/// "supported formats" copy (see `README.md` / the i18n filter labels).
/// `.skp` is the SketchUp preview lane (triangles only, never a measurement
/// source; an edge-only model is refused by name, not by the picker).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
const OPEN_EXTENSIONS: &[&str] = &[
    "ymodel", "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "gltf", "glb", "step", "stp",
    "ifc", "rvt", "rte", "rfa", "rft", "skp", "dgn",
];
mod load_config;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) use key_picker_title::open_filter_spec;
pub use key_picker_title::{
    FileChooser, FileChooserOutcome, ReactConfigStore, ReactFiles, ReactSurface,
    WindowsOpenDialogLabels,
};
pub(crate) use key_picker_title::{
    OpenState, KEY_PICKER_EMPTY, KEY_PICKER_FAILED, KEY_PICKER_FILTER, KEY_PICKER_LOCAL,
    KEY_PICKER_TITLE,
};
#[cfg(not(target_os = "windows"))]
pub(crate) use load_config::replace_file;
pub(crate) use load_config::{
    atomic_replace, backend_preference_from_json, backup_previous, load_file, read_failure,
    recent_directory, write_then_replace, TEMP_SEQUENCE,
};
pub use load_config::{config_paths, recovery_dir, wgpu_backend_preference, WGPU_BACKEND_KEY};
#[cfg(target_os = "windows")]
pub(crate) use load_config::{replace_file, wide};
