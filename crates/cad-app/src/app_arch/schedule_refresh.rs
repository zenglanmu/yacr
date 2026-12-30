//! `SCHEDULEREFRESH <name...>`: rebuild one static `SCHEDULE` table from the
//! current BIM category counts.
//!
//! `SCHEDULE` snapshots the document's BIM categories once and never updates;
//! this command replaces that snapshot with a fresh table in place. The target
//! is one existing `schedule` BIM element (category exactly `"schedule"`)
//! looked up by:
//!
//! 1. exact BIM element `name` (for example `Schedule 1`, which may contain
//!    spaces), and
//! 2. when no element name matches, exact `Identity Data` / `Title` pset text
//!    (a custom title such as `Room Summary`).
//!
//! When several elements match in the winning tier, the one with the **smallest
//! entity id** is refreshed and the `schedulerefresh.applied` diagnostic says
//! how many candidates matched; no other table is touched.
//!
//! # What is read
//!
//! * `Identity Data` / `Title` (the new table's title TEXT and `Title` value),
//! * `Dimensions` / `OriginX`, `OriginY` (the new table's top-left origin),
//! * `Dimensions` / `CategoryCount` (the old category count reported in the
//!   diagnostic),
//! * the BIM element `name` (preserved verbatim on the new table's identity:
//!   the refreshed table keeps `Schedule 1`, never `Schedule 2`),
//! * `Schedule Data` / `EntityCount` and `Entities` (`Entities 2`, ...), the
//!   list of entity ids recorded by `SCHEDULE` and used to remove the old rows.
//!
//! The old table must be a current-format table: the recorded ids must parse
//! as decimal `u128`s without duplicates, start with the target's own entity
//! id (the title TEXT carrying the BIM identity), count `9 + 3 * CategoryCount`
//! rows, and every recorded entity must still exist. A table without the
//! `Schedule Data` / `Entities` record (created before `SCHEDULE` recorded its
//! entities) is refused with `schedulerefresh.legacy`; a malformed or dangling
//! record is refused with `schedulerefresh.table`. Neither path guesses which
//! overlapping entities belonged to the table.
//!
//! # What is written
//!
//! Category counts are recomputed with the shared `schedule_object` grouping
//! rules (category trimmed and lowercased, ascending key order, blank/missing
//! categories skipped) **excluding the target table's own BIM identity**,
//! because that identity is being replaced: a table never counts itself, while
//! every other element with a non-blank category — including any other
//! `schedule` table — is counted exactly like `SCHEDULE` counts it. If no such
//! element remains, the command is refused with `schedule.empty` and writes
//! nothing.
//!
//! The new table uses the same layout as `SCHEDULE` at the old origin with the
//! old title, in one revision and one undo step:
//!
//! * every old recorded entity is deleted and its old BIM identity removed;
//! * new entities with fresh ids are allocated, counting the new rows, and the
//!   `schedule` BIM identity (same name, new `Title`/`Dimensions` and a new
//!   `Schedule Data` entity record) is attached to the new title TEXT;
//! * even when the old and new counts are identical the table is rebuilt (new
//!   ids, same content); only the refusal paths write nothing.
//!
//! One undo restores the old entities, the old BIM identity (name and psets)
//! and removes the new rows; redo restores the refreshed table. The outcome
//! objects are the new entity ids and the single `schedulerefresh.applied`
//! diagnostic reports the table name, title, old/new entity and category
//! counts, the new entity ids, and the match tier (plus the candidate count
//! when the lookup was ambiguous and the skipped unclassified count when it is
//! non-zero).
//!
//! # Refusals (all before any write)
//!
//! * `schedulerefresh.payload`: the command did not carry a
//!   `ScheduleRefreshInput`.
//! * `schedulerefresh.name`: the trimmed name is empty, longer than 64
//!   characters, or contains a control character (including C1 `0x7f..=0x9f`).
//! * `schedulerefresh.not_found`: no `schedule` element matches the name or
//!   title.
//! * `schedulerefresh.legacy`: the matched table has no recorded entity list.
//! * `schedulerefresh.table`: the matched table's stored origin/title/name/
//!   category count or entity record is malformed or names a missing entity.
//! * `schedule.empty`: after excluding the target table there is no BIM element
//!   with a non-blank category to count.

