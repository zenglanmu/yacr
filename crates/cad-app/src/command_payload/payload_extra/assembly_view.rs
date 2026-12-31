//! The typed `ASSEMBLYVIEW` payload, split out of `arch.rs` so that file stays
//! inside the 1000-line code gate.

/// `ASSEMBLYVIEW <name...>`: the trimmed assembly name (may contain internal
/// spaces; case preserved). The host validates it as `1..=64` characters
/// without control characters and looks up the stored assembly marker by that
/// exact name.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyViewInput {
    pub name: String,
}
