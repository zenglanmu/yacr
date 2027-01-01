//! Associative-dimension rebuild / degradation on source edits (R58).
//!
//! [`append_dimension_updates`] is called by the single validated new-write path
//! (`apply_drawing_changes_combined` with `EntityGeometryCheck::NewWrite`)
//! **before** validation, next to the associative-HATCH hook, so every command
//! that edits, moves, stretches, grips, trims, scales or deletes an associated
//! dimension's source CIRCLE/ARC through the shared transaction/write path gets
//! the same dependent update — no command carries its own dimension logic. The
//! two parametric write paths that rewrite bound element geometry directly
//! (`apply_parametric_update` / `set_active_configuration`) stage their derived
//! writes and call this same hook before mutating, so a parameter- or
//! constraint-driven radial change rebuilds an associated dimension in that same
//! revision and `ChangeSet`.
//!
//! The rules implemented here:
//!
//! * a dimension whose stored [`DimensionAssociativity`] names a source entity
//!   whose geometry changed in this batch is rebuilt from the **post-batch**
//!   source CIRCLE/ARC (centre, radius, arc span) with the domain rebuild helper
//!   and written as an ordinary `Update` of the same dimension entity in the
//!   **same transaction / revision / ChangeSet**. The style snapshot, text
//!   override, glyph alignment, layer and the association record are kept;
//! * a source that disappeared (`ERASE`) or no longer yields a valid frame
//!   (not a CIRCLE/ARC, zero radius, off the XY plane, zero-sweep arc, …)
//!   degrades the dimension: only the association record is cleared and the
//!   previously stored definition, display and text are kept verbatim;
//! * a dimension on a **locked or frozen** layer is skipped entirely and keeps
//!   its association; a source on an `off`/`frozen` layer is still rebuilt;
//! * a dimension that is itself part of the batch (creation, DIMEDIT, DIMREASSOC,
//!   DIMTEDIT, deletion, a direct MOVE/STRETCH of the dimension) is skipped, so
//!   the command keeps owning its row and there is no duplicate write;
//! * a non-associative dimension (`assoc == None`) is never touched.
//!
//! Entity-row history replay uses `EntityGeometryCheck::RestoreStored` and is
//! therefore **not** run through the combined-write hook: undo/redo restore the
//! exact stored dimension before/after rows (the app layer records them in the
//! same undo step). Parametric replay swaps the parameter/binding patches and
//! replays through `apply_parametric_update`, whose derived geometry calls the
//! hook again, so the rebuilt dimension is derived from the restored rows in the
//! same undo step.

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::DrawingDatabase;
use crate::entity::DbEntity;

