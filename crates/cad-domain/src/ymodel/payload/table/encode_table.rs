#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_table(table: &TableGeometry) -> Value {
    let (geometry, appearance) = table.display_parts();
    object(
        "cad:Table",
        vec![
            ("frame", encode_frame(table.frame())),
            (
                "columns",
                Value::Array(table.columns().iter().map(encode_column).collect()),
            ),
            (
                "rows",
                Value::Array(table.rows().iter().map(encode_row).collect()),
            ),
            ("style", encode_style(table.style())),
            (
                "margins",
                Value::Array(
                    table
                        .margin_overrides()
                        .map(|(address, margins)| encode_margin_entry(address, margins))
                        .collect(),
                ),
            ),
            ("name", Value::String(table.name().to_string())),
            (
                "description",
                Value::String(table.description().to_string()),
            ),
            (
                "display",
                fields(vec![
                    (
                        "geometry",
                        Value::Array(geometry.iter().map(super::super::encode).collect()),
                    ),
                    (
                        "appearance",
                        Value::Array(appearance.iter().map(encode_appearance).collect()),
                    ),
                ]),
            ),
        ],
    )
}
pub(crate) fn decode_table(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Table")?;
    let frame = decode_frame(&reader.take("frame")?)?;
    let raw_columns = reader.take("columns")?;
    let columns = match &raw_columns {
        Value::Array(items) => items.iter().map(decode_column).collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("cad:Table.columns: expected an array"));
        }
    };
    let raw_rows = reader.take("rows")?;
    let rows = match &raw_rows {
        Value::Array(items) => items.iter().map(decode_row).collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("cad:Table.rows: expected an array"));
        }
    };
    let style = decode_style(&reader.take("style")?)?;
    let raw_margins = reader.take("margins")?;
    let margins = match &raw_margins {
        Value::Array(items) => items
            .iter()
            .map(decode_margin_entry)
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(PayloadError::new(
                "cad:Table.margins: expected an array of addressed cells",
            ));
        }
    };
    let name = reader.string("name")?;
    let description = reader.string("description")?;
    let display = decode_display(&reader.take("display")?)?;
    reader.finish()?;
    Ok(SemanticGeometry::Table(Box::new(
        TableGeometry::from_persisted(
            frame,
            columns,
            rows,
            style,
            margins,
            name,
            description,
            display.0,
            display.1,
        ),
    )))
}

