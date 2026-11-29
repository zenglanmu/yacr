#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_multileader(multileader: &MultiLeaderGeometry) -> Value {
    object(
        "cad:MultiLeader",
        vec![
            ("style", encode_style(multileader.style())),
            (
                "style_name",
                Value::String(multileader.style_name().to_string()),
            ),
            ("override_mask", Value::from(multileader.override_mask())),
            ("content", encode_content(multileader.content())),
            ("text", encode_text(multileader.text())),
            (
                "roots",
                Value::Array(multileader.roots().iter().map(encode_root).collect()),
            ),
            (
                "lines",
                Value::Array(multileader.lines().iter().map(encode_line).collect()),
            ),
            ("reserved", encode_reserved(multileader.reserved())),
            ("plane", encode_plane(multileader.plane())),
            (
                "display",
                Value::Array(
                    multileader
                        .display()
                        .iter()
                        .map(super::super::encode)
                        .collect(),
                ),
            ),
        ],
    )
}
pub(crate) fn decode_multileader(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:MultiLeader")?;
    let style = decode_style(&reader.take("style")?)?;
    let style_name = reader.string("style_name")?;
    let override_mask = reader.u32("override_mask")?;
    let content = decode_content(&reader.take("content")?)?;
    let text = decode_text(&reader.take("text")?)?;
    let raw_roots = reader.take("roots")?;
    let roots = match &raw_roots {
        Value::Array(items) => items.iter().map(decode_root).collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new(
                "cad:MultiLeader.roots: expected an array",
            ));
        }
    };
    let raw_lines = reader.take("lines")?;
    let lines = match &raw_lines {
        Value::Array(items) => items.iter().map(decode_line).collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new(
                "cad:MultiLeader.lines: expected an array",
            ));
        }
    };
    let reserved = decode_reserved(&reader.take("reserved")?)?;
    let plane = decode_plane(&reader.take("plane")?)?;
    let display = reader.vec_geometry("display")?;
    reader.finish()?;
    Ok(SemanticGeometry::MultiLeader(Box::new(
        MultiLeaderGeometry::from_persisted(
            style,
            style_name,
            override_mask,
            content,
            text,
            roots,
            lines,
            reserved,
            plane,
            display,
        ),
    )))
}

// ---------------------------------------------------------------------------
// Style snapshot.
// ---------------------------------------------------------------------------
pub(crate) fn encode_style(style: &MLeaderStyleValues) -> Value {
    fields(vec![
        ("path_type", encode_path_type(style.path_type)),
        ("enable_landing", Value::Bool(style.enable_landing)),
        ("enable_dogleg", Value::Bool(style.enable_dogleg)),
        ("landing_distance", json::encode_f64(style.landing_distance)),
        ("landing_gap", json::encode_f64(style.landing_gap)),
        ("arrowhead_size", json::encode_f64(style.arrowhead_size)),
        ("text_height", json::encode_f64(style.text_height)),
        (
            "text_style",
            id_ref_value(IdKind::Style, style.text_style.0),
        ),
        (
            "text_style_name",
            Value::String(style.text_style_name.clone()),
        ),
        (
            "text_font",
            style
                .text_font
                .as_ref()
                .map_or(Value::Null, |font| Value::String(font.clone())),
        ),
        ("scale_factor", json::encode_f64(style.scale_factor)),
        ("text_angle_type", encode_text_angle(style.text_angle_type)),
    ])
}
pub(crate) fn decode_style(value: &Value) -> Result<MLeaderStyleValues, PayloadError> {
    let mut reader = ObjectReader::new(value, "style")?;
    let style = MLeaderStyleValues {
        path_type: decode_path_type(&reader.take("path_type")?)?,
        enable_landing: reader.bool("enable_landing")?,
        enable_dogleg: reader.bool("enable_dogleg")?,
        landing_distance: reader.f64("landing_distance")?,
        landing_gap: reader.f64("landing_gap")?,
        arrowhead_size: reader.f64("arrowhead_size")?,
        text_height: reader.f64("text_height")?,
        text_style: StyleId(reader.id_seq("text_style", IdKind::Style)?),
        text_style_name: reader.string("text_style_name")?,
        text_font: reader.opt_string("text_font")?,
        scale_factor: reader.f64("scale_factor")?,
        text_angle_type: decode_text_angle(&reader.take("text_angle_type")?)?,
    };
    reader.finish()?;
    Ok(style)
}
pub(crate) fn encode_path_type(path_type: MLeaderPathType) -> Value {
    Value::String(
        match path_type {
            MLeaderPathType::Invisible => "invisible",
            MLeaderPathType::StraightLineSegments => "straight",
            MLeaderPathType::Spline => "spline",
        }
        .to_string(),
    )
}
pub(crate) fn decode_path_type(value: &Value) -> Result<MLeaderPathType, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "invisible" => Ok(MLeaderPathType::Invisible),
            "straight" => Ok(MLeaderPathType::StraightLineSegments),
            "spline" => Ok(MLeaderPathType::Spline),
            other => Err(PayloadError::new(format!(
                "style.path_type: unknown path type {other:?}"
            ))),
        },
        _ => Err(PayloadError::new(
            "style.path_type: expected a string token",
        )),
    }
}
pub(crate) fn encode_text_angle(angle: MLeaderTextAngle) -> Value {
    Value::String(
        match angle {
            MLeaderTextAngle::ParallelToLastLeaderLine => "parallel",
            MLeaderTextAngle::Horizontal => "horizontal",
            MLeaderTextAngle::Optimized => "optimized",
        }
        .to_string(),
    )
}
pub(crate) fn decode_text_angle(value: &Value) -> Result<MLeaderTextAngle, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "parallel" => Ok(MLeaderTextAngle::ParallelToLastLeaderLine),
            "horizontal" => Ok(MLeaderTextAngle::Horizontal),
            "optimized" => Ok(MLeaderTextAngle::Optimized),
            other => Err(PayloadError::new(format!(
                "style.text_angle_type: unknown text angle type {other:?}"
            ))),
        },
        _ => Err(PayloadError::new(
            "style.text_angle_type: expected a string token",
        )),
    }
}

