//! Runtime external-reference payloads (`-XREF RELOAD` / `-XREF PATH` /
//! `-XREF ATTACH`).
//!
//! The typed command line is parsed in `cad-ui-core`, which cannot touch the
//! filesystem (it also runs in the browser). The host strategy
//! (`cad_host::HostResources::xref_options`) supplies the external-reference
//! read policy and the open drawing's own path, and both travel in this
//! payload; the application itself never opens a file.

use std::path::PathBuf;
use std::sync::Arc;

use cad_connector_core::XrefOptions;
use cad_db::XrefPathType;

/// One typed runtime xref write.
#[derive(Clone)]
pub struct XrefRuntimeCommand {
    pub action: XrefRuntimeAction,
    /// The host's external-reference read policy, or `None` for a runtime with
    /// no filesystem (every reference is then refused as `browser-unavailable`).
    pub options: Option<Arc<XrefOptions>>,
    /// The open drawing's local path, when it has one. Used as the non-counting
    /// cycle root: a nested reference resolving back to the host is a cycle.
    pub host_path: Option<PathBuf>,
    /// The host's persisted `REFPATHTYPE` preference (default `Relative`):
    /// the path type an attachment uses when neither the typed line nor the
    /// dialog names one explicitly.
    pub default_path_type: XrefPathType,
}

/// Which runtime xref write the typed line asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum XrefRuntimeAction {
    /// `-XREF RELOAD <name...>`.
    Reload { names: Vec<String> },
    /// `-XREF PATH <name> <newpath> [PATHTYPE FULL|RELATIVE|NONE]`.
    Path {
        name: String,
        new_path: String,
        path_type: Option<XrefPathType>,
    },
    /// `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
    /// [ROTATE deg] [INSERT x y [z]] [PATHTYPE FULL|RELATIVE|NONE]`.
    Attach(XrefAttachSpec),
}

/// One typed `-XREF ATTACH` request.
///
/// The grammar accepts either one uniform `SCALE` value (applied to X/Y/Z, the
/// original spelling) or three per-axis values (`SCALE sx sy sz`). The
/// insertion point is three-dimensional; the original `INSERT x y` form keeps
/// `Z = 0`. The path is kept verbatim as the reference row's `raw_path`; the
/// host loader applies the same lexical path policy and depth/cycle/budget
/// limits as `RELOAD`/`PATH`.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefAttachSpec {
    /// New reference name (also the new host xref block name).
    pub name: String,
    /// Referenced drawing path (`raw_path` stored on the new row).
    pub raw_path: String,
    /// `true` for `OVERLAY`, `false` for `ATTACH` (the default).
    pub overlay: bool,
    /// Per-axis scale factors `[x, y, z]` (default `[1.0, 1.0, 1.0]`; the
    /// one-value `SCALE s` spelling fills all three with `s`).
    pub scale: [f64; 3],
    /// Rotation in degrees about the insertion point (default `0.0`).
    pub rotation_degrees: f64,
    /// Model-space insertion point `[x, y, z]` (default `[0.0, 0.0, 0.0]`; the
    /// two-value `INSERT x y` spelling keeps `Z = 0`).
    pub insertion: [f64; 3],
    /// Explicit `PATHTYPE` option, or `None` to use the host's `REFPATHTYPE`
    /// preference (`default_path_type` on [`XrefRuntimeCommand`]).
    pub path_type: Option<XrefPathType>,
}