use super::schedule_object::{
    build_schedule_rows, schedule_groups, SCHEDULE_DATA_PSET, SCHEDULE_ENTITIES_CHUNK_PREFIX,
    SCHEDULE_ENTITIES_PROPERTY, SCHEDULE_ENTITY_COUNT_PROPERTY,
};
use super::*;
use cad_db::{BimElement, BimValue, DbEntity, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Point3};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Title/name length bound shared with `SCHEDULE` (`validate_name`).
const MAX_SCHEDULE_LABEL_CHARS: usize = 64;
/// Entity count of an empty table (title + grid + header, zero category rows).
const SCHEDULE_TABLE_ENTITY_BASE: usize = 9;
/// Entities added per category row (category TEXT + count TEXT + one rule).
const SCHEDULE_TABLE_ENTITY_STEP: usize = 3;

/// The result of the target lookup in the winning match tier.
struct RefreshTarget {
    id: EntityId,
    matched_by: &'static str,
    candidates: usize,
}

/// A malformed or absent `Schedule Data` entity record.
enum EntityRecordError {
    /// No `Schedule Data` pset or no `Entities` property: a pre-refresh table.
    Legacy,
    /// The record exists but cannot be trusted.
    Invalid(String),
}

/// Find the target `schedule` element by name, then by title.
///
/// The BIM element map is a `BTreeMap`, so iteration is ascending by entity id
/// and the first candidate in the winning tier is always the smallest id.
fn find_target(drawing: &DrawingDatabase, requested: &str) -> Option<RefreshTarget> {
    let schedules = || {
        drawing
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("schedule"))
    };
    let by_name: Vec<EntityId> = schedules()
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
    let by_title: Vec<EntityId> = schedules()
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
        && raw.chars().count() <= MAX_SCHEDULE_LABEL_CHARS
        && !raw.chars().any(char::is_control)
}

/// Parse the `Schedule Data` entity record of one schedule BIM element.
///
/// `Ok(None)` means the record is absent (legacy); `Err` carries the reason the
/// present record is malformed. The ids are returned in recorded (insertion)
/// order.
fn parse_entity_record(element: &BimElement) -> Result<Option<Vec<EntityId>>, String> {
    let Some(data) = element
        .psets
        .iter()
        .find(|set| set.name == SCHEDULE_DATA_PSET)
    else {
        return Ok(None);
    };
    let Some(entities_property) = data
        .properties
        .iter()
        .find(|property| property.name == SCHEDULE_ENTITIES_PROPERTY)
    else {
        return Err(format!(
            "{SCHEDULE_DATA_PSET} has no {SCHEDULE_ENTITIES_PROPERTY} property"
        ));
    };
    let entity_count = match data
        .properties
        .iter()
        .find(|property| property.name == SCHEDULE_ENTITY_COUNT_PROPERTY)
        .map(|property| &property.value)
    {
        Some(BimValue::Integer(count)) if *count >= 0 => match usize::try_from(*count) {
            Ok(count) => count,
            Err(_) => {
                return Err(format!(
                    "{SCHEDULE_DATA_PSET}.{SCHEDULE_ENTITY_COUNT_PROPERTY} does not fit this \
                     platform's entity count"
                ))
            }
        },
        Some(_) => {
            return Err(format!(
            "{SCHEDULE_DATA_PSET}.{SCHEDULE_ENTITY_COUNT_PROPERTY} is not a non-negative integer"
        ))
        }
        None => {
            return Err(format!(
                "{SCHEDULE_DATA_PSET} has no {SCHEDULE_ENTITY_COUNT_PROPERTY} property"
            ))
        }
    };
    let mut chunks: Vec<&str> = Vec::new();
    match &entities_property.value {
        BimValue::Text(text) => chunks.push(text.as_str()),
        _ => {
            return Err(format!(
                "{SCHEDULE_DATA_PSET}.{SCHEDULE_ENTITIES_PROPERTY} is not text"
            ))
        }
    }
    let mut index = 2usize;
    loop {
        let name = format!("{SCHEDULE_ENTITIES_CHUNK_PREFIX}{index}");
        match data
            .properties
            .iter()
            .find(|property| property.name == name)
        {
            Some(property) => match &property.value {
                BimValue::Text(text) => {
                    chunks.push(text.as_str());
                    index += 1;
                }
                _ => return Err(format!("{SCHEDULE_DATA_PSET}.{name} is not text")),
            },
            None => break,
        }
    }
    let entity_named = data
        .properties
        .iter()
        .filter(|property| {
            property.name == SCHEDULE_ENTITIES_PROPERTY
                || property.name.starts_with(SCHEDULE_ENTITIES_CHUNK_PREFIX)
        })
        .count();
    if entity_named != chunks.len() {
        return Err(format!(
            "{SCHEDULE_DATA_PSET} entity chunks are not contiguous from \
             {SCHEDULE_ENTITIES_PROPERTY}"
        ));
    }
    let mut ids: Vec<EntityId> = Vec::new();
    for chunk in chunks {
        if chunk.is_empty() {
            return Err(format!(
                "{SCHEDULE_DATA_PSET}.{SCHEDULE_ENTITIES_PROPERTY} has an empty chunk"
            ));
        }
        for part in chunk.split(',') {
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(format!(
                    "{SCHEDULE_DATA_PSET} entity token {part:?} is not a decimal entity id"
                ));
            }
            let raw = part.parse::<u128>().map_err(|_| {
                format!("{SCHEDULE_DATA_PSET} entity token {part:?} does not fit an entity id")
            })?;
            ids.push(EntityId(raw));
        }
    }
    if ids.len() != entity_count {
        return Err(format!(
            "{SCHEDULE_DATA_PSET}.{SCHEDULE_ENTITY_COUNT_PROPERTY} is {entity_count} but \
             {} id(s) are recorded",
            ids.len()
        ));
    }
    if ids.is_empty() {
        return Err(format!("{SCHEDULE_DATA_PSET} records no entity ids"));
    }
    let mut seen: BTreeSet<u128> = BTreeSet::new();
    for id in &ids {
        if !seen.insert(id.0) {
            return Err(format!(
                "{SCHEDULE_DATA_PSET} lists entity {} more than once",
                id.0
            ));
        }
    }
    Ok(Some(ids))
}

