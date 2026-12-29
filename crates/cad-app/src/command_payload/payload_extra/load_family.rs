//! Payload for `LOADFAMILY <path.rfa>` / `LOADFAMILYTYPE <path.rfa> <type-name>`.
//!
//! The session layer owns the typed path grammar, the `.rfa`/`.rft` extension
//! check, the host file read (`HostResources::read_named_file`) and the
//! per-carrier refusal when no filesystem is available. The application layer
//! owns the RVT family parse (`cad-connector-rvt`, only when the `formats-rvt`
//! lane is compiled) and the atomic definition-table merge.

/// One parsed `LOADFAMILY`/`LOADFAMILYTYPE` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFamilyCommand {
    /// The trimmed user-typed path (kept for diagnostics).
    pub path: String,
    /// The bytes read from the host file.
    pub bytes: Vec<u8>,
    /// `None` for `LOADFAMILY` (every named type); `Some(name)` for
    /// `LOADFAMILYTYPE` (only the exactly matching type, first occurrence).
    pub type_name: Option<String>,
}
