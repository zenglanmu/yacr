#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_root_extras(root: &MLeaderRootExtras) -> Value {
    fields(vec![
        ("root_index", Value::from(root.root_index as u64)),
        ("content_valid", Value::Bool(root.content_valid)),
        ("unknown", Value::Bool(root.unknown)),
        (
            "text_attachment_direction",
            Value::from(root.text_attachment_direction),
        ),
        (
            "breaks",
            Value::Array(root.breaks.iter().map(encode_break).collect()),
        ),
    ])
}
pub(crate) fn decode_root_extras(value: &Value) -> Result<MLeaderRootExtras, PayloadError> {
    let mut reader = ObjectReader::new(value, "root_extras")?;
    let root = MLeaderRootExtras {
        root_index: reader.usize("root_index")?,
        content_valid: reader.bool("content_valid")?,
        unknown: reader.bool("unknown")?,
        text_attachment_direction: reader.i16("text_attachment_direction")?,
        breaks: decode_breaks(&reader.take("breaks")?)?,
    };
    reader.finish()?;
    Ok(root)
}
pub(crate) fn encode_line_extras(line: &MLeaderLineExtras) -> Value {
    fields(vec![
        ("root_index", Value::from(line.root_index as u64)),
        ("line_index", Value::from(line.line_index as u64)),
        ("segment_index", Value::from(line.segment_index)),
        (
            "breaks",
            Value::Array(line.breaks.iter().map(encode_line_break).collect()),
        ),
        ("break_info_count", Value::from(line.break_info_count)),
        (
            "legacy_breaks",
            Value::Array(line.legacy_breaks.iter().map(encode_break).collect()),
        ),
        ("line_color", encode_color(line.line_color)),
        (
            "line_type_handle",
            line.line_type_handle.map_or(Value::Null, Value::from),
        ),
        ("line_weight", Value::from(line.line_weight)),
    ])
}
pub(crate) fn decode_line_extras(value: &Value) -> Result<MLeaderLineExtras, PayloadError> {
    let mut reader = ObjectReader::new(value, "line_extras")?;
    let raw_breaks = reader.take("breaks")?;
    let breaks = match &raw_breaks {
        Value::Array(items) => items
            .iter()
            .map(decode_line_break)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("line_extras.breaks: expected an array"));
        }
    };
    let line = MLeaderLineExtras {
        root_index: reader.usize("root_index")?,
        line_index: reader.usize("line_index")?,
        segment_index: reader.i32("segment_index")?,
        breaks,
        break_info_count: reader.i32("break_info_count")?,
        legacy_breaks: decode_breaks(&reader.take("legacy_breaks")?)?,
        line_color: decode_color(&reader.take("line_color")?)?,
        line_type_handle: reader.opt_u64("line_type_handle")?,
        line_weight: reader.i16("line_weight")?,
    };
    reader.finish()?;
    Ok(line)
}
pub(crate) fn encode_line_break(record: &MLeaderLineBreak) -> Value {
    fields(vec![
        ("segment_index", Value::from(record.segment_index)),
        (
            "points",
            Value::Array(record.points.iter().map(encode_break).collect()),
        ),
    ])
}
pub(crate) fn decode_line_break(value: &Value) -> Result<MLeaderLineBreak, PayloadError> {
    let mut reader = ObjectReader::new(value, "line_break")?;
    let record = MLeaderLineBreak {
        segment_index: reader.i32("segment_index")?,
        points: decode_breaks(&reader.take("points")?)?,
    };
    reader.finish()?;
    Ok(record)
}
pub(crate) fn encode_break(break_: &MLeaderBreak) -> Value {
    fields(vec![
        ("start", json::encode_point3(break_.start)),
        ("end", json::encode_point3(break_.end)),
    ])
}
pub(crate) fn decode_break(value: &Value) -> Result<MLeaderBreak, PayloadError> {
    let mut reader = ObjectReader::new(value, "break")?;
    let break_ = MLeaderBreak {
        start: reader.point3("start")?,
        end: reader.point3("end")?,
    };
    reader.finish()?;
    Ok(break_)
}
pub(crate) fn decode_breaks(value: &Value) -> Result<Vec<MLeaderBreak>, PayloadError> {
    let Value::Array(items) = value else {
        return Err(PayloadError::new("breaks: expected an array"));
    };
    items.iter().map(decode_break).collect()
}
pub(crate) fn encode_color(color: MLeaderColor) -> Value {
    fields(vec![
        ("index", color.index.map_or(Value::Null, Value::from)),
        (
            "true_color",
            color.true_color.map_or(Value::Null, Value::from),
        ),
    ])
}
pub(crate) fn decode_color(value: &Value) -> Result<MLeaderColor, PayloadError> {
    let mut reader = ObjectReader::new(value, "line_color")?;
    let index = reader.opt_u16("index")?;
    let true_color = reader.opt_i32("true_color")?;
    reader.finish()?;
    Ok(MLeaderColor { index, true_color })
}
pub(crate) fn encode_background(background: &MLeaderBackground) -> Value {
    fields(vec![
        ("fill_enabled", Value::Bool(background.fill_enabled)),
        ("mask_fill_on", Value::Bool(background.mask_fill_on)),
        ("fill_color", encode_color(background.fill_color)),
        ("scale_factor", json::encode_f64(background.scale_factor)),
        ("transparency", Value::from(background.transparency)),
    ])
}
pub(crate) fn decode_background(value: &Value) -> Result<MLeaderBackground, PayloadError> {
    let mut reader = ObjectReader::new(value, "background")?;
    let background = MLeaderBackground {
        fill_enabled: reader.bool("fill_enabled")?,
        mask_fill_on: reader.bool("mask_fill_on")?,
        fill_color: decode_color(&reader.take("fill_color")?)?,
        scale_factor: reader.f64("scale_factor")?,
        transparency: reader.i32("transparency")?,
    };
    reader.finish()?;
    Ok(background)
}
pub(crate) fn encode_columns(columns: &MLeaderColumns) -> Value {
    fields(vec![
        ("column_type", Value::from(columns.column_type)),
        ("width", json::encode_f64(columns.width)),
        ("gutter", json::encode_f64(columns.gutter)),
        ("flow_reversed", Value::Bool(columns.flow_reversed)),
        ("sizes", super::super::basic::encode_vec_f64(&columns.sizes)),
    ])
}
pub(crate) fn decode_columns(value: &Value) -> Result<MLeaderColumns, PayloadError> {
    let mut reader = ObjectReader::new(value, "columns")?;
    let columns = MLeaderColumns {
        column_type: reader.i16("column_type")?,
        width: reader.f64("width")?,
        gutter: reader.f64("gutter")?,
        flow_reversed: reader.bool("flow_reversed")?,
        sizes: reader.vec_f64("sizes")?,
    };
    reader.finish()?;
    Ok(columns)
}

// ---------------------------------------------------------------------------
// Plane frame.
// ---------------------------------------------------------------------------
pub(crate) fn encode_plane(plane: PlaneFrame) -> Value {
    fields(vec![
        ("origin", json::encode_point3(plane.origin)),
        ("u", json::encode_point3(plane.u)),
        ("v", json::encode_point3(plane.v)),
        ("normal_reversed", Value::Bool(plane.normal_reversed)),
    ])
}
pub(crate) fn decode_plane(value: &Value) -> Result<PlaneFrame, PayloadError> {
    let mut reader = ObjectReader::new(value, "plane")?;
    let plane = PlaneFrame {
        origin: reader.point3("origin")?,
        u: reader.point3("u")?,
        v: reader.point3("v")?,
        normal_reversed: reader.bool("normal_reversed")?,
    };
    reader.finish()?;
    Ok(plane)
}
