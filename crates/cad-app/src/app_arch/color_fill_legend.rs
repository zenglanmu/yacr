//! `COLORFILLLEGEND`: static room color-fill legend on the model-space `z = 0`
//! plane.
//!
//! `COLORFILLLEGEND <x> <y> [title]` builds one static legend table at the
//! requested origin (its top-left corner): an optional title TEXT, then one
//! row per document room element that carries a real `Area` attribute — a
//! coloured swatch quad (a `Mesh` with one colour per vertex), the room name
//! TEXT and the area TEXT formatted with two decimals. All rows belong to one
//! `color_fill_legend` BIM element attached to the first layout row.
//!
//! * Rows come from the document's `room` BIM elements only. A room's name is
//!   its non-blank element name or `Room <entity id>`; its area is the first
//!   finite real `Area` property in its psets. A room without such an `Area`
//!   is skipped and counted in the diagnostic; no name, area or colour is
//!   invented. Rows are ordered by `(name.to_lowercase(), entity id)`.
//! * A row's swatch colour comes from the document's `"Area"` color scheme
//!   (`tables/color-schemes.json`, minor 104) when one exists and has a rule
//!   whose half-open range `[min, max)` contains the room's `Area`; the first
//!   matching rule in `(min, label)` order wins. Without a scheme, or when no
//!   rule matches that area, the fixed eight-colour palette is cycled by row
//!   index, so documents without a scheme keep the original palette exactly.
//!   No filter or material colour query is involved. The row height (1.5), the
//!   swatch size (0.9 x 0.9), the swatch-to-name gap (0.3), the area column
//!   offset (5.0) and the text heights (0.8 title, 0.6 name/area) are declared
//!   constants.
//! * A legend with no room carrying a real `Area` is refused with
//!   `colorfilllegend.empty` instead of writing an empty table.
//! * The legend is static: rows do not update when rooms change, and the
//!   layout uses only `Mesh` and `Text` rows, so it works on a carrier without
//!   a solid modeler.
//!
//! Refusals (all before any write: zero revision, zero undo, zero new rows):
//! `colorfilllegend.payload` (the command did not carry a
//! `ColorFillLegendInput`), `colorfilllegend.origin` (non-finite, outside the
//! architecture extent, or `z != 0`), `colorfilllegend.empty` (no room with a
//! real `Area`).

use super::*;

/// Legend title TEXT height (drawing units).
const LEGEND_TITLE_HEIGHT: f64 = 0.8;
/// Legend row TEXT height for the room name and area (drawing units).
const LEGEND_ROW_TEXT_HEIGHT: f64 = 0.6;
/// Vertical offset from the legend origin to the title anchor.
const LEGEND_TITLE_OFFSET: f64 = 0.5;
/// Vertical distance between two legend rows (drawing units).
const LEGEND_ROW_HEIGHT: f64 = 1.5;
/// Side length of one square colour swatch (drawing units).
const LEGEND_SWATCH_SIZE: f64 = 0.9;
/// Horizontal gap between a swatch and the room name (drawing units).
const LEGEND_SWATCH_GAP: f64 = 0.3;
/// Horizontal offset from the legend origin to the area column (drawing units).
const LEGEND_AREA_OFFSET: f64 = 5.0;
/// Fixed eight-colour palette, cycled by row index.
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

/// One room row with a real area.
struct LegendRow {
    name: String,
    area: f64,
    entity: EntityId,
}

/// The first finite real `Area` property of a room, in pset order.
fn room_area(element: &BimElement) -> Option<f64> {
    element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .filter(|property| property.name == "Area")
        .find_map(|property| match &property.value {
            BimValue::Real { value, .. } if value.is_finite() => Some(*value),
            _ => None,
        })
}

