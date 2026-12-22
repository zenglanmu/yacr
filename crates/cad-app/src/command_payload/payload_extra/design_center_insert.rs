//! Payload and host file-source contract for `ADCINSERT <path> <kind> <name>
//! [REDEFINE]`.
//!
//! The typed line is parsed in `cad-ui-core`, which cannot touch the
//! filesystem. The host strategy (`cad_host::HostResources::design_center_insert_source`)
//! supplies a bounded user-named drawing reader; the application layer reads the
//! source bytes only through this shared contract and never opens a file itself.
//! A carrier with no filesystem returns `None` for the source and the command
//! refuses with `adcinsert.no-file-access` instead of reporting a missing file.

use std::path::Path;
use std::sync::Arc;

/// Largest source drawing the insert path will read into memory (16 MiB).
///
/// Matches the read-only content-index bound: one read parses the file into a
/// temporary `ImportedDrawing`, and a hostile or mistyped path must be refused by
/// name instead of exhausting memory first.
pub const DESIGN_CENTER_INSERT_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Why one user-named drawing could not deliver its bytes for an insert.
///
/// The variants stay distinct so a runtime with no filesystem is never reported
/// as a missing file, and a permission error is never collapsed into "not found".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesignCenterFileError {
    /// The path does not resolve to an existing regular file.
    Missing(String),
    /// The file exists but could not be read (permissions, I/O, not a regular
    /// file).
    Unreadable(String),
    /// The file is larger than the caller's bound.
    TooLarge { size: u64, limit: u64 },
}

/// Read one user-named drawing file for a DesignCenter insert.
///
/// Implementations are called from the command handler on the owner thread.
/// `Ok(None)` means this runtime has no filesystem for user-named drawing files
/// (a browser/wasm carrier); a missing/unreadable/over-limit file is an explicit
/// error, never empty bytes.
pub trait DesignCenterFileSource: Send + Sync {
    /// Read the bytes at `path`, refusing anything over `max_bytes`.
    fn read(&self, path: &Path, max_bytes: u64)
        -> Result<Option<Arc<[u8]>>, DesignCenterFileError>;
}

/// One typed `ADCINSERT` request.
///
/// `kind` is kept verbatim as typed so the application owns the semantics:
/// `BLOCK`, `LAYER`, `LINETYPE` and `STYLE` are supported (case-insensitively,
/// with `TEXTSTYLE`/`TEXT_STYLE` accepted as text-style aliases), any other
/// kind is refused with the stable `adcinsert.kind_unsupported` reason and zero
/// writes, and a non-`BLOCK` kind with `redefine` is refused with
/// `adcinsert.redefine_unsupported` and zero writes. The session only enforces
/// the quote-aware token shape. `redefine` is set when the optional trailing
/// `REDEFINE` token was present: the target block must then already exist in
/// the current drawing and its members are replaced in place.
#[derive(Clone)]
pub struct DesignCenterInsertCommand {
    /// User-named source drawing path (as typed).
    pub path: String,
    /// Kind token as typed; the application validates it against the
    /// supported definition categories.
    pub kind: String,
    /// Source definition name as typed.
    pub name: String,
    /// `true` for the trailing `REDEFINE` form (update an existing block in
    /// place); `false` copies the block under a new definition.
    pub redefine: bool,
    /// Host-supplied file source, or `None` when this carrier has no filesystem.
    pub source: Option<Arc<dyn DesignCenterFileSource>>,
}
