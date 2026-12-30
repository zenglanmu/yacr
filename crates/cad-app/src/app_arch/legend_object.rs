//! `LEGEND`: static family/type legend table on the model-space `z = 0` plane.
//!
//! `LEGEND <x> <y> [title]` builds one static legend table whose top-left
//! corner is `(x, y, 0)`. Every `BimDefinition::Type` row currently loaded in
//! the document's shared definition table (`tables/bim-definitions.json`, fed
//! by `LOADFAMILY` and the importers) contributes one row: a coloured swatch
//! quad (a `Mesh` with one explicit colour per vertex) and one label TEXT
//! formatted `"<family>: <type>"`. Non-`Type` definition rows (levels,
//! materials) are skipped.
//!
//! * Family display name: the first `Name` property of the type row's first
//!   `Family` pset, when its value is `BimValue::Text`; the text is trimmed. A
//!   missing `Family` pset, a missing `Name`, a non-text value or blank text
//!   falls back to the literal `"Family"`. No other pset or property is
//!   searched. The type display name is the definition `name`, trimmed; an
//!   empty name (not representable through the validated table, but possible
//!   on an unchecked row) falls back to the literal `"Type"`.
//! * Rows are ordered by `(family.to_lowercase(), type_name.to_lowercase(),
//!   id)` on the display names. The case-insensitive comparison can tie for
//!   families/types differing only in case; the composite definition id breaks
//!   those ties deterministically.
//! * Layout (drawing units, all `z = 0`; `origin` is the table's top-left
//!   corner): the title TEXT has its bottom-left baseline at `(x, y - 0.8)`
//!   with height `0.8`, so it occupies `y - 0.8 .. y`. Row `i` swatch top is
//!   `y - 1.5 * (i + 1)`: a `0.9 x 0.9` square from `x` to `x + 0.9`. Its
//!   label TEXT is left-aligned at `x + 1.2` with baseline
//!   `top - 0.75` and height `0.6`, vertically centred on the swatch. No header
//!   or divider LINE is written: the table is the title TEXT plus one swatch
//!   and one label per row. The constants (`0.8`, `1.5`, `0.9`, `1.2`, `0.6`)
//!   are declared below.
//! * Every legend carries a title. An absent title (`None` payload title, or
//!   `LEGEND <x> <y>` with no trailing text) defaults to the literal
//!   `"Legend"`, which is rendered as the title TEXT and recorded in
//!   `Identity Data` / `Title`. An explicit title is trimmed and must be
//!   1..=64 characters with no control characters; an explicit blank title is
//!   refused with `legend.title` (never silently replaced by the default).
//! * The swatch colour is the fixed eight-colour palette below, cycled by
//!   sorted row index (`index % 8`). No document colour scheme, material or
//!   layer colour is consulted.
//! * All rows belong to one BIM element of category `legend`, named by
//!   `auto_name(drawing, "legend", "Legend")` — never the title. Its identity
//!   is attached to the first new entity (the title TEXT); every other new
//!   entity carries no BIM block. Psets: `Dimensions` = `OriginX`, `OriginY`,
//!   `EntryCount`; `Identity Data` = `Category = "legend"`, `Name`, `Title`;
//!   `Legend Data` = `EntityCount` (integer) and `Entities` (text: the table's
//!   entity ids as comma-separated unsigned decimals in insertion order, so
//!   the first id is the title TEXT that carries this identity). When the
//!   joined id text would exceed the 4 KiB BIM string budget it spills into
//!   `Entities 2`, `Entities 3`, ... chunks split at id boundaries (never
//!   splitting an id), exactly like `SCHEDULE`'s `Schedule Data`;
//!   `LEGENDREFRESH` reads this record to replace the table's old entities
//!   instead of leaving orphans behind.
//! * The legend is static: it snapshots the definition table at creation time.
//!   Later `LOADFAMILY` or definition edits do not update, add or remove rows;
//!   `LEGENDREFRESH <name...>` rebuilds the table explicitly in place.
//! * New entities are Model-space rows on the session's active layer with
//!   consecutive `draw_order` values after the current maximum. Geometry is
//!   `Mesh` + `Text` only, so no solid modeler is consulted on success or
//!   refusal (it works on carriers without a modeler, and every refusal leaves
//!   the modeler untouched).
//!
//! Refusals (all before any write: zero revision change, zero undo step, zero
//! new entities, zero BIM rows, zero modeler calls):
//! `legend.payload` (the command did not carry a `LegendInput`), `legend.origin`
//! (non-finite or outside the architecture extent `±1000000`; the payload has
//! no z field and the table is always on `z = 0`), `legend.title` (an explicit
//! title that is blank after trimming, longer than 64 characters, or contains a
//! control character), `legend.empty` (the definition table holds no
//! `BimDefinition::Type` row).

