//! `LEGENDREFRESH <name...>`: rebuild one static `LEGEND` table from the
//! document's currently loaded `BimDefinition::Type` rows.
//!
//! `LEGEND` snapshots the document's loaded family type definitions once and
//! never updates; this command replaces that snapshot with a fresh table in
//! place. The target is one existing `legend` BIM element (category exactly
//! `"legend"`) looked up by:
//!
//! 1. exact BIM element `name` (for example `Legend 1`, which may contain
//!    spaces), and
//! 2. when no element name matches, exact `Identity Data` / `Title` pset text
//!    (a custom title such as `Room Types`).
//!
//! When several elements match in the winning tier, the one with the **smallest
//! entity id** is refreshed and the `legendrefresh.applied` diagnostic says how
//! many candidates matched; no other table is touched.
//!
//! # What is read
//!
//! * `Identity Data` / `Title` (the new table's title TEXT and `Title` value),
//! * `Identity Data` / `Category` / `Name` and the BIM element `name`
//!   (preserved verbatim on the new table's identity: the refreshed table
//!   keeps `Legend 1`, never `Legend 2`),
//! * `Dimensions` / `OriginX`, `OriginY` (the new table's top-left origin),
//! * `Dimensions` / `EntryCount` (the old row count reported in the
//!   diagnostic),
//! * `Legend Data` / `EntityCount` and `Entities` (`Entities 2`, ...), the
//!   list of entity ids recorded by `LEGEND` and used to remove the old rows.
//!
//! The old table must be a current-format table: the recorded ids must parse
//! as decimal `u128`s without duplicates, start with the target's own entity
//! id (the title TEXT carrying the BIM identity), count `1 + 2 * EntryCount`
//! rows, and every recorded entity must still exist. A table without the
//! `Legend Data` pset (created before `LEGEND` recorded its entities) is
//! refused with `legendrefresh.legacy`; a malformed or dangling record is
//! refused with `legendrefresh.table`. Neither path guesses which overlapping
//! entities belonged to the table.
//!
//! # What is written
//!
//! The rows are recomputed with the shared `legend_object` rules (only
//! `BimDefinition::Type` rows, sorted by lowercased family/type then definition
//! id, the fixed eight-colour palette, the same layout as `LEGEND`). If the
//! current definition table holds no `Type` row, the command is refused with
//! `legend.empty` and writes nothing (the same rule as `LEGEND`; no empty
//! table is created).
//!
//! The new table uses the same layout as `LEGEND` at the old origin with the
//! old title and the old BIM element name, in one revision and one undo step:
//!
//! * every old recorded entity is deleted and its old BIM identity removed;
//! * new entities with fresh ids are allocated, counting the new rows, and the
//!   `legend` BIM identity (same name, new `Title`/`Dimensions`/`Legend Data`
//!   entity record) is attached to the new title TEXT;
//! * even when the old and new entry counts are identical the table is rebuilt
//!   (new ids, same content); only the refusal paths write nothing.
//!
//! One undo restores the old entities, the old BIM identity (name and psets)
//! and removes the new rows; redo restores the refreshed table. The outcome
//! objects are the new entity ids and the single `legendrefresh.applied`
//! diagnostic reports the table name, title, origin, old/new entry and entity
//! counts, the new entity ids, and the match tier (plus the candidate count
//! when the lookup was ambiguous).
//!
//! # Refusals (all before any write)
//!
//! * `legendrefresh.payload`: the command did not carry a
//!   `LegendRefreshInput`.
//! * `legendrefresh.name`: the trimmed name is empty, longer than 64
//!   characters, or contains a control character (including C1 `0x7f..=0x9f`).
//! * `legendrefresh.not_found`: no `legend` element matches the name or title.
//! * `legendrefresh.legacy`: the matched table has no `Legend Data` pset.
//! * `legendrefresh.table`: the matched table's stored name/title/origin/entry
//!   count or entity record is malformed or names a missing entity.
//! * `legend.empty`: the current definition table holds no
//!   `BimDefinition::Type` row.

use super::legend_object::{
    build_legend_rows, legend_rows, parse_legend_entity_record, LEGEND_DATA_PSET,
};
use super::*;
use cad_db::{BimElement, BimValue, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Point3};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::sync::Arc;

/// Title/name length bound shared with `LEGEND` (`validate_name`).
const MAX_LEGEND_LABEL_CHARS: usize = 64;

/// The result of the target lookup in the winning match tier.
struct RefreshTarget {
    id: EntityId,
    matched_by: &'static str,
    candidates: usize,
}

