//! App-side companion of the `cad-db` associative-dimension rebuild hook (R58).
//!
//! The database layer rebuilds or degrades an associated radial, diameter,
//! arc-length or jogged dimension inside the command's own validated transaction
//! (see `cad_db::drawing::dimension_rebind`), so the entity update is already
//! part of the commit `ChangeSet` and the command's one revision. Two things
//! still belong to the application layer, and both live here so every command
//! shares one implementation:
//!
//! * [`append_undo_patches`] appends the rebuilt/degraded dimension before/after
//!   patch to the command's undo record when the command published its
//!   candidate. The source patch and the dimension patch then undo/redo together
//!   in **one** undo step; history replay itself runs under
//!   `EntityGeometryCheck::RestoreStored` and never re-runs the rebuild hook.
//!   A dimension whose id is already patched by the command (creation, DIMEDIT,
//!   DIMREASSOC, DIMTEXT, a direct MOVE/STRETCH of the dimension) is left alone,
//!   so a record never carries a duplicate id.
//! * [`extend_outcome_diagnostics`] reports the stable codes `dim.rebuilt` (the
//!   dimension was rebuilt from its edited source and kept associated) and
//!   `dim.association_lost` (the source is missing or no longer yields a valid
//!   circle/arc frame; the association was cleared and the stored geometry/text
//!   kept, with the reason in the message) on the command outcome that caused
//!   the change.
//!
//! R62 adds the `DIMBREAK` counterpart: an associative gap (a `breaks` row with
//! `sources`) is recomputed by the same database hook when a crossing source
//! changes, so the same `append_undo_patches` records the dimension patch
//! (one undo step with the source edit). [`extend_outcome_diagnostics`] reports:
//!
//! * `dimbreak.rebuilt` (message carries the count of rebuilt associative gaps)
//!   when the stored gap list actually changed through an automatic recompute
//!   (not a manual `DIMBREAK`, which reports `dimbreak.applied`/`dimbreak.removed`);
//! * `dimbreak.source_lost` when a recorded crossing source entity was erased;
//! * `dimbreak.source_unsupported` when a recorded source is now a geometry
//!   kind `DIMBREAK` cannot cross (its gaps are removed);
//! * `dimbreak.source_no_intersection` when a recorded source moved/edited so it
//!   no longer crosses the drawn dimension or extension lines (its gaps are
//!   removed).
//!
//! A source-loss diagnostic is only emitted when the source entity itself was
//! changed/erased in the command; a gap removed because the user re-ran
//! `DIMBREAK` (or moved the dimension away from an unchanged source) has no
//! per-source diagnostic — the manual command reports its own outcome and the
//! automatic path reports `dimbreak.rebuilt`.

use cad_db::DrawingDatabase;
use cad_domain::{DimensionBreakSourceKind, EntityId};
use cad_history::{DrawingPatch, DrawingUndoRecord};

use super::*;

/// Stable diagnostic codes for the dependent dimension rebuild.
pub(crate) const DIM_REBUILT_CODE: &str = "dim.rebuilt";
pub(crate) const DIM_ASSOCIATION_LOST_CODE: &str = "dim.association_lost";
/// Stable diagnostic codes for the associative `DIMBREAK` gap rebuild (R62).
pub(crate) const DIMBREAK_REBUILT_CODE: &str = "dimbreak.rebuilt";
pub(crate) const DIMBREAK_SOURCE_LOST_CODE: &str = "dimbreak.source_lost";
pub(crate) const DIMBREAK_SOURCE_UNSUPPORTED_CODE: &str = "dimbreak.source_unsupported";
pub(crate) const DIMBREAK_SOURCE_NO_INTERSECTION_CODE: &str = "dimbreak.source_no_intersection";