use super::*;
use cad_db::{
    BimDefinition, BimElement, BimProperty, BimPropertySet, BimValue, DbEntity, DbObject,
    DrawingDatabase,
};
use cad_domain::{EntityId, ObjectId, Point3, Revision, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Effective title used when the command carries no title.
const LEGEND_DEFAULT_TITLE: &str = "Legend";
/// Title TEXT height (drawing units).
const LEGEND_TITLE_HEIGHT: f64 = 0.8;
/// Row label TEXT height (drawing units).
const LEGEND_ROW_TEXT_HEIGHT: f64 = 0.6;
/// Vertical distance between two legend rows (drawing units).
const LEGEND_ROW_HEIGHT: f64 = 1.5;
/// Side length of one square colour swatch (drawing units).
const LEGEND_SWATCH_SIZE: f64 = 0.9;
/// Horizontal gap between a swatch and its label (drawing units).
const LEGEND_SWATCH_GAP: f64 = 0.3;
/// Fixed eight-colour palette, cycled by sorted row index.
const LEGEND_PALETTE: [[u8; 3]; 8] = [
    [255, 99, 71],
    [60, 179, 113],
    [65, 105, 225],
    [255, 215, 0],
    [138, 43, 226],
    [0, 206, 209],
    [255, 140, 0],
    [112, 128, 144],
];
/// Pset recording the table's entity ids for `LEGENDREFRESH`.
pub(crate) const LEGEND_DATA_PSET: &str = "Legend Data";
/// First (and usually only) property holding the comma-separated entity ids.
pub(crate) const LEGEND_ENTITIES_PROPERTY: &str = "Entities";
/// Property holding the number of recorded entity ids.
pub(crate) const LEGEND_ENTITY_COUNT_PROPERTY: &str = "EntityCount";
/// Prefix of the overflow id chunk properties (`Entities 2`, `Entities 3`, ...).
pub(crate) const LEGEND_ENTITIES_CHUNK_PREFIX: &str = "Entities ";

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

/// The family display name of one `Type` definition row.
///
/// Only the first `Family` pset's first `Name` property is read, and only when
/// it is text; anything else falls back to the literal `"Family"`. Other psets
/// (`Identity Data`, type parameters, ...) are never consulted.
fn family_display_name(psets: &[BimPropertySet]) -> String {
    psets
        .iter()
        .find(|set| set.name == "Family")
        .and_then(|set| {
            set.properties
                .iter()
                .find(|property| property.name == "Name")
        })
        .and_then(|property| match &property.value {
            BimValue::Text(text) => {
                let trimmed = text.trim();
                (!trimmed.is_empty()).then(|| trimmed.to_string())
            }
            _ => None,
        })
        .unwrap_or_else(|| "Family".to_string())
}

/// The type display name of one `Type` definition row (trimmed definition name).
fn type_display_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        "Type".to_string()
    } else {
        trimmed.to_string()
    }
}

/// One legend entry: a loaded `BimDefinition::Type` row.
pub(crate) struct LegendRow {
    id: String,
    family: String,
    type_name: String,
}

impl LegendRow {
    /// The single deterministic label TEXT of this row.
    fn label(&self) -> String {
        format!("{}: {}", self.family, self.type_name)
    }
}

