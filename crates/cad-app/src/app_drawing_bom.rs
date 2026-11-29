//! `DRAWBOM`: the drawing sheet's bill of materials.
//!
//! The rows are **derived from the document**, never a second model: every
//! top-level model-space block reference (`SemanticGeometry::Insert`) is grouped
//! by its block name and counted. The command writes a paper-space BOM table
//! (grid lines + TEXT cells) at a fixed bottom-left anchor, so the table persists
//! and undoes like any other drawing geometry.
//!
//! This is the bounded first slice: quantities are counts of INSERT rows, parts
//! have no part number/description/material columns, the table cannot be edited
//! after insertion, and there is no BOM template/balloon/format editing. Re-running
//! the command on a sheet that already has the header refuses with
//! `drawing.bom_exists` instead of stacking a second table.

use crate::app_drawing::next_transaction_id;
use crate::*;
use cad_db::{DbEntity, DrawingDatabase, Style, StyleTableChanges};
use cad_domain::{
    EntityId, Point3, Revision, SemanticGeometry, SpaceId, StyleId, TextAlignH, TextAlignV,
    TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// Anchor of the BOM table (paper millimetres).
const BOM_X: f64 = 15.0;
const BOM_Y: f64 = 12.0;
/// A wider table (extra columns) is anchored above the title block instead of
/// beside it, so the two never overlap.
const BOM_Y_WIDE: f64 = 50.0;
const ROW_H: f64 = 8.0;
const MAX_ROWS: usize = 24;

fn line(id: EntityId, layout: LayoutId, a: (f64, f64), b: (f64, f64), order: i64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

fn text(
    id: EntityId,
    layout: LayoutId,
    position: (f64, f64),
    value: String,
    height: f64,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Text {
            text: value,
            position: Point3 {
                x: position.0,
                y: position.1,
                z: 0.0,
            },
            style: StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Bottom,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: order,
    }
}

/// Whether this sheet already carries the BOM geometry (its `draw_order` band is
/// owned by the table, so a renamed header still counts).
fn has_bom(drawing: &DrawingDatabase, layout: LayoutId) -> bool {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .any(|entity| entity.draw_order >= 1000)
}

/// `(part name, quantity)` in name order.
pub(crate) fn bom_rows(drawing: &DrawingDatabase) -> Vec<(String, usize)> {
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model {
            continue;
        }
        if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
            let name = drawing
                .block_name(*block)
                .filter(|name| !name.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("block #{}", block.0));
            *counts.entry(name).or_insert(0) += 1;
        }
    }
    counts.into_iter().collect()
}

/// Render the BOM grid and text for one row set and its column template.
pub(crate) fn render_rows(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    rows: &[crate::BomRow],
    template: &crate::BomTemplate,
    columns: &[crate::BomColumn],
    derived: &[crate::BomDerivedColumn],
) -> Vec<DbEntity> {
    let mut entities: Vec<DbEntity> = Vec::new();
    let mut push_line = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
        let id = candidate.allocate_entity_id();
        entities.push(line(id, layout, a, b, 1000 + entities.len() as i64));
    };
    let mut widths: Vec<f64> = template.widths.to_vec();
    let mut headers: Vec<String> = template.headers.to_vec();
    for column in columns {
        widths.push(
            template
                .extra_widths
                .get(&column.key)
                .copied()
                .unwrap_or(crate::DEFAULT_EXTRA_WIDTH),
        );
        headers.push(column.header.clone());
    }
    for column in derived {
        widths.push(crate::DEFAULT_DERIVED_WIDTH);
        headers.push(column.header.clone());
    }
    let mut xs = vec![BOM_X];
    for width in &widths {
        xs.push(xs.last().copied().unwrap_or(BOM_X) + width);
    }
    let right = xs[xs.len() - 1];
    let base_y = if columns.is_empty() {
        BOM_Y
    } else {
        BOM_Y_WIDE
    };
    let height = ROW_H * (rows.len() as f64 + 1.0);
    for (a, b) in [
        ((BOM_X, base_y), (right, base_y)),
        ((right, base_y), (right, base_y + height)),
        ((right, base_y + height), (BOM_X, base_y + height)),
        ((BOM_X, base_y + height), (BOM_X, base_y)),
        (
            (BOM_X, base_y + height - ROW_H),
            (right, base_y + height - ROW_H),
        ),
    ] {
        push_line(candidate, a, b);
    }
    for column in &xs[1..xs.len() - 1] {
        push_line(candidate, (*column, base_y), (*column, base_y + height));
    }
    for index in 1..=rows.len() {
        let y = base_y + ROW_H * (rows.len() - index) as f64 + ROW_H;
        push_line(candidate, (BOM_X, y), (right, y));
    }
    let text_height = template.text_height;
    let header_y = base_y + height - ROW_H + (ROW_H - text_height) / 2.0;
    for (index, header) in headers.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(text(
            id,
            layout,
            (xs[index] + 1.0, header_y),
            header.clone(),
            text_height,
            2000 + entities.len() as i64,
        ));
    }
    for (index, row) in rows.iter().enumerate() {
        let row_top = base_y + ROW_H * (rows.len() - index) as f64;
        let y = row_top - (ROW_H + text_height) / 2.0;
        let mut values = vec![
            row.item.to_string(),
            row.part.clone(),
            row.quantity.to_string(),
        ];
        for column in columns {
            values.push(row.values.get(&column.key).cloned().unwrap_or_default());
        }
        for column in derived {
            values.push(
                column
                    .value(row)
                    .map(|value| format!("{value:.2}"))
                    .unwrap_or_default(),
            );
        }
        for (column, value) in values.into_iter().enumerate() {
            let id = candidate.allocate_entity_id();
            entities.push(text(
                id,
                layout,
                (xs[column] + 1.0, y),
                value,
                text_height,
                2000 + entities.len() as i64,
            ));
        }
    }
    entities
}

