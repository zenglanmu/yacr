#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn decode_opaque(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Opaque")?;
    let type_key = reader.string("type_key")?;
    let version = reader.u32("version")?;
    let payload = reader.hex_bytes("payload")?;
    reader.finish()?;
    Ok(SemanticGeometry::Opaque {
        type_key,
        version,
        payload,
    })
}
pub(crate) fn encode_compound(children: &[SemanticGeometry]) -> Value {
    object(
        "cad:Compound",
        vec![(
            "children",
            Value::Array(children.iter().map(super::super::encode).collect()),
        )],
    )
}
pub(crate) fn decode_compound(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Compound")?;
    let children = reader.vec_geometry("children")?;
    reader.finish()?;
    Ok(SemanticGeometry::Compound(children))
}

// ---------------------------------------------------------------------------
// Image / mask.
// ---------------------------------------------------------------------------
#[allow(clippy::too_many_arguments)]
pub(crate) fn encode_image(
    origin: Point3,
    u: Point3,
    v: Point3,
    pixels: [f64; 2],
    file: Option<&str>,
    clip: Option<&ImageClip>,
    visible: bool,
    adjust: &ImageAdjust,
) -> Value {
    object(
        "cad:Image",
        vec![
            ("origin", json::encode_point3(origin)),
            ("u", json::encode_point3(u)),
            ("v", json::encode_point3(v)),
            ("pixels", json::encode_f64x2(pixels)),
            (
                "file",
                file.map_or(Value::Null, |file| Value::String(file.to_string())),
            ),
            ("clip", clip.map_or(Value::Null, encode_image_clip)),
            ("visible", Value::Bool(visible)),
            ("adjust", encode_image_adjust(adjust)),
        ],
    )
}
pub(crate) fn decode_image(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Image")?;
    let origin = reader.point3("origin")?;
    let u = reader.point3("u")?;
    let v = reader.point3("v")?;
    let pixels = reader.f64x2("pixels")?;
    let file = reader.opt_string("file")?;
    let clip = match reader.take("clip")? {
        Value::Null => None,
        value => Some(decode_image_clip(&value)?),
    };
    let visible = reader.bool("visible")?;
    let adjust = decode_image_adjust(&reader.take("adjust")?)?;
    reader.finish()?;
    Ok(SemanticGeometry::Image {
        origin,
        u,
        v,
        pixels,
        file,
        clip,
        visible,
        adjust,
    })
}
pub(crate) fn encode_image_clip(clip: &ImageClip) -> Value {
    fields(vec![
        (
            "vertices",
            Value::Array(
                clip.vertices
                    .iter()
                    .map(|vertex| json::encode_f64x2(*vertex))
                    .collect(),
            ),
        ),
        ("inside", Value::Bool(clip.inside)),
    ])
}
pub(crate) fn decode_image_clip(value: &Value) -> Result<ImageClip, PayloadError> {
    let mut reader = ObjectReader::new(value, "clip")?;
    let vertices = reader.vec_f64x2("vertices")?;
    let inside = reader.bool("inside")?;
    reader.finish()?;
    Ok(ImageClip { vertices, inside })
}
pub(crate) fn encode_image_adjust(adjust: &ImageAdjust) -> Value {
    fields(vec![
        ("brightness", Value::from(adjust.brightness)),
        ("contrast", Value::from(adjust.contrast)),
        ("fade", Value::from(adjust.fade)),
        ("monochrome", Value::Bool(adjust.monochrome)),
    ])
}
pub(crate) fn decode_image_adjust(value: &Value) -> Result<ImageAdjust, PayloadError> {
    let mut reader = ObjectReader::new(value, "adjust")?;
    let brightness = reader.u8("brightness")?;
    let contrast = reader.u8("contrast")?;
    let fade = reader.u8("fade")?;
    let monochrome = reader.bool("monochrome")?;
    reader.finish()?;
    Ok(ImageAdjust {
        brightness,
        contrast,
        fade,
        monochrome,
    })
}
pub(crate) fn encode_mask(boundary: &[Point3], inverted: bool) -> Value {
    object(
        "cad:Mask",
        vec![
            ("boundary", encode_vec_point3(boundary)),
            ("inverted", Value::Bool(inverted)),
        ],
    )
}
pub(crate) fn decode_mask(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Mask")?;
    let boundary = reader.vec_point3("boundary")?;
    let inverted = reader.bool("inverted")?;
    reader.finish()?;
    Ok(SemanticGeometry::Mask { boundary, inverted })
}