/// The current definition table's legend rows in legend display order.
///
/// Shared by `LEGEND` (create) and `LEGENDREFRESH` (rebuild): only
/// `BimDefinition::Type` rows are listed, in ascending
/// `(family.to_lowercase(), type_name.to_lowercase(), id)` order.
pub(crate) fn legend_rows(drawing: &DrawingDatabase) -> Vec<LegendRow> {
    let mut rows: Vec<LegendRow> = Vec::new();
    for definition in drawing.bim_definitions().iter() {
        let BimDefinition::Type {
            id, name, psets, ..
        } = definition
        else {
            continue;
        };
        rows.push(LegendRow {
            id: id.clone(),
            family: family_display_name(psets),
            type_name: type_display_name(name),
        });
    }
    rows.sort_by(|a, b| {
        a.family
            .to_lowercase()
            .cmp(&b.family.to_lowercase())
            .then(a.type_name.to_lowercase().cmp(&b.type_name.to_lowercase()))
            .then(a.id.cmp(&b.id))
    });
    rows
}

/// The `Legend Data` properties recording every table entity id.
///
/// `EntityCount` carries the count; `Entities` carries the comma-separated
/// unsigned decimals in insertion order. When the joined list would exceed the
/// BIM string budget, further chunks named `Entities 2`, `Entities 3`, ... are
/// added at id boundaries (never splitting an id), so no single text property
/// is over budget.
fn legend_entity_properties(entity_ids: &[EntityId]) -> Vec<BimProperty> {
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
        LEGEND_ENTITY_COUNT_PROPERTY,
        entity_ids.len() as i64,
    )];
    for (index, chunk) in chunks.into_iter().enumerate() {
        let chunk_index = index + 1;
        let name = if index == 0 {
            LEGEND_ENTITIES_PROPERTY.to_string()
        } else {
            format!("{LEGEND_ENTITIES_CHUNK_PREFIX}{chunk_index}")
        };
        properties.push(text_property(&name, chunk));
    }
    properties
}

