#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl<'a> ImporterBuilder<'a> {
    /// A TABLE as its first-class cell grid plus per-cell formatting.
    ///
    /// Each cell's effective style (`cell.style` -> `row.style` -> `base_style`
    /// -> the `TableStyle` object's value set for that row's kind) decides which
    /// of its four edges are visible, its text height/style, its text alignment
    /// and its rotation. Cells whose style still equals the table style's values
    /// for their row therefore count as inheriting, which is what `TABLESTYLE`
    /// re-resolves.
    ///
    /// The per-cell appearance is modelled: the text colour (cell content colour,
    /// group 64), the background fill (groups 63 + 283) and each border edge's
    /// colour/lineweight (groups 65-69 and 275-279) are resolved through the same
    /// cell -> row -> base -> `TABLESTYLE` row precedence and stored on the cell,
    /// so the display and the exporter both carry them. The result is still
    /// `Partial` and the reasons state exactly what is *not* applied.
    ///
    /// The grid and the merge coverage are unchanged from the pre-table-entity
    /// `Compound` output; the display itself is derived by [`TableGeometry`]
    /// from the neutral definition.
    pub(crate) fn table_semantics(
        &self,
        t: &acadrust::entities::Table,
    ) -> (SemanticGeometry, Completeness) {
        let opaque = || SemanticGeometry::Opaque {
            type_key: "AcDbTable".into(),
            version: 1,
            payload: Vec::new(),
        };
        let origin = p3(t.insertion_point);
        let ux = cad_geometry::normalize(p3(t.horizontal_direction));
        let normal = cad_geometry::normalize(p3(t.normal));
        if cad_geometry::length(ux) < 1e-9 || cad_geometry::length(normal) < 1e-9 {
            return (
                opaque(),
                Completeness::Partial(vec!["table plane is degenerate".into()]),
            );
        }
        let widths: Vec<f64> = t.columns.iter().map(|c| c.width.max(0.0)).collect();
        let total_width: f64 = widths.iter().sum();
        let total_height: f64 = t.rows.iter().map(|r| r.height.max(0.0)).sum();
        if total_width <= 1e-9 || total_height <= 1e-9 {
            return (
                opaque(),
                Completeness::Partial(vec!["table has no positive extent".into()]),
            );
        }

        // Base styling for cells without an override of their own: the table
        // style object reached through `table_style_handle`. Table styles live in
        // `self.acad.objects` (there is no typed table for them). The object
        // carries one value set per row type, and the snapshot's suppression
        // flags say which rows are title/header rows, so each row resolves from
        // its own set instead of from the data row.
        let table_style = t
            .table_style_handle
            .and_then(|handle| self.acad.objects.get(&handle))
            .and_then(|object| match object {
                acadrust::objects::ObjectType::TableStyle(style) => Some(style.as_ref()),
                _ => None,
            });
        let linetypes = &self.linetype_names_by_handle;
        let mut snapshot = table_style_snapshot(table_style, linetypes);
        // The table's own flow direction (DXF group 70 of the entity or the
        // R2010+ base cell style) takes precedence over its TABLESTYLE object's
        // direction; only a table that states none falls back to the style, and
        // then to the default Down.
        if let Some(direction) = t.own_flow_direction() {
            snapshot.direction = if direction == 1 {
                TableDirection::Up
            } else {
                TableDirection::Down
            };
        }

        // The per-cell `GRIDFORMAT`/`CELLMARGIN` values live on the companion
        // `TABLECONTENT` object acadrust writes beside the entity (the
        // `ACAD_TABLE` entity record carries no such block). 0.6.9 links it
        // through the table's extension dictionary, not by ownership; when it
        // is absent the table keeps exactly the values the entity record
        // carries.
        let table_content = table_content_for(self.acad, t);
        let mut margin_overrides: Vec<((usize, usize), TableCellMargins)> = Vec::new();
        let mut malformed_margins = false;

        // Whether any cell/row/base/table style was found; only then is the
        // border-fidelity reason reported instead of the plain-grid one.
        let mut styled = false;
        let mut unresolved_style = false;
        let mut dropped_extra_contents = false;
        let mut has_field_cells = false;
        let mut unmodelled_cell_format = false;
        let mut unmodelled_cell_state = false;
        let mut unresolved_border_linetype = false;
        if table_style.is_some_and(|style| {
            [
                TableRowKind::Title,
                TableRowKind::Header,
                TableRowKind::Data,
            ]
            .into_iter()
            .any(|kind| table_row_linetype_unresolved(row_style_for(style, kind), linetypes))
        }) {
            unresolved_border_linetype = true;
        }
        let row_count = t.rows.len();
        let mut rows: Vec<TableRowGeometry> = Vec::with_capacity(row_count);
        for (row_index, row) in t.rows.iter().enumerate() {
            // The row's own value set from the style object, if the object is
            // there at all.
            let table_row_style = table_style
                .map(|style| row_style_for(style, snapshot.row_kind(row_index, row_count)));
            let table_style_borders = table_row_style.map(CellBorderSet::from_row_style);
            let mut cells: Vec<TableCellGeometry> = Vec::with_capacity(row.cells.len());
            for (column_index, cell) in row.cells.iter().enumerate() {
                // Effective style precedence: cell -> row -> base -> table style.
                // Visibility and spacing come from the **highest level that has a
                // style record at all** (a level with no record sets nothing),
                // while a colour/lineweight is only meaningful when it is
                // concrete, so those two resolve per property from the first
                // level that carries a value — a cell style that exists only to
                // hide an edge cannot wipe the row's border colour.
                let level_sets: [Option<CellBorderSet>; 4] = [
                    cell.style.as_ref().map(CellBorderSet::from_cell_style),
                    row.style.as_ref().map(CellBorderSet::from_cell_style),
                    t.base_style.as_ref().map(CellBorderSet::from_cell_style),
                    table_style_borders,
                ];
                if level_sets.iter().any(Option::is_some) {
                    styled = true;
                }
                let borders = level_sets
                    .iter()
                    .flatten()
                    .next()
                    .copied()
                    .unwrap_or_default()
                    .with_resolved_appearance(&level_sets);
                if [borders.top, borders.right, borders.bottom, borders.left]
                    .iter()
                    .any(|border| border_linetype_unresolved(border, linetypes))
                {
                    unresolved_border_linetype = true;
                }

                // The cell's own `GRIDFORMAT` block, when the companion
                // `TABLECONTENT` object carries one. Its double-line spacing is
                // the border **type** this build stores (a spacing above zero is
                // the DXF `Double` type) and its `CELLMARGIN` block is the only
                // source of a per-cell margin override.
                let content_style = table_content
                    .and_then(|content| content.rows.get(row_index))
                    .and_then(|row| row.cells.get(column_index))
                    .and_then(|cell| cell.style.as_ref());
                let cell_borders = {
                    let mut borders = TableCellBorders {
                        top: border_view(borders.top, linetypes),
                        right: border_view(borders.right, linetypes),
                        bottom: border_view(borders.bottom, linetypes),
                        left: border_view(borders.left, linetypes),
                    };
                    if let Some(spacing) = content_style.and_then(grid_spacing) {
                        borders.top.double_spacing = spacing[0];
                        borders.right.double_spacing = spacing[1];
                        borders.bottom.double_spacing = spacing[2];
                        borders.left.double_spacing = spacing[3];
                    }
                    borders
                };
                if let Some(style) = content_style {
                    let (margins, malformed) = cell_margins_from_style(style);
                    malformed_margins |= malformed;
                    if let Some(margins) = margins {
                        margin_overrides.push(((row_index, column_index), margins));
                    }
                }

                // Text height/style precedence: cell -> row -> base -> resolved
                // TableStyle row -> the cell content -> the importer default. The
                // DXF reader stores group 140/7 on `cell.style`, not on the
                // content (content defaults are 0.18 / ""), so reading the
                // content first would silently lose every source value.
                let content = cell.contents.first();
                let text_height = resolve_text_height(
                    cell.style.as_ref(),
                    row.style.as_ref(),
                    t.base_style.as_ref(),
                    table_row_style,
                    content,
                )
                .unwrap_or(DEFAULT_CELL_TEXT_HEIGHT);
                let style_name = resolve_text_style_name(
                    cell.style.as_ref(),
                    row.style.as_ref(),
                    t.base_style.as_ref(),
                    table_row_style,
                    content,
                )
                .unwrap_or_default();
                let resolved = self.style_ids.get(&style_name).copied();
                if !style_name.is_empty() && resolved.is_none() {
                    // The name is real source data; only the numeric id/font
                    // would have to be invented, so they are not.
                    unresolved_style = true;
                }
                let style = resolved.unwrap_or(StyleId(0));
                let font = if resolved.is_some() {
                    self.style_font(&style_name)
                } else {
                    None
                };
                // Per-property appearance: unlike the border set (one level wins
                // for all four edges), a colour resolves from the highest level
                // that carries a **concrete** value, so a cell style that exists
                // only to set a text height cannot wipe the row's colour.
                let text_color = resolve_text_color(
                    cell.style.as_ref(),
                    row.style.as_ref(),
                    t.base_style.as_ref(),
                    table_row_style,
                );
                let fill_color = resolve_fill(
                    cell.style.as_ref(),
                    row.style.as_ref(),
                    t.base_style.as_ref(),
                    table_row_style,
                );
                // Alignment follows the same precedence, but a level only counts
                // when it actually overrides the property: a cell style that
                // exists only to hide a border must not reset the table style's
                // alignment to the DXF default.
                let alignment = resolve_alignment(
                    cell.style.as_ref(),
                    row.style.as_ref(),
                    t.base_style.as_ref(),
                    table_row_style,
                );

                has_field_cells |= cell
                    .contents
                    .iter()
                    .any(|content| content.field_handle.is_some());
                if cell.contents.len() > 1
                    || cell
                        .contents
                        .iter()
                        .any(|content| content.block_handle.is_some())
                {
                    dropped_extra_contents = true;
                }

                // Only the first content is drawn: `formatted_value` when the
                // source has one, otherwise its raw text.
                let text = content
                    .map(|content| {
                        let stored = if !content.value.formatted_value.is_empty() {
                            content.value.formatted_value.clone()
                        } else {
                            content.value.text.clone()
                        };
                        if !stored.is_empty() {
                            return stored;
                        }
                        // A FIELD cell stores no display value on the content
                        // record; its cached text lives in the field tree. Keep
                        // that cached display without evaluating anything.
                        content
                            .field_handle
                            .and_then(|handle| {
                                crate::fields_static::cached_cell_field_display(self.acad, handle)
                            })
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                // The cell data format lives on the first content (group 92/93
                // and 300 inside `CONTENTFORMAT`); when the content carries no
                // format block, the precedence continues cell style override ->
                // row style -> base style -> the TABLESTYLE row record -> the
                // all-zero default. A level that carries no format (zeros, or
                // the default General/Unitless/empty triple) falls through.
                let explicit = |data_type: i32, unit_type: i32, format: &str| {
                    data_type != 0 || unit_type != 0 || !format.is_empty()
                };
                let row_format = row.style.as_ref().map(|style| {
                    (
                        style.value_data_type,
                        style.value_unit_type,
                        style.value_format.as_str(),
                    )
                });
                let base_format = t.base_style.as_ref().map(|style| {
                    (
                        style.value_data_type,
                        style.value_unit_type,
                        style.value_format.as_str(),
                    )
                });
                let table_row_format = table_row_style
                    .filter(|row| {
                        !(row.data_type == 512
                            && row.unit_type == 0
                            && row.format_string.is_empty())
                    })
                    .map(|row| (row.data_type, row.unit_type, row.format_string.as_str()));
                let format_source = content
                    .filter(|content| {
                        explicit(
                            content.format_value_data_type,
                            content.format_value_unit_type,
                            &content.value_format,
                        )
                    })
                    .map(|content| {
                        (
                            content.format_value_data_type,
                            content.format_value_unit_type,
                            content.value_format.as_str(),
                        )
                    })
                    .or_else(|| {
                        cell.style
                            .as_ref()
                            .map(|style| {
                                (
                                    style.value_data_type,
                                    style.value_unit_type,
                                    style.value_format.as_str(),
                                )
                            })
                            .filter(|(data_type, unit_type, format)| {
                                explicit(*data_type, *unit_type, format)
                            })
                    })
                    .or_else(|| {
                        row_format.filter(|(data_type, unit_type, format)| {
                            explicit(*data_type, *unit_type, format)
                        })
                    })
                    .or_else(|| {
                        base_format.filter(|(data_type, unit_type, format)| {
                            explicit(*data_type, *unit_type, format)
                        })
                    })
                    .or(table_row_format)
                    .unwrap_or((0, 0, ""));
                let (format, format_recognised) =
                    crate::table_cell_format_dxf::cell_format_from_dxf(
                        format_source.0,
                        format_source.1,
                        format_source.2,
                    );
                if !format_recognised {
                    unmodelled_cell_format = true;
                }
                let (state, state_unmodelled) =
                    crate::table_cell_format_dxf::state_from_dxf(cell.state.bits());
                unmodelled_cell_state |= state_unmodelled;
                cells.push(TableCellGeometry {
                    text,
                    text_height,
                    style_name,
                    style,
                    font,
                    alignment,
                    // Group 145 is the cell's own rotation in the table's
                    // coordinate system, i.e. relative to the frame. A
                    // non-finite source value has no placement and resolves to
                    // the neutral rotation.
                    rotation: if cell.rotation.is_finite() {
                        cell.rotation
                    } else {
                        0.0
                    },
                    merge_width: clamp_source_span(cell.merge_width, t.columns.len(), column_index),
                    merge_height: clamp_source_span(cell.merge_height, t.rows.len(), row_index),
                    borders: cell_borders,
                    text_color,
                    fill_color,
                    format,
                    state,
                });
            }
            rows.push(TableRowGeometry {
                height: row.height,
                cells,
            });
        }

        let geometry = TableGeometry::from_import_with_style(
            TableParts {
                frame: TableFrame {
                    origin,
                    horizontal: ux,
                    normal,
                },
                columns: t
                    .columns
                    .iter()
                    .map(|c| TableColumnGeometry {
                        width: c.width,
                        name: c.name.clone(),
                    })
                    .collect(),
                rows,
                style_name: t
                    .table_style_handle
                    .and_then(|handle| self.style_name_of_object(handle))
                    .unwrap_or_default(),
                // The linked-data name/description are written on the companion
                // `TABLECONTENT` object (the entity record has no group for
                // them in this writer), so the object's values are the ones that
                // come back; the entity's own are used when it carries any.
                name: if t.name.is_empty() {
                    table_content
                        .map(|content| content.name.clone())
                        .unwrap_or_default()
                } else {
                    t.name.clone()
                },
                description: if t.description.is_empty() {
                    table_content
                        .map(|content| content.description.clone())
                        .unwrap_or_default()
                } else {
                    t.description.clone()
                },
            },
            snapshot,
        );
        // The `CELLMARGIN` overrides are stored sparsely, so they are applied in
        // one write (one display rebuild) rather than one per cell.
        let mut margin_refused: Option<String> = None;
        let geometry = if margin_overrides.is_empty() {
            geometry
        } else {
            match geometry.with_cell_margins_bulk(margin_overrides) {
                Ok(updated) => updated,
                Err(error) => {
                    // A margin the model refuses is a source defect, never a
                    // silent drop: the cells keep their inherited placement and
                    // the reason names the loss.
                    margin_refused = Some(format!(
                        "a per-cell CELLMARGIN block was not applied: {error}"
                    ));
                    geometry
                }
            }
        };
        if geometry.display().is_empty() {
            return (
                opaque(),
                Completeness::Partial(vec!["table has no drawable cells".into()]),
            );
        }
        let mut reasons = vec![if styled {
            "table borders drawn from cell styles; merged ranges emit only their anchor text; the \
             double-line border offset direction is assumed inward; border_type/override_flags are \
             not honoured; each cell takes its border visibility/spacing from the highest-priority \
             style level that has a record, and each edge's colour/lineweight from the first level \
             that carries a concrete value"
                .to_string()
        } else {
            "table grid and cell text drawn; merged cells and borders are approximated".to_string()
        }];
        // Named limitations of the modelling itself, kept separate so a caller
        // can see exactly what was not applied.
        reasons.push(
            "per-cell text colour, background fill, border colour/lineweight, border type \
             (double-line spacing) and CELLMARGIN margins are stored and drawn, but a cell that \
             turns an inherited background fill *off* over a style row that enables one re-resolves \
             to the row's fill on re-import (the DXF cell record has no 'fill explicitly off' value \
             this reader can tell from 'not written'); the CELLMARGIN block's two *content* \
             spacings (horizontal/vertical spacing, not the text inset) are not modelled; a \
             per-border line **type** *name* is stored from the source LTYPE handle and written \
             back as the matching document line-type handle, but this build's fragment expansion \
             has no per-primitive dash source, so no dashed border is drawn; and the renderer \
             draws every border one pixel wide, so a stored lineweight reaches the batch but no \
             wider stroke"
                .to_string(),
        );
        if malformed_margins {
            reasons.push(
                "a per-cell CELLMARGIN value was negative or not finite and was dropped; the cell \
                 keeps its inherited margin"
                    .to_string(),
            );
        }
        if let Some(reason) = margin_refused {
            reasons.push(reason);
        }
        if table_style.is_some() {
            reasons.push(
                "table-style row value sets are applied per row type from the style's title/header \
                 suppression flags; a table that overrides which rows are title/header in \
                 TABLECONTENT data is not recoverable from this entity"
                    .to_string(),
            );
        }
        if dropped_extra_contents {
            reasons.push(
                "cell block content and contents after the first are not drawn; \
                 only the first content's text is kept"
                    .to_string(),
            );
        }
        if has_field_cells {
            reasons.push(crate::fields_static::FIELD_STATIC_REASON.to_string());
        }
        if (normal.z - 1.0).abs() > 1e-9 {
            reasons.push(
                "the table plane normal is not +Z; cell text is drawn in world XY (rotation 0) \
                 because a flat Text cannot represent a tilted plane"
                    .to_string(),
            );
        }
        if unresolved_style {
            reasons.push(
                "cell text style name(s) not in the drawing's STYLE table are kept by name only; \
                 no style id or font is invented"
                    .to_string(),
            );
        }
        if unmodelled_cell_format {
            reasons.push(
                "a cell content format code outside the modelled data-type/unit-type table was \
                 kept as its decimal token instead of being guessed; the recognised codes cover \
                 General/Text/Date/Point and the numeric types"
                    .to_string(),
            );
        }
        if unmodelled_cell_state {
            reasons.push(
                "a cell state carried flag bits above the stored 8-bit state byte; the low eight \
                 bits are kept and the higher bits are dropped"
                    .to_string(),
            );
        }
        if unresolved_border_linetype {
            reasons.push(
                "a per-border line type handle did not resolve to a name in the drawing's \
                 line-type table; that edge keeps no line-type name instead of an invented one"
                    .to_string(),
            );
        }
        (
            SemanticGeometry::Table(Box::new(geometry)),
            Completeness::Partial(reasons),
        )
    }

    /// The name of a `TableStyle` object, when the handle resolves to one.
    fn style_name_of_object(&self, handle: acadrust::Handle) -> Option<String> {
        match self.acad.objects.get(&handle) {
            Some(acadrust::objects::ObjectType::TableStyle(style)) => Some(style.name.clone()),
            _ => None,
        }
    }
}

/// The `TABLECONTENT` object linked to a table.
///
/// acadrust 0.6.9 writes the content object beside every `ACAD_TABLE` and
/// links it through the table's extension dictionary
/// (`ACAD_XREC_ROUNDTRIP` → XRecord → group 360). The object is then owned by
/// that XRecord, not by the entity, so only the dictionary route identifies it.
/// Files written before 0.6.9 owned the object directly, which is kept as a
/// fallback.
fn table_content_for<'a>(
    acad: &'a acadrust::CadDocument,
    table: &acadrust::entities::Table,
) -> Option<&'a acadrust::entities::Table> {
    use acadrust::objects::{ObjectType, XRecordValue};

    let linked = table
        .common
        .xdictionary_handle
        .and_then(|handle| acad.objects.get(&handle))
        .and_then(|object| match object {
            ObjectType::Dictionary(dictionary) => dictionary
                .entries
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case("ACAD_XREC_ROUNDTRIP"))
                .map(|(_, handle)| *handle),
            _ => None,
        })
        .and_then(|record| acad.objects.get(&record))
        .and_then(|object| match object {
            ObjectType::XRecord(record) => record
                .entries
                .iter()
                .find(|entry| entry.code == 360)
                .and_then(|entry| match entry.value {
                    XRecordValue::Handle(handle) => Some(handle),
                    _ => None,
                }),
            _ => None,
        })
        .and_then(|handle| acad.objects.get(&handle))
        .and_then(|object| match object {
            ObjectType::TableContent(content) => Some(content.as_ref()),
            _ => None,
        });
    linked.or_else(|| {
        acad.objects.iter().find_map(|(_, object)| match object {
            ObjectType::TableContent(content)
                if !table.common.handle.is_null()
                    && content.common.owner_handle == table.common.handle =>
            {
                Some(content.as_ref())
            }
            _ => None,
        })
    })
}
