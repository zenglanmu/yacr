//! `ASSEMBLY <name...>` / `ASSEMBLYDELETE <name...>` payloads.

/// `ASSEMBLY <name...>`: the trimmed assembly name (may contain internal
/// spaces; case preserved). The host validates it as `1..=64` characters
/// without control characters.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyInput {
    pub name: String,
}

/// `ASSEMBLYDELETE <name...>`: the trimmed assembly name (may contain internal
/// spaces; case preserved). The host validates it as `1..=64` characters
/// without control characters; lookup uses the same exact name.
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyDeleteInput {
    pub name: String,
}