impl Application {
    /// `COLORFILLLEGEND <x> <y> [title]`.
    pub(crate) fn build_color_fill_legend(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ColorFillLegend(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "colorfilllegend.payload",
                    "COLORFILLLEGEND takes <x> <y> [title]",
                ))
            }
        };
        require_point(
            input.origin,
            "colorfilllegend.origin",
            "COLORFILLLEGEND origin",
        )?;
        if input.origin.z != 0.0 {
            return Err(invalid(
                "colorfilllegend.origin",
                format!(
                    "COLORFILLLEGEND places its legend on the z=0 plane; the origin z is {}",
                    input.origin.z
                ),
            ));
        }
        let origin = Point3 {
            x: input.origin.x,
            y: input.origin.y,
            z: 0.0,
        };
        let title = input.title.filter(|title| !title.trim().is_empty());
        let (mut rows, skipped, el_name, scheme) = {
            let drawing = self.drawing(command.document)?;
            let mut rows: Vec<LegendRow> = Vec::new();
            let mut skipped = 0usize;
            for (id, element) in drawing.bim_elements() {
                if element.category.as_deref() != Some("room") {
                    continue;
                }
                let Some(area) = room_area(element) else {
                    skipped += 1;
                    continue;
                };
                let name = element
                    .name
                    .clone()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| format!("Room {}", id.0));
                rows.push(LegendRow {
                    name,
                    area,
                    entity: *id,
                });
            }
            let el_name = match &title {
                Some(title) => title.clone(),
                None => auto_name(drawing, "color_fill_legend", "ColorFillLegend"),
            };
            (rows, skipped, el_name, drawing.color_schemes())
        };
        if rows.is_empty() {
            return Err(invalid(
                "colorfilllegend.empty",
                if skipped > 0 {
                    format!(
                        "no room with a real Area was found; {skipped} room(s) lack a finite Area"
                    )
                } else {
                    "the document has no room element with a real Area".to_string()
                },
            ));
        }
        rows.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.entity.cmp(&b.entity))
        });
        let total_area: f64 = rows.iter().map(|row| row.area).sum();
        let psets = vec![
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "color_fill_legend"),
                    text_property("Name", &el_name),
                ],
            ),
            pset(
                "Dimensions",
                vec![
                    integer_property("RowCount", rows.len() as i64),
                    real_property("TotalArea", total_area),
                ],
            ),
        ];
        let mut entries: Vec<ArchitectureEntry> = Vec::new();
        if let Some(title) = &title {
            entries.push(text_entry(
                Point3 {
                    x: origin.x,
                    y: origin.y + LEGEND_TITLE_OFFSET,
                    z: 0.0,
                },
                title.clone(),
                LEGEND_TITLE_HEIGHT,
            ));
        }
        let name_x = origin.x + LEGEND_SWATCH_SIZE + LEGEND_SWATCH_GAP;
        for (index, row) in rows.iter().enumerate() {
            let top = origin.y - index as f64 * LEGEND_ROW_HEIGHT;
            let bottom = top - LEGEND_SWATCH_SIZE;
            let color = scheme
                .as_ref()
                .and_then(|scheme| scheme.rule_color_for_area(row.area))
                .unwrap_or(LEGEND_PALETTE[index % LEGEND_PALETTE.len()]);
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
            let text_y = top - LEGEND_ROW_HEIGHT * 0.5;
            entries.push(text_entry(
                Point3 {
                    x: name_x,
                    y: text_y,
                    z: 0.0,
                },
                row.name.clone(),
                LEGEND_ROW_TEXT_HEIGHT,
            ));
            let area = row.area;
            entries.push(text_entry(
                Point3 {
                    x: origin.x + LEGEND_AREA_OFFSET,
                    y: text_y,
                    z: 0.0,
                },
                format!("{area:.2}"),
                LEGEND_ROW_TEXT_HEIGHT,
            ));
        }
        let element = native_element("color_fill_legend", &el_name, psets);
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "colorfilllegend")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "colorfilllegend.created".into(),
            message: format!(
                "COLORFILLLEGEND: created `{el_name}` with {} row(s), total area {total_area}, \
                 {skipped} room(s) skipped",
                rows.len()
            ),
        }];
        Ok(outcome)
    }
}