/// The deterministic table entries for `origin`, `title` and sorted `rows`.
///
/// The first entry is the title TEXT, which carries the BIM identity once the
/// caller has allocated the entity ids and attached the element.
fn legend_table_entries(origin: Point3, title: &str, rows: &[LegendRow]) -> Vec<ArchitectureEntry> {
    let entry_count = rows.len();
    let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(1 + entry_count * 2);
    entries.push(text_entry(
        Point3 {
            x: origin.x,
            y: origin.y - LEGEND_TITLE_HEIGHT,
            z: 0.0,
        },
        title.to_string(),
        LEGEND_TITLE_HEIGHT,
    ));
    let label_x = origin.x + LEGEND_SWATCH_SIZE + LEGEND_SWATCH_GAP;
    for (index, row) in rows.iter().enumerate() {
        let top = origin.y - LEGEND_ROW_HEIGHT * (index as f64 + 1.0);
        let bottom = top - LEGEND_SWATCH_SIZE;
        let color = LEGEND_PALETTE[index % LEGEND_PALETTE.len()];
        let swatch = cad_domain::Mesh {
            vertices: vec![
                Point3 {
                    x: origin.x,
                    y: top,
                    z: 0.0,
                },
                Point3 {
                    x: origin.x + LEGEND_SWATCH_SIZE,
                    y: top,
                    z: 0.0,
                },
                Point3 {
                    x: origin.x + LEGEND_SWATCH_SIZE,
                    y: bottom,
                    z: 0.0,
                },
                Point3 {
                    x: origin.x,
                    y: bottom,
                    z: 0.0,
                },
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            colors: vec![color; 4],
            ..cad_domain::Mesh::default()
        };
        entries.push(ArchitectureEntry::typed(
            SemanticGeometry::Mesh(swatch),
            crate::app_drawing::MESH_TYPE_KEY,
        ));
        entries.push(text_entry(
            Point3 {
                x: label_x,
                y: top - LEGEND_ROW_HEIGHT * 0.5,
                z: 0.0,
            },
            row.label(),
            LEGEND_ROW_TEXT_HEIGHT,
        ));
    }
    entries
}

/// The `legend` BIM identity for a table of `entry_count` rows with
/// `entity_ids`.
fn legend_element(
    name: &str,
    origin: Point3,
    title: &str,
    entry_count: usize,
    entity_ids: &[EntityId],
) -> BimElement {
    let psets = vec![
        pset(
            "Dimensions",
            vec![
                real_property("OriginX", origin.x),
                real_property("OriginY", origin.y),
                integer_property("EntryCount", entry_count as i64),
            ],
        ),
        pset(
            "Identity Data",
            vec![
                text_property("Category", "legend"),
                text_property("Name", name),
                text_property("Title", title),
            ],
        ),
        pset(LEGEND_DATA_PSET, legend_entity_properties(entity_ids)),
    ];
    native_element("legend", name, psets)
}

/// Parse the `Legend Data` entity record of one legend BIM element.
///
/// `Ok(None)` means the record is absent (legacy); `Err` carries the reason the
/// present record is malformed. The ids are returned in recorded (insertion)
/// order.
pub(crate) fn parse_legend_entity_record(
    element: &BimElement,
) -> Result<Option<Vec<EntityId>>, String> {
    let Some(data) = element
        .psets
        .iter()
        .find(|set| set.name == LEGEND_DATA_PSET)
    else {
        return Ok(None);
    };
    let Some(entities_property) = data
        .properties
        .iter()
        .find(|property| property.name == LEGEND_ENTITIES_PROPERTY)
    else {
        return Err(format!(
            "{LEGEND_DATA_PSET} has no {LEGEND_ENTITIES_PROPERTY} property"
        ));
    };
    let entity_count = match data
        .properties
        .iter()
        .find(|property| property.name == LEGEND_ENTITY_COUNT_PROPERTY)
        .map(|property| &property.value)
    {
        Some(BimValue::Integer(count)) if *count >= 0 => match usize::try_from(*count) {
            Ok(count) => count,
            Err(_) => {
                return Err(format!(
                    "{LEGEND_DATA_PSET}.{LEGEND_ENTITY_COUNT_PROPERTY} does not fit this \
                     platform's entity count"
                ))
            }
        },
        Some(_) => {
            return Err(format!(
                "{LEGEND_DATA_PSET}.{LEGEND_ENTITY_COUNT_PROPERTY} is not a non-negative integer"
            ))
        }
        None => {
            return Err(format!(
                "{LEGEND_DATA_PSET} has no {LEGEND_ENTITY_COUNT_PROPERTY} property"
            ))
        }
    };
    let mut chunks: Vec<&str> = Vec::new();
    match &entities_property.value {
        BimValue::Text(text) => chunks.push(text.as_str()),
        _ => {
            return Err(format!(
                "{LEGEND_DATA_PSET}.{LEGEND_ENTITIES_PROPERTY} is not text"
            ))
        }
    }
    let mut index = 2usize;
    loop {
        let name = format!("{LEGEND_ENTITIES_CHUNK_PREFIX}{index}");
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
                _ => return Err(format!("{LEGEND_DATA_PSET}.{name} is not text")),
            },
            None => break,
        }
    }
    let entity_named = data
        .properties
        .iter()
        .filter(|property| {
            property.name == LEGEND_ENTITIES_PROPERTY
                || property.name.starts_with(LEGEND_ENTITIES_CHUNK_PREFIX)
        })
        .count();
    if entity_named != chunks.len() {
        return Err(format!(
            "{LEGEND_DATA_PSET} entity chunks are not contiguous from \
             {LEGEND_ENTITIES_PROPERTY}"
        ));
    }
    let mut ids: Vec<EntityId> = Vec::new();
    for chunk in chunks {
        if chunk.is_empty() {
            return Err(format!(
                "{LEGEND_DATA_PSET}.{LEGEND_ENTITIES_PROPERTY} has an empty chunk"
            ));
        }
        for part in chunk.split(',') {
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(format!(
                    "{LEGEND_DATA_PSET} entity token {part:?} is not a decimal entity id"
                ));
            }
            let raw = part.parse::<u128>().map_err(|_| {
                format!("{LEGEND_DATA_PSET} entity token {part:?} does not fit an entity id")
            })?;
            ids.push(EntityId(raw));
        }
    }
    if ids.len() != entity_count {
        return Err(format!(
            "{LEGEND_DATA_PSET}.{LEGEND_ENTITY_COUNT_PROPERTY} is {entity_count} but \
             {} id(s) are recorded",
            ids.len()
        ));
    }
    if ids.is_empty() {
        return Err(format!("{LEGEND_DATA_PSET} records no entity ids"));
    }
    let mut seen: BTreeSet<u128> = BTreeSet::new();
    for id in &ids {
        if !seen.insert(id.0) {
            return Err(format!(
                "{LEGEND_DATA_PSET} lists entity {} more than once",
                id.0
            ));
        }
    }
    Ok(Some(ids))
}

