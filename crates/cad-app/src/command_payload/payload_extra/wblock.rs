//! `WBLOCK` / `-WBLOCK` typed payload, split out of `payload_extra.rs` to keep
//! every code file inside the code-size gate.
//!
//! The typed command line is `WBLOCK <block-name> <path.dxf|path.dwg>` (and the
//! `-WBLOCK` spelling). The session owns the line grammar and the host file
//! write; this payload carries the two parsed values plus the host's current
//! Save-As export options (ACIS payload version / DXF container) so the
//! standalone file follows the same export settings as `EXPORT`.
//!
//! The application command only **reads** the open document: it builds a
//! temporary database holding the selected block definition and its reachable
//! dependencies (nested blocks, members, tables), exports it through the
//! connector registry and hands the bytes back to the session for the named-file
//! write. No drawing revision, history entry or entity/database write happens.

use crate::host::ExportOptions;

/// The typed `WBLOCK` / `-WBLOCK` arguments.
///
/// `block` is the block name the user typed (trimmed by the parser; the
/// database resolves exact-then-case-insensitive, like every other block-name
/// lookup). `path` is the destination path ending in `.dxf` or `.dwg`; its
/// extension selects the writer (final authority for the format).
#[derive(Debug, Clone, PartialEq)]
pub struct WBlockCommand {
    pub block: String,
    pub path: String,
    /// The host's current Save-As export options, read from the live
    /// `HostController` before dispatch (never document state).
    pub options: ExportOptions,
}
