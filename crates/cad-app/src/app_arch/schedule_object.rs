//! `SCHEDULE`: a static, independent model-space element schedule.
//!
//! `SCHEDULE <x> <y> [title]` builds one static schedule table on the
//! model-space `z = 0` plane at the requested origin `(x, y)`, which is the
//! table's **top-left** corner. It is not a paper-space `BIMTABLE`, is not
//! attached to a sheet or viewport, and is not a live associative object: the
//! rows are counted once when the command runs and never update when BIM
//! elements are added, changed or removed afterwards.
//!
//! # Rows
//!
//! * The command reads the current document's `drawing.bim_elements()` and
//!   counts each element by its `category`.
//! * Categories are matched **case-insensitively** (`to_lowercase()`) and
//!   grouped by that key. The displayed name is the canonical **lowercase**
//!   key, so `"Wall"`, `"wall"` and `"WALL"` all collapse into the one row
//!   `wall`. Rows are ordered ascending by that lowercase key (a `BTreeMap`
//!   key), which is fully deterministic regardless of insertion order.
//! * A BIM element whose category is missing (`None`) or blank after trimming
//!   is **skipped** and counted in the `skipped` diagnostic count. It never
//!   appears as an `unclassified` row and never invents a category.
//! * The Count cell is formatted as the plain decimal integer `N`
//!   (deterministic text; no unit suffix).
//! * If no BIM element carries a non-blank category, the command is refused
//!   with `schedule.empty` and writes nothing (no empty table is created).
//!
//! # Table layout
//!
//! The table has a title band, a header row (`Category` / `Count`) and one row
//! per category. Origin `(x, y)` is the top-left corner; y decreases down the
//! table. All z coordinates are `0`.
//!
//! | band | vertical extent |
//! | --- | --- |
//! | title TEXT | baseline at `y - 0.8`, height 0.8 (top at `y`) |
//! | title band | `y` down to `y - 1.5` |
//! | header row | height 1.2; baseline at row top - 0.9 |
//! | each category row | height 1.2; baseline at row top - 0.9 |
//!
//! Column widths are 8.0 (Category) and 4.0 (Count); the Count column text and
//! the separator start at `x + 8.0`, and the table is 12.0 wide. The grid is
//! drawn with `Line` entities: horizontal lines at the table top, at the
//! bottom of the title band, at the bottom of the header and at the bottom of
//! every category row (`n + 3` lines), plus three vertical lines (left edge,
//! column separator, right edge) from the top to the table bottom. The table
//! height is `1.5 + 1.2 * (n + 1)` where `n` is the number of category rows.
//!
//! Entities are inserted in this deterministic order: the title `Text`, the
//! horizontal lines (top to bottom), the three vertical lines (left to right),
//! the two header `Text`s (`Category`, `Count`), then for each category row
//! the category `Text` followed by the count `Text`. All rows are ordinary
//! `Text`/`Line` entities (no modeler, no GPU geometry) and use the same
//! model-space / active-layer / ascending `draw_order` insertion as
//! `COLORFILLLEGEND` (`insert_with_bim`: one transaction, one undo step).
//!
//! # BIM identity
//!
//! One `schedule` BIM element is attached to the **first** inserted entity (the
//! title `Text`); all other table entities carry no BIM identity. The element
//! name is `auto_name(drawing, "schedule", "Schedule")` (`Schedule 1`,
//! `Schedule 2`, ...), independent of the title. Its psets are:
//!
//! * `Identity Data`: `Category = "schedule"`, `Name = <auto name>`,
//!   `Title = <effective title>`.
//! * `Dimensions`: `OriginX`, `OriginY` (reals), `RowCount` (integer: title row
//!   plus header row plus category rows = `n + 2`), `CategoryCount`
//!   (integer: `n`), `TableWidth`, `TableHeight` (reals).
//! * `Schedule Data`: `EntityCount` (integer: the number of table entities) and
//!   `Entities` (text: the table's entity ids as comma-separated ascending
//!   unsigned decimals in insertion order, so the first id is the title row
//!   that carries this BIM identity). When the joined id text would exceed the
//!   4 KiB BIM string budget it spills into `Entities 2`, `Entities 3`, ...
//!   chunks split at id boundaries; `SCHEDULEREFRESH` reads this record to
//!   replace the table's old entities instead of leaving orphans behind.
//!
//! The effective title is the trimmed explicit title when one is supplied, or
//! the default title `Schedule` when `title` is absent.
//!
//! # Refusals (all before any write: zero revision, zero undo, zero entities)
//!
//! * `schedule.payload`: the command did not carry a `ScheduleInput`.
//! * `schedule.origin`: `x`/`y` non-finite or outside the architecture extent
//!   `±1_000_000` (the table always lies on `z = 0`).
//! * `schedule.title`: an explicit title is blank after trimming, longer than
//!   64 characters, or contains a control character. An explicit blank title is
//!   refused rather than treated as the default.
//! * `schedule.empty`: the document has no BIM element with a non-blank
//!   category.
//!
//! On success the outcome carries a single `schedule.created` diagnostic with
//! the element name, title, category count, row count, origin and skipped
//! count.

