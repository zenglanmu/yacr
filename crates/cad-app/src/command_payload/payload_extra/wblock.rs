//! `WBLOCK` / `-WBLOCK` typed payload, split out of `payload_extra.rs` to keep
//! every code file inside the code-size gate.
//!
//! The typed command line has three forms (all also spelled `-WBLOCK`):
//!
//! * `WBLOCK <block-name> <path.dxf|path.dwg>` — write one block definition;
//! * `WBLOCK * <path.dxf|path.dwg>` — write the whole current drawing;
//! * `WBLOCK SELECT <path.dxf|path.dwg>` — write the current selection.
//!
//! The session owns the line grammar and the host file write; this payload
//! carries the selected mode, the block name (block mode only) and destination
//! path plus the host's current Save-As export options (ACIS payload version /
//! DXF container) so the standalone file follows the same export settings as
//! `EXPORT`.
//!
//! The application command only **reads** the open document: it builds a
//! temporary database holding the selected block definition and its reachable
//! dependencies (nested blocks, members, tables), exports it through the
//! connector registry and hands the bytes back to the session for the named-file
//! write. No drawing revision, history entry or entity/database write happens.

use crate::host::ExportOptions;

/// Which typed `WBLOCK` mode the line selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WBlockMode {
    /// `WBLOCK <block-name> <path>`: one block definition (its closure).
    Block,
    /// `WBLOCK * <path>`: the whole current drawing, written like Save-As.
    WholeDrawing,
    /// `WBLOCK SELECT <path>`: the current model-space selection set.
    Selection,
}

/// The typed `WBLOCK` / `-WBLOCK` arguments.
///
/// `block` is the block name the user typed for [`WBlockMode::Block`] (trimmed
/// by the parser; the database resolves exact-then-case-insensitive, like every
/// other block-name lookup); it is empty for the whole-drawing and selection
/// modes. `path` is the destination path ending in `.dxf` or `.dwg`; its
/// extension selects the writer (final authority for the format).
#[derive(Debug, Clone, PartialEq)]
pub struct WBlockCommand {
    pub mode: WBlockMode,
    pub block: String,
    pub path: String,
    /// The host's current Save-As export options, read from the live
    /// `HostController` before dispatch (never document state).
    pub options: ExportOptions,
}
