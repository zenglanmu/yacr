//! Runtime external-reference payloads (`-XREF RELOAD` / `-XREF PATH`).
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XrefRuntimeAction {
    /// `-XREF RELOAD <name...>`.
    Reload { names: Vec<String> },
    /// `-XREF PATH <name> <newpath>`.
    Path { name: String, new_path: String },
}
