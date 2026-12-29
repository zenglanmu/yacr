
/// The draw-order value every row of the weldment cut-list table carries.
pub(crate) const WELD_CUTLIST_ORDER: i64 = 900;
/// The draw-order value every row of the sheet-list table carries.
pub(crate) const SHEET_LIST_ORDER: i64 = 910;
/// The draw-order value every row of the material-list table carries.
pub(crate) const MAT_LIST_ORDER: i64 = 920;
/// The draw-order value every row of the BIM schedule table carries.
pub(crate) const BIM_TABLE_ORDER: i64 = 930;
/// The draw-order value every row of the revision table carries.
pub(crate) const REVISION_TABLE_ORDER: i64 = 940;

const ROW_H: f64 = 8.0;
const TEXT_H: f64 = 3.5;
const PAD: f64 = 1.2;
const MAX_ROWS: usize = 24;
const MAX_WIDTH: f64 = 400.0;
const REVISION_WIDTHS: &[f64] = &[20.0, 120.0];
const REVISION_HEADERS: &[&str] = &["REV", "DESCRIPTION"];
const REVISION_DETAIL_MIN_WIDTH: f64 = 24.0;
const REVISION_DETAIL_MAX_WIDTH: f64 = 64.0;
const REVISION_COLUMN_PADDING: f64 = 2.0;
const REVISION_ASCII_WIDTH_FACTOR: f64 = 0.6;
const REVISION_WIDE_WIDTH_FACTOR: f64 = 1.0;
const REVISION_DETAIL_WIDTHS: &[f64] = &[
    20.0,
    120.0,
    REVISION_DETAIL_MIN_WIDTH,
    REVISION_DETAIL_MIN_WIDTH,
];
const REVISION_DETAIL_HEADERS: &[&str] = &["REV", "DESCRIPTION", "DATE", "APPROVED"];

/// The three fixed `MATLIST` columns (`MATERIAL`, `COLOR`, `TRANSPARENCY`).
const MATERIAL_WIDTHS: &[f64] = &[55.0, 20.0, 25.0];
/// The `MATLIST` header row, in column order.
const MATERIAL_HEADERS: &[&str] = &["MATERIAL", "COLOR", "TRANSPARENCY", "TEXTURE"];
/// Floor of the adaptive `TEXTURE` column: keeps the header and an empty cell
/// readable even when no row carries a texture.
const MATERIAL_TEXTURE_MIN_WIDTH: f64 = 24.0;
/// Ceiling of the adaptive `TEXTURE` column. A canonical key (`36` ASCII
/// characters) needs `75.6 + 2.0` mm and fits under this cap.
const MATERIAL_TEXTURE_MAX_WIDTH: f64 = 80.0;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Estimated width of one paper-table cell in millimetres.
///
/// The table has no glyph metrics: ASCII takes 0.6 × [`TEXT_H`] and every
/// non-ASCII glyph (CJK etc.) takes 1.0 × [`TEXT_H`]. This is a declared
/// estimate, never a measured font advance.
fn cell_text_width(value: &str) -> f64 {
    value
        .chars()
        .map(|character| {
            if character.is_ascii() {
                TEXT_H * REVISION_ASCII_WIDTH_FACTOR
            } else {
                TEXT_H * REVISION_WIDE_WIDTH_FACTOR
            }
        })
        .sum()
}

/// Adaptive width of one `DATE`/`APPROVED` revision column:
/// `clamp(max(24.0, header_width, longest_non_empty_value_width + 2.0), 24.0, 64.0)`.
fn revision_detail_column_width(header: &str, value_widths: impl Iterator<Item = f64>) -> f64 {
    let header_width = cell_text_width(header);
    let longest = value_widths
        .filter(|width| *width > 0.0)
        .fold(0.0_f64, f64::max);
    let needed = header_width.max(longest + REVISION_COLUMN_PADDING);
    needed.clamp(REVISION_DETAIL_MIN_WIDTH, REVISION_DETAIL_MAX_WIDTH)
}

