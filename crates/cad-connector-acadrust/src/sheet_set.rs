//! Read-only inspection of Sheet Set (DST) files.
//!
//! acadrust's `sheet_set` module owns the real file codec: the byte cipher, the
//! XML tree and the `AcSmDatabase` component model. This module only
//! **projects** that parsed model into a serializable inspection report. It
//! never edits a sheet set, never writes bytes, never resolves or opens the
//! drawings a sheet references and never publishes anything: the caller reads
//! the file through the host's user-named-file bridge and the answer is a pure
//! description of what the file says (`readOnly: true` is attached by the
//! shared wire response).
//!
//! Reference paths are reported **exactly as stored** (`FileName`,
//! `Relative_FileName`, layout/view name and handle). This module never calls
//! acadrust's `resolve_file`, which would stat the host filesystem and rewrite
//! a stored Windows path on another platform.
//!
//! Only fields acadrust 0.6.9 actually models are reported: a stored field that
//! is absent stays `None`/`null`, never an invented default. The only acadrust
//! types touched here are its public `sheet_set::Element` /
//! `SheetSetDatabase` API; no third-party type escapes this module.

use acadrust::sheet_set::{
    custom_properties, number_and_title, ComponentKind, Element, SheetSetDatabase,
    CUSTOM_SHEET_PROP, CUSTOM_SHEET_SET_PROP,
};
use serde::{Deserialize, Serialize};
include!("sheet_set_unsupported.rs");
include!("project.rs");
