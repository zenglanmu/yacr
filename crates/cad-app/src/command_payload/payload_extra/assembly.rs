//! `ASSEMBLY <name...>` payload.

/// `ASSEMBLY <name...>`: the trimmed assembly name (may contain internal
/// spaces; case preserved). The host validates it as `1..=64` characters
/// without control characters.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyInput {
    pub name: String,
}