impl Application {
    /// `SCHEDULEREFRESH <name...>`: rebuild one static schedule table in place.
    pub(crate) fn schedule_refresh(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ScheduleRefresh(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "schedulerefresh.payload",
                    "SCHEDULEREFRESH takes <name>",
                ))
            }
        };
        let requested = validate_name("schedulerefresh.name", &input.name)?;

        // Phase 1: read-only lookup, validation and category counting.
        let (
            target_id,
            matched_by,
            candidates,
            old_name,
            title,
            origin,
            old_category_count,
            old_element,
            old_ids,
            old_entities,
            groups,
            skipped,
        ) = {
            let drawing = self.drawing(command.document)?;
            let Some(target) = find_target(drawing, &requested) else {
                return Err(invalid(
                    "schedulerefresh.not_found",
                    format!("there is no `schedule` element named or titled `{requested}`"),
                ));
            };
            let target_id = target.id;
            let element = drawing.bim_element(target_id).ok_or_else(|| {
                invalid(
                    "schedulerefresh.table",
                    format!("schedule entity {} has no BIM identity", target_id.0),
                )
            })?;
            let old_name = match element.name.as_deref() {
                Some(name) if valid_stored_label(name) => name.to_string(),
                _ => {
                    return Err(invalid(
                        "schedulerefresh.table",
                        format!("schedule entity {} has no valid name", target_id.0),
                    ))
                }
            };
            let title = match element.pset_text("Identity Data", "Title") {
                Some(title) if valid_stored_label(title) => title.to_string(),
                _ => {
                    return Err(invalid(
                        "schedulerefresh.table",
                        format!("schedule `{old_name}` has no valid Identity Data.Title"),
                    ))
                }
            };
            let origin_x = element.pset_real("Dimensions", "OriginX").ok_or_else(|| {
                invalid(
                    "schedulerefresh.table",
                    format!("schedule `{old_name}` has no Dimensions.OriginX"),
                )
            })?;
            let origin_y = element.pset_real("Dimensions", "OriginY").ok_or_else(|| {
                invalid(
                    "schedulerefresh.table",
                    format!("schedule `{old_name}` has no Dimensions.OriginY"),
                )
            })?;
            let origin = Point3 {
                x: origin_x,
                y: origin_y,
                z: 0.0,
            };
            require_point(
                origin,
                "schedulerefresh.table",
                "the stored SCHEDULE origin",
            )?;
            let old_category_count = match element.pset_value("Dimensions", "CategoryCount") {
                Some(BimValue::Integer(count)) if *count >= 0 => match usize::try_from(*count) {
                    Ok(count) => count,
                    Err(_) => {
                        return Err(invalid(
                            "schedulerefresh.table",
                            format!(
                                "schedule `{old_name}` Dimensions.CategoryCount does not fit \
                                 this platform's count"
                            ),
                        ))
                    }
                },
                _ => {
                    return Err(invalid(
                        "schedulerefresh.table",
                        format!(
                            "schedule `{old_name}` has no non-negative \
                             Dimensions.CategoryCount"
                        ),
                    ))
                }
            };
            let old_ids = match parse_entity_record(element) {
                Ok(Some(ids)) => ids,
                Ok(None) => {
                    return Err(invalid(
                        "schedulerefresh.legacy",
                        format!(
                            "schedule `{old_name}` has no {SCHEDULE_DATA_PSET} entity record; \
                             it was created before SCHEDULE recorded its entities, so the rows \
                             to replace cannot be identified safely; recreate it with SCHEDULE"
                        ),
                    ))
                }
                Err(detail) => {
                    return Err(invalid(
                        "schedulerefresh.table",
                        format!("schedule `{old_name}` has an invalid entity record: {detail}"),
                    ))
                }
            };
            if old_ids.first() != Some(&target_id) {
                return Err(invalid(
                    "schedulerefresh.table",
                    format!(
                        "schedule `{old_name}` entity record does not start with its BIM \
                         identity entity {}",
                        target_id.0
                    ),
                ));
            }
            let expected_entities = old_category_count
                .checked_mul(SCHEDULE_TABLE_ENTITY_STEP)
                .and_then(|count| count.checked_add(SCHEDULE_TABLE_ENTITY_BASE));
            if expected_entities != Some(old_ids.len()) {
                return Err(invalid(
                    "schedulerefresh.table",
                    format!(
                        "schedule `{old_name}` records {} entity(ies) but CategoryCount \
                         {old_category_count} implies {}",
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
                        "schedulerefresh.table",
                        format!(
                            "schedule `{old_name}` entity record names missing entity {}",
                            id.0
                        ),
                    ));
                };
                old_entities.push(entity.clone());
            }
            let (groups, skipped) = schedule_groups(drawing, Some(target_id));
            if groups.is_empty() {
                return Err(invalid(
                    "schedule.empty",
                    if skipped > 0 {
                        format!(
                            "the document has no other BIM element with a non-blank category; \
                             {skipped} element(s) have an empty category"
                        )
                    } else {
                        "the document has no other BIM element with a non-blank category"
                            .to_string()
                    },
                ));
            }
            (
                target_id,
                target.matched_by,
                target.candidates,
                old_name,
                title,
                origin,
                old_category_count,
                element.clone(),
                old_ids,
                old_entities,
                groups,
                skipped,
            )
        };

        // Phase 2: build the new table and swap it in as one revision/undo step.
        let category_count = groups.len();
        let mut candidate = self.drawing(command.document)?.clone();
        let built =
            build_schedule_rows(&mut candidate, session, origin, &title, &old_name, &groups)?;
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
            "schedulerefresh",
            transaction,
            entity_changes,
            &bim_changes,
        )?;
        let mut patches: Vec<cad_history::DrawingPatch> =
            Vec::with_capacity(old_entities.len() + built.entities.len());
        for (id, entity) in old_ids.iter().zip(old_entities.into_iter()) {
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
                label: "schedulerefresh".to_string(),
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
            "SCHEDULEREFRESH: refreshed `{old_name}` titled `{title}` at ({}, {}): old entities \
             {} -> new entities {}; old categories {} -> new categories {}; new entity ids \
             [{}]; matched by {matched_by}",
            origin.x,
            origin.y,
            old_ids.len(),
            built.entities.len(),
            old_category_count,
            category_count,
            new_ids_text
        );
        if candidates > 1 {
            message.push_str(&format!(
                "; {candidates} candidates matched, selected lowest entity id {}",
                target_id.0
            ));
        }
        if skipped > 0 {
            message.push_str(&format!("; {skipped} unclassified element(s) skipped"));
        }
        Ok(CommandOutcome {
            objects: new_ids.iter().map(|id| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: new_ids.first().map(|id| ObjectId(id.0)),
                code: "schedulerefresh.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