// ---------------------------------------------------------------------------
// Frame, columns, rows and cells.
// ---------------------------------------------------------------------------
pub(crate) fn encode_frame(frame: TableFrame) -> Value {
    fields(vec![
        ("origin", json::encode_point3(frame.origin)),
        ("horizontal", json::encode_point3(frame.horizontal)),
        ("normal", json::encode_point3(frame.normal)),
    ])
}
pub(crate) fn decode_frame(value: &Value) -> Result<TableFrame, PayloadError> {
    let mut reader = ObjectReader::new(value, "frame")?;
    let frame = TableFrame {
        origin: reader.point3("origin")?,
        horizontal: reader.point3("horizontal")?,
        normal: reader.point3("normal")?,
    };
    reader.finish()?;
    Ok(frame)
}
pub(crate) fn encode_column(column: &TableColumnGeometry) -> Value {
    fields(vec![
        ("width", json::encode_f64(column.width)),
        ("name", Value::String(column.name.clone())),
    ])
}
pub(crate) fn decode_column(value: &Value) -> Result<TableColumnGeometry, PayloadError> {
    let mut reader = ObjectReader::new(value, "column")?;
    let column = TableColumnGeometry {
        width: reader.f64("width")?,
        name: reader.string("name")?,
    };
    reader.finish()?;
    Ok(column)
}
pub(crate) fn encode_row(row: &TableRowGeometry) -> Value {
    fields(vec![
        ("height", json::encode_f64(row.height)),
        (
            "cells",
            Value::Array(row.cells.iter().map(encode_cell).collect()),
        ),
    ])
}
pub(crate) fn decode_row(value: &Value) -> Result<TableRowGeometry, PayloadError> {
    let mut reader = ObjectReader::new(value, "row")?;
    let height = reader.f64("height")?;
    let raw_cells = reader.take("cells")?;
    let cells = match &raw_cells {
        Value::Array(items) => items.iter().map(decode_cell).collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("row.cells: expected an array"));
        }
    };
    reader.finish()?;
    Ok(TableRowGeometry { height, cells })
}
pub(crate) fn encode_cell(cell: &TableCellGeometry) -> Value {
    let mut out = vec![
        ("text", Value::String(cell.text.clone())),
        ("text_height", json::encode_f64(cell.text_height)),
        ("style_name", Value::String(cell.style_name.clone())),
        (
            "style",
            super::super::id_ref_value(crate::ymodel::id::IdKind::Style, cell.style.0),
        ),
        (
            "font",
            cell.font
                .as_ref()
                .map_or(Value::Null, |font| Value::String(font.clone())),
        ),
        ("alignment", encode_alignment(cell.alignment)),
        ("rotation", json::encode_f64(cell.rotation)),
        ("merge_width", Value::from(cell.merge_width)),
        ("merge_height", Value::from(cell.merge_height)),
        ("borders", encode_borders(&cell.borders)),
        ("text_color", encode_color(cell.text_color)),
        ("fill_color", encode_color(cell.fill_color)),
    ];
    // Minor 65: the format triple and the state byte are sparse — omitted when
    // they hold their pre-format defaults so an ordinary table keeps its exact
    // pre-65 bytes and minor.
    if cell.format != TableCellFormat::default() {
        out.push(("format", encode_cell_format(&cell.format)));
    }
    if cell.state.bits() != 0 {
        out.push(("state", Value::from(cell.state.bits())));
    }
    fields(out)
}
pub(crate) fn encode_cell_format(format: &TableCellFormat) -> Value {
    fields(vec![
        ("data_type", Value::String(format.data_type.clone())),
        ("unit_type", Value::String(format.unit_type.clone())),
        ("format_string", Value::String(format.format_string.clone())),
    ])
}
pub(crate) fn decode_cell_format(value: &Value) -> Result<TableCellFormat, PayloadError> {
    let mut reader = ObjectReader::new(value, "cell format")?;
    let format = TableCellFormat::new(
        reader.string("data_type")?,
        reader.string("unit_type")?,
        reader.string("format_string")?,
    );
    reader.finish()?;
    Ok(format)
}
fn decode_cell_state(value: &Value) -> Result<TableCellState, PayloadError> {
    match value {
        Value::Number(number) => number
            .as_u64()
            .and_then(|bits| u8::try_from(bits).ok())
            .map(TableCellState::from_bits),
        _ => None,
    }
    .ok_or_else(|| PayloadError::new("cell.state: expected an integer 0..=255"))
}
pub(crate) fn decode_cell(value: &Value) -> Result<TableCellGeometry, PayloadError> {
    let mut reader = ObjectReader::new(value, "cell")?;
    let cell = TableCellGeometry {
        text: reader.string("text")?,
        text_height: reader.f64("text_height")?,
        style_name: reader.string("style_name")?,
        style: crate::StyleId(reader.id_seq("style", crate::ymodel::id::IdKind::Style)?),
        font: reader.opt_string("font")?,
        alignment: decode_alignment(&reader.take("alignment")?)?,
        rotation: reader.f64("rotation")?,
        merge_width: reader.u32("merge_width")?,
        merge_height: reader.u32("merge_height")?,
        borders: decode_borders(&reader.take("borders")?)?,
        text_color: reader.opt_u8x3("text_color")?,
        fill_color: reader.opt_u8x3("fill_color")?,
        format: match reader.raw_if_present("format") {
            None | Some(Value::Null) => TableCellFormat::default(),
            Some(value) => decode_cell_format(&value)?,
        },
        state: match reader.raw_if_present("state") {
            None | Some(Value::Null) => TableCellState::NONE,
            Some(value) => decode_cell_state(&value)?,
        },
    };
    reader.finish()?;
    Ok(cell)
}

