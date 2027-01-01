//! The `BCLOSE` payload option, split out of the payload types so the command
//! payload module stays inside the 1000-line code gate.
//!
//! It is the session-only disposition of the bounded block-definition edit
//! ([`crate::app_block_edit`]); the public path (`cad_app::BCloseOption`) is
//! unchanged.

/// The disposition of an active block-definition edit (`BCLOSE SAVE|DISCARD`).
///
/// `Save` writes the model-space working set back into the block definition;
/// `Discard` deletes the working copies and leaves the definition untouched. A
/// bare `BCLOSE` carries no option and is refused by name
/// (`bclose.needs_option`), never defaulted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BCloseOption {
    /// Write the working set back into the block definition.
    Save,
    /// Delete the working copies and leave the block definition unchanged.
    Discard,
}
