//! macOS host platform contracts.
//!
//! Concrete `cad-platform` implementations for the macOS desktop host,
//! decoupled from the Tauri/AppKit wiring:
//!
//! * [`ReactFiles`] — [`PlatformFiles`]: a native open via an in-process
//!   `NSOpenPanel` **and** a native save via `NSSavePanel`, plus the
//!   `--open`/fixture target read and the atomic save write. AppKit requires
//!   panel work on the main thread, so `begin_*` spawns a worker that hops onto
//!   the main thread with [`tauri::AppHandle::run_on_main_thread`] and blocks on
//!   a one-shot channel for the outcome before publishing it. It never
//!   fabricates a success: the panel's OK/cancel response is the real one, a
//!   cancelled chooser is a [`FileEvent::Cancelled`], a missing/unreadable file
//!   or a failed panel is an explicit [`FileEvent::Failed`], and a second
//!   interaction is refused while one is pending (bounded, single-flight). The
//!   save write is temp file → `sync_all` → `.bak` of the previous file →
//!   rename → best-effort parent-directory fsync (ADR-0041 D4).
//! * [`ReactSurface`] — [`SurfaceSource`]: the CAD content rectangle and scale
//!   reported by the frontend DOM, shared through an `Rc<Cell<..>>`.
//! * [`ReactConfigStore`] — [`ConfigStore`]: std-fs config/preference loading
//!   (`Absent` vs `Unreadable` distinguished) and atomic preference persistence
//!   under `$HOME/Library/Application Support/yacr`, or an explicit
//!   `Unsupported` when no durable path is configured.
//!
//! User-visible dialog strings come from the single UI i18n catalogue
//! (`crates/cad-ui-core/i18n/*.json`), selected by locale through
//! `cad_ui_core::i18n` — no host-side hardcoded UI text. macOS owns its own
//! `macos.*` keys so a future platform label change cannot leak across hosts.
//!
//! Every native failure is surfaced as a localized [`FileChooserOutcome::Failed`]
//! string; only the panel's own OK response with a resolved local path is a
//! path, and a non-OK modal response is a cancellation. Nothing here turns a
//! failure or a cancellation into a synthetic success.
//!
//! The module is target-independent: everything except the AppKit panels is
//! plain std-fs/trait code, so the open/save/write/config contracts are
//! unit-tested on any host. Only [`native_choose`] and the save panel
//! (`platform/save.rs`) need the real macOS target to compile.
//!
//! Resource resolution (`cad_host::DesktopResources`) and the `HostPlatform`
//! composition are built by the caller; this module only supplies the contracts.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use cad_domain::{CadError, CadResult};
use cad_platform::{
    ConfigLoad, ConfigStore, FileEvent, FilePurpose, FileTarget, PlatformFiles, SavePurpose,
    SurfaceMetrics, SurfaceSource,
};
use cad_ui_core::i18n::MessageSource;

#[path = "platform/fs.rs"]
pub(crate) mod fs;

#[path = "platform/save.rs"]
pub mod save;

pub(crate) use fs::atomic_replace;
pub use save::{save_allowed_extensions, IosSaveDialogLabels, SaveChooser};

mod key_picker_title;
/// The extensions `NSOpenPanel` allows, in display order.
///
/// `.rfa`/`.rft` are listed **on purpose**: the RVT adapter refuses a family file
/// with a precise `import.rvt.family_no_geometry` diagnostic, which is more
/// useful than the file being unselectable. They are deliberately *not* in any
/// "supported formats" copy (see `README.md` / the i18n filter labels).
/// `.skp` is the SketchUp preview lane (triangles only, never a measurement
/// source; an edge-only model is refused by name, not by the picker).
#[cfg_attr(target_os = "ios", allow(dead_code))]
const OPEN_EXTENSIONS: &[&str] = &[
    "ymodel", "dwg", "dxf", "obj", "stl", "ply", "off", "coff", "gltf", "glb", "step", "stp",
    "ifc", "rvt", "rte", "rfa", "rft", "skp", "dgn",
];
mod load_config;
#[cfg(test)]
#[path = "platform/tests.rs"]
mod tests;
pub use key_picker_title::{
    FileChooser, FileChooserOutcome, IosOpenDialogLabels, ReactConfigStore, ReactFiles,
    ReactSurface,
};
pub(crate) use key_picker_title::{
    OpenState, KEY_PICKER_EMPTY, KEY_PICKER_FAILED, KEY_PICKER_FILTER, KEY_PICKER_LOCAL,
    KEY_PICKER_TITLE,
};
#[cfg(target_os = "ios")]
pub(crate) use load_config::native_choose;
pub use load_config::{
    app_documents_dir, bundled_font_dir, config_dir, config_paths, home_dir, recovery_dir,
    wgpu_backend_preference, WGPU_BACKEND_KEY,
};
pub(crate) use load_config::{
    atomic_write, backend_preference_from_json, load_file, read_failure, recent_directory,
};
