//! The mechanical document-context projection (`cad_status.documentKind`).
//!
//! This application has no separate part/assembly/drawing document types: every
//! document is one authoritative drawing database. The Simplified Interface's
//! CommandManager context is therefore derived from that document's current
//! state, not from a stored file type, a label/extension guess or a UI mirror.

use cad_db::DrawingDatabase;
use cad_domain::SemanticGeometry;

use super::super::*;

/// Derive the mechanical document context from the authoritative drawing.
///
/// * `None` without a document;
/// * `"drawing"` while a paper layout is the active space (this wins even when
///   model space holds INSERT components);
/// * `"assembly"` when the model space holds at least one `INSERT` component
///   (components are ordinary block references in this application);
/// * `"part"` otherwise, including an empty model space.
pub(super) fn project(
    drawing: Option<&DrawingDatabase>,
    active_space: &CadActiveSpace,
) -> Option<String> {
    let drawing = drawing?;
    if !matches!(active_space, CadActiveSpace::Model) {
        return Some("drawing".to_string());
    }
    let has_insert = drawing
        .model_space()
        .into_iter()
        .any(|entity| matches!(&entity.geometry, SemanticGeometry::Insert { .. }));
    Some(if has_insert { "assembly" } else { "part" }.to_string())
}
