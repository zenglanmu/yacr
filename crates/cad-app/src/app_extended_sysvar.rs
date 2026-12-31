//! The modelled system-variable table, plus the session-only `SYSVARMONITOR`
//! watch set.
//!
//! # One closed set, one reader
//!
//! [`MODELLED_SYSTEM_VARIABLES`] is the **only** list of variables this build
//! models. `SETVAR` (report + write), `SYSVDLG` and `SYSVARMONITOR` all read it,
//! so no report can advertise a name the router cannot handle and no name can be
//! watched that `SETVAR` cannot read.
//!
//! Membership is not the same question as having a value. `INSBASE`, `LIMMIN`,
//! `LIMMAX` and `CVPORT` are modelled but a particular drawing/session may hold
//! no value for them (a blank drawing has never stored the three header points —
//! the DXF/DWG importer seeds them from the source header — and `CVPORT` has no
//! value outside a paper layout with a viewport). Those cases are
//! [`ModelledValue::Absent`] with a stable reason — never a fabricated `0`, `0,0`
//! or `1`.
//!
//! # Where each value lives (one owner per variable)
//!
//! | variable | owner | write path |
//! |---|---|---|
//! | `PDMODE`, `PDSIZE` | drawing header (`cad-db`) | `PDMODE`/`PDSIZE` commands |
//! | `LTSCALE` | drawing header (`cad-db`) | `LTSCALE` command |
//! | `MAXACTVP` | drawing header (`cad-db`) | `SETVAR MAXACTVP <n>` / `SYSVDLG` (one header revision) |
//! | `INSBASE` | drawing header (`cad-db`) | `BASE` command |
//! | `LIMMIN`, `LIMMAX` | drawing header (`cad-db`) | `LIMITS` command |
//! | `CVPORT` | session (`SessionState`) | `CVPORT` command — **nothing is written to the drawing** |
//! | `ELEV` | session (`SessionState::drafting_extras`) | `ELEV` command — **nothing is written to the drawing** |
//! | `FSMODE` | session (`SessionState::drafting_extras`) | `FSMODE` command — **nothing is written to the drawing** |
//! | `GRID`, `SNAP`, `ORTHO` | session flags | the `GRID`/`SNAP`/`ORTHO` toggles |
//! | `GRIDMODE`, `SNAPMODE`, `ORTHOMODE` | the same session flags (AutoCAD reference aliases) | the same `GRID`/`SNAP`/`ORTHO` toggles and set-to-value path |
//! | `TEXTSIZE` | session tool parameter | the shared `set_tool_parameter` |
//! | `CLAYER` | session active layer (`SessionState::active_layer`) | the ordinary `SetActiveLayer` path — **nothing is written to the drawing** |
//! | `VIEWRES` | session `SessionState::view_extras` percentage | the `VIEWRES` command — **nothing is written to the drawing** |
//! | `POLYSIDES`, `FILLETRAD`, `CHAMFERA`, `CHAMFERB` | session tool parameters POLYGON/FILLET/CHAMFER read | the shared `set_tool_parameter` channel — **nothing is written to the drawing** |
//! | `WIPEOUTFRAME` | session display token | the `WIPEOUTFRAME` command |
//! | `AUTOSNAP` | session bitcode | `SETVAR AUTOSNAP <mask>` (also clears `ORTHO` while polar tracking is on) |
//! | `POLARANG`, `POLARADDANG`, `POLARMODE`, `POLARDIST`, `SNAPTYPE` | session polar tokens | `SETVAR <name> <value>` through the session setters |
//! | `SELECTIONCYCLING` | session selection-cycling token | `SETVAR SELECTIONCYCLING <value>`, the Ctrl+W toggle and the status-bar chip — **nothing is written to the drawing** |
//! | `PICKADD` | session click-selection add/replace token (0..=3, initial 2) | `SETVAR PICKADD <value>` and the Properties palette toggle — **nothing is written to the drawing** |
//! | `DYNPIVIS`, `DYNPICOORDS`, `DYNPIFORMAT`, `DYNDIGRIP`, `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS` | session mirror of the persisted `interaction.dyn*` preferences | `SETVAR <name> <value>` / `SYSVDLG <name> <value>` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `HPASSOC` | session mirror of the persisted root `hatchAssoc` preference (default `1`) | `SETVAR HPASSOC 0|1` / `SYSVDLG HPASSOC 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `DIMASSOC` | session mirror of the persisted root `dimAssoc` preference (default `2`, `0`/`1`/`2`) | `SETVAR DIMASSOC 0|1|2` / `SYSVDLG DIMASSOC 0|1|2` through the host settings write (durable in `preference.json`); `2` lets entity-picked radial/diameter/arc-length/jogged creation record its bounded source association, `0`/`1` create them non-associative (`0`'s explode behaviour is not implemented and is named by `dimassoc.unsupported`); the drawing is untouched |
//! | `HPGAPTOL` | session mirror of the persisted root `hpgapTol` preference (default `0.0` world units) | `SETVAR HPGAPTOL <decimal>` / `SYSVDLG HPGAPTOL <decimal>` through the host settings write (durable in `preference.json`); a positive value bridges open `LINE`/`ARC` boundary chains whose free endpoints are within the tolerance by straight segments when a new hatch is created (`0` bridges nothing); the drawing and existing hatches are untouched |
//! | `VPLAYEROVERRIDESMODE` | session mirror of the persisted root `vplayerOverridesMode` preference (default `1`) | `SETVAR VPLAYEROVERRIDESMODE 0|1` / `SYSVDLG VPLAYEROVERRIDESMODE 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `VPLAYEROVERRIDES` | read-only query of the active paper layout's current viewport | **read-only**: `SETVAR VPLAYEROVERRIDES <value>` / `SYSVDLG VPLAYEROVERRIDES <value>` are refused; nothing is written |
//! | `ZOOMWHEEL` | session mirror of the persisted root `zoomWheel` preference (default `0`: forward zooms in) | `SETVAR ZOOMWHEEL 0|1` / `SYSVDLG ZOOMWHEEL 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `LAYEREVAL` | session mirror of the drawing `file_settings` value (default `0`, `0..=2`; minor 76, stored only) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the host file-settings sync marks the drawing header dirty — no evaluation runs |
//! | `LAYERNOTIFY` | session mirror of the drawing `file_settings` value (default `0`, 6-bit mask `0..=63`; minor 76, stored only) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — no notification is produced |
//! | `VISRETAIN` | session mirror of the drawing `file_settings` value (default `1`; minor 76, mapped to DXF/DWG `retain_xref_visibility`) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — consumed by xref attach/reload (`1` keeps host xref layer overrides, `0` replaces them from the source) |
//! | `XREFOVERRIDE` | session mirror of the drawing `file_settings` value (default `0`; minor 76) | `SETVAR`/`SYSVDLG` through the typed `LayerSettings` payload; the drawing header is marked dirty — consumed by open-time xref splice and runtime xref attach/reload (`1` treats imported xref entity properties as ByLayer) |
//! | `LAYEREVALCTL` | session mirror of the persisted root `layerEvalCtl` preference (default `1`) | `SETVAR LAYEREVALCTL 0|1` / `SYSVDLG LAYEREVALCTL 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched — stored/reported only |
//! | `SHOWLAYERUSAGE` | session mirror of the persisted root `showLayerUsage` preference (default `0`) | `SETVAR SHOWLAYERUSAGE 0|1` / `SYSVDLG SHOWLAYERUSAGE 0|1` through the host settings write (durable in `preference.json`); the drawing is untouched |
//! | `VISRETAINMODE` | session mirror of the persisted root `visRetainMode` preference (default `0`, `0..=2047` bitcode) | `SETVAR VISRETAINMODE <mask>` / `SYSVDLG VISRETAINMODE <mask>` through the host settings write (durable in `preference.json`); the drawing is untouched — consumed by xref attach/reload when `VISRETAIN` is `1` |
//!
//! Every one of them is readable **and** writable through `SETVAR`, and the write
//! reuses the ordinary command so there is exactly one setter per value.
//!
//! The AutoCAD "Saved In: Drawing" file-level variables among these
//! (`SNAPUNIT`, `GRID`, `SNAP`, `ORTHO`, `TEXTSIZE`, `WIPEOUTFRAME`, `CVPORT`,
//! `ELEV`, `CECOLOR`, `CELTYPE`, `CELWEIGHT`, `CETRANSPARENCY`, `TEXTSTYLE`)
//! stay session-owned at runtime and are carried into `.ymodel`
//! (`document.json` → `variables.file_settings`) by the host snapshot, so a
//! save/reopen round-trips them. `OSMODE`/`QPMODE`/`QPLOCATION` (registry), the
//! polar-tracking tokens `AUTOSNAP`/`POLARANG`/`POLARADDANG`/`POLARMODE`/
//! `POLARDIST`/`SNAPTYPE` (registry) and `FSMODE`/`EXPLMODE`/`EXPMODE` (not
//! saved) remain session-only: nothing about them is written into the document.
//!
//! # `SYSVARMONITOR`
//!
//! `SYSVARMONITOR ADD <name>` starts watching one modelled variable and records
//! its current value as the snapshot. `REMOVE <name>` stops watching it.
//! `LIST [<name>]` (and the bare selector) reads the live value through the same
//! reader and reports `sysvarmonitor.changed` when the value differs from the
//! snapshot, then updates the snapshot. There is **no background notification**: a
//! change is discovered only when the monitor is queried, and nothing is invented
//! between queries.
//!
//! The monitor is session state only: no transaction, no revision bump, no
//! `cad-history` entry, no `ChangeSet` and no persisted preference.

use super::*;
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::document_drawing;
include!("modelled_system.rs");
include!("setvar_report.rs");
