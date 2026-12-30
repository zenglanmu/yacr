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

/// `ASSEMBLYRENAME <old> <new>`: the two parsed fields (each trimmed and
/// validated by the host as `1..=64` characters without control characters;
/// case and inner spaces are preserved).
#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyRenameInput {
    pub old_name: String,
    pub new_name: String,
}
