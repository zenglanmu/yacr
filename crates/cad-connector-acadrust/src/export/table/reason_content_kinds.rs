#![allow(unused_imports, unused_macros)]
use super::*;

/// Named conversion reason: block content / extra contents / unmodeled fields
/// have no representation.
///
/// A cell that carries a modeled `TableCell` field row is rewritten after the
/// entity pass into a real field content by the field pass and is named by the
/// `export.note.fields_written` note; any other field content (a shape the
/// import could not model, a second content, block content) stays the first
/// content's static text.
pub(crate) const REASON_CONTENT_KINDS: &str =
    "cell block content and contents after the first are not representable; only the first \
     content's text is written, and a FIELD content with no modeled cell field row stays static \
     text (a modeled cell row is written as a FIELD object owned by the table; see \
     export.note.fields_written)";
/// Named conversion reason: how a stored colour is written back.
pub(crate) const REASON_CELL_APPEARANCE: &str =
    "cell/row colours are stored as sRGB and written as the nearest ACI index (the form these DXF \
     groups carry for a plain TABLE); a palette colour round-trips exactly, a true colour \
     canonicalises to the nearest palette entry; a per-border line type name is written as the \
     matching document LINETYPE handle when the name resolves (an unresolved name keeps the \
     default handle and is reported), and this build does not draw dashed borders";
/// Named conversion reason: a stored border lineweight is not drawn wider.
pub(crate) const REASON_CELL_LINEWEIGHT: &str =
    "a stored border lineweight is written back exactly (1/100 mm, groups 275-279) but this build \
     draws every line one pixel wide, so the width is a stored/exported value rather than a drawn \
     stroke";
/// Named conversion reason: where the per-cell `GRIDFORMAT` values are written.
pub(crate) const REASON_CELL_GRID: &str =
    "a cell's double-line spacing (its border type), margins and the table's linked-data name/\
     description ride the TABLECONTENT object written beside the ACAD_TABLE entity: the DXF \
     writer emits no per-cell GRIDFORMAT/CELLMARGIN block on the entity record itself, so a reader \
     that ignores that object sees the legacy grid (geometry, text, colour, lineweight and \
     visibility are all still exact) but not the spacing/margins. The CELLMARGIN block's two \
     *content* spacings (horizontal/vertical spacing, not the text inset) are written as zero \
     because this build does not model them; a per-border line type name is carried to the \
     matching LINETYPE handle when it resolves in the exported table, and an unresolved name is \
     reported rather than given a fabricated handle";
