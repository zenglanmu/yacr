//! The one xref namespace naming rule shared by the import splice and the
//! runtime merge entry.
//!
//! Layers become `<prefix>|<layer>` (composing through nesting as
//! `<outer>|<inner>|<layer>`) and block definitions become
//! `<prefix>$0$<name>`. Keeping the spelling in one place stops the builder
//! splice and the runtime reload/path merge from drifting apart.

use cad_db::DrawingDatabase;
use cad_domain::BlockId;

/// Namespaced layer name for a referenced layer under `prefix`.
pub(crate) fn xref_layer_target_name(prefix: &str, layer: &str) -> String {
    format!("{prefix}|{layer}")
}

/// Namespaced block name for a referenced block under `prefix`.
pub(crate) fn xref_block_target_name(prefix: &str, block: &str) -> String {
    format!("{prefix}$0${block}")
}

/// The source drawing's own block name, with the stable `*U<id>` fallback used
/// for unnamed blocks by the importer.
pub(crate) fn source_block_name(database: &DrawingDatabase, id: BlockId) -> String {
    database
        .block_name(id)
        .map(str::to_string)
        .unwrap_or_else(|| format!("*U{}", id.0))
}