use super::*;
use cad_db::{BimElement, BimProperty, DbEntity, DbObject, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Revision, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Default title when `SCHEDULE` is called without one.
const SCHEDULE_DEFAULT_TITLE: &str = "Schedule";
/// Title TEXT height (drawing units).
const SCHEDULE_TITLE_HEIGHT: f64 = 0.8;
/// Header/data row TEXT height (drawing units).
const SCHEDULE_ROW_TEXT_HEIGHT: f64 = 0.6;
/// Vertical offset from the table top to the title TEXT baseline.
const SCHEDULE_TITLE_BASELINE_OFFSET: f64 = 0.8;
/// Height of the title band (drawing units).
const SCHEDULE_TITLE_BAND: f64 = 1.5;
/// Height of one header/data row (drawing units).
const SCHEDULE_ROW_HEIGHT: f64 = 1.2;
/// Vertical offset from a row top to its TEXT baseline (drawing units).
const SCHEDULE_ROW_BASELINE_OFFSET: f64 = 0.9;
/// Width of the Category column (drawing units).
const SCHEDULE_CATEGORY_COL_WIDTH: f64 = 8.0;
/// Width of the Count column (drawing units).
const SCHEDULE_COUNT_COL_WIDTH: f64 = 4.0;
/// Total table width (drawing units).
const SCHEDULE_TABLE_WIDTH: f64 = SCHEDULE_CATEGORY_COL_WIDTH + SCHEDULE_COUNT_COL_WIDTH;
/// Pset recording the table's entity ids for `SCHEDULEREFRESH`.
pub(crate) const SCHEDULE_DATA_PSET: &str = "Schedule Data";
/// First (and usually only) property holding the comma-separated entity ids.
pub(crate) const SCHEDULE_ENTITIES_PROPERTY: &str = "Entities";
/// Property holding the number of recorded entity ids.
pub(crate) const SCHEDULE_ENTITY_COUNT_PROPERTY: &str = "EntityCount";
/// Prefix of the overflow id chunk properties (`Entities 2`, `Entities 3`, ...).
pub(crate) const SCHEDULE_ENTITIES_CHUNK_PREFIX: &str = "Entities ";

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

/// A horizontal table rule from `x` to `x + width` at height `y`.
fn horizontal_rule(x: f64, y: f64) -> ArchitectureEntry {
    ArchitectureEntry::new(SemanticGeometry::Line {
        start: Point3 { x, y, z: 0.0 },
        end: Point3 {
            x: x + SCHEDULE_TABLE_WIDTH,
            y,
            z: 0.0,
        },
    })
}

/// A vertical table rule from `top` down to `bottom` at `x`.
fn vertical_rule(x: f64, top: f64, bottom: f64) -> ArchitectureEntry {
    ArchitectureEntry::new(SemanticGeometry::Line {
        start: Point3 { x, y: top, z: 0.0 },
        end: Point3 {
            x,
            y: bottom,
            z: 0.0,
        },
    })
}

/// The explicit title, validated and trimmed, or `None` when absent.
fn schedule_title(title: Option<&str>) -> CadResult<Option<String>> {
    let Some(raw) = title else {
        return Ok(None);
    };
    if raw.chars().any(char::is_control) {
        return Err(invalid(
            "schedule.title",
            format!("{raw:?} must not contain control characters"),
        ));
    }
    let trimmed = validate_name("schedule.title", raw)?;
    Ok(Some(trimmed))
}

/// Count the document's non-blank BIM categories like `SCHEDULE` does.
///
/// Categories are trimmed, lowercased and grouped in ascending key order; a
/// `None` or blank category is skipped and counted. `exclude` removes one BIM
/// element from the count: `SCHEDULEREFRESH` passes the table's own identity so
/// the table being replaced does not count itself.
pub(crate) fn schedule_groups(
    drawing: &DrawingDatabase,
    exclude: Option<EntityId>,
) -> (BTreeMap<String, usize>, usize) {
    let mut groups: BTreeMap<String, usize> = BTreeMap::new();
    let mut skipped = 0usize;
    for (id, element) in drawing.bim_elements() {
        if Some(*id) == exclude {
            continue;
        }
        let Some(category) = element
            .category
            .as_deref()
            .map(str::trim)
            .filter(|category| !category.is_empty())
        else {
            skipped += 1;
            continue;
        };
        let key = category.to_lowercase();
        *groups.entry(key).or_insert(0) += 1;
    }
    (groups, skipped)
}

/// The `Schedule Data` properties recording every table entity id.
///
/// `EntityCount` carries the count; `Entities` carries the comma-separated
/// unsigned decimals in insertion order. When the joined list would exceed the
/// BIM string budget, further chunks named `Entities 2`, `Entities 3`, ... are
/// added at id boundaries (never splitting an id), so no single text property
/// is over budget.
fn schedule_entity_properties(entity_ids: &[EntityId]) -> Vec<BimProperty> {
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    for id in entity_ids {
        let token = id.0.to_string();
        if !current.is_empty() && current.len() + 1 + token.len() > cad_db::BIM_MAX_STRING_BYTES {
            chunks.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(',');
        }
        current.push_str(&token);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    let mut properties = vec![integer_property(
        SCHEDULE_ENTITY_COUNT_PROPERTY,
        entity_ids.len() as i64,
    )];
    for (index, chunk) in chunks.into_iter().enumerate() {
        let chunk_index = index + 1;
        let name = if index == 0 {
            SCHEDULE_ENTITIES_PROPERTY.to_string()
        } else {
            format!("{SCHEDULE_ENTITIES_CHUNK_PREFIX}{chunk_index}")
        };
        properties.push(text_property(&name, chunk));
    }
    properties
}

/// The deterministic table rows for `origin`, `title` and category `groups`.
///
/// The first entry is the title TEXT, which carries the BIM identity once the
/// caller has allocated the entity ids and attached the element.
pub(crate) fn schedule_table_entries(
    origin: Point3,
    title: &str,
    groups: &BTreeMap<String, usize>,
) -> Vec<ArchitectureEntry> {
    let category_count = groups.len();
    let header_top = origin.y - SCHEDULE_TITLE_BAND;
    let table_bottom = header_top - SCHEDULE_ROW_HEIGHT * (category_count as f64 + 1.0);
    let count_x = origin.x + SCHEDULE_CATEGORY_COL_WIDTH;
    let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(9 + 3 * category_count);
    // 1. Title TEXT (carries the schedule's BIM identity below).
    entries.push(text_entry(
        Point3 {
            x: origin.x,
            y: origin.y - SCHEDULE_TITLE_BASELINE_OFFSET,
            z: 0.0,
        },
        title.to_string(),
        SCHEDULE_TITLE_HEIGHT,
    ));
    // 2. Horizontal rules: table top, title band bottom, then one at the
    //    bottom of the header row and of every category row.
    entries.push(horizontal_rule(origin.x, origin.y));
    entries.push(horizontal_rule(origin.x, header_top));
    for index in 1..=category_count + 1 {
        let y = header_top - SCHEDULE_ROW_HEIGHT * index as f64;
        entries.push(horizontal_rule(origin.x, y));
    }
    // 3. Vertical rules: left edge, column separator, right edge.
    entries.push(vertical_rule(origin.x, origin.y, table_bottom));
    entries.push(vertical_rule(count_x, origin.y, table_bottom));
    entries.push(vertical_rule(
        origin.x + SCHEDULE_TABLE_WIDTH,
        origin.y,
        table_bottom,
    ));
    // 4. Header row texts.
    let header_baseline = header_top - SCHEDULE_ROW_BASELINE_OFFSET;
    entries.push(text_entry(
        Point3 {
            x: origin.x,
            y: header_baseline,
            z: 0.0,
        },
        "Category".to_string(),
        SCHEDULE_ROW_TEXT_HEIGHT,
    ));
    entries.push(text_entry(
        Point3 {
            x: count_x,
            y: header_baseline,
            z: 0.0,
        },
        "Count".to_string(),
        SCHEDULE_ROW_TEXT_HEIGHT,
    ));
    // 5. One row per category, in ascending lowercase-key order.
    for (index, (category, count)) in groups.iter().enumerate() {
        let row_top = header_top - SCHEDULE_ROW_HEIGHT * (index as f64 + 1.0);
        let baseline = row_top - SCHEDULE_ROW_BASELINE_OFFSET;
        entries.push(text_entry(
            Point3 {
                x: origin.x,
                y: baseline,
                z: 0.0,
            },
            category.clone(),
            SCHEDULE_ROW_TEXT_HEIGHT,
        ));
        entries.push(text_entry(
            Point3 {
                x: count_x,
                y: baseline,
                z: 0.0,
            },
            count.to_string(),
            SCHEDULE_ROW_TEXT_HEIGHT,
        ));
    }
    entries
}

/// The `schedule` BIM identity for a table of `groups` with `entity_ids`.
pub(crate) fn schedule_element(
    name: &str,
    origin: Point3,
    title: &str,
    groups: &BTreeMap<String, usize>,
    entity_ids: &[EntityId],
) -> BimElement {
    let category_count = groups.len();
    let row_count = category_count + 2;
    let table_height = SCHEDULE_TITLE_BAND + SCHEDULE_ROW_HEIGHT * (category_count as f64 + 1.0);
    let psets = vec![
        pset(
            "Identity Data",
            vec![
                text_property("Category", "schedule"),
                text_property("Name", name),
                text_property("Title", title),
            ],
        ),
        pset(
            "Dimensions",
            vec![
                real_property("OriginX", origin.x),
                real_property("OriginY", origin.y),
                integer_property("RowCount", row_count as i64),
                integer_property("CategoryCount", category_count as i64),
                real_property("TableWidth", SCHEDULE_TABLE_WIDTH),
                real_property("TableHeight", table_height),
            ],
        ),
        pset(SCHEDULE_DATA_PSET, schedule_entity_properties(entity_ids)),
    ];
    native_element("schedule", name, psets)
}

/// One freshly built table on a candidate database: the new entity rows and
/// the BIM identity (attached to the first row by the caller's batch).
pub(crate) struct BuiltSchedule {
    pub(crate) entities: Vec<DbEntity>,
    pub(crate) element: BimElement,
    pub(crate) category_count: usize,
    pub(crate) row_count: usize,
}

/// Allocate the table's entity ids and build its rows and BIM identity.
///
/// The ids are allocated before the psets are built because `Schedule Data`
/// records every id. The entity rows are Model-space rows on the session's
/// active layer, with consecutive `draw_order` values after the current model
/// maximum, exactly like the shared `insert_with_bim` create path.
pub(crate) fn build_schedule_rows(
    candidate: &mut DrawingDatabase,
    session: &SessionState,
    origin: Point3,
    title: &str,
    name: &str,
    groups: &BTreeMap<String, usize>,
) -> CadResult<BuiltSchedule> {
    let layer = session.active_layer;
    if candidate.layer(layer).is_none() {
        return Err(invalid(
            "arch.layer_missing",
            format!("the active layer {} does not exist", layer.0),
        ));
    }
    let base_order = candidate
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .map(|entity| entity.draw_order)
        .max()
        .map(|order| order.saturating_add(1))
        .unwrap_or(0);
    let entries = schedule_table_entries(origin, title, groups);
    let mut entity_ids: Vec<EntityId> = Vec::with_capacity(entries.len());
    for _ in 0..entries.len() {
        entity_ids.push(candidate.allocate_entity_id());
    }
    let element = schedule_element(name, origin, title, groups, &entity_ids);
    let entities: Vec<DbEntity> = entries
        .into_iter()
        .zip(entity_ids)
        .enumerate()
        .map(|(index, (entry, id))| {
            let type_key = entry
                .type_key
                .map(str::to_string)
                .unwrap_or_else(|| crate::app_drawing::class_name(&entry.geometry).to_string());
            DbEntity {
                object: DbObject {
                    id: ObjectId(id.0),
                    type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer,
                space: SpaceId::Model,
                geometry: entry.geometry,
                draw_order: base_order + index as i64,
            }
        })
        .collect();
    Ok(BuiltSchedule {
        entities,
        element,
        category_count: groups.len(),
        row_count: groups.len() + 2,
    })
}

impl Application {
    /// `SCHEDULE <x> <y> [title]`.
    pub(crate) fn build_schedule(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Schedule(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "schedule.payload",
                    "SCHEDULE takes <x> <y> [title]",
                ))
            }
        };
        let origin = Point3 {
            x: input.x,
            y: input.y,
            z: 0.0,
        };
        require_point(origin, "schedule.origin", "SCHEDULE origin")?;
        let explicit_title = schedule_title(input.title.as_deref())?;
        let title = explicit_title.unwrap_or_else(|| SCHEDULE_DEFAULT_TITLE.to_string());
        let (groups, skipped, el_name) = {
            let drawing = self.drawing(command.document)?;
            let (groups, skipped) = schedule_groups(drawing, None);
            let el_name = auto_name(drawing, "schedule", "Schedule");
            (groups, skipped, el_name)
        };
        if groups.is_empty() {
            return Err(invalid(
                "schedule.empty",
                if skipped > 0 {
                    format!(
                        "the document has no BIM element with a non-blank category; \
                         {skipped} element(s) have an empty category"
                    )
                } else {
                    "the document has no BIM element".to_string()
                },
            ));
        }
        let mut candidate = self.drawing(command.document)?.clone();
        let built =
            build_schedule_rows(&mut candidate, session, origin, &title, &el_name, &groups)?;
        let category_count = built.category_count;
        let row_count = built.row_count;
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = built
            .entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let bim_changes: Vec<(EntityId, Option<BimElement>)> =
            vec![(built.entities[0].id, Some(built.element.clone()))];
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            "schedule",
            transaction,
            entity_changes,
            &bim_changes,
        )?;
        let patches: Vec<cad_history::DrawingPatch> = built
            .entities
            .iter()
            .map(|entity| {
                let stored = candidate
                    .entity(entity.id)
                    .cloned()
                    .unwrap_or_else(|| entity.clone());
                drawing_patch(entity.id, None, Some(stored))
            })
            .collect();
        let bim_patches = vec![BimPatch {
            id: built.entities[0].id,
            before: None,
            after: Some(built.element.clone()),
        }];
        self.publish_candidate_with_bim(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "schedule".to_string(),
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
        Ok(CommandOutcome {
            objects: built
                .entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: built.entities.first().map(|entity| ObjectId(entity.id.0)),
                code: "schedule.created".into(),
                message: format!(
                    "SCHEDULE: created `{el_name}` titled `{title}` with {category_count} \
                     category(ies), {row_count} row(s) at ({}, {}), {skipped} unclassified \
                     element(s) skipped",
                    origin.x, origin.y
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