/// Append dependent dimension updates for the given new-write entity batch.
///
/// Called once by `apply_drawing_changes_combined` when the batch is a real
/// write (`EntityGeometryCheck::NewWrite`). The batch is not mutated until the
/// apply path validates it, so every refusal stays all-or-nothing.
pub(crate) fn append_dimension_updates(
    database: &DrawingDatabase,
    changes: &mut Vec<(EntityId, Option<DbEntity>)>,
) {
    if changes.is_empty() {
        return;
    }
    // Source ids whose geometry changed or which were deleted in this batch.
    // A pure metadata/layer/draw-order update or an insertion does not trigger
    // a rebuild.
    let changed: BTreeSet<EntityId> = changes
        .iter()
        .filter_map(|(id, change)| match (database.entity(*id), change) {
            (Some(_), None) => Some(*id),
            (Some(before), Some(after)) => (before.geometry != after.geometry).then_some(*id),
            _ => None,
        })
        .collect();
    if changed.is_empty() {
        return;
    }
    let staged: BTreeMap<EntityId, Option<DbEntity>> = changes
        .iter()
        .map(|(id, change)| (*id, change.clone()))
        .collect();
    let staged_ids: BTreeSet<EntityId> = staged.keys().copied().collect();

    let mut updates: Vec<(EntityId, DbEntity)> = Vec::new();
    for entity in database.entities() {
        if staged_ids.contains(&entity.id) {
            continue;
        }
        let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
            continue;
        };
        let Some(assoc) = dimension.assoc() else {
            continue;
        };
        let source_id = assoc.source();
        if !changed.contains(&source_id) {
            continue;
        }
        let attributes = database.layer_attributes(entity.layer);
        if attributes.locked || attributes.frozen {
            // The dimension's own layer is locked/frozen: skip the update and
            // keep the stored association/geometry untouched.
            continue;
        }
        let old_source = database
            .entity(source_id)
            .map(|source| source.geometry.clone());
        let outcome = match resolve(database, &staged, source_id) {
            None => Rebuild::Lost,
            Some(source) => {
                let rebuilt = match &old_source {
                    Some(old) => dimension.rebuilt_for_source_change(old, &source.geometry),
                    None => dimension.rebound_to_source(&source.geometry),
                };
                match rebuilt {
                    Ok(rebuilt) if rebuilt == **dimension => Rebuild::Unchanged,
                    Ok(rebuilt) => Rebuild::Updated(Box::new(rebuilt)),
                    Err(_) => Rebuild::Lost,
                }
            }
        };
        let mut after = entity.clone();
        match outcome {
            Rebuild::Updated(rebuilt) => {
                after.geometry = SemanticGeometry::Dimension(rebuilt);
            }
            Rebuild::Lost => {
                let Ok(cleared) = dimension.with_associativity(None) else {
                    continue;
                };
                after.geometry = SemanticGeometry::Dimension(Box::new(cleared));
            }
            Rebuild::Unchanged => continue,
        }
        if after != *entity {
            updates.push((entity.id, after));
        }
    }
    updates.sort_by_key(|(id, _)| id.0);
    for (id, entity) in updates {
        changes.push((id, Some(entity)));
    }
    // R62: the associative `DIMBREAK` gaps follow their crossing sources. Run
    // after the association rebuild (which owns non-linear kinds) and append
    // to the same batch, so the source edit and the recomputed gaps are one
    // transaction / revision / ChangeSet (and one undo step by construction).
    append_break_updates(database, changes);
}

