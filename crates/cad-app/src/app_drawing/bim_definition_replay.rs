//! Replay of a BIM definition-table history step (`tables/bim-definitions.json`).
//!
//! Split out of `helpers.rs` for the file-size gate, like the material replay.
//! A `LOADFAMILY` step carries the whole definition table on both sides, so
//! redo applies `after` and undo applies `before` through the same validated
//! [`cad_db::DrawingDatabase::apply_bim_definitions`] path as the command.

use cad_db::{ChangeSet, DrawingDatabase};
use cad_domain::{CadResult, TransactionId};

/// The BIM-definition branch of [`super::helpers::apply_drawing_patches`].
///
/// Returns `None` when the step carries no definition patch (the caller
/// continues to its other lanes). Otherwise the whole table travels on both
/// sides, so undo applies `before` and redo applies `after`; the history
/// validator refuses a mixed step, so this branch cannot drop entity/table rows.
pub(crate) fn bim_definition_step(
    drawing: &mut DrawingDatabase,
    transaction: TransactionId,
    reason: &str,
    step: &cad_history::DrawingHistoryStep,
    forward: bool,
) -> Option<CadResult<ChangeSet>> {
    if step.bim_definition_patches.is_empty() {
        return None;
    }
    Some(replay_bim_definition_patches(
        drawing,
        transaction,
        reason,
        step,
        forward,
    ))
}

/// Apply one history step's definition patch in the requested direction.
fn replay_bim_definition_patches(
    drawing: &mut DrawingDatabase,
    transaction: TransactionId,
    reason: &str,
    step: &cad_history::DrawingHistoryStep,
    forward: bool,
) -> CadResult<ChangeSet> {
    let patch = step
        .bim_definition_patches
        .first()
        .expect("the history validator requires at least one BIM definition patch");
    let next = if forward {
        patch.after.clone()
    } else {
        patch.before.clone()
    };
    drawing.apply_bim_definitions(next, transaction, reason)
}