/// Adaptive width of the `MATLIST` `TEXTURE` column:
/// `clamp(max(24.0, header_width, longest_key_width + 2.0), 24.0, 80.0)` mm.
///
/// The table never truncates a cell, so the column must hold the whole
/// canonical texture key (`36` ASCII glyphs ≈ `75.6` mm) rather than let it
/// overrun the table border. Rows without a texture contribute nothing.
fn material_texture_column_width(value_widths: impl Iterator<Item = f64>) -> f64 {
    let header_width = cell_text_width("TEXTURE");
    let longest = value_widths
        .filter(|width| *width > 0.0)
        .fold(0.0_f64, f64::max);
    let needed = header_width.max(longest + REVISION_COLUMN_PADDING);
    needed.clamp(MATERIAL_TEXTURE_MIN_WIDTH, MATERIAL_TEXTURE_MAX_WIDTH)
}

/// The `SHEETLIST` rows shared by the paper table and `SHEETLISTEXPORT`:
/// 1-based sheet index, layout name, paper entity count and the derived sheet
/// format token (empty when the layout has no recognisable standard frame).
pub fn sheet_list_rows(drawing: &DrawingDatabase) -> Vec<[String; 4]> {
    drawing
        .layouts()
        .enumerate()
        .map(|(index, layout)| {
            let format = current_sheet_format(drawing, layout.id)
                .map(|format| format.token().to_string())
                .unwrap_or_default();
            [
                (index + 1).to_string(),
                layout.name.clone(),
                drawing.layout_entities(layout.id).len().to_string(),
                format,
            ]
        })
        .collect()
}

/// The `MATLIST` rows shared by the paper table and `MATLISTEXPORT`: material
/// name, hex colour, transparency percent and texture key (empty when none).
pub fn material_list_rows(drawing: &DrawingDatabase) -> Vec<[String; 4]> {
    drawing
        .materials()
        .iter()
        .map(|material| {
            [
                material.name.clone(),
                cad_domain::material::color_hex(material.color),
                format!("{:.0}%", material.transparency * 100.0),
                material.texture.clone().unwrap_or_default(),
            ]
        })
        .collect()
}

/// The `REVISIONTABLE` header and rows shared by the paper table and
/// `REVISIONTABLEEXPORT`: two columns (`REV`, `DESCRIPTION`) unless any row
/// carries a non-empty date or approver, in which case the four-column
/// `REV`/`DESCRIPTION`/`DATE`/`APPROVED` form is used. A missing detail is an
/// empty string; row order follows the document's revision rows.
pub fn revision_table_rows(
    revisions: &[crate::RevisionRow],
) -> (&'static [&'static str], Vec<Vec<String>>) {
    let has_details = revisions
        .iter()
        .any(|row| !row.date.is_empty() || !row.approved.is_empty());
    let headers = if has_details {
        REVISION_DETAIL_HEADERS
    } else {
        REVISION_HEADERS
    };
    let rows = revisions
        .iter()
        .map(|row| {
            if has_details {
                vec![
                    row.label.clone(),
                    row.description.clone(),
                    row.date.clone(),
                    row.approved.clone(),
                ]
            } else {
                vec![row.label.clone(), row.description.clone()]
            }
        })
        .collect();
    (headers, rows)
}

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
            height: TEXT_H,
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

/// The previous table entities of one command on `layout`.
fn previous(drawing: &DrawingDatabase, layout: LayoutId, order: i64) -> Vec<DbEntity> {
    drawing
        .layout_entities(layout)
        .into_iter()
        .filter(|entity| entity.draw_order == order)
        .cloned()
        .collect()
}