/// One freshly built legend table on a candidate database: the new entity rows
/// and the BIM identity (attached to the first row by the caller's batch).
pub(crate) struct BuiltLegend {
    pub(crate) entities: Vec<DbEntity>,
    pub(crate) element: BimElement,
}

/// Allocate the table's entity ids and build its rows and BIM identity.
///
/// The ids are allocated before the psets are built because `Legend Data`
/// records every id. The entity rows are Model-space rows on the session's
/// active layer, with consecutive `draw_order` values after the current model
/// maximum, exactly like the shared `insert_with_bim` create path.
pub(crate) fn build_legend_rows(
    candidate: &mut DrawingDatabase,
    session: &SessionState,
    origin: Point3,
    title: &str,
    name: &str,
    rows: &[LegendRow],
) -> CadResult<BuiltLegend> {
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
    let entries = legend_table_entries(origin, title, rows);
    let mut entity_ids: Vec<EntityId> = Vec::with_capacity(entries.len());
    for _ in 0..entries.len() {
        entity_ids.push(candidate.allocate_entity_id());
    }
    let element = legend_element(name, origin, title, rows.len(), &entity_ids);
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
    Ok(BuiltLegend { entities, element })
}

impl Application {
    /// `LEGEND <x> <y> [title]`: one static family/type legend table.
    pub(crate) fn build_legend(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (x, y, raw_title) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Legend(input)) => {
                (input.x, input.y, input.title.clone())
            }
            _ => return Err(invalid("legend.payload", "LEGEND takes <x> <y> [title]")),
        };
        let origin = Point3 { x, y, z: 0.0 };
        require_point(origin, "legend.origin", "LEGEND origin")?;
        let title = match raw_title.as_deref() {
            Some(raw) => validate_name("legend.title", raw)?,
            None => LEGEND_DEFAULT_TITLE.to_string(),
        };
        let (rows, el_name) = {
            let drawing = self.drawing(command.document)?;
            let rows = legend_rows(drawing);
            let el_name = auto_name(drawing, "legend", "Legend");
            (rows, el_name)
        };
        if rows.is_empty() {
            return Err(invalid(
                "legend.empty",
                "the document has no loaded family type definition (BimDefinition::Type) to list",
            ));
        }
        let entry_count = rows.len();
        let mut candidate = self.drawing(command.document)?.clone();
        let built = build_legend_rows(&mut candidate, session, origin, &title, &el_name, &rows)?;
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = built
            .entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let bim_changes: Vec<(EntityId, Option<BimElement>)> =
            vec![(built.entities[0].id, Some(built.element.clone()))];
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            "legend",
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
                label: "legend".to_string(),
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
        let mut outcome = CommandOutcome {
            objects: built
                .entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        };
        let entry_noun = if entry_count == 1 { "entry" } else { "entries" };
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "legend.created".into(),
            message: format!(
                "LEGEND: created `{el_name}` titled `{title}` with {entry_count} {entry_noun} \
                 at ({}, {})",
                origin.x, origin.y
            ),
        }];
        Ok(outcome)
    }
}
