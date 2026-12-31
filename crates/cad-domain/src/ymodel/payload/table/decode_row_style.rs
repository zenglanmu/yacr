#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_row_style(value: &Value) -> Result<TableRowStyle, PayloadError> {
    let mut reader = ObjectReader::new(value, "row_style")?;
    let format = match reader.raw_if_present("format") {
        None | Some(Value::Null) => TableCellFormat::general(),
        Some(value) => decode_cell_format(&value)?,
    };
    // Minor 115: absent/null row text angle is 0.0.
    let rotation = match reader.raw_if_present("rotation") {
        None | Some(Value::Null) => 0.0,
        Some(value) => json::decode_f64(&value)?,
    };
    let row = TableRowStyle {
        text_height: reader.f64("text_height")?,
        text_style_name: reader.string("text_style_name")?,
        alignment: decode_alignment(&reader.take("alignment")?)?,
        borders: decode_borders(&reader.take("borders")?)?,
        text_color: reader.opt_u8x3("text_color")?,
        fill_color: reader.opt_u8x3("fill_color")?,
        format,
        rotation,
    };
    reader.finish()?;
    Ok(row)
}

// ---------------------------------------------------------------------------
// Margin overrides.
// ---------------------------------------------------------------------------
pub(crate) fn encode_margin_entry(address: (usize, usize), margins: TableCellMargins) -> Value {
    fields(vec![
        ("row", Value::from(address.0 as u64)),
        ("column", Value::from(address.1 as u64)),
        ("left", json::encode_opt_f64(margins.left)),
        ("top", json::encode_opt_f64(margins.top)),
        ("right", json::encode_opt_f64(margins.right)),
        ("bottom", json::encode_opt_f64(margins.bottom)),
    ])
}
pub(crate) fn decode_margin_entry(
    value: &Value,
) -> Result<((usize, usize), TableCellMargins), PayloadError> {
    let mut reader = ObjectReader::new(value, "margin")?;
    let address = (reader.usize("row")?, reader.usize("column")?);
    let margins = TableCellMargins {
        left: reader.opt_f64("left")?,
        top: reader.opt_f64("top")?,
        right: reader.opt_f64("right")?,
        bottom: reader.opt_f64("bottom")?,
    };
    reader.finish()?;
    Ok((address, margins))
}

// ---------------------------------------------------------------------------
// Derived display cache.
// ---------------------------------------------------------------------------
pub(crate) fn encode_appearance(appearance: &TableDisplayAppearance) -> Value {
    fields(vec![
        ("color", encode_color(appearance.color)),
        (
            "lineweight_hundredths",
            appearance
                .lineweight_hundredths
                .map_or(Value::Null, Value::from),
        ),
    ])
}
pub(crate) fn decode_appearance(value: &Value) -> Result<TableDisplayAppearance, PayloadError> {
    let mut reader = ObjectReader::new(value, "appearance")?;
    let appearance = TableDisplayAppearance {
        color: reader.opt_u8x3("color")?,
        lineweight_hundredths: reader.opt_u16("lineweight_hundredths")?,
    };
    reader.finish()?;
    Ok(appearance)
}
pub(crate) fn decode_display(
    value: &Value,
) -> Result<(Vec<SemanticGeometry>, Vec<TableDisplayAppearance>), PayloadError> {
    let mut reader = ObjectReader::new(value, "display")?;
    let raw_geometry = reader.take("geometry")?;
    let geometry = match &raw_geometry {
        Value::Array(items) => items
            .iter()
            .map(super::super::decode)
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(PayloadError::new("display.geometry: expected an array"));
        }
    };
    let raw_appearance = reader.take("appearance")?;
    let appearance = match &raw_appearance {
        Value::Array(items) => items
            .iter()
            .map(decode_appearance)
            .collect::<Result<Vec<_>, _>>()?,
        _ => {
            return Err(PayloadError::new("display.appearance: expected an array"));
        }
    };
    reader.finish()?;
    if geometry.len() != appearance.len() {
        return Err(PayloadError::new(format!(
            "display: {} primitives but {} appearances (they are stored in lockstep)",
            geometry.len(),
            appearance.len()
        )));
    }
    Ok((geometry, appearance))
}
