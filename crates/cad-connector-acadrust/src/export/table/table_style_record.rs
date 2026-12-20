#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the `TABLESTYLE` record from the entity's snapshot.
///
/// One `AcDbTableStyle` row record per row type, written in the order the DXF
/// reader expects them back (data, title, header), which is also the order
/// acadrust's writer emits them in.
pub(crate) fn table_style_record(
    style: &TableStyleValues,
    text_styles: &[RowTextStyle],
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
    write_row_style(data, &style.data_row(), &text_styles[0]);
    // The inside borders are the separators between cells of a range; the model
    // has one border set per cell edge, so the inside edges repeat the row's
    // outer edges rather than being left at the record default.
    data.horizontal_inside_border = table_cell_border(style.borders.bottom);
    data.vertical_inside_border = table_cell_border(style.borders.right);
    let title = &mut record.title_row_style;
    write_row_style(
        title,
        &style.row_style(TableRowKind::Title),
        &text_styles[1],
    );
    title.horizontal_inside_border =
        table_cell_border(style.row_style(TableRowKind::Title).borders.bottom);
    title.vertical_inside_border =
        table_cell_border(style.row_style(TableRowKind::Title).borders.right);
    let header = &mut record.header_row_style;
    write_row_style(
        header,
        &style.row_style(TableRowKind::Header),
        &text_styles[2],
    );
    header.horizontal_inside_border =
        table_cell_border(style.row_style(TableRowKind::Header).borders.bottom);
    header.vertical_inside_border =
        table_cell_border(style.row_style(TableRowKind::Header).borders.right);
    record
}
/// Copy one neutral row value set into an `AcDbTableStyle` row record.
pub(crate) fn write_row_style(
    target: &mut acadrust::objects::RowCellStyle,
    row: &TableRowStyle,
    text_style: &RowTextStyle,
) {
    target.text_height = row.text_height;
    target.text_style_name = text_style.style_name.clone();
    target.text_style_handle = (!text_style.handle.is_null()).then_some(text_style.handle);
    target.alignment = acadrust::objects::CellAlignment::from(row.alignment.dxf_code() as i16);
    target.top_border = table_cell_border(row.borders.top);
    target.right_border = table_cell_border(row.borders.right);
    target.bottom_border = table_cell_border(row.borders.bottom);
    target.left_border = table_cell_border(row.borders.left);
    target.text_color = dxf_color(row.text_color);
    target.fill_color = dxf_color(row.fill_color);
    target.fill_enabled = row.fill_color.is_some();
    let format = crate::table_cell_format_dxf::cell_format_to_dxf(&row.format);
    target.data_type = format.data_type;
    target.unit_type = format.unit_type;
    target.format_string = format.format_string;
}
/// One style-object border from the resolved edge.
pub(crate) fn table_cell_border(border: TableBorder) -> TableCellBorder {
    let mut out = TableCellBorder::new();
    out.is_invisible = !border.visible;
    out.double_line_spacing = border.double_spacing;
    out.color = dxf_color(border.color);
    out.line_weight = dxf_lineweight(border.lineweight_hundredths);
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
        && row_style_matches(&existing.data_row_style, &style.data_row(), &text_styles[0])
        && row_style_matches(
            &existing.title_row_style,
            &style.row_style(TableRowKind::Title),
            &text_styles[1],
        )
        && row_style_matches(
            &existing.header_row_style,
            &style.row_style(TableRowKind::Header),
            &text_styles[2],
        )
}
/// Compare one written row record on the fields the writer emits.
pub(crate) fn row_style_matches(
    existing: &acadrust::objects::RowCellStyle,
    row: &TableRowStyle,
    text_style: &RowTextStyle,
) -> bool {
    existing.text_height == row.text_height
        && existing
            .text_style_name
            .eq_ignore_ascii_case(&text_style.style_name)
        && i32::from(existing.alignment as i16) == row.alignment.dxf_code()
        && existing.text_color == dxf_color(row.text_color)
        && {
            let format = crate::table_cell_format_dxf::cell_format_to_dxf(&row.format);
            existing.data_type == format.data_type
                && existing.unit_type == format.unit_type
                && existing.format_string == format.format_string
        }
        && (existing.fill_enabled, existing.fill_color)
            == (row.fill_color.is_some(), dxf_color(row.fill_color))
        && border_matches(&existing.top_border, row.borders.top)
        && border_matches(&existing.right_border, row.borders.right)
        && border_matches(&existing.bottom_border, row.borders.bottom)
        && border_matches(&existing.left_border, row.borders.left)
}
/// Compare only the border fields the writer emits: visibility, colour and
/// lineweight. The style object's double-line spacing has no group in this
/// writer, so comparing it would report a difference that no re-import can ever
/// reproduce.
pub(crate) fn border_matches(existing: &TableCellBorder, border: TableBorder) -> bool {
    existing.is_invisible == !border.visible
        && existing.color == dxf_color(border.color)
        && existing.line_weight == dxf_lineweight(border.lineweight_hundredths)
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
        && !row.top_border.is_invisible
        && !row.right_border.is_invisible
        && !row.bottom_border.is_invisible
        && !row.left_border.is_invisible
        && row.top_border.color == default.top_border.color
        && row.right_border.color == default.right_border.color
        && row.bottom_border.color == default.bottom_border.color
        && row.left_border.color == default.left_border.color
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
/// (63/283), the four edge visibilities (285/286/288/289), colours (65-69) and
/// lineweights (275-279), which is exactly what the model resolved (a symbolic
/// `ByBlock` / no-fill value is written for an absent override). The cell's own
/// text rotation rides on the cell record itself (group 145). A doubled edge also
/// writes its `double_spacing` and the `Double` border type, so a reader that
/// looks at the record sees the values this build resolved — the DXF **writer**
/// emits no per-cell `GRIDFORMAT`, which the entity's conversion reason states.
pub(crate) fn apply_cell(target: &mut TableCell, cell: &TableCellGeometry) {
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
    let apply = |border: TableBorder| {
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
        out
    };
    style.top_border = apply(cell.borders.top);
    style.right_border = apply(cell.borders.right);
    style.bottom_border = apply(cell.borders.bottom);
    style.left_border = apply(cell.borders.left);
    // The four edges are marked applied because that is the record a writer that
    // emits per-cell borders would need. The DXF writer this build links against
    // emits no per-cell GRIDFORMAT at all, which the entity's conversion reason
    // states; keeping the record complete means a reader that does see a
    // `CellStyle` reads the values this build resolved, not defaults.
    style.applied_border_edges =
        CellEdgeFlags::TOP | CellEdgeFlags::RIGHT | CellEdgeFlags::BOTTOM | CellEdgeFlags::LEFT;
    target.style = Some(style);
}