/// Recompute the `DIMBREAK` gaps of every dimension that carries associative
/// gaps and whose crossing source changed in this batch.
///
/// Rules (see `cad_domain::dimension` for the pure gap geometry):
///
/// * a static gap (no source list) is never touched;
/// * a source whose geometry changed (move/stretch/grip/rotate/scale/mirror or
///   a parametric/constraint rewrite) is re-intersected with the dimension's
///   **post-batch** drawn dimension/extension lines using the same rule as the
///   `DIMBREAK` command (fixed 1.0 gap width, overlapping gaps merged, one gap
///   per target line); a source erased in this batch, or edited into a kind
///   `DIMBREAK` cannot cross, contributes no gap, so its old gaps are removed;
/// * a dimension the batch itself rewrites (for example a MOVE of the
///   dimension together with its source, or a DIMBREAK/DIMJOGLINE edit) is
///   recomputed from its **post-batch** definition and the post-batch sources,
///   so a transform is never applied twice and a moved dimension re-crosses its
///   stationary sources;
/// * a dimension on a locked or frozen layer is skipped (same rule as the
///   association rebuild);
/// * a dimension without associative gaps, or whose recomputed gap list equals
///   the stored one, is not touched (no row, no revision).
fn append_break_updates(
    database: &DrawingDatabase,
    changes: &mut Vec<(EntityId, Option<DbEntity>)>,
) {
    // Geometry-changed, inserted or deleted entity ids in this batch.
    let touched: BTreeSet<EntityId> = changes
        .iter()
        .filter_map(|(id, change)| match (database.entity(*id), change) {
            (Some(_), None) => Some(*id),
            (Some(before), Some(after)) => (before.geometry != after.geometry).then_some(*id),
            (None, Some(_)) => Some(*id),
            (None, None) => None,
        })
        .collect();
    if touched.is_empty() {
        return;
    }
    // Post-batch view: the staged rows (including the association rebuilds
    // appended above) win over the stored rows.
    let staged: BTreeMap<EntityId, Option<DbEntity>> = changes
        .iter()
        .map(|(id, change)| (*id, change.clone()))
        .collect();
    // (id, post-batch entity, stored entity when staged, in_batch)
    let mut candidates: Vec<(EntityId, DbEntity, Option<DbEntity>, bool)> = Vec::new();
    for entity in database.entities() {
        if staged.contains_key(&entity.id) {
            continue;
        }
        if matches!(&entity.geometry, SemanticGeometry::Dimension(_)) {
            candidates.push((entity.id, entity.clone(), None, false));
        }
    }
    for (id, change) in &staged {
        let Some(after) = change else {
            continue;
        };
        if !matches!(&after.geometry, SemanticGeometry::Dimension(_)) {
            continue;
        }
        let old = database.entity(*id).cloned();
        candidates.push((*id, (*after).clone(), old, true));
    }
    candidates.sort_by_key(|(id, ..)| id.0);

    let mut appended: Vec<(EntityId, DbEntity)> = Vec::new();
    for (id, current, old, in_batch) in candidates {
        let SemanticGeometry::Dimension(dimension) = &current.geometry else {
            continue;
        };
        if dimension
            .breaks()
            .iter()
            .all(|gap| gap.sources().is_empty())
        {
            // Static-only (or no) breaks are never recomputed.
            continue;
        }
        let source_changed = dimension
            .breaks()
            .iter()
            .flat_map(|gap| gap.sources().iter())
            .any(|source| touched.contains(&source.entity()));
        let triggered = if in_batch {
            // A command that rewrites the dimension itself (a direct MOVE/
            // ROTATE/SCALE, DIMBREAK/DIMJOGLINE edit, ...): recompute from the
            // post-batch definition, not from the transformed stored gaps.
            let own_changed = old
                .as_ref()
                .is_none_or(|old| old.geometry != current.geometry);
            own_changed || source_changed
        } else {
            source_changed
        };
        if !triggered {
            continue;
        }
        let attributes = database.layer_attributes(current.layer);
        if attributes.locked || attributes.frozen {
            // The dimension's own layer is locked/frozen: skip the update and
            // keep the stored gaps untouched (same rule as the association).
            continue;
        }
        let mut post_sources: BTreeMap<EntityId, Option<SemanticGeometry>> = BTreeMap::new();
        for gap in dimension.breaks() {
            for source in gap.sources() {
                post_sources.entry(source.entity()).or_insert_with(|| {
                    resolve(database, &staged, source.entity())
                        .map(|entity| entity.geometry.clone())
                });
            }
        }
        let rebuilt = rebuild_dimension_breaks(dimension, &post_sources);
        if !rebuilt.changed {
            continue;
        }
        let Ok(after_dimension) = dimension.with_breaks(rebuilt.breaks) else {
            // A picture-display or otherwise unrepresentable dimension keeps
            // its stored state rather than being corrupted by a failed rebuild.
            continue;
        };
        if after_dimension == **dimension {
            continue;
        }
        let mut amended = current.clone();
        amended.geometry = SemanticGeometry::Dimension(Box::new(after_dimension));
        if in_batch {
            if let Some(entry) = changes.iter_mut().find(|(changed, _)| *changed == id) {
                *entry = (id, Some(amended));
            }
        } else {
            appended.push((id, amended));
        }
    }
    appended.sort_by_key(|(id, _)| id.0);
    for (id, entity) in appended {
        changes.push((id, Some(entity)));
    }
}

/// Post-state lookup for one entity id (the staged batch wins over the stored
/// row; `None` means the entity is absent after the batch).
fn resolve<'a>(
    database: &'a DrawingDatabase,
    staged: &'a BTreeMap<EntityId, Option<DbEntity>>,
    id: EntityId,
) -> Option<&'a DbEntity> {
    match staged.get(&id) {
        Some(change) => change.as_ref(),
        None => database.entity(id),
    }
}

enum Rebuild {
    Updated(Box<DimensionGeometry>),
    Lost,
    Unchanged,
}