impl Application {
    /// `DRAWBOM`: insert the derived bill-of-materials table on the active sheet.
    pub(crate) fn draw_bom(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "DRAWBOM")?;
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWBOM writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                "DRAWBOM draws on layer 0, which this document does not have",
            ));
        }
        if has_bom(&drawing, layout) {
            return Err(invalid(
                "drawing.bom_exists",
                "this sheet already has a BOM table; edit it with BOMSET/BOMDELETE (re-running DRAWBOM is refused)",
            ));
        }
        let rows = bom_rows(&drawing);
        if rows.is_empty() {
            return Err(invalid(
                "drawing.bom_empty",
                "the model has no block component references to list",
            ));
        }
        if rows.len() > MAX_ROWS {
            return Err(invalid(
                "drawing.bom_too_large",
                format!(
                    "the BOM has {} distinct parts, over the {MAX_ROWS}-row sheet budget",
                    rows.len()
                ),
            ));
        }

        let bom_rows: Vec<crate::BomRow> = rows
            .iter()
            .enumerate()
            .map(|(index, (part, quantity))| crate::BomRow {
                item: index as u32 + 1,
                part: part.clone(),
                quantity: *quantity as u64,
                values: Default::default(),
            })
            .collect();
        let table =
            crate::DrawingBomTable::new(layout, bom_rows.clone()).map_err(CadError::Unsupported)?;
        let width = crate::drawing_bom::total_width(
            &table.template,
            &session.bom_columns,
            &session.bom_derived,
        );
        if width > 400.0 {
            return Err(invalid(
                "drawing.bom_width",
                format!("the BOM columns total {width} mm, over the 400 mm sheet budget"),
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let entities: Vec<DbEntity> = render_rows(
            &mut candidate,
            layout,
            &bom_rows,
            &table.template,
            &session.bom_columns,
            &session.bom_derived,
        );

        // The BOM TEXT uses the same `Standard` style the sheet's title block
        // relies on; create it in this revision when the document has none.
        let style_id = StyleId(0);
        let style_before = candidate.style(style_id).cloned();
        let style_changes: Vec<(StyleId, Option<Style>)> = if style_before.is_none() {
            vec![(
                style_id,
                Some(Style {
                    id: style_id,
                    name: "Standard".into(),
                    resource_keys: Vec::new(),
                }),
            )]
        } else {
            Vec::new()
        };
        let style_after = style_changes.first().and_then(|(_, row)| row.clone());
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts_and_styles(
                "drawbom",
                transaction,
                &[],
                entity_changes,
                &[],
                &[],
                &[],
                StyleTableChanges {
                    styles: &style_changes,
                    ..Default::default()
                },
            )?;
        change_set.scope.header();
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawbom".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: if style_changes.is_empty() {
                    Vec::new()
                } else {
                    vec![cad_history::style_patch(
                        style_id,
                        style_before,
                        style_after,
                    )]
                },
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        session
            .drawing_bom
            .retain(|existing| existing.sheet != table.sheet);
        session.drawing_bom.push(table);
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.bom_created".into(),
                message: format!(
                    "DRAWBOM: wrote a {}-row bill of materials on layout {} (quantities are \
                     INSERT counts; BOMSET/BOMDELETE edit rows, while templates/formatting are \
                     NOT IMPLEMENTED)",
                    rows.len(),
                    layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