/// Find the target `legend` element by name, then by title.
///
/// The BIM element map is a `BTreeMap`, so iteration is ascending by entity id
/// and the first candidate in the winning tier is always the smallest id.
fn find_target(drawing: &DrawingDatabase, requested: &str) -> Option<RefreshTarget> {
    let legends = || {
        drawing
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("legend"))
    };
    let by_name: Vec<EntityId> = legends()
        .filter(|(_, element)| element.name.as_deref() == Some(requested))
        .map(|(id, _)| *id)
        .collect();
    if !by_name.is_empty() {
        return Some(RefreshTarget {
            id: by_name[0],
            matched_by: "name",
            candidates: by_name.len(),
        });
    }
    let by_title: Vec<EntityId> = legends()
        .filter(|(_, element)| element.pset_text("Identity Data", "Title") == Some(requested))
        .map(|(id, _)| *id)
        .collect();
    if by_title.is_empty() {
        return None;
    }
    Some(RefreshTarget {
        id: by_title[0],
        matched_by: "title",
        candidates: by_title.len(),
    })
}

/// A stored title/name that is non-blank, at most 64 characters and free of
/// control characters; it is rebuilt verbatim (never trimmed or rewritten).
fn valid_stored_label(raw: &str) -> bool {
    !raw.trim().is_empty()
        && raw.chars().count() <= MAX_LEGEND_LABEL_CHARS
        && !raw.chars().any(char::is_control)
}

