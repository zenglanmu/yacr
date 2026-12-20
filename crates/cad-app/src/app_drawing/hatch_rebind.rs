//! App-side companion of the `cad-db` associative-HATCH rebuild hook (S5 P0).
//!
//! The database layer rebuilds or degrades an associated HATCH inside the
//! command's own validated transaction (see
//! `cad_db::drawing::hatch_rebind`), so the entity update is already part of
//! the commit `ChangeSet` and the command's one revision. Two things still
//! belong to the application layer, and both live here so every command shares
//! one implementation:
//!
//! * [`append_undo_patches`] appends the rebuilt/degraded hatch before/after
//!   patch to the command's undo record when the command published its
//!   candidate. The boundary patch and the hatch patch then undo/redo together
//!   in **one** undo step; history replay itself runs under
//!   `EntityGeometryCheck::RestoreStored` and never re-runs the rebuild hook.
//!   A hatch whose id is already patched by the command (HATCHEDIT, creation,
//!   deletion) is left alone, so a record never carries a duplicate id.
//!   Parametric steps (`apply_parametric_update` replay) derive their geometry
//!   from the restored parameter/binding rows and re-run the same database hook
//!   during replay, so their hatch row is restored in the same undo step
//!   without an entity patch.
//! * [`extend_outcome_diagnostics`] reports the stable codes
//!   `hatch.rebuilt` (the hatch was rebuilt and kept associated) and
//!   `hatch.association_lost` (a boundary is missing or no longer closes a
//!   loop; the association was cleared and the stored hatch geometry kept) on
//!   the command outcome that caused the change.

use cad_db::DrawingDatabase;
use cad_history::{DrawingPatch, DrawingUndoRecord};

use super::*;

/// Stable diagnostic codes for the dependent HATCH rebuild.
pub(crate) const HATCH_REBUILT_CODE: &str = "hatch.rebuilt";
pub(crate) const HATCH_ASSOCIATION_LOST_CODE: &str = "hatch.association_lost";

/// Append a `DrawingPatch` for every hatch that changed between `before` and
/// `after` without already being patched by the command.
pub(crate) fn append_undo_patches(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    record: &mut DrawingUndoRecord,
) {
    for entity in after.entities() {
        if !matches!(&entity.geometry, SemanticGeometry::Hatch(_)) {
            continue;
        }
        if record.patches.iter().any(|patch| patch.id == entity.id) {
            continue;
        }
        let Some(previous) = before.entity(entity.id) else {
            continue;
        };
        if previous == entity {
            continue;
        }
        record.patches.push(DrawingPatch {
            id: entity.id,
            before: Some(previous.clone()),
            after: Some(entity.clone()),
            before_state: Some(before.entity_display_state(entity.id)),
            after_state: Some(after.entity_display_state(entity.id)),
        });
    }
}

/// Whether any boundary entity named by `assoc` changed geometry (or vanished)
/// between `before` and `after`.
fn boundary_changed(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    assoc: &HatchAssociativity,
) -> bool {
    for path in assoc.paths() {
        for id in path.boundaries() {
            match (before.entity(*id), after.entity(*id)) {
                (Some(old), Some(new)) => {
                    if old.geometry != new.geometry {
                        return true;
                    }
                }
                (Some(_), None) => return true,
                _ => {}
            }
        }
    }
    false
}

/// Push the rebuild/degradation diagnostics for every hatch whose associated
/// boundary changed during this command.
pub(crate) fn extend_outcome_diagnostics(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    outcome: &mut CommandOutcome,
) {
    for entity in after.entities() {
        let SemanticGeometry::Hatch(hatch) = &entity.geometry else {
            continue;
        };
        let Some(old_entity) = before.entity(entity.id) else {
            continue;
        };
        let SemanticGeometry::Hatch(old_hatch) = &old_entity.geometry else {
            continue;
        };
        let Some(old_assoc) = old_hatch.assoc() else {
            continue;
        };
        if !boundary_changed(before, after, old_assoc) {
            continue;
        }
        if hatch.assoc().is_none() {
            outcome.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: HATCH_ASSOCIATION_LOST_CODE.into(),
                message: format!(
                    "HATCH {}: a boundary entity is missing or no longer forms a closed loop; \
                     the boundary association was cleared and the existing hatch geometry kept",
                    entity.id.0
                ),
            });
        } else if hatch.loops() != old_hatch.loops() || hatch.plane() != old_hatch.plane() {
            outcome.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: HATCH_REBUILT_CODE.into(),
                message: format!(
                    "HATCH {}: rebuilt from the edited boundary entities and kept associated",
                    entity.id.0
                ),
            });
        }
    }
}