/// Write a TABLE entity from the domain definition.
pub(crate) fn emit_table(
    doc: &mut CadDocument,
    entity: &DbEntity,
    table: &TableGeometry,
    transform: &Transform3,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
) -> CadResult<()> {
    let placed;
    let table: &TableGeometry = if transform == &Transform3::identity() {
        table
    } else {
        match transform_geometry(&SemanticGeometry::Table(Box::new(table.clone())), transform) {
            Ok(SemanticGeometry::Table(placed_table)) => {
                placed = *placed_table;
                &placed
            }
            // `transform_geometry` only ever returns the same variant it was
            // given; this arm is defensive and never reached.
            Ok(_) => {
                acc.record(
                    Some(entity.object.id),
                    "transform",
                    MappingOutcome::Dropped(vec![
                        "table transform returned a different geometry variant".to_string(),
                    ]),
                );
                return Ok(());
            }
            Err(error) => {
                acc.record(
                    Some(entity.object.id),
                    "transform",
                    MappingOutcome::Dropped(vec![format!(
                        "cannot place {} under an insert transform: {error}",
                        kind_name(&SemanticGeometry::Table(Box::new(table.clone())))
                    )]),
                );
                return Ok(());
            }
        }
    };
    let object = Some(entity.object.id);
    let rows = table.rows().len().max(1);
    let columns = table.columns().len().max(1);
    let frame = table.frame();
    let mut out = AcadTable::new(v3(frame.origin), rows, columns);
    out.horizontal_direction = v3(frame.horizontal);
    out.normal = v3(frame.normal);
    let (common, mut reasons) = common_for(doc, entity, ctx);
    out.common = common;
    let (linetypes, linetype_notes) = resolve_table_border_linetypes(doc, table);
    out.name = table.name().to_string();
    out.description = table.description().to_string();

    for (column_index, column) in table.columns().iter().enumerate() {
        if let Some(target) = out.columns.get_mut(column_index) {
            target.width = column.width;
            target.name = column.name.clone();
        }
    }
    for (row_index, row) in table.rows().iter().enumerate() {
        if let Some(target) = out.rows.get_mut(row_index) {
            target.height = row.height;
        }
        for (column_index, cell) in row.cells.iter().enumerate() {
            if let Some(target) = out
                .rows
                .get_mut(row_index)
                .and_then(|row| row.cells.get_mut(column_index))
            {
                apply_cell(target, cell, &linetypes);
            }
        }
    }
    // Keep the header's merged-range list consistent with the cells' spans.
    out.sync_merged_ranges_from_cells();

    // Every distinct cell text style must exist so group 7/340 resolve on
    // re-import. Collect first (one entry per distinct name), then ensure each
    // exactly once: the previous nested `break` only left the inner loop and
    // registered at most one style per row.
    let mut styles: std::collections::BTreeMap<String, Option<String>> =
        std::collections::BTreeMap::new();
    for row in table.rows() {
        for cell in &row.cells {
            if cell.style_name.is_empty() {
                continue;
            }
            match styles.get_mut(&cell.style_name) {
                Some(font) => {
                    if font.is_none() {
                        *font = cell.font.clone();
                    }
                }
                None => {
                    styles.insert(cell.style_name.clone(), cell.font.clone());
                }
            }
        }
    }
    for (name, font) in &styles {
        let (_name, notes) = ensure_text_style(doc, name, font.as_deref());
        reasons.extend(notes);
    }

    // Write (or reuse) the `TABLESTYLE` object and point the entity at it, so
    // the style name and its values survive the round trip. One record per
    // distinct name (the MLEADERSTYLE rule, ADR 0019 D); a second table with the
    // same name but different values is reported, never silently overwritten.
    let (style_handle, style_notes) = ensure_table_style(doc, table.style(), &linetypes);
    out.table_style_handle = Some(style_handle);
    reasons.extend(style_notes);

    // Margins must ride the ACAD_TABLE entity's own cell styles. acadrust
    // 0.6.9 derives the `TABLECONTENT` object it writes beside the entity from
    // the entity record (`prepare_table_entity_roundtrip`), linking it through
    // the table's extension dictionary; a hand-inserted object is an orphan
    // that the writer overwrites from the entity. Name/description and the
    // border GRIDFORMAT data are already on `out`.
    let content_written = table_needs_content(table);
    if content_written {
        reasons.extend(apply_cell_margins(&mut out, table));
    }

    acc.push(EntityType::Table(Box::new(out)), ctx)?;
    reasons.extend(linetype_notes);
    reasons.push(REASON_CONTENT_KINDS.to_string());
    reasons.push(REASON_CELL_APPEARANCE.to_string());
    reasons.push(REASON_CELL_LINEWEIGHT.to_string());
    // Cell data format (content format groups 92/93/300; cell style override)
    // and cell state (group 90) are written for the declared code table; the
    // mapping is canonical, so the reason names the corner where a stored
    // triple reads back differently.
    reasons.push(
        "cell data format is written as the DXF content-format data-type/unit-type codes plus \
         the format string, and the cell state byte as the cell state flags; Angle, Currency \
         and Percentage are Double with their unit type and Point writes Point2D, so a stored \
         triple whose data type and unit type are not the canonical pair is canonicalised on \
         re-import"
            .to_string(),
    );
    if [
        TableRowKind::Data,
        TableRowKind::Title,
        TableRowKind::Header,
    ]
    .into_iter()
    .any(|kind| {
        crate::table_cell_format_dxf::dxf_round_trip_changes(&table.style().row_style(kind).format)
    }) {
        reasons.push(
            "a table style row's stored format triple is not the canonical DXF data-type/unit-type \
             pair; the row record carries the canonical pair and a re-import yields that pair, not \
             the original spelling"
                .to_string(),
        );
    }
    if table
        .rows()
        .iter()
        .flat_map(|row| row.cells.iter())
        .any(|cell| crate::table_cell_format_dxf::dxf_round_trip_changes(&cell.format))
    {
        reasons.push(
            "at least one cell's stored format triple is not the canonical DXF data-type/unit-type \
             pair; the file carries the canonical pair and a re-import yields that pair, not the \
             original spelling"
                .to_string(),
        );
    }
    if content_written {
        reasons.push(REASON_CELL_GRID.to_string());
    }
    acc.record(object, "table", MappingOutcome::Converted(reasons));
    Ok(())
}
/// Store each modelled margin override on the `ACAD_TABLE` entity's own cell
/// style. acadrust writes a `TABLECONTENT` object beside the entity (linked
/// through the extension dictionary) from this record, and the per-cell
/// `CELLMARGIN` block comes from `margin_override_flags` plus the property
/// flags, so both the entity record and the companion object carry the values.
///
/// The caller asks [`table_needs_content`] first; a table without margins,
/// linked data or doubled borders still gets an upstream-written (empty)
/// content object in 0.6.9, it just carries nothing beyond the legacy grid.
pub(crate) fn apply_cell_margins(entity: &mut AcadTable, table: &TableGeometry) -> Vec<String> {
    let mut notes = Vec::new();
    for ((row, column), margins) in table.margin_overrides() {
        let Some(cell) = entity
            .rows
            .get_mut(row)
            .and_then(|row| row.cells.get_mut(column))
        else {
            // The model and the written grid are the same grid; a missing cell
            // here would mean the two disagreed, which is reported rather than
            // silently skipped.
            notes.push(format!(
                "the margin override of cell ({row}, {column}) is not written: the exported grid \
                 has no such cell"
            ));
            continue;
        };
        let style = cell
            .style
            .get_or_insert_with(acadrust::entities::CellStyle::new);
        let mut flags = 0i16;
        if let Some(top) = margins.top {
            flags |= CellStylePropertyFlags::MARGIN_TOP.bits() as i16;
            style.property_flags |= CellStylePropertyFlags::MARGIN_TOP;
            style.margin_top = top;
        }
        if let Some(left) = margins.left {
            flags |= CellStylePropertyFlags::MARGIN_LEFT.bits() as i16;
            style.property_flags |= CellStylePropertyFlags::MARGIN_LEFT;
            style.margin_left = left;
        }
        if let Some(bottom) = margins.bottom {
            flags |= CellStylePropertyFlags::MARGIN_BOTTOM.bits() as i16;
            style.property_flags |= CellStylePropertyFlags::MARGIN_BOTTOM;
            style.margin_bottom = bottom;
        }
        if let Some(right) = margins.right {
            flags |= CellStylePropertyFlags::MARGIN_RIGHT.bits() as i16;
            style.property_flags |= CellStylePropertyFlags::MARGIN_RIGHT;
            style.margin_right = right;
        }
        style.margin_override_flags = flags;
    }
    notes
}
/// Whether this table stores a field the companion `TABLECONTENT` object carries
/// and the `ACAD_TABLE` entity record cannot: a per-cell `GRIDFORMAT`
/// double-line spacing (the border type), a `CELLMARGIN` margin override, or the
/// linked-data name/description.
///
/// A table with none of them writes no object at all, which is what keeps its
/// file byte-for-byte what it was before the channel existed.
pub(crate) fn table_needs_content(table: &TableGeometry) -> bool {
    table.margin_overrides().next().is_some()
        || !table.name().is_empty()
        || !table.description().is_empty()
        || table.rows().iter().any(|row| {
            row.cells.iter().any(|cell| {
                [
                    &cell.borders.top,
                    &cell.borders.right,
                    &cell.borders.bottom,
                    &cell.borders.left,
                ]
                .into_iter()
                .any(|border| border.double_spacing > 0.0)
            })
        })
}
/// Named conversion reason: one `TABLESTYLE` field has no DXF group in the
/// writer this build uses.
pub(crate) const REASON_STYLE_TEXT_LOSSES: &str =
    "the table style's double-line border spacing is not written (the DXF writer emits no \
     style-border spacing group); re-import resolves it to its default. The style description \
     and the three row value sets do round-trip";
