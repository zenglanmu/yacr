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
}

/// Which runtime xref write the typed line asked for.
#[derive(Debug, Clone, PartialEq)]
pub enum XrefRuntimeAction {
    /// `-XREF RELOAD <name...>`.
    Reload { names: Vec<String> },
    /// `-XREF PATH <name> <newpath>`.
    Path { name: String, new_path: String },
    /// `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s] [ROTATE deg]
    /// [INSERT x y]`.
    Attach(XrefAttachSpec),
}

/// One typed `-XREF ATTACH` request.
///
/// The grammar accepts one uniform `SCALE` value (applied to X/Y/Z); per-axis
/// scale is not part of `-XREF ATTACH`. The insertion point is two-dimensional
/// (`Z = 0`), matching the declared `INSERT x y` form. The path is kept verbatim
/// as the reference row's `raw_path`; the host loader applies the same lexical
/// path policy and depth/cycle/budget limits as `RELOAD`/`PATH`.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefAttachSpec {
    /// New reference name (also the new host xref block name).
    pub name: String,
    /// Referenced drawing path (`raw_path` stored on the new row).
    pub raw_path: String,
    /// `true` for `OVERLAY`, `false` for `ATTACH` (the default).
    pub overlay: bool,
    /// Uniform scale factor (default `1.0`).
    pub scale: f64,
    /// Rotation in degrees about the insertion point (default `0.0`).
    pub rotation_degrees: f64,
    /// Model-space insertion point `[x, y]` (default `[0.0, 0.0]`).
    pub insertion: [f64; 2],
}
