//! Replay of a document-georeference history step (`tables/georeference.json`).
//!
//! Undo passes the swapped whole-slot patch; the write is one revision through
//! `DrawingDatabase::apply_georeference_patches` and carries no layer/entity
//! rows.

use cad_db::{ChangeSet, DrawingDatabase, GeoReferencePatch};
use cad_domain::{CadResult, TransactionId};

/// The georeference branch of `apply_drawing_patches`; `None` when the step
/// carries no georeference patch.
pub(crate) fn georeference_step(
    drawing: &mut DrawingDatabase,
    transaction: TransactionId,
    reason: &str,
    step: &cad_history::DrawingHistoryStep,
    forward: bool,
) -> Option<CadResult<ChangeSet>> {
    if step.georeference_patches.is_empty() {
        return None;
    }
    let patches: Vec<GeoReferencePatch> = step
        .georeference_patches
        .iter()
        .map(|patch| {
            if forward {
                patch.clone()
            } else {
                patch.inverse()
            }
        })
        .collect();
    Some(drawing.apply_georeference_patches(&patches, transaction, reason))
}