/// The text style each of the three row records points at.
pub(crate) struct RowTextStyle {
    pub(crate) style_name: String,
    pub(crate) handle: Handle,
}
/// Write (or reuse) the `TABLESTYLE` object `style` names and return its handle.
///
/// The object goes into the document's `ACAD_TABLESTYLE` dictionary — the place
/// AutoCAD and this reader look for it — with the three row value sets (data,
/// title, header) the display resolved. A record that already exists with the
/// **same** values is reused as is (the document's `Standard` object is created
/// by `CadDocument::new`); one with different values for the same name keeps the
/// first snapshot and reports the disagreement.
pub(crate) fn ensure_table_style(
    doc: &mut CadDocument,
    style: &TableStyleValues,
    linetypes: &BorderLineTypes,
) -> (Handle, Vec<String>) {
    let mut reasons = Vec::new();
    // Every row record names its own text style, so each distinct name must
    // exist in the STYLE table with a handle the record can point at.
    let mut resolved: Vec<RowTextStyle> = Vec::new();
    for kind in [
        TableRowKind::Data,
        TableRowKind::Title,
        TableRowKind::Header,
    ] {
        let row = style.row_style(kind);
        let text_style = if row.text_style_name.trim().is_empty() {
            "Standard".to_string()
        } else {
            row.text_style_name.trim().to_string()
        };
        let (_name, notes) = ensure_text_style(doc, &text_style, None);
        reasons.extend(notes);
        let handle = text_style_handle(doc, &text_style);
        resolved.push(RowTextStyle {
            style_name: text_style,
            handle,
        });
    }

    match existing_table_style_handle(doc, &style.name) {
        Some(handle) => {
            let existing = doc.objects.get(&handle).and_then(|object| match object {
                ObjectType::TableStyle(existing) => Some(existing.as_ref()),
                _ => None,
            });
            let matches = existing
                .is_some_and(|existing| table_style_matches(existing, style, &resolved, linetypes));
            let untouched_default = existing.is_some_and(is_document_default_style);
            if !matches && untouched_default {
                // The document's own `Standard` record (created by
                // `CadDocument::new`) has never been written by a table, so this
                // table's snapshot replaces it in place: the first table that
                // names a style owns that record.
                let mut record = table_style_record(style, &resolved, linetypes);
                record.handle = handle;
                record.owner_handle = existing
                    .map(|existing| existing.owner_handle)
                    .unwrap_or(Handle::NULL);
                doc.objects
                    .insert(handle, ObjectType::TableStyle(Box::new(record)));
                reasons.push(REASON_STYLE_TEXT_LOSSES.to_string());
            } else if !matches {
                reasons.push(format!(
                    "the TABLESTYLE record '{}' was written from another table's snapshot; this \
                     table's style values differ, so re-import resolves this table to the first \
                     snapshot",
                    style.name
                ));
            }
            (handle, reasons)
        }
        None => {
            let mut record = table_style_record(style, &resolved, linetypes);
            let handle = doc.allocate_handle();
            record.handle = handle;
            match table_style_dictionary(doc) {
                Some(owner) => {
                    record.owner_handle = owner;
                    if let Some(ObjectType::Dictionary(dictionary)) = doc.objects.get_mut(&owner) {
                        dictionary.add_entry(style.name.clone(), handle);
                    }
                }
                None => reasons.push(
                    "the ACAD_TABLESTYLE dictionary is missing; the TABLESTYLE record is written \
                     with a null owner"
                        .into(),
                ),
            }
            doc.objects
                .insert(handle, ObjectType::TableStyle(Box::new(record)));
            reasons.push(REASON_STYLE_TEXT_LOSSES.to_string());
            (handle, reasons)
        }
    }
}
/// The `ACAD_TABLESTYLE` dictionary handle, when the document has one.
pub(crate) fn table_style_dictionary(doc: &CadDocument) -> Option<Handle> {
    let root = doc.header.named_objects_dict_handle;
    match doc.objects.get(&root) {
        Some(ObjectType::Dictionary(dictionary)) => dictionary
            .entries
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("ACAD_TABLESTYLE"))
            .map(|(_, handle)| *handle),
        _ => None,
    }
}
/// The handle of the `TABLESTYLE` record already carrying `name`.
pub(crate) fn existing_table_style_handle(doc: &CadDocument, name: &str) -> Option<Handle> {
    doc.objects
        .iter()
        .find_map(|(handle, object)| match object {
            ObjectType::TableStyle(style) if style.name.eq_ignore_ascii_case(name) => Some(*handle),
            _ => None,
        })
}
/// The handle of a text-style table entry, allocating one when it has none.
///
/// The DXF writer only fills null table-entry handles on its own copy, so a
/// style reference needs a stable value here.
pub(crate) fn text_style_handle(doc: &mut CadDocument, name: &str) -> Handle {
    let needs_handle = doc
        .text_styles
        .get(name)
        .map(|entry| entry.handle.is_null())
        .unwrap_or(false);
    if needs_handle {
        let handle = doc.allocate_handle();
        if let Some(entry) = doc.text_styles.get_mut(name) {
            entry.handle = handle;
        }
    }
    doc.text_styles
        .get(name)
        .map(|entry| entry.handle)
        .unwrap_or(Handle::NULL)
}