impl Application {
    /// `LEGENDREFRESH <name...>`: rebuild one static legend table in place.
    pub(crate) fn legend_refresh(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let requested = match &command.payload {
            CommandPayload::Architecture(ArchCommand::LegendRefresh(input)) => input.name.clone(),
            _ => {
                return Err(invalid(
                    "legendrefresh.payload",
                    "LEGENDREFRESH takes <name>",
                ))
            }
        };
        let requested = validate_name("legendrefresh.name", &requested)?;

        // Phase 1: read-only lookup and validation.
        let (
            target_id,
            matched_by,
            candidates,
            old_name,
            title,
            origin,
            old_entry_count,
            old_element,
            old_ids,
            old_entities,
            rows,
        ) = {
            let drawing = self.drawing(command.document)?;
            let Some(target) = find_target(drawing, &requested) else {
                return Err(invalid(
                    "legendrefresh.not_found",
                    format!("there is no `legend` element named or titled `{requested}`"),
                ));
            };
            let target_id = target.id;
            let element = drawing.bim_element(target_id).ok_or_else(|| {
                invalid(
                    "legendrefresh.table",
                    format!("legend entity {} has no BIM identity", target_id.0),
                )
            })?;
            if !element.psets.iter().any(|set| set.name == LEGEND_DATA_PSET) {
                return Err(invalid(
                    "legendrefresh.legacy",
                    format!(
                        "legend entity {} has no {LEGEND_DATA_PSET} entity record; it was \
                         created before LEGEND recorded its entities, so the rows to replace \
                         cannot be identified safely; recreate it with LEGEND",
                        target_id.0
                    ),
                ));
            }
            let old_name = match element.name.as_deref() {
                Some(name) if valid_stored_label(name) => name.to_string(),
                _ => {
                    return Err(invalid(
                        "legendrefresh.table",
                        format!("legend entity {} has no valid name", target_id.0),
                    ))
                }
            };
            let title = match element.pset_text("Identity Data", "Title") {
                Some(title) if valid_stored_label(title) => title.to_string(),
                _ => {
                    return Err(invalid(
                        "legendrefresh.table",
                        format!("legend `{old_name}` has no valid Identity Data.Title"),
                    ))
                }
            };
            let origin_x = element.pset_real("Dimensions", "OriginX").ok_or_else(|| {
                invalid(
                    "legendrefresh.table",
                    format!("legend `{old_name}` has no Dimensions.OriginX"),
                )
            })?;
            let origin_y = element.pset_real("Dimensions", "OriginY").ok_or_else(|| {
                invalid(
                    "legendrefresh.table",
                    format!("legend `{old_name}` has no Dimensions.OriginY"),
                )
            })?;
            let origin = Point3 {
                x: origin_x,
                y: origin_y,
                z: 0.0,
            };
            require_point(origin, "legendrefresh.table", "the stored LEGEND origin")?;
            let old_entry_count = match element.pset_value("Dimensions", "EntryCount") {
                Some(BimValue::Integer(count)) if *count >= 0 => match usize::try_from(*count) {
                    Ok(count) => count,
                    Err(_) => {
                        return Err(invalid(
                            "legendrefresh.table",
                            format!(
                                "legend `{old_name}` Dimensions.EntryCount does not fit this \
                                 platform's count"
                            ),
                        ))
                    }
                },
                _ => {
                    return Err(invalid(
                        "legendrefresh.table",
                        format!("legend `{old_name}` has no non-negative Dimensions.EntryCount"),
                    ))
                }
            };
            let old_ids = match parse_legend_entity_record(element) {
                Ok(Some(ids)) => ids,
                Ok(None) => {
                    return Err(invalid(
                        "legendrefresh.legacy",
                        format!(
                            "legend `{old_name}` has no {LEGEND_DATA_PSET} entity record; \
                             recreate it with LEGEND"
                        ),
                    ))
                }
                Err(detail) => {
                    return Err(invalid(
                        "legendrefresh.table",
                        format!("legend `{old_name}` has an invalid entity record: {detail}"),
                    ))
                }
            };
            if old_ids.first() != Some(&target_id) {
                return Err(invalid(
                    "legendrefresh.table",
                    format!(
                        "legend `{old_name}` entity record does not start with its BIM \
                         identity entity {}",
                        target_id.0
                    ),
                ));
            }
            let expected_entities = old_entry_count
                .checked_mul(2)
                .and_then(|count| count.checked_add(1));
            if expected_entities != Some(old_ids.len()) {
                return Err(invalid(
                    "legendrefresh.table",
                    format!(
                        "legend `{old_name}` records {} entity(ies) but EntryCount \
                         {old_entry_count} implies {}",
                        old_ids.len(),
                        expected_entities
                            .map(|count| count.to_string())
                            .unwrap_or_else(|| "an unrepresentable count".to_string())
                    ),
                ));
            }
            let mut old_entities: Vec<DbEntity> = Vec::with_capacity(old_ids.len());
            for id in &old_ids {
                let Some(entity) = drawing.entity(*id) else {
                    return Err(invalid(
                        "legendrefresh.table",
                        format!(
                            "legend `{old_name}` entity record names missing entity {}",
                            id.0
                        ),
                    ));
                };
                old_entities.push(entity.clone());
            }
            let rows = legend_rows(drawing);
            if rows.is_empty() {
                return Err(invalid(
                    "legend.empty",
                    "the document has no loaded family type definition (BimDefinition::Type) \
                     to list",
                ));
            }
            (
                target_id,
                target.matched_by,
                target.candidates,
                old_name,
                title,
                origin,
                old_entry_count,
                element.clone(),
                old_ids,
                old_entities,
                rows,
            )
        };

        // Phase 2: build the new table and swap it in as one revision/undo step.
        let new_entry_count = rows.len();
        let mut candidate = self.drawing(command.document)?.clone();
        let built = build_legend_rows(&mut candidate, session, origin, &title, &old_name, &rows)?;
        let new_ids: Vec<EntityId> = built.entities.iter().map(|entity| entity.id).collect();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> =
            Vec::with_capacity(old_ids.len() + built.entities.len());
        for id in &old_ids {
            entity_changes.push((*id, None));
        }
        for entity in &built.entities {
            entity_changes.push((entity.id, Some(entity.clone())));
        }
        let bim_changes: Vec<(EntityId, Option<BimElement>)> = vec![
            (target_id, None),
            (built.entities[0].id, Some(built.element.clone())),
        ];
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            "legendrefresh",
            transaction,
            entity_changes,
            &bim_changes,
        )?;
        let mut patches: Vec<cad_history::DrawingPatch> =
            Vec::with_capacity(old_entities.len() + built.entities.len());
        for (id, entity) in old_ids.iter().zip(old_entities) {
            patches.push(drawing_patch(*id, Some(entity), None));
        }
        for entity in &built.entities {
            let stored = candidate
                .entity(entity.id)
                .cloned()
                .unwrap_or_else(|| entity.clone());
            patches.push(drawing_patch(entity.id, None, Some(stored)));
        }
        let bim_patches = vec![
            BimPatch {
                id: target_id,
                before: Some(old_element),
                after: None,
            },
            BimPatch {
                id: built.entities[0].id,
                before: None,
                after: Some(built.element.clone()),
            },
        ];
        self.publish_candidate_with_bim(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "legendrefresh".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            bim_patches,
        )?;
        let new_ids_text = new_ids
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mut message = format!(
            "LEGENDREFRESH: refreshed `{old_name}` titled `{title}` at ({}, {}): old entries \
             {old_entry_count} -> new entries {new_entry_count}; old entities {} -> new \
             entities {}; new entity ids [{}]; matched by {matched_by}",
            origin.x,
            origin.y,
            old_ids.len(),
            built.entities.len(),
            new_ids_text
        );
        if candidates > 1 {
            message.push_str(&format!(
                "; {candidates} candidates matched, selected lowest entity id {}",
                target_id.0
            ));
        }
        Ok(CommandOutcome {
            objects: new_ids.iter().map(|id| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: new_ids.first().map(|id| ObjectId(id.0)),
                code: "legendrefresh.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
