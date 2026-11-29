#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_line(start: Point3, end: Point3) -> Value {
    object(
        "cad:Line",
        vec![
            ("start", json::encode_point3(start)),
            ("end", json::encode_point3(end)),
        ],
    )
}
pub(crate) fn decode_line(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Line")?;
    let start = reader.point3("start")?;
    let end = reader.point3("end")?;
    reader.finish()?;
    Ok(SemanticGeometry::Line { start, end })
}
pub(crate) fn encode_polyline(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    width: f64,
) -> Value {
    object(
        "cad:Polyline",
        vec![
            ("points", encode_vec_point3(points)),
            ("bulges", encode_vec_f64(bulges)),
            ("closed", Value::Bool(closed)),
            ("width", json::encode_f64(width)),
        ],
    )
}
pub(crate) fn decode_polyline(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Polyline")?;
    let points = reader.vec_point3("points")?;
    let bulges = reader.vec_f64("bulges")?;
    let closed = reader.bool("closed")?;
    let width = reader.f64("width")?;
    reader.finish()?;
    Ok(SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width,
    })
}
pub(crate) fn encode_circle(center: Point3, normal: Point3, radius: f64) -> Value {
    object(
        "cad:Circle",
        vec![
            ("center", json::encode_point3(center)),
            ("normal", json::encode_point3(normal)),
            ("radius", json::encode_f64(radius)),
        ],
    )
}
pub(crate) fn decode_circle(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Circle")?;
    let center = reader.point3("center")?;
    let normal = reader.point3("normal")?;
    let radius = reader.f64("radius")?;
    reader.finish()?;
    Ok(SemanticGeometry::Circle {
        center,
        normal,
        radius,
    })
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_arc(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> Value {
    object(
        "cad:Arc",
        vec![
            ("center", json::encode_point3(center)),
            ("normal", json::encode_point3(normal)),
            ("radius", json::encode_f64(radius)),
            ("start", json::encode_f64(start)),
            ("sweep", json::encode_f64(sweep)),
        ],
    )
}
pub(crate) fn decode_arc(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Arc")?;
    let center = reader.point3("center")?;
    let normal = reader.point3("normal")?;
    let radius = reader.f64("radius")?;
    let start = reader.f64("start")?;
    let sweep = reader.f64("sweep")?;
    reader.finish()?;
    Ok(SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    })
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_ellipse(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> Value {
    object(
        "cad:Ellipse",
        vec![
            ("center", json::encode_point3(center)),
            ("normal", json::encode_point3(normal)),
            ("major_axis", json::encode_point3(major_axis)),
            ("ratio", json::encode_f64(ratio)),
            ("start", json::encode_f64(start)),
            ("sweep", json::encode_f64(sweep)),
        ],
    )
}
pub(crate) fn decode_ellipse(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Ellipse")?;
    let center = reader.point3("center")?;
    let normal = reader.point3("normal")?;
    let major_axis = reader.point3("major_axis")?;
    let ratio = reader.f64("ratio")?;
    let start = reader.f64("start")?;
    let sweep = reader.f64("sweep")?;
    reader.finish()?;
    Ok(SemanticGeometry::Ellipse {
        center,
        normal,
        major_axis,
        ratio,
        start,
        sweep,
    })
}
pub(crate) fn encode_spline(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    closed: bool,
) -> Value {
    object(
        "cad:Spline",
        vec![
            ("degree", Value::from(degree)),
            ("knots", encode_vec_f64(knots)),
            ("control_points", encode_vec_point3(control_points)),
            ("weights", encode_vec_f64(weights)),
            ("closed", Value::Bool(closed)),
        ],
    )
}
pub(crate) fn decode_spline(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Spline")?;
    let degree = reader.u32("degree")?;
    let knots = reader.vec_f64("knots")?;
    let control_points = reader.vec_point3("control_points")?;
    let weights = reader.vec_f64("weights")?;
    let closed = reader.bool("closed")?;
    reader.finish()?;
    Ok(SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        closed,
    })
}
pub(crate) fn encode_point(point: Point3) -> Value {
    object("cad:Point", vec![("point", json::encode_point3(point))])
}
pub(crate) fn decode_point(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Point")?;
    let point = reader.point3("point")?;
    reader.finish()?;
    Ok(SemanticGeometry::Point(point))
}

// ---------------------------------------------------------------------------
// Insert / transform.
// ---------------------------------------------------------------------------
pub(crate) fn encode_insert(
    block: u128,
    transform: &Transform3,
    attributes: &[crate::AttributeValue],
) -> Value {
    let mut entries = vec![
        ("block", id_ref_value(IdKind::Block, block)),
        ("transform", encode_transform3(transform)),
    ];
    // ADR-0055: the list is omitted when empty, so a minor-13 reader sees the
    // two-field object it models. A present non-empty list is a minor-14 row.
    if !attributes.is_empty() {
        entries.push((
            "attributes",
            super::super::attribute::encode_attribute_values(attributes),
        ));
    }
    object("cad:Insert", entries)
}
pub(crate) fn decode_insert(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Insert")?;
    let block = reader.id_seq("block", IdKind::Block)?;
    let transform = decode_transform3(&reader.take("transform")?)?;
    // Absent `attributes` is `[]` (a minor-13 row); a present key must be an
    // array — `"attributes": null` is refused rather than guessed.
    let attributes = match reader.raw_if_present("attributes") {
        None => Vec::new(),
        Some(Value::Null) => {
            return Err(PayloadError::new(
                "cad:Insert.attributes: expected an array, not null",
            ));
        }
        Some(value) => {
            super::super::attribute::decode_attribute_values(&value, "cad:Insert.attributes")?
        }
    };
    reader.finish()?;
    Ok(SemanticGeometry::Insert {
        block: BlockId(block),
        transform,
        attributes,
    })
}
/// `Transform3` as `{"matrix": [[f64; 4]; 4]}` (row-major, as the type stores
/// it).
pub(crate) fn encode_transform3(transform: &Transform3) -> Value {
    let rows: Vec<Value> = transform
        .matrix
        .iter()
        .map(|row| Value::Array(row.iter().map(|value| json::encode_f64(*value)).collect()))
        .collect();
    // A plain nested object: only element payloads carry a `class` key.
    let mut map = serde_json::Map::new();
    map.insert("matrix".to_string(), Value::Array(rows));
    Value::Object(map)
}
pub(crate) fn decode_transform3(value: &Value) -> Result<Transform3, PayloadError> {
    let mut reader = ObjectReader::new(value, "transform")?;
    let raw = reader.take("matrix")?;
    reader.finish()?;
    let rows = match &raw {
        Value::Array(rows) if rows.len() == 4 => rows,
        _ => {
            return Err(PayloadError::new(
                "transform.matrix: expected four rows of four numbers",
            ));
        }
    };
    let mut matrix = [[0.0f64; 4]; 4];
    for (row_index, row) in rows.iter().enumerate() {
        let cells = match row {
            Value::Array(cells) if cells.len() == 4 => cells,
            _ => {
                return Err(PayloadError::new(
                    "transform.matrix: expected four rows of four numbers",
                ));
            }
        };
        for (column, cell) in cells.iter().enumerate() {
            matrix[row_index][column] = json::decode_f64(cell)
                .map_err(|error| PayloadError::with("transform.matrix", error))?;
        }
    }
    Ok(Transform3 { matrix })
}

// ---------------------------------------------------------------------------
// Text / shape.
// ---------------------------------------------------------------------------
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_text(
    text: &str,
    position: Point3,
    style: u128,
    height: f64,
    rotation: f64,
    font: Option<&str>,
    h_align: TextAlignH,
    v_align: TextAlignV,
    wrap_width: Option<f64>,
    width_factor: f64,
    line_spacing: &TextLineSpacing,
    mirrored: bool,
) -> Value {
    let mut fields = vec![
        ("text", Value::String(text.to_string())),
        ("position", json::encode_point3(position)),
        ("style", id_ref_value(IdKind::Style, style)),
        ("height", json::encode_f64(height)),
        ("rotation", json::encode_f64(rotation)),
        (
            "font",
            font.map_or(Value::Null, |font| Value::String(font.to_string())),
        ),
        ("h_align", encode_align_h(h_align)),
        ("v_align", align_v_token(v_align)),
        ("wrap_width", json::encode_opt_f64(wrap_width)),
        ("width_factor", json::encode_f64(width_factor)),
        ("line_spacing", encode_line_spacing(line_spacing)),
    ];
    // Minor 15: the MIRRTEXT glyph-mirror flag. It is omitted when false so an
    // ordinary document stays byte-compatible with the minor-14 payload and a
    // minor-14 reader (which refuses unknown keys) can still open it.
    if mirrored {
        fields.push(("mirrored", Value::Bool(true)));
    }
    object("cad:Text", fields)
}
pub(crate) fn decode_text(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Text")?;
    let text = reader.string("text")?;
    let position = reader.point3("position")?;
    let style = reader.id_seq("style", IdKind::Style)?;
    let height = reader.f64("height")?;
    let rotation = reader.f64("rotation")?;
    let font = reader.opt_string("font")?;
    let h_align = decode_align_h(&reader.take("h_align")?)?;
    let v_align = decode_align_v(&reader.take("v_align")?)?;
    let wrap_width = reader.opt_f64("wrap_width")?;
    let width_factor = reader.f64("width_factor")?;
    let line_spacing = decode_line_spacing(&reader.take("line_spacing")?)?;
    let mirrored = reader.boolean_if_present("mirrored")?;
    reader.finish()?;
    Ok(SemanticGeometry::Text {
        text,
        position,
        style: StyleId(style),
        height,
        rotation,
        font,
        h_align,
        v_align,
        wrap_width,
        width_factor,
        line_spacing,
        mirrored,
    })
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_shape(
    shape_name: &str,
    code: u32,
    position: Point3,
    size: f64,
    rotation: f64,
    font: Option<&str>,
) -> Value {
    object(
        "cad:Shape",
        vec![
            ("shape_name", Value::String(shape_name.to_string())),
            ("code", Value::from(code)),
            ("position", json::encode_point3(position)),
            ("size", json::encode_f64(size)),
            ("rotation", json::encode_f64(rotation)),
            (
                "font",
                font.map_or(Value::Null, |font| Value::String(font.to_string())),
            ),
        ],
    )
}
pub(crate) fn decode_shape(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Shape")?;
    let shape_name = reader.string("shape_name")?;
    let code = reader.u32("code")?;
    let position = reader.point3("position")?;
    let size = reader.f64("size")?;
    let rotation = reader.f64("rotation")?;
    let font = reader.opt_string("font")?;
    reader.finish()?;
    Ok(SemanticGeometry::Shape {
        shape_name,
        code,
        position,
        size,
        rotation,
        font,
    })
}

// ---------------------------------------------------------------------------
// Opaque / compound.
// ---------------------------------------------------------------------------
pub(crate) fn encode_opaque(type_key: &str, version: u32, payload: &[u8]) -> Value {
    object(
        "cad:Opaque",
        vec![
            ("type_key", Value::String(type_key.to_string())),
            ("version", Value::from(version)),
            ("payload", Value::String(super::super::encode_hex(payload))),
        ],
    )
}