// ---------------------------------------------------------------------------
// Shared encoders for the family modules.
// ---------------------------------------------------------------------------
pub(crate) fn encode_vec_point3(points: &[Point3]) -> Value {
    Value::Array(
        points
            .iter()
            .map(|point| json::encode_point3(*point))
            .collect(),
    )
}
pub(crate) fn encode_vec_f64(values: &[f64]) -> Value {
    Value::Array(
        values
            .iter()
            .map(|value| json::encode_f64(*value))
            .collect(),
    )
}
pub(crate) fn encode_line_spacing(spacing: &TextLineSpacing) -> Value {
    fields(vec![
        ("factor", json::encode_f64(spacing.factor)),
        (
            "style",
            Value::String(
                match spacing.style {
                    TextLineSpacingStyle::AtLeast => "at_least",
                    TextLineSpacingStyle::Exactly => "exactly",
                }
                .to_string(),
            ),
        ),
    ])
}
pub(crate) fn decode_line_spacing(value: &Value) -> Result<TextLineSpacing, PayloadError> {
    let mut reader = ObjectReader::new(value, "line_spacing")?;
    let factor = reader.f64("factor")?;
    let style = match reader.take("style")? {
        Value::String(token) => match token.as_str() {
            "at_least" => TextLineSpacingStyle::AtLeast,
            "exactly" => TextLineSpacingStyle::Exactly,
            other => {
                return Err(PayloadError::new(format!(
                    "line_spacing.style: unknown spacing style {other:?}"
                )));
            }
        },
        _ => {
            return Err(PayloadError::new(
                "line_spacing.style: expected a string token",
            ));
        }
    };
    reader.finish()?;
    Ok(TextLineSpacing { factor, style })
}
pub(crate) fn encode_align_h(align: TextAlignH) -> Value {
    Value::String(
        match align {
            TextAlignH::Left => "left",
            TextAlignH::Center => "center",
            TextAlignH::Right => "right",
        }
        .to_string(),
    )
}
pub(crate) fn decode_align_h(value: &Value) -> Result<TextAlignH, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "left" => Ok(TextAlignH::Left),
            "center" => Ok(TextAlignH::Center),
            "right" => Ok(TextAlignH::Right),
            other => Err(PayloadError::new(format!(
                "h_align: unknown horizontal alignment {other:?}"
            ))),
        },
        _ => Err(PayloadError::new("h_align: expected a string token")),
    }
}
pub(crate) fn align_v_token(align: TextAlignV) -> Value {
    Value::String(
        match align {
            TextAlignV::Baseline => "baseline",
            TextAlignV::Bottom => "bottom",
            TextAlignV::Middle => "middle",
            TextAlignV::Top => "top",
        }
        .to_string(),
    )
}
pub(crate) fn decode_align_v(value: &Value) -> Result<TextAlignV, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "baseline" => Ok(TextAlignV::Baseline),
            "bottom" => Ok(TextAlignV::Bottom),
            "middle" => Ok(TextAlignV::Middle),
            "top" => Ok(TextAlignV::Top),
            other => Err(PayloadError::new(format!(
                "v_align: unknown vertical alignment {other:?}"
            ))),
        },
        _ => Err(PayloadError::new("v_align: expected a string token")),
    }
}
