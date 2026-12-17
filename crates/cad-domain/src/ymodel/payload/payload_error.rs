#![allow(unused_imports, unused_macros)]
use super::*;

/// A payload codec failure.
///
/// The message always names the class (or nested shape) and field; it is the
/// diagnostic a connector or the store surfaces as
/// `ymodel.invalid_document`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadError {
    message: String,
}
impl PayloadError {
    /// A failure with its own message.
    pub fn new(message: impl Into<String>) -> Self {
        PayloadError {
            message: message.into(),
        }
    }

    /// A failure inside `context` (a class or field name).
    pub(crate) fn with(context: &str, error: impl fmt::Display) -> Self {
        PayloadError::new(format!("{context}: {error}"))
    }

    /// The message, for callers that map it onto a stable marker.
    pub fn message(&self) -> &str {
        &self.message
    }
}
impl fmt::Display for PayloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for PayloadError {}
impl From<JsonError> for PayloadError {
    fn from(error: JsonError) -> Self {
        PayloadError::new(error.to_string())
    }
}
/// Encode one semantic geometry as its payload object.
pub fn encode(geometry: &SemanticGeometry) -> Value {
    match geometry {
        SemanticGeometry::Line { start, end } => basic::encode_line(*start, *end),
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => basic::encode_polyline(points, bulges, *closed, *width),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => basic::encode_circle(*center, *normal, *radius),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => basic::encode_arc(*center, *normal, *radius, *start, *sweep),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => basic::encode_ellipse(*center, *normal, *major_axis, *ratio, *start, *sweep),
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => basic::encode_spline(*degree, knots, control_points, weights, *closed),
        SemanticGeometry::Point(point) => basic::encode_point(*point),
        SemanticGeometry::Mesh(mesh) => mesh::encode_mesh(mesh),
        SemanticGeometry::Body3d(body) => mesh::encode_body(body),
        SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        } => basic::encode_insert(block.0, transform, attributes),
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            mirrored,
        } => basic::encode_text(
            text,
            *position,
            style.0,
            *height,
            *rotation,
            font.as_deref(),
            *h_align,
            *v_align,
            *wrap_width,
            *width_factor,
            line_spacing,
            *mirrored,
        ),
        SemanticGeometry::Shape {
            shape_name,
            code,
            position,
            size,
            rotation,
            font,
        } => basic::encode_shape(
            shape_name,
            *code,
            *position,
            *size,
            *rotation,
            font.as_deref(),
        ),
        SemanticGeometry::Opaque {
            type_key,
            version,
            payload,
        } => basic::encode_opaque(type_key, *version, payload),
        SemanticGeometry::Compound(children) => basic::encode_compound(children),
        SemanticGeometry::Dimension(dimension) => dimension::encode_dimension(dimension),
        SemanticGeometry::Hatch(hatch) => hatch::encode_hatch(hatch),
        SemanticGeometry::MultiLeader(multileader) => multileader::encode_multileader(multileader),
        SemanticGeometry::Table(table) => table::encode_table(table),
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            file,
            clip,
            visible,
            adjust,
        } => basic::encode_image(
            *origin,
            *u,
            *v,
            *pixels,
            file.as_deref(),
            clip.as_ref(),
            *visible,
            adjust,
        ),
        SemanticGeometry::Mask { boundary, inverted } => basic::encode_mask(boundary, *inverted),
        SemanticGeometry::AttributeDefinition(definition) => {
            attribute::encode_attribute_definition(definition)
        }
        SemanticGeometry::PointCloud {
            resource,
            transform,
            bounds_min,
            bounds_max,
            point_count,
            visible,
        } => basic::encode_pointcloud(
            resource.as_deref(),
            transform,
            *bounds_min,
            *bounds_max,
            *point_count,
            *visible,
        ),
    }
}
/// Decode a payload object into a semantic geometry.
///
/// An unknown `class`, a missing field or an extra field is an error; nothing is
/// defaulted.
pub fn decode(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let class = ObjectReader::new(value, "geometry")?.class()?.to_string();
    match class.as_str() {
        "cad:Line" => basic::decode_line(value),
        "cad:Polyline" => basic::decode_polyline(value),
        "cad:Circle" => basic::decode_circle(value),
        "cad:Arc" => basic::decode_arc(value),
        "cad:Ellipse" => basic::decode_ellipse(value),
        "cad:Spline" => basic::decode_spline(value),
        "cad:Point" => basic::decode_point(value),
        "cad:Mesh" => mesh::decode_mesh(value).map(SemanticGeometry::Mesh),
        "cad:Body3d" => mesh::decode_body(value),
        "cad:Insert" => basic::decode_insert(value),
        "cad:Text" => basic::decode_text(value),
        "cad:Shape" => basic::decode_shape(value),
        "cad:Opaque" => basic::decode_opaque(value),
        "cad:Compound" => basic::decode_compound(value),
        "cad:Dimension" => dimension::decode_dimension(value),
        "cad:Hatch" => hatch::decode_hatch(value),
        "cad:MultiLeader" => multileader::decode_multileader(value),
        "cad:Table" => table::decode_table(value),
        "cad:Image" => basic::decode_image(value),
        "cad:Mask" => basic::decode_mask(value),
        "cad:AttributeDefinition" => attribute::decode_attribute_definition(value),
        "cad:PointCloud" => basic::decode_pointcloud(value),
        other => Err(PayloadError::new(format!(
            "unknown element class {other:?} (this build models 22 geometry classes)"
        ))),
    }
}
/// Build one payload object: the `class` key plus the descriptor's fields.
pub(crate) fn object(class: &'static str, fields: Vec<(&'static str, Value)>) -> Value {
    let mut map = Map::new();
    map.insert("class".to_string(), Value::String(class.to_string()));
    for (name, value) in fields {
        let previous = map.insert(name.to_string(), value);
        debug_assert!(previous.is_none(), "duplicate payload field {name}");
    }
    Value::Object(map)
}
/// Build a nested object: the given fields only, **no** `class` key.
///
/// Only a top-level element payload carries `class`; a nested value (a
/// transform matrix object, a hatch plane, a table cell) is a plain object.
pub(crate) fn fields(fields: Vec<(&'static str, Value)>) -> Value {
    let mut map = Map::new();
    for (name, value) in fields {
        let previous = map.insert(name.to_string(), value);
        debug_assert!(previous.is_none(), "duplicate payload field {name}");
    }
    Value::Object(map)
}
/// Encode one `IdRef` field: the persistent identifier as a JSON number.
///
/// The writer only ever sees ids the allocator minted (`seq <= MAX_SEQ`);
/// `PersistentId::expect` panics on a sequence this format cannot store, which
/// is a programming error, not a document one.
pub(crate) fn id_ref_value(kind: IdKind, seq: u128) -> Value {
    Value::Number(Number::from(PersistentId::expect(kind, seq).raw()))
}

// ---------------------------------------------------------------------------
// Typed reads. `json` supplies the numeric codecs; the shapes below are the
// geometry-level ones, so they live beside the payload codecs that use them.
// ---------------------------------------------------------------------------