// ---------------------------------------------------------------------------
// Content.
// ---------------------------------------------------------------------------
pub(crate) fn encode_content(content: &MLeaderContent) -> Value {
    match content {
        MLeaderContent::None => fields(vec![("kind", Value::String("none".to_string()))]),
        MLeaderContent::Text => fields(vec![("kind", Value::String("text".to_string()))]),
        MLeaderContent::Block(block) => {
            let mut map = Map::new();
            map.insert("kind".to_string(), Value::String("block".to_string()));
            map.insert(
                "block".to_string(),
                block
                    .block
                    .map_or(Value::Null, |block| id_ref_value(IdKind::Block, block.0)),
            );
            map.insert("name".to_string(), Value::String(block.name.clone()));
            map.insert(
                "handle".to_string(),
                block.handle.map_or(Value::Null, Value::from),
            );
            map.insert(
                "base_point".to_string(),
                json::encode_opt_point3(block.base_point),
            );
            map.insert("location".to_string(), json::encode_point3(block.location));
            map.insert("scale".to_string(), json::encode_point3(block.scale));
            map.insert("rotation".to_string(), json::encode_f64(block.rotation));
            map.insert("connection".to_string(), Value::from(block.connection));
            Value::Object(map)
        }
        MLeaderContent::Tolerance(tolerance) => fields(vec![
            ("kind", Value::String("tolerance".to_string())),
            ("text", Value::String(tolerance.text.clone())),
            ("height", json::encode_f64(tolerance.height)),
        ]),
    }
}
pub(crate) fn decode_content(value: &Value) -> Result<MLeaderContent, PayloadError> {
    let mut reader = ObjectReader::new(value, "content")?;
    let content = match reader.string("kind")?.as_str() {
        "none" => MLeaderContent::None,
        "text" => MLeaderContent::Text,
        "block" => {
            let block = match reader.take("block")? {
                Value::Null => None,
                value => Some(BlockId(super::super::decode_id_value(
                    &value,
                    "block",
                    IdKind::Block,
                )?)),
            };
            MLeaderContent::Block(MLeaderBlockContent {
                block,
                name: reader.string("name")?,
                handle: reader.opt_u64("handle")?,
                base_point: reader.opt_point3("base_point")?,
                location: reader.point3("location")?,
                scale: reader.point3("scale")?,
                rotation: reader.f64("rotation")?,
                connection: reader.i16("connection")?,
            })
        }
        "tolerance" => MLeaderContent::Tolerance(MLeaderToleranceContent {
            text: reader.string("text")?,
            height: reader.f64("height")?,
        }),
        other => {
            return Err(PayloadError::new(format!(
                "cad:MultiLeader.content.kind: unknown content {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(content)
}

// ---------------------------------------------------------------------------
// Text, roots and lines.
// ---------------------------------------------------------------------------
pub(crate) fn encode_text(text: &MLeaderText) -> Value {
    fields(vec![
        ("string", Value::String(text.string.clone())),
        ("location", json::encode_point3(text.location)),
        ("rotation", json::encode_f64(text.rotation)),
        ("height", json::encode_f64(text.height)),
        ("width", json::encode_f64(text.width)),
        ("attachment_point", Value::from(text.attachment_point)),
        ("left_attachment", Value::from(text.left_attachment)),
    ])
}
pub(crate) fn decode_text(value: &Value) -> Result<MLeaderText, PayloadError> {
    let mut reader = ObjectReader::new(value, "text")?;
    let text = MLeaderText {
        string: reader.string("string")?,
        location: reader.point3("location")?,
        rotation: reader.f64("rotation")?,
        height: reader.f64("height")?,
        width: reader.f64("width")?,
        attachment_point: reader.i16("attachment_point")?,
        left_attachment: reader.i16("left_attachment")?,
    };
    reader.finish()?;
    Ok(text)
}
pub(crate) fn encode_root(root: &MLeaderRoot) -> Value {
    fields(vec![
        ("leader_index", Value::from(root.leader_index)),
        ("landing_point", json::encode_point3(root.landing_point)),
        ("dogleg_vector", json::encode_point3(root.dogleg_vector)),
        ("dogleg_length", json::encode_f64(root.dogleg_length)),
    ])
}
pub(crate) fn decode_root(value: &Value) -> Result<MLeaderRoot, PayloadError> {
    let mut reader = ObjectReader::new(value, "root")?;
    let root = MLeaderRoot {
        leader_index: reader.i32("leader_index")?,
        landing_point: reader.point3("landing_point")?,
        dogleg_vector: reader.point3("dogleg_vector")?,
        dogleg_length: reader.f64("dogleg_length")?,
    };
    reader.finish()?;
    Ok(root)
}
pub(crate) fn encode_line(line: &MLeaderLine) -> Value {
    fields(vec![
        ("root_index", Value::from(line.root_index as u64)),
        ("index", Value::from(line.index)),
        (
            "points",
            super::super::basic::encode_vec_point3(&line.points),
        ),
        ("path_type", encode_path_type(line.path_type)),
        ("override_flags", Value::from(line.override_flags)),
        ("arrowhead_size", json::encode_f64(line.arrowhead_size)),
        (
            "arrowhead_handle",
            line.arrowhead_handle.map_or(Value::Null, Value::from),
        ),
    ])
}
pub(crate) fn decode_line(value: &Value) -> Result<MLeaderLine, PayloadError> {
    let mut reader = ObjectReader::new(value, "line")?;
    let root_index = reader.usize("root_index")?;
    let index = reader.i32("index")?;
    let points = reader.vec_point3("points")?;
    let path_type = decode_path_type(&reader.take("path_type")?)?;
    let override_flags = reader.u32("override_flags")?;
    let arrowhead_size = reader.f64("arrowhead_size")?;
    let arrowhead_handle = reader.opt_u64("arrowhead_handle")?;
    reader.finish()?;
    Ok(MLeaderLine {
        root_index,
        index,
        points,
        path_type,
        override_flags,
        arrowhead_size,
        arrowhead_handle,
    })
}

// ---------------------------------------------------------------------------
// The reserved bag.
// ---------------------------------------------------------------------------
pub(crate) fn encode_reserved(reserved: &MLeaderReserved) -> Value {
    fields(vec![
        (
            "roots",
            Value::Array(reserved.roots.iter().map(encode_root_extras).collect()),
        ),
        (
            "lines",
            Value::Array(reserved.lines.iter().map(encode_line_extras).collect()),
        ),
        (
            "background",
            reserved
                .background
                .as_ref()
                .map_or(Value::Null, encode_background),
        ),
        (
            "columns",
            reserved
                .columns
                .as_ref()
                .map_or(Value::Null, encode_columns),
        ),
    ])
}
pub(crate) fn decode_reserved(value: &Value) -> Result<MLeaderReserved, PayloadError> {
    let mut reader = ObjectReader::new(value, "reserved")?;
    let raw_roots = reader.take("roots")?;
    let roots = match &raw_roots {
        Value::Array(items) => items
            .iter()
            .map(decode_root_extras)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("reserved.roots: expected an array"));
        }
    };
    let raw_lines = reader.take("lines")?;
    let lines = match &raw_lines {
        Value::Array(items) => items
            .iter()
            .map(decode_line_extras)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(PayloadError::new("reserved.lines: expected an array"));
        }
    };
    let background = match reader.take("background")? {
        Value::Null => None,
        value => Some(decode_background(&value)?),
    };
    let columns = match reader.take("columns")? {
        Value::Null => None,
        value => Some(decode_columns(&value)?),
    };
    reader.finish()?;
    Ok(MLeaderReserved {
        roots,
        lines,
        background,
        columns,
    })
}