/// Append a `DrawingPatch` for every dimension that changed between `before`
/// and `after` without already being patched by the command.
pub(crate) fn append_undo_patches(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    record: &mut DrawingUndoRecord,
) {
    for entity in after.entities() {
        if !matches!(&entity.geometry, SemanticGeometry::Dimension(_)) {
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

/// Whether the associated source entity's geometry changed (or vanished) between
/// `before` and `after`.
fn source_changed(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    assoc: &DimensionAssociativity,
) -> bool {
    let id = assoc.source();
    match (before.entity(id), after.entity(id)) {
        (Some(old), Some(new)) => old.geometry != new.geometry,
        (Some(_), None) => true,
        _ => false,
    }
}

/// The human-readable reason of a domain refusal (the diagnostic message suffix).
pub(crate) fn refusal_reason(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(message)
        | CadError::Unsupported(message)
        | CadError::ResourceMissing(message)
        | CadError::CorruptData(message)
        | CadError::Invariant(message) => message.clone(),
        other => format!("{other:?}"),
    }
}

/// Push the rebuild/degradation diagnostics for every associated dimension whose
/// source changed during this command.
pub(crate) fn extend_outcome_diagnostics(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    outcome: &mut CommandOutcome,
) {
    // A manual DIMBREAK reports its own `dimbreak.applied` / `dimbreak.removed`
    // outcome; its dimension edit is not an automatic source-driven rebuild.
    let manual_break_edit = outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "dimbreak.applied" || diagnostic.code == "dimbreak.removed"
    });
    for entity in after.entities() {
        let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
            continue;
        };
        let Some(old_entity) = before.entity(entity.id) else {
            continue;
        };
        let SemanticGeometry::Dimension(old_dimension) = &old_entity.geometry else {
            continue;
        };
        if old_dimension.breaks() != dimension.breaks() {
            extend_break_diagnostics(
                before,
                after,
                entity.id,
                old_dimension,
                dimension,
                manual_break_edit,
                outcome,
            );
        }
        let Some(assoc) = old_dimension.assoc() else {
            continue;
        };
        if !source_changed(before, after, assoc) {
            continue;
        }
        let source_id = assoc.source();
        if dimension.assoc().is_none() {
            let reason = match (before.entity(source_id), after.entity(source_id)) {
                (Some(old_source), Some(new_source)) => {
                    match old_dimension
                        .rebuilt_for_source_change(&old_source.geometry, &new_source.geometry)
                    {
                        Err(error) => refusal_reason(&error),
                        Ok(_) => "the source geometry no longer yields a valid circle/arc frame"
                            .to_string(),
                    }
                }
                (Some(_), None) => "the source entity no longer exists".to_string(),
                _ => "the source entity is missing".to_string(),
            };
            outcome.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: DIM_ASSOCIATION_LOST_CODE.into(),
                message: format!(
                    "dimension {}: association with source entity {source_id} was cleared because \
                     {reason}; the existing dimension geometry and text were kept",
                    entity.id.0,
                    source_id = source_id.0
                ),
            });
        } else if **dimension != **old_dimension {
            // Only report a rebuild when the stored geometry really is the
            // source-derived result (a command that moved the dimension and its
            // source together keeps the association without a rebuild).
            let rebuilt = match (before.entity(source_id), after.entity(source_id)) {
                (Some(old_source), Some(new_source)) => old_dimension
                    .rebuilt_for_source_change(&old_source.geometry, &new_source.geometry)
                    .ok()
                    .is_some_and(|expected| expected == **dimension),
                _ => false,
            };
            if rebuilt {
                outcome.diagnostics.push(Diagnostic {
                    object: Some(ObjectId(entity.id.0)),
                    code: DIM_REBUILT_CODE.into(),
                    message: format!(
                        "dimension {}: rebuilt from its edited source entity {source_id} and kept \
                         associated",
                        entity.id.0,
                        source_id = source_id.0
                    ),
                });
            }
        }
    }
}

/// The crossing source entity ids recorded by a dimension's associative gaps.
fn break_source_entities(dimension: &DimensionGeometry) -> std::collections::BTreeSet<EntityId> {
    dimension
        .breaks()
        .iter()
        .flat_map(|gap| gap.sources().iter())
        .map(|source| source.entity())
        .collect()
}

/// Push the `DIMBREAK` gap-rebuild diagnostics for one dimension whose stored
/// gap list changed between `before` and `after`.
fn extend_break_diagnostics(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    dimension_id: EntityId,
    old_dimension: &DimensionGeometry,
    dimension: &DimensionGeometry,
    manual_break_edit: bool,
    outcome: &mut CommandOutcome,
) {
    let old_sources = break_source_entities(old_dimension);
    let new_sources = break_source_entities(dimension);
    for source_id in old_sources.difference(&new_sources) {
        // Only a recorded source that the command itself changed or erased is
        // a lost/broken source (a manual DIMBREAK removal is not).
        let source_changed = match (before.entity(*source_id), after.entity(*source_id)) {
            (Some(old), Some(new)) => old.geometry != new.geometry,
            (Some(_), None) => true,
            _ => false,
        };
        if !source_changed {
            continue;
        }
        let (code, reason) = match after.entity(*source_id) {
            None => (
                DIMBREAK_SOURCE_LOST_CODE,
                "the source entity no longer exists".to_string(),
            ),
            Some(source) if DimensionBreakSourceKind::of_geometry(&source.geometry).is_none() => (
                DIMBREAK_SOURCE_UNSUPPORTED_CODE,
                format!(
                    "the source is now a {}, which DIMBREAK cannot follow",
                    geometry_kind(&source.geometry)
                ),
            ),
            Some(_) => (
                DIMBREAK_SOURCE_NO_INTERSECTION_CODE,
                "the source no longer crosses the drawn dimension or extension lines".to_string(),
            ),
        };
        outcome.diagnostics.push(Diagnostic {
            object: Some(ObjectId(dimension_id.0)),
            code: code.into(),
            message: format!(
                "dimension {}: DIMBREAK gap(s) from crossing source entity {} were removed \
                 because {reason}",
                dimension_id.0, source_id.0
            ),
        });
    }
    let had_associative = old_dimension
        .breaks()
        .iter()
        .any(|gap| !gap.sources().is_empty());
    let count = dimension
        .breaks()
        .iter()
        .filter(|gap| !gap.sources().is_empty())
        .count();
    if (had_associative || count > 0) && !manual_break_edit {
        outcome.diagnostics.push(Diagnostic {
            object: Some(ObjectId(dimension_id.0)),
            code: DIMBREAK_REBUILT_CODE.into(),
            message: format!(
                "dimension {}: rebuilt {count} DIMBREAK gap(s) from the edited crossing \
                 source(s)",
                dimension_id.0
            ),
        });
    }
}
