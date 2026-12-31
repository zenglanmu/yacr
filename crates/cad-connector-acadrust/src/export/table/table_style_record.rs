#![allow(unused_imports, unused_macros)]
use super::*;
use acadrust::{CadDocument, Handle};

/// Resolved line-type handles for the border line-type names of one table.
///
/// The map is keyed by the trimmed lowercase name. `None` means the name is not
/// in the document's `LINETYPE` table: the caller reports that gap and the
/// border keeps the default (null/ByBlock) handle instead of a fabricated one.
pub(crate) type BorderLineTypes = std::collections::BTreeMap<String, Option<Handle>>;

/// Resolve every border line-type name on `table` (cells and all three style
/// rows) against the exported document's `LINETYPE` table.
///
/// A name that resolves gets its table entry's handle (allocating one when the
/// entry has none, the same rule the MLEADERSTYLE exporter uses); a name the
/// table does not contain is left `None` and named in the returned notes, so
/// the border keeps its existing default and the report says why it could not
/// be written back.
pub(crate) fn resolve_table_border_linetypes(
    doc: &mut CadDocument,
    table: &TableGeometry,
) -> (BorderLineTypes, Vec<String>) {
    let mut names: Vec<String> = Vec::new();
    let mut collect = |border: &TableBorder| {
        if let Some(name) = &border.linetype {
            names.push(name.clone());
        }
    };
    for row in table.rows() {
        for cell in &row.cells {
            collect(&cell.borders.top);
            collect(&cell.borders.right);
            collect(&cell.borders.bottom);
            collect(&cell.borders.left);
        }
    }
    for kind in [
        TableRowKind::Data,
        TableRowKind::Title,
        TableRowKind::Header,
    ] {
        let row = table.style().row_style(kind);
        collect(&row.borders.top);
        collect(&row.borders.right);
        collect(&row.borders.bottom);
        collect(&row.borders.left);
    }
    drop(collect);
    let mut map = BorderLineTypes::new();
    let mut notes = Vec::new();
    for name in names {
        let trimmed = name.trim();
        let key = trimmed.to_ascii_lowercase();
        if map.contains_key(&key) {
            continue;
        }
        if trimmed.is_empty() {
            map.insert(key, None);
            continue;
        }
        let found = doc
            .line_types
            .iter()
            .find(|linetype| linetype.name.eq_ignore_ascii_case(trimmed))
            .map(|linetype| linetype.name.clone());
        match found {
            Some(found) => {
                let handle = ensure_border_linetype_handle(doc, &found);
                map.insert(key, Some(handle));
            }
            None => {
                notes.push(format!(
                    "the table border line type '{}' is not in the exported LINETYPE table; the \
                     border keeps its default line type instead of a dangling handle",
                    trimmed
                ));
                map.insert(key, None);
            }
        }
    }
    (map, notes)
}
/// Ensure a line-type table entry has a non-null handle and return it.
fn ensure_border_linetype_handle(doc: &mut CadDocument, name: &str) -> Handle {
    if let Some(linetype) = doc.line_types.get(name) {
        if !linetype.handle.is_null() {
            return linetype.handle;
        }
    }
    let handle = doc.allocate_handle();
    if let Some(linetype) = doc.line_types.get_mut(name) {
        linetype.handle = handle;
    }
    handle
}
/// The handle a stored border line-type name resolves to, or the default null
/// handle when the name is absent or was not found in the `LINETYPE` table.
pub(crate) fn border_linetype_handle(border: &TableBorder, linetypes: &BorderLineTypes) -> Handle {
    border
        .linetype
        .as_ref()
        .and_then(|name| linetypes.get(&name.trim().to_ascii_lowercase()))
        .copied()
        .flatten()
        .unwrap_or(Handle::NULL)
}
/// Build the `TABLESTYLE` record from the entity's snapshot.
///
/// One `AcDbTableStyle` row record per row type, written in the order the DXF
/// reader expects them back (data, title, header), which is also the order
/// acadrust's writer emits them in.
pub(crate) fn table_style_record(
    style: &TableStyleValues,
    text_styles: &[RowTextStyle],
    linetypes: &BorderLineTypes,
) -> AcadTableStyle {
    let mut record = AcadTableStyle::new(&style.name);
    record.description = style.description.clone();
    record.horizontal_margin = style.horizontal_margin;
    record.vertical_margin = style.vertical_margin;
    record.title_suppressed = style.title_suppressed;
    record.header_suppressed = style.header_suppressed;
    record.flow_direction = match style.direction {
        TableDirection::Up => acadrust::objects::TableFlowDirection::Up,
        TableDirection::Down => acadrust::objects::TableFlowDirection::Down,
    };
    let data = &mut record.data_row_style;
    write_row_style(data, &style.data_row(), &text_styles[0], linetypes);
    // The inside borders are the separators between cells of a range; the model
    // has one border set per cell edge, so the inside edges repeat the row's
    // outer edges rather than being left at the record default.
    data.horizontal_inside_border = table_cell_border(&style.borders.bottom, linetypes);
    data.vertical_inside_border = table_cell_border(&style.borders.right, linetypes);
    let title = &mut record.title_row_style;
    write_row_style(
        title,
        &style.row_style(TableRowKind::Title),
        &text_styles[1],
        linetypes,
    );
    title.horizontal_inside_border = table_cell_border(
        &style.row_style(TableRowKind::Title).borders.bottom,
        linetypes,
    );
    title.vertical_inside_border = table_cell_border(
        &style.row_style(TableRowKind::Title).borders.right,
        linetypes,
    );
    let header = &mut record.header_row_style;
    write_row_style(
        header,
        &style.row_style(TableRowKind::Header),
        &text_styles[2],
        linetypes,
    );
    header.horizontal_inside_border = table_cell_border(
        &style.row_style(TableRowKind::Header).borders.bottom,
        linetypes,
    );
    header.vertical_inside_border = table_cell_border(
        &style.row_style(TableRowKind::Header).borders.right,
        linetypes,
    );
    record
}
/// Copy one neutral row value set into an `AcDbTableStyle` row record.
pub(crate) fn write_row_style(
    target: &mut acadrust::objects::RowCellStyle,
    row: &TableRowStyle,
    text_style: &RowTextStyle,
    linetypes: &BorderLineTypes,
) {
    target.text_height = row.text_height;
    target.text_style_name = text_style.style_name.clone();
    target.text_style_handle = (!text_style.handle.is_null()).then_some(text_style.handle);
    target.alignment = acadrust::objects::CellAlignment::from(row.alignment.dxf_code() as i16);
    target.top_border = table_cell_border(&row.borders.top, linetypes);
    target.right_border = table_cell_border(&row.borders.right, linetypes);
    target.bottom_border = table_cell_border(&row.borders.bottom, linetypes);
    target.left_border = table_cell_border(&row.borders.left, linetypes);
    target.text_color = dxf_color(row.text_color);
    target.fill_color = dxf_color(row.fill_color);
    target.fill_enabled = row.fill_color.is_some();
    target.rotation = row.rotation;
    let format = crate::table_cell_format_dxf::cell_format_to_dxf(&row.format);
    target.data_type = format.data_type;
    target.unit_type = format.unit_type;
    target.format_string = format.format_string;
}
/// One style-object border from the resolved edge.
pub(crate) fn table_cell_border(
    border: &TableBorder,
    linetypes: &BorderLineTypes,
) -> TableCellBorder {
    let mut out = TableCellBorder::new();
    out.is_invisible = !border.visible;
    out.double_line_spacing = border.double_spacing;
    out.color = dxf_color(border.color);
    out.line_weight = dxf_lineweight(border.lineweight_hundredths);
    out.line_type = border_linetype_handle(border, linetypes);
    out
}
/// The DXF colour for one stored sRGB value: the nearest ACI index, or `ByBlock`
/// (the neutral "inherit" value) when the model stores no override.
///
/// The cell/row colour groups carry an ACI index; a true colour would need the
/// paired `420`-`427` groups, which the entity-cell writer does not emit for a
/// plain TABLE. Writing the nearest index keeps the record self-consistent (the
/// style-object writer emits index `7` for any `Color::Rgb`), so the colour is
/// canonicalised here, once, and the conversion reason names it.
pub(crate) fn dxf_color(rgb: Option<[u8; 3]>) -> acadrust::Color {
    match rgb {
        None => acadrust::Color::ByBlock,
        Some([r, g, b]) => acadrust::Color::Index(
            acadrust::Color::Rgb { r, g, b }
                .approximate_index()
                .clamp(1, 255) as u8,
        ),
    }
}
/// The DXF lineweight for a stored 1/100 mm weight: the same integer, or
/// `ByLayer` (the neutral "inherit" value) when the model stores none.
///
/// Written back **verbatim**: the DXF groups 275-279 carry a 1/100 mm integer,
/// so the stored value is the written value and no rounding happens on save.
/// `TableGeometry::new` refuses a weight outside the documented `0..=211` range;
/// an imported value is never silently clamped here.
pub(crate) fn dxf_lineweight(hundredths: Option<u16>) -> acadrust::LineWeight {
    match hundredths {
        None => acadrust::LineWeight::ByLayer,
        Some(value) => acadrust::LineWeight::Value(i16::try_from(value).unwrap_or(i16::MAX)),
    }
}
/// Whether an existing `TABLESTYLE` record already holds this snapshot.
///
/// All three row records are compared on the fields the writer emits, so a
/// record written from a *different* table's snapshot (including a different
/// title/header row set) is reported instead of silently reused.
pub(crate) fn table_style_matches(
    existing: &AcadTableStyle,
    style: &TableStyleValues,
    text_styles: &[RowTextStyle],
    linetypes: &BorderLineTypes,
) -> bool {
    existing.name.eq_ignore_ascii_case(&style.name)
        && existing.flow_direction
            == match style.direction {
                TableDirection::Up => acadrust::objects::TableFlowDirection::Up,
                TableDirection::Down => acadrust::objects::TableFlowDirection::Down,
            }
        && existing.horizontal_margin == style.horizontal_margin
        && existing.vertical_margin == style.vertical_margin
        && existing.title_suppressed == style.title_suppressed
        && existing.header_suppressed == style.header_suppressed
        && row_style_matches(
            &existing.data_row_style,
            &style.data_row(),
            &text_styles[0],
            linetypes,
        )
        && row_style_matches(
            &existing.title_row_style,
            &style.row_style(TableRowKind::Title),
            &text_styles[1],
            linetypes,
        )
        && row_style_matches(
            &existing.header_row_style,
            &style.row_style(TableRowKind::Header),
            &text_styles[2],
            linetypes,
        )
}
/// Compare one written row record on the fields the writer emits.
pub(crate) fn row_style_matches(
    existing: &acadrust::objects::RowCellStyle,
    row: &TableRowStyle,
    text_style: &RowTextStyle,
    linetypes: &BorderLineTypes,
) -> bool {
    existing.text_height == row.text_height
        && existing
            .text_style_name
            .eq_ignore_ascii_case(&text_style.style_name)
        && i32::from(existing.alignment as i16) == row.alignment.dxf_code()
        && existing.text_color == dxf_color(row.text_color)
        && existing.rotation == row.rotation
        && {
            let format = crate::table_cell_format_dxf::cell_format_to_dxf(&row.format);
            existing.data_type == format.data_type
                && existing.unit_type == format.unit_type
                && existing.format_string == format.format_string
        }
        && (existing.fill_enabled, existing.fill_color)
            == (row.fill_color.is_some(), dxf_color(row.fill_color))
        && border_matches(&existing.top_border, &row.borders.top, linetypes)
        && border_matches(&existing.right_border, &row.borders.right, linetypes)
        && border_matches(&existing.bottom_border, &row.borders.bottom, linetypes)
        && border_matches(&existing.left_border, &row.borders.left, linetypes)
}
/// Compare only the border fields the writer emits: visibility, colour,
/// lineweight and line type. The style object's double-line spacing has no
/// group in this writer, so comparing it would report a difference that no
/// re-import can ever reproduce.
pub(crate) fn border_matches(
    existing: &TableCellBorder,
    border: &TableBorder,
    linetypes: &BorderLineTypes,
) -> bool {
    existing.is_invisible == !border.visible
        && existing.color == dxf_color(border.color)
        && existing.line_weight == dxf_lineweight(border.lineweight_hundredths)
        && existing.line_type == border_linetype_handle(border, linetypes)
}
/// Whether a `TABLESTYLE` record is still the one `CadDocument::new` created.
///
/// The document's untouched `Standard` record is the place the first table's
/// snapshot is written; a record that no longer equals those defaults was
/// written by an earlier entity of this export and keeps its values. **All three**
/// row records are checked: a record whose title/header row was written by an
/// earlier table is not "untouched" even when its data row still matches.
pub(crate) fn is_document_default_style(style: &AcadTableStyle) -> bool {
    let default = AcadTableStyle::standard();
    style.name.eq_ignore_ascii_case(&default.name)
        && style.description.is_empty()
        && style.flow_direction == default.flow_direction
        && style.horizontal_margin == default.horizontal_margin
        && style.vertical_margin == default.vertical_margin
        && !style.title_suppressed
        && !style.header_suppressed
        && row_is_record_default(&style.data_row_style, &default.data_row_style)
        && row_is_record_default(&style.title_row_style, &default.title_row_style)
        && row_is_record_default(&style.header_row_style, &default.header_row_style)
}
/// Whether one row record still equals the `CadDocument::new` default for it.
pub(crate) fn row_is_record_default(
    row: &acadrust::objects::RowCellStyle,
    default: &acadrust::objects::RowCellStyle,
) -> bool {
    row.text_height == default.text_height
        && row
            .text_style_name
            .eq_ignore_ascii_case(&default.text_style_name)
        && row.alignment == default.alignment
        && row.text_color == default.text_color
        && row.fill_enabled == default.fill_enabled
        && row.fill_color == default.fill_color
        && row.rotation == default.rotation
        && !row.top_border.is_invisible
        && !row.right_border.is_invisible
        && !row.bottom_border.is_invisible
        && !row.left_border.is_invisible
        && row.top_border.color == default.top_border.color
        && row.right_border.color == default.right_border.color
        && row.bottom_border.color == default.bottom_border.color
        && row.left_border.color == default.left_border.color
        && row.top_border.line_type == default.top_border.line_type
        && row.right_border.line_type == default.right_border.line_type
        && row.bottom_border.line_type == default.bottom_border.line_type
        && row.left_border.line_type == default.left_border.line_type
        && row.data_type == default.data_type
        && row.unit_type == default.unit_type
        && row.format_string == default.format_string
}
/// Copy one cell into the acadrust cell record.
///
/// The borders, the text height/style, the cell alignment and the per-cell
/// appearance are written through a `CellStyle`: with `override_flags == 0` the
/// DXF writer emits the alignment (group 170), the text height/style (groups
/// 140/7), the content colour (64), the background colour and its enabled flag
/// (63/283), the four edge visibilities (285/286/288/289), colours (65-69),
/// lineweights (275-279) and line types (340) that the record carries, which is
/// exactly what the model resolved (a symbolic `ByBlock` / no-fill value is
/// written for an absent override). The cell's own text rotation rides on the
/// cell record itself (group 145). A doubled edge also writes its
/// `double_spacing` and the `Double` border type, so a reader that looks at the
/// record sees the values this build resolved — the DXF **writer** emits no
/// per-cell `GRIDFORMAT`, which the entity's conversion reason states.
pub(crate) fn apply_cell(
    target: &mut TableCell,
    cell: &TableCellGeometry,
    linetypes: &BorderLineTypes,
) {
    let dxf_format = crate::table_cell_format_dxf::cell_format_to_dxf(&cell.format);
    // A default `General`/`Unitless`/empty triple writes no format block, so an
    // ordinary cell keeps the pre-format DXF record exactly.
    let has_format = cell.format != TableCellFormat::default();
    if !cell.text.is_empty() {
        target.set_text(&cell.text);
        if let Some(content) = target.contents.first_mut() {
            content.text_height = cell.text_height;
            content.text_style_name = cell.style_name.clone();
        }
    }
    // The content format block (groups 92/93/300) is only emitted when the
    // content carries a format; set it on the first content when one exists and
    // always on the cell style override so an empty cell keeps its format too.
    if has_format {
        if let Some(content) = target.contents.first_mut() {
            content.format_value_data_type = dxf_format.data_type;
            content.format_value_unit_type = dxf_format.unit_type;
            content.value_format = dxf_format.format_string.clone();
        }
    }
    target.merge_width = cell.merge_width.max(1) as i32;
    target.merge_height = cell.merge_height.max(1) as i32;
    target.rotation = cell.rotation;
    target.state =
        CellStateFlags::from_bits_retain(crate::table_cell_format_dxf::state_to_dxf(cell.state));

    let mut style = CellStyle::new();
    style.text_style_name = cell.style_name.clone();
    style.text_height = cell.text_height;
    style.alignment = cell.alignment.dxf_code();
    if has_format {
        style.value_data_type = dxf_format.data_type;
        style.value_unit_type = dxf_format.unit_type;
        style.value_format = dxf_format.format_string;
    }
    style.content_color = dxf_color(cell.text_color);
    style.background_color = dxf_color(cell.fill_color);
    style.fill_enabled = cell.fill_color.is_some();
    let apply = |border: &TableBorder| {
        let mut out = acadrust::entities::CellBorder::new();
        out.invisible = !border.visible;
        out.double_spacing = border.double_spacing;
        out.border_type = if border.double_spacing > 0.0 {
            acadrust::entities::BorderType::Double
        } else {
            acadrust::entities::BorderType::Single
        };
        out.color = dxf_color(border.color);
        out.line_weight = dxf_lineweight(border.lineweight_hundredths);
        let handle = border_linetype_handle(border, linetypes);
        out.line_type_handle = (!handle.is_null()).then_some(handle);
        out
    };
    style.top_border = apply(&cell.borders.top);
    style.right_border = apply(&cell.borders.right);
    style.bottom_border = apply(&cell.borders.bottom);
    style.left_border = apply(&cell.borders.left);
    // The four edges are marked applied because that is the record a writer that
    // emits per-cell borders would need. The DXF writer this build links against
    // emits no per-cell GRIDFORMAT at all, which the entity's conversion reason
    // states; keeping the record complete means a reader that does see a
    // `CellStyle` reads the values this build resolved, not defaults.
    style.applied_border_edges =
        CellEdgeFlags::TOP | CellEdgeFlags::RIGHT | CellEdgeFlags::BOTTOM | CellEdgeFlags::LEFT;
    target.style = Some(style);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_styles() -> Vec<RowTextStyle> {
        (0..3)
            .map(|_| RowTextStyle {
                style_name: "Standard".into(),
                handle: Handle::NULL,
            })
            .collect()
    }

    fn table_with(border_linetype: Option<&str>, rotation: f64) -> TableGeometry {
        let mut style = TableStyleValues::standard();
        style.borders.top.linetype = border_linetype.map(str::to_string);
        style.data_row_rotation = rotation;
        let mut title = style.data_row();
        title.rotation = 0.5;
        style.set_row_style(TableRowKind::Title, title);
        let cell = TableCellGeometry {
            text: "x".into(),
            text_height: 2.5,
            style_name: "Standard".into(),
            style: StyleId(0),
            font: None,
            alignment: TableCellAlignment::DEFAULT,
            rotation: 0.0,
            merge_width: 1,
            merge_height: 1,
            borders: TableCellBorders::default(),
            text_color: None,
            fill_color: None,
            format: TableCellFormat::general(),
            state: TableCellState::NONE,
        };
        TableGeometry::from_import_with_style(
            TableParts {
                frame: TableFrame::default(),
                columns: vec![TableColumnGeometry {
                    width: 4.0,
                    name: "A".into(),
                }],
                rows: vec![TableRowGeometry {
                    height: 3.0,
                    cells: vec![cell],
                }],
                style_name: "Standard".into(),
                name: String::new(),
                description: String::new(),
            },
            style,
        )
    }

    #[test]
    fn a_border_line_type_name_resolves_to_the_linetype_handle_and_rotation_is_written() {
        let mut doc = CadDocument::new();
        doc.line_types
            .add_or_replace(acadrust::tables::LineType::new("DASHED"));
        let table = table_with(Some("DASHED"), 0.25);
        let (linetypes, notes) = resolve_table_border_linetypes(&mut doc, &table);
        assert!(notes.is_empty(), "{notes:?}");
        let handle = doc
            .line_types
            .get("DASHED")
            .expect("linetype table entry")
            .handle;
        assert!(!handle.is_null());
        assert_eq!(linetypes.get("dashed").copied().flatten(), Some(handle));

        let record = table_style_record(table.style(), &text_styles(), &linetypes);
        assert_eq!(record.data_row_style.rotation, 0.25);
        assert_eq!(record.data_row_style.top_border.line_type, handle);
        assert_eq!(record.title_row_style.rotation, 0.5);
        assert!(table_style_matches(
            &record,
            table.style(),
            &text_styles(),
            &linetypes
        ));
    }

    #[test]
    fn an_unknown_border_line_type_name_is_reported_and_keeps_the_default_handle() {
        let mut doc = CadDocument::new();
        let table = table_with(Some("MISSING_LTYPE"), 0.0);
        let (linetypes, notes) = resolve_table_border_linetypes(&mut doc, &table);
        assert_eq!(linetypes.get("missing_ltype").copied().flatten(), None);
        assert!(
            notes
                .iter()
                .any(|note| note.contains("MISSING_LTYPE") && note.contains("LINETYPE table")),
            "{notes:?}"
        );
        let mut row = acadrust::objects::RowCellStyle::new();
        write_row_style(
            &mut row,
            &table.style().data_row(),
            &text_styles()[0],
            &linetypes,
        );
        assert_eq!(row.top_border.line_type, Handle::NULL);
    }

    #[test]
    fn apply_cell_writes_the_linetype_handle_and_rotation() {
        let mut doc = CadDocument::new();
        doc.line_types
            .add_or_replace(acadrust::tables::LineType::new("DASHED"));
        let mut cell = TableCellGeometry {
            text: "x".into(),
            text_height: 2.5,
            style_name: "Standard".into(),
            style: StyleId(0),
            font: None,
            alignment: TableCellAlignment::DEFAULT,
            rotation: 0.125,
            merge_width: 1,
            merge_height: 1,
            borders: TableCellBorders::default(),
            text_color: None,
            fill_color: None,
            format: TableCellFormat::general(),
            state: TableCellState::NONE,
        };
        cell.borders.left.linetype = Some("DASHED".into());
        let table = table_with(Some("DASHED"), 0.0);
        let (linetypes, _notes) = resolve_table_border_linetypes(&mut doc, &table);
        let handle = doc
            .line_types
            .get("DASHED")
            .expect("linetype table entry")
            .handle;
        let mut target = acadrust::entities::TableCell::new();
        apply_cell(&mut target, &cell, &linetypes);
        assert_eq!(target.rotation, 0.125);
        let style = target.style.expect("cell style");
        assert_eq!(style.left_border.line_type_handle, Some(handle));
    }
}