/// Render one grid and its cells; every entity carries `order`.
fn render_table(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    origin: (f64, f64),
    order: i64,
    widths: &[f64],
    headers: &[&str],
    rows: &[Vec<String>],
) -> Vec<DbEntity> {
    let mut entities: Vec<DbEntity> = Vec::new();
    let total: f64 = widths.iter().sum();
    let row_count = rows.len() as f64 + 1.0;
    let top = origin.1 + row_count * ROW_H;
    let mut xs = vec![origin.0];
    for width in widths {
        xs.push(xs.last().copied().unwrap_or(origin.0) + width);
    }
    let mut push_line = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
        let id = candidate.allocate_entity_id();
        entities.push(line(id, layout, a, b, order));
    };
    push_line(
        candidate,
        (origin.0, origin.1),
        (origin.0 + total, origin.1),
    );
    push_line(candidate, (origin.0, top), (origin.0 + total, top));
    push_line(
        candidate,
        (origin.0, origin.1 + (row_count - 1.0) * ROW_H),
        (origin.0 + total, origin.1 + (row_count - 1.0) * ROW_H),
    );
    for x in &xs {
        push_line(candidate, (*x, origin.1), (*x, top));
    }
    drop(push_line);
    for (column, header) in headers.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(text(
            id,
            layout,
            (xs[column] + PAD, origin.1 + (row_count - 1.0) * ROW_H + PAD),
            (*header).to_string(),
            order,
        ));
    }
    for (index, row) in rows.iter().enumerate() {
        let y = origin.1 + (rows.len() - 1 - index) as f64 * ROW_H;
        for (column, value) in row.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            entities.push(text(
                id,
                layout,
                (xs[column] + PAD, y + PAD),
                value.clone(),
                order,
            ));
        }
    }
    entities
}

/// Validate the shared coordinates and row/width budgets.
fn check_table(
    input: crate::PaperTableInput,
    rows: usize,
    total_width: f64,
    max_rows: usize,
) -> CadResult<()> {
    if !(input.x.is_finite() && input.y.is_finite()) {
        return Err(invalid(
            "drawing.tables.coordinates",
            "the paper coordinates must be finite",
        ));
    }
    if rows > max_rows {
        return Err(invalid(
            "drawing.tables.cap",
            format!("the table has {rows} rows; it is capped at {max_rows}"),
        ));
    }
    if total_width > MAX_WIDTH {
        return Err(invalid(
            "drawing.tables.width",
            format!("the table is {total_width} mm, over the {MAX_WIDTH} mm budget"),
        ));
    }
    Ok(())
}

/// Replace one command's table on the active sheet with `rows`.
#[allow(clippy::too_many_arguments)]
fn write_table(
    app: &mut Application,
    session: &SessionState,
    command: &Command,
    label: &str,
    order: i64,
    widths: &[f64],
    headers: &[&str],
    rows: &[Vec<String>],
    input: crate::PaperTableInput,
    empty_code: &str,
    empty_detail: &str,
    max_rows: usize,
) -> CadResult<CommandOutcome> {
    let SpaceId::Paper(layout) = session.active_space else {
        return Err(invalid(
            "drawing.no_sheet",
            format!("{label} writes a paper table on the active sheet"),
        ));
    };
    if rows.is_empty() {
        return Err(invalid(empty_code, empty_detail));
    }
    let total_width: f64 = widths.iter().sum();
    check_table(input, rows.len(), total_width, max_rows)?;
    let document_id = command.document;
    let drawing = app.drawing(document_id)?.clone();
    let mut candidate = drawing;
    let old = previous(&candidate, layout, order);
    let new = render_table(
        &mut candidate,
        layout,
        (input.x, input.y),
        order,
        widths,
        headers,
        rows,
    );
    let transaction = next_transaction_id();
    let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
    for entity in &old {
        changes.push((entity.id, None));
    }
    for entity in &new {
        changes.push((entity.id, Some(entity.clone())));
    }
    let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
        label,
        transaction,
        &[],
        changes,
        &[],
        &[],
        &[],
    )?;
    let mut patches: Vec<DrawingPatch> = old
        .iter()
        .map(|entity| drawing_patch(entity.id, Some(entity.clone()), None))
        .collect();
    patches.extend(
        new.iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone()))),
    );
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord::entity_only(transaction, label, patches),
    )?;
    Ok(CommandOutcome {
        objects: new.iter().map(|entity| ObjectId(entity.id.0)).collect(),
        changes: Some(Arc::new(change_set)),
        diagnostics: vec![Diagnostic {
            object: None,
            code: "drawing.tables.written".into(),
            message: format!(
                "{label}: wrote {} row(s) on layout {} at ({:.3}, {:.3})",
                rows.len(),
                layout.0,
                input.x,
                input.y
            ),
        }],
        measurement: None,
        point_report: None,
    })
}