// ---------------------------------------------------------------------------
// Alignment, borders and colour.
// ---------------------------------------------------------------------------
pub(crate) fn encode_alignment(alignment: TableCellAlignment) -> Value {
    fields(vec![
        (
            "horizontal",
            Value::String(
                match alignment.horizontal {
                    TableCellAlignH::Left => "left",
                    TableCellAlignH::Center => "center",
                    TableCellAlignH::Right => "right",
                }
                .to_string(),
            ),
        ),
        (
            "vertical",
            Value::String(
                match alignment.vertical {
                    TableCellAlignV::Top => "top",
                    TableCellAlignV::Middle => "middle",
                    TableCellAlignV::Bottom => "bottom",
                }
                .to_string(),
            ),
        ),
    ])
}
pub(crate) fn decode_alignment(value: &Value) -> Result<TableCellAlignment, PayloadError> {
    let mut reader = ObjectReader::new(value, "alignment")?;
    let horizontal = match reader.string("horizontal")?.as_str() {
        "left" => TableCellAlignH::Left,
        "center" => TableCellAlignH::Center,
        "right" => TableCellAlignH::Right,
        other => {
            return Err(PayloadError::new(format!(
                "alignment.horizontal: unknown alignment {other:?}"
            )));
        }
    };
    let vertical = match reader.string("vertical")?.as_str() {
        "top" => TableCellAlignV::Top,
        "middle" => TableCellAlignV::Middle,
        "bottom" => TableCellAlignV::Bottom,
        other => {
            return Err(PayloadError::new(format!(
                "alignment.vertical: unknown alignment {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(TableCellAlignment {
        horizontal,
        vertical,
    })
}
pub(crate) fn encode_borders(borders: &TableCellBorders) -> Value {
    fields(vec![
        ("top", encode_border(&borders.top)),
        ("right", encode_border(&borders.right)),
        ("bottom", encode_border(&borders.bottom)),
        ("left", encode_border(&borders.left)),
    ])
}
pub(crate) fn decode_borders(value: &Value) -> Result<TableCellBorders, PayloadError> {
    let mut reader = ObjectReader::new(value, "borders")?;
    let borders = TableCellBorders {
        top: decode_border(&reader.take("top")?)?,
        right: decode_border(&reader.take("right")?)?,
        bottom: decode_border(&reader.take("bottom")?)?,
        left: decode_border(&reader.take("left")?)?,
    };
    reader.finish()?;
    Ok(borders)
}
pub(crate) fn encode_border(border: &TableBorder) -> Value {
    let mut out = vec![
        ("visible", Value::Bool(border.visible)),
        ("double_spacing", json::encode_f64(border.double_spacing)),
        ("color", encode_color(border.color)),
        (
            "lineweight_hundredths",
            border
                .lineweight_hundredths
                .map_or(Value::Null, Value::from),
        ),
    ];
    // Minor 115: the resolved line-type name is sparse — omitted when the
    // source carried no named line type so an ordinary border keeps its exact
    // pre-115 payload.
    if let Some(linetype) = &border.linetype {
        out.push(("linetype", Value::String(linetype.clone())));
    }
    fields(out)
}
pub(crate) fn decode_border(value: &Value) -> Result<TableBorder, PayloadError> {
    let mut reader = ObjectReader::new(value, "border")?;
    let linetype = match reader.raw_if_present("linetype") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) => Some(name),
        Some(_) => {
            return Err(PayloadError::new(
                "border.linetype: expected a string or null",
            ));
        }
    };
    let border = TableBorder {
        visible: reader.bool("visible")?,
        double_spacing: reader.f64("double_spacing")?,
        color: reader.opt_u8x3("color")?,
        lineweight_hundredths: reader.opt_u16("lineweight_hundredths")?,
        linetype,
    };
    reader.finish()?;
    Ok(border)
}
pub(crate) fn encode_color(color: Option<[u8; 3]>) -> Value {
    color.map_or(Value::Null, |color| {
        Value::Array(color.iter().map(|byte| Value::from(*byte)).collect())
    })
}

// ---------------------------------------------------------------------------
// Style snapshot and row value sets.
// ---------------------------------------------------------------------------
pub(crate) fn encode_style(style: &TableStyleValues) -> Value {
    let mut out = vec![
        ("name", Value::String(style.name.clone())),
        ("description", Value::String(style.description.clone())),
        (
            "horizontal_margin",
            json::encode_f64(style.horizontal_margin),
        ),
        ("vertical_margin", json::encode_f64(style.vertical_margin)),
        ("text_height", json::encode_f64(style.text_height)),
        (
            "text_style_name",
            Value::String(style.text_style_name.clone()),
        ),
        ("borders", encode_borders(&style.borders)),
        (
            "data_row_alignment",
            encode_alignment(style.data_row_alignment),
        ),
        ("text_color", encode_color(style.text_color)),
        ("fill_color", encode_color(style.fill_color)),
        (
            "title_row",
            style
                .title_row
                .as_ref()
                .map_or(Value::Null, encode_row_style),
        ),
        (
            "header_row",
            style
                .header_row
                .as_ref()
                .map_or(Value::Null, encode_row_style),
        ),
        ("title_suppressed", Value::Bool(style.title_suppressed)),
        ("header_suppressed", Value::Bool(style.header_suppressed)),
    ];
    // Minor 69: both keys are sparse — omitted at their default so an ordinary
    // table keeps its exact pre-69 payload and minor.
    if style.direction != TableDirection::Down {
        out.push((
            "direction",
            Value::String(style.direction.label().to_string()),
        ));
    }
    if style.data_row_format != TableCellFormat::default() {
        out.push((
            "data_row_format",
            encode_cell_format(&style.data_row_format),
        ));
    }
    // Minor 115: the data row's text angle is sparse (0 is the default).
    if style.data_row_rotation != 0.0 {
        out.push((
            "data_row_rotation",
            json::encode_f64(style.data_row_rotation),
        ));
    }
    fields(out)
}
pub(crate) fn decode_style(value: &Value) -> Result<TableStyleValues, PayloadError> {
    let mut reader = ObjectReader::new(value, "style")?;
    let name = reader.string("name")?;
    let description = reader.string("description")?;
    let horizontal_margin = reader.f64("horizontal_margin")?;
    let vertical_margin = reader.f64("vertical_margin")?;
    let text_height = reader.f64("text_height")?;
    let text_style_name = reader.string("text_style_name")?;
    let borders = decode_borders(&reader.take("borders")?)?;
    let data_row_alignment = decode_alignment(&reader.take("data_row_alignment")?)?;
    let text_color = reader.opt_u8x3("text_color")?;
    let fill_color = reader.opt_u8x3("fill_color")?;
    let title_row = match reader.take("title_row")? {
        Value::Null => None,
        value => Some(decode_row_style(&value)?),
    };
    let header_row = match reader.take("header_row")? {
        Value::Null => None,
        value => Some(decode_row_style(&value)?),
    };
    let title_suppressed = reader.bool("title_suppressed")?;
    let header_suppressed = reader.bool("header_suppressed")?;
    // Minor 69: absent (or null) direction/format default to Down/General.
    let direction = match reader.raw_if_present("direction") {
        None | Some(Value::Null) => TableDirection::Down,
        Some(Value::String(token)) => TableDirection::from_label(&token).ok_or_else(|| {
            PayloadError::new(format!(
                "style.direction: unknown table direction {token:?} (expected `down` or `up`)"
            ))
        })?,
        Some(_) => {
            return Err(PayloadError::new(
                "style.direction: expected a string token",
            ));
        }
    };
    let data_row_format = match reader.raw_if_present("data_row_format") {
        None | Some(Value::Null) => TableCellFormat::general(),
        Some(value) => decode_cell_format(&value)?,
    };
    // Minor 115: absent/null data-row rotation is 0.0.
    let data_row_rotation = match reader.raw_if_present("data_row_rotation") {
        None | Some(Value::Null) => 0.0,
        Some(value) => json::decode_f64(&value)?,
    };
    reader.finish()?;
    Ok(TableStyleValues {
        name,
        description,
        horizontal_margin,
        vertical_margin,
        text_height,
        text_style_name,
        borders,
        data_row_alignment,
        text_color,
        fill_color,
        data_row_format,
        data_row_rotation,
        title_row,
        header_row,
        title_suppressed,
        header_suppressed,
        direction,
    })
}
pub(crate) fn encode_row_style(row: &TableRowStyle) -> Value {
    let mut out = vec![
        ("text_height", json::encode_f64(row.text_height)),
        (
            "text_style_name",
            Value::String(row.text_style_name.clone()),
        ),
        ("alignment", encode_alignment(row.alignment)),
        ("borders", encode_borders(&row.borders)),
        ("text_color", encode_color(row.text_color)),
        ("fill_color", encode_color(row.fill_color)),
    ];
    // Minor 69: the row's data format is sparse.
    if row.format != TableCellFormat::default() {
        out.push(("format", encode_cell_format(&row.format)));
    }
    // Minor 115: the row's text angle is sparse (0 is the default).
    if row.rotation != 0.0 {
        out.push(("rotation", json::encode_f64(row.rotation)));
    }
    fields(out)
}
