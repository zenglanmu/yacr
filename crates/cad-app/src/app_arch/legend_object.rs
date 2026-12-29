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
//!   `EntryCount`; `Identity Data` = `Category = "legend"`, `Name`, `Title`.
//!   There is no optional `Entries` summary: the table can list up to the
//!   definition-table budget, and a joined summary could exceed the 4 KiB BIM
//!   string budget.
//! * The legend is static: it snapshots the definition table at creation time.
//!   Later `LOADFAMILY` or definition edits do not update, add or remove rows.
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
use cad_db::BimDefinition;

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
struct LegendRow {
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
        let (mut rows, el_name) = {
            let drawing = self.drawing(command.document)?;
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
            let el_name = auto_name(drawing, "legend", "Legend");
            (rows, el_name)
        };
        if rows.is_empty() {
            return Err(invalid(
                "legend.empty",
                "the document has no loaded family type definition (BimDefinition::Type) to list",
            ));
        }
        rows.sort_by(|a, b| {
            a.family
                .to_lowercase()
                .cmp(&b.family.to_lowercase())
                .then(a.type_name.to_lowercase().cmp(&b.type_name.to_lowercase()))
                .then(a.id.cmp(&b.id))
        });
        let entry_count = rows.len();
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
                    text_property("Name", &el_name),
                    text_property("Title", &title),
                ],
            ),
        ];
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(1 + entry_count * 2);
        entries.push(text_entry(
            Point3 {
                x: origin.x,
                y: origin.y - LEGEND_TITLE_HEIGHT,
                z: 0.0,
            },
            title.clone(),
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
        let element = native_element("legend", &el_name, psets);
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "legend")?;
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
