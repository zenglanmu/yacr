//! The `cad:Dimension` payload (ADR-0037 D8).
//!
//! A dimension stores its definition (subtype, points, text fields, normal), the
//! resolved `DIMSTYLE` snapshot, the raw measurement, the user text override,
//! the glyph alignment, the display provenance **and the derived display
//! geometry**. Phase 1 persists `measurement` and `display` verbatim: the
//! synthesis is the only builder that can produce them, and re-running it on
//! load would replace stored display data on the first save (ADR-0037 D8).
//!
//! Restoring therefore goes through
//! [`DimensionGeometry::from_persisted`](crate::DimensionGeometry), the
//! crate-visible constructor that re-synthesizes nothing and validates nothing.
//! The fields themselves stay private; only that constructor is reachable.

use serde_json::Value;

use super::{fields, id_ref_value, object, PayloadError};
use crate::dimension::DisplaySource;
use crate::ymodel::id::IdKind;
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    DimensionAssocAnchor, DimensionAssociativity, DimensionBreak, DimensionBreakSource,
    DimensionBreakSourceKind, DimensionBreakTarget, DimensionDefinition, DimensionGeometry,
    DimensionJog, DimensionKind, DimensionPoints, DimensionStyleValues, DimensionTextFormat,
    EntityId, SemanticGeometry, StyleId, MAX_DIMENSION_BREAK_SOURCES,
};

// ---------------------------------------------------------------------------
// The entity.
// ---------------------------------------------------------------------------

pub(super) fn encode_dimension(dimension: &DimensionGeometry) -> Value {
    let mut entries = vec![
        ("definition", encode_definition(dimension.definition())),
        (
            "style_name",
            Value::String(dimension.style_name().to_string()),
        ),
        ("style", encode_style(dimension.style())),
        ("measurement", json::encode_f64(dimension.measurement())),
        (
            "text_override",
            dimension
                .text_override()
                .map_or(Value::Null, |text| Value::String(text.to_string())),
        ),
        (
            "display",
            Value::Array(dimension.display().iter().map(super::encode).collect()),
        ),
        (
            "text_h_align",
            super::basic::encode_align_h(dimension.text_h_align()),
        ),
        ("source", encode_display_source(dimension.display_source())),
    ];
    // Only an associated dimension writes `assoc`; a non-associative dimension
    // keeps the exact field set it had before minor 124 (omitted = no record).
    if let Some(assoc) = dimension.assoc() {
        entries.push(("assoc", encode_assoc(assoc)));
    }
    // Minor 127: the optional line decorations are sparse keys too. A dimension
    // without a jog or breaks keeps the exact pre-127 field set.
    if let Some(jog) = dimension.jog() {
        entries.push(("jog", encode_jog(jog)));
    }
    if !dimension.breaks().is_empty() {
        entries.push(("breaks", encode_breaks(dimension.breaks())));
    }
    object("cad:Dimension", entries)
}

/// Encode the `DIMJOGLINE` jog as
/// `{"position": <point>, "height": <f64>}`.
fn encode_jog(jog: &DimensionJog) -> Value {
    fields(vec![
        ("position", json::encode_point3(jog.position())),
        ("height", json::encode_f64(jog.height())),
    ])
}

/// Decode a minor-127 `jog` object. Strict: both keys are required, unknown keys
/// are refused and the value must be finite with a positive height.
fn decode_jog(value: &Value) -> Result<DimensionJog, PayloadError> {
    let mut reader = ObjectReader::new(value, "cad:Dimension.jog")?;
    let position = reader.point3("position")?;
    let height = reader.f64("height")?;
    reader.finish()?;
    DimensionJog::new(position, height)
        .map_err(|error| PayloadError::new(format!("cad:Dimension.jog: {error}")))
}

/// Encode the `DIMBREAK` gaps as an array of
/// `{"target": "<token>", "start": <point>, "end": <point>}` plus, for an
/// associative gap (minor 131), `"sources": [{"entity": <id>, "kind": "<token>"}]`.
/// The `sources` key is omitted for a static gap, so a pre-131 payload keeps
/// its exact row shape.
fn encode_breaks(breaks: &[DimensionBreak]) -> Value {
    Value::Array(
        breaks
            .iter()
            .map(|gap| {
                let mut entries = vec![
                    ("target", Value::String(gap.target().token().to_string())),
                    ("start", json::encode_point3(gap.start())),
                    ("end", json::encode_point3(gap.end())),
                ];
                if !gap.sources().is_empty() {
                    entries.push((
                        "sources",
                        Value::Array(
                            gap.sources()
                                .iter()
                                .map(|source| {
                                    fields(vec![
                                        ("entity", id_ref_value(IdKind::Entity, source.entity().0)),
                                        ("kind", Value::String(source.kind().token().to_string())),
                                    ])
                                })
                                .collect(),
                        ),
                    ));
                }
                fields(entries)
            })
            .collect(),
    )
}

/// Decode the `breaks` array (minor 127, extended by minor 131 with the
/// optional per-row `sources` array). Strict: every row has the three core
/// keys, unknown keys or target tokens are refused and each gap must have a
/// positive finite length. A row without `sources` (or `sources: null`) decodes
/// as a static gap; a present `sources` value must be a non-empty array of
/// `{"entity": <entity id>, "kind": "<line|polyline|circle|arc>"}` objects with
/// non-zero, unique entity ids and at most `MAX_DIMENSION_BREAK_SOURCES`
/// entries. The caller then validates kind/overlap through
/// `validate_line_decorations`.
fn decode_breaks(value: &Value) -> Result<Vec<DimensionBreak>, PayloadError> {
    let Value::Array(items) = value else {
        return Err(PayloadError::new(
            "cad:Dimension.breaks: expected an array".to_string(),
        ));
    };
    let mut breaks = Vec::with_capacity(items.len());
    for item in items {
        let mut reader = ObjectReader::new(item, "cad:Dimension.breaks[]")?;
        let token = reader.string("target")?;
        let target = DimensionBreakTarget::from_token(&token).ok_or_else(|| {
            PayloadError::new(format!(
                "cad:Dimension.breaks[].target: unknown break target {token:?}"
            ))
        })?;
        let start = reader.point3("start")?;
        let end = reader.point3("end")?;
        let sources = match reader.raw_if_present("sources") {
            None | Some(Value::Null) => Vec::new(),
            Some(value) => decode_break_sources(&value)?,
        };
        reader.finish()?;
        let gap = DimensionBreak::new(target, start, end)
            .map_err(|error| PayloadError::new(format!("cad:Dimension.breaks[]: {error}")))?;
        let gap = if sources.is_empty() {
            gap
        } else {
            gap.with_sources(sources)
                .map_err(|error| PayloadError::new(format!("cad:Dimension.breaks[]: {error}")))?
        };
        breaks.push(gap);
    }
    Ok(breaks)
}

/// Decode a minor-131 `breaks[].sources` array. Strict: a non-empty array of
/// `{"entity", "kind"}` objects (each exactly those two keys), entity ids in
/// the entity family, non-zero and unique, at most
/// `MAX_DIMENSION_BREAK_SOURCES` entries.
fn decode_break_sources(value: &Value) -> Result<Vec<DimensionBreakSource>, PayloadError> {
    let Value::Array(items) = value else {
        return Err(PayloadError::new(
            "cad:Dimension.breaks[].sources: expected an array".to_string(),
        ));
    };
    if items.is_empty() {
        return Err(PayloadError::new(
            "cad:Dimension.breaks[].sources: an empty source list must be omitted, not written"
                .to_string(),
        ));
    }
    if items.len() > MAX_DIMENSION_BREAK_SOURCES {
        return Err(PayloadError::new(format!(
            "cad:Dimension.breaks[].sources: at most {MAX_DIMENSION_BREAK_SOURCES} sources may \
             back one gap, got {}",
            items.len()
        )));
    }
    let mut sources: Vec<DimensionBreakSource> = Vec::with_capacity(items.len());
    for item in items {
        let mut reader = ObjectReader::new(item, "cad:Dimension.breaks[].sources[]")?;
        let entity = EntityId(reader.id_seq("entity", IdKind::Entity)?);
        let token = reader.string("kind")?;
        let kind = DimensionBreakSourceKind::from_token(&token).ok_or_else(|| {
            PayloadError::new(format!(
                "cad:Dimension.breaks[].sources[].kind: unknown crossing kind {token:?}"
            ))
        })?;
        reader.finish()?;
        let source = DimensionBreakSource::new(entity, kind).map_err(|error| {
            PayloadError::new(format!("cad:Dimension.breaks[].sources[]: {error}"))
        })?;
        if sources.iter().any(|kept| kept.entity() == entity) {
            return Err(PayloadError::new(format!(
                "cad:Dimension.breaks[].sources: entity {} is listed twice on one gap",
                entity.0
            )));
        }
        sources.push(source);
    }
    Ok(sources)
}

/// Encode the recorded association as
/// `{"source": <entity id>, "anchor": "<token>"}`.
fn encode_assoc(assoc: &DimensionAssociativity) -> Value {
    fields(vec![
        ("source", id_ref_value(IdKind::Entity, assoc.source().0)),
        ("anchor", Value::String(assoc.anchor().token().to_string())),
    ])
}

/// Decode a minor-124 `assoc` object. Strict: unknown keys, a non-entity id and
/// an unknown anchor token are refused; the caller validates the anchor against
/// the dimension subtype through `with_associativity`.
fn decode_assoc(value: &Value) -> Result<DimensionAssociativity, PayloadError> {
    let mut reader = ObjectReader::new(value, "cad:Dimension.assoc")?;
    let source = EntityId(reader.id_seq("source", IdKind::Entity)?);
    let token = reader.string("anchor")?;
    let anchor = DimensionAssocAnchor::from_token(&token).ok_or_else(|| {
        PayloadError::new(format!(
            "cad:Dimension.assoc.anchor: unknown anchor token {token:?}"
        ))
    })?;
    reader.finish()?;
    Ok(DimensionAssociativity::new(source, anchor))
}

pub(super) fn decode_dimension(value: &Value) -> Result<SemanticGeometry, PayloadError> {
    let mut reader = ObjectReader::payload(value, "cad:Dimension")?;
    let definition = decode_definition(&reader.take("definition")?)?;
    let style_name = reader.string("style_name")?;
    let style = decode_style(&reader.take("style")?)?;
    let measurement = reader.f64("measurement")?;
    let text_override = reader.opt_string("text_override")?;
    let display = reader.vec_geometry("display")?;
    let text_h_align = super::basic::decode_align_h(&reader.take("text_h_align")?)?;
    let source = decode_display_source(&reader.take("source")?)?;
    // Minor 124: the key is absent on a pre-124 / non-associative dimension. A
    // present value is strict and validated against the dimension subtype.
    let assoc: Option<DimensionAssociativity> = match reader.raw_if_present("assoc") {
        None | Some(Value::Null) => None,
        Some(value) => Some(decode_assoc(&value)?),
    };
    // Minor 127: absent/null means no jog / no breaks. A present value is strict
    // and validated against the dimension subtype (linear/aligned only, no
    // overlapping gaps on one target line).
    let jog: Option<DimensionJog> = match reader.raw_if_present("jog") {
        None | Some(Value::Null) => None,
        Some(value) => Some(decode_jog(&value)?),
    };
    let breaks: Vec<DimensionBreak> = match reader.raw_if_present("breaks") {
        None | Some(Value::Null) => Vec::new(),
        Some(value) => decode_breaks(&value)?,
    };
    reader.finish()?;
    crate::dimension::validate_line_decorations(definition.kind, jog.as_ref(), &breaks)
        .map_err(|error| PayloadError::new(format!("cad:Dimension: {error}")))?;
    if source == DisplaySource::Picture && (jog.is_some() || !breaks.is_empty()) {
        return Err(PayloadError::new(
            "cad:Dimension: a picture-display dimension has no synthesized dimension line to jog or \
             break"
                .to_string(),
        ));
    }
    let geometry = DimensionGeometry::from_persisted(
        definition,
        style_name,
        style,
        measurement,
        text_override,
        display,
        text_h_align,
        source,
        None,
        jog,
        breaks,
    );
    let geometry = match assoc {
        Some(assoc) => geometry
            .with_associativity(Some(assoc))
            .map_err(|error| PayloadError::new(format!("cad:Dimension.assoc: {error}")))?,
        None => geometry,
    };
    Ok(SemanticGeometry::Dimension(Box::new(geometry)))
}

fn encode_display_source(source: DisplaySource) -> Value {
    Value::String(
        match source {
            DisplaySource::Synthesized => "synthesized",
            DisplaySource::Picture => "picture",
        }
        .to_string(),
    )
}

fn decode_display_source(value: &Value) -> Result<DisplaySource, PayloadError> {
    match value {
        Value::String(token) => match token.as_str() {
            "synthesized" => Ok(DisplaySource::Synthesized),
            "picture" => Ok(DisplaySource::Picture),
            other => Err(PayloadError::new(format!(
                "cad:Dimension.source: unknown display source {other:?}"
            ))),
        },
        _ => Err(PayloadError::new(
            "cad:Dimension.source: expected a string token",
        )),
    }
}

// ---------------------------------------------------------------------------
// Definition.
// ---------------------------------------------------------------------------

fn encode_definition(definition: &DimensionDefinition) -> Value {
    fields(vec![
        ("kind", encode_kind(definition.kind)),
        ("points", encode_points(&definition.points)),
        ("text_middle", json::encode_point3(definition.text_middle)),
        ("text_rotation", json::encode_f64(definition.text_rotation)),
        ("normal", json::encode_point3(definition.normal)),
    ])
}

fn decode_definition(value: &Value) -> Result<DimensionDefinition, PayloadError> {
    let mut reader = ObjectReader::new(value, "definition")?;
    let kind = decode_kind(&reader.take("kind")?)?;
    let points = decode_points(&reader.take("points")?)?;
    let text_middle = reader.point3("text_middle")?;
    let text_rotation = reader.f64("text_rotation")?;
    let normal = reader.point3("normal")?;
    reader.finish()?;
    Ok(DimensionDefinition {
        kind,
        points,
        text_middle,
        text_rotation,
        normal,
    })
}

fn encode_kind(kind: DimensionKind) -> Value {
    match kind {
        DimensionKind::Linear { rotation } => fields(vec![
            ("kind", Value::String("linear".to_string())),
            ("rotation", json::encode_f64(rotation)),
        ]),
        DimensionKind::Aligned => fields(vec![("kind", Value::String("aligned".to_string()))]),
        DimensionKind::Angular2Ln => {
            fields(vec![("kind", Value::String("angular_2ln".to_string()))])
        }
        DimensionKind::Angular3Pt => {
            fields(vec![("kind", Value::String("angular_3pt".to_string()))])
        }
        DimensionKind::Radius => fields(vec![("kind", Value::String("radius".to_string()))]),
        DimensionKind::Diameter => fields(vec![("kind", Value::String("diameter".to_string()))]),
        DimensionKind::Ordinate { x_ordinate } => fields(vec![
            ("kind", Value::String("ordinate".to_string())),
            ("x_ordinate", Value::Bool(x_ordinate)),
        ]),
        DimensionKind::ArcLength {
            radius,
            start_angle,
            end_angle,
            is_partial,
            has_leader,
        } => fields(vec![
            ("kind", Value::String("arc_length".to_string())),
            ("radius", json::encode_f64(radius)),
            ("start_angle", json::encode_f64(start_angle)),
            ("end_angle", json::encode_f64(end_angle)),
            ("is_partial", Value::Bool(is_partial)),
            ("has_leader", Value::Bool(has_leader)),
        ]),
        DimensionKind::LargeRadial { jog_angle } => fields(vec![
            ("kind", Value::String("large_radial".to_string())),
            ("jog_angle", json::encode_f64(jog_angle)),
        ]),
    }
}

fn decode_kind(value: &Value) -> Result<DimensionKind, PayloadError> {
    let mut reader = ObjectReader::new(value, "kind")?;
    let kind = match reader.string("kind")?.as_str() {
        "linear" => DimensionKind::Linear {
            rotation: reader.f64("rotation")?,
        },
        "aligned" => DimensionKind::Aligned,
        "angular_2ln" => DimensionKind::Angular2Ln,
        "angular_3pt" => DimensionKind::Angular3Pt,
        "radius" => DimensionKind::Radius,
        "diameter" => DimensionKind::Diameter,
        "ordinate" => DimensionKind::Ordinate {
            x_ordinate: reader.bool("x_ordinate")?,
        },
        "arc_length" => DimensionKind::ArcLength {
            radius: reader.f64("radius")?,
            start_angle: reader.f64("start_angle")?,
            end_angle: reader.f64("end_angle")?,
            is_partial: reader.bool("is_partial")?,
            has_leader: reader.bool("has_leader")?,
        },
        "large_radial" => DimensionKind::LargeRadial {
            jog_angle: reader.f64("jog_angle")?,
        },
        other => {
            return Err(PayloadError::new(format!(
                "definition.kind: unknown dimension subtype {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(kind)
}

fn encode_points(points: &DimensionPoints) -> Value {
    match points {
        DimensionPoints::Linear {
            first,
            second,
            dimension_line,
        } => fields(vec![
            ("kind", Value::String("linear".to_string())),
            ("first", json::encode_point3(*first)),
            ("second", json::encode_point3(*second)),
            ("dimension_line", json::encode_point3(*dimension_line)),
        ]),
        DimensionPoints::Radial {
            center,
            point_on_arc,
            leader_length,
        } => fields(vec![
            ("kind", Value::String("radial".to_string())),
            ("center", json::encode_point3(*center)),
            ("point_on_arc", json::encode_point3(*point_on_arc)),
            ("leader_length", json::encode_f64(*leader_length)),
        ]),
        DimensionPoints::Angular2Ln {
            line1_start,
            line1_end,
            line2_start,
            line2_end,
            arc_point,
        } => fields(vec![
            ("kind", Value::String("angular_2ln".to_string())),
            ("line1_start", json::encode_point3(*line1_start)),
            ("line1_end", json::encode_point3(*line1_end)),
            ("line2_start", json::encode_point3(*line2_start)),
            ("line2_end", json::encode_point3(*line2_end)),
            ("arc_point", json::encode_point3(*arc_point)),
        ]),
        DimensionPoints::Angular3Pt {
            vertex,
            first,
            second,
            arc_point,
        } => fields(vec![
            ("kind", Value::String("angular_3pt".to_string())),
            ("vertex", json::encode_point3(*vertex)),
            ("first", json::encode_point3(*first)),
            ("second", json::encode_point3(*second)),
            ("arc_point", json::encode_point3(*arc_point)),
        ]),
        DimensionPoints::Ordinate {
            feature,
            leader_end,
            base,
        } => fields(vec![
            ("kind", Value::String("ordinate".to_string())),
            ("feature", json::encode_point3(*feature)),
            ("leader_end", json::encode_point3(*leader_end)),
            ("base", json::encode_point3(*base)),
        ]),
        DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            first_leader,
            second_leader,
        } => fields(vec![
            ("kind", Value::String("arc_length".to_string())),
            ("center", json::encode_point3(*center)),
            ("first_extension", json::encode_point3(*first_extension)),
            ("second_extension", json::encode_point3(*second_extension)),
            ("arc_point", json::encode_point3(*arc_point)),
            ("first_leader", json::encode_point3(*first_leader)),
            ("second_leader", json::encode_point3(*second_leader)),
        ]),
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => fields(vec![
            ("kind", Value::String("large_radial".to_string())),
            ("definition", json::encode_point3(*definition)),
            ("chord", json::encode_point3(*chord)),
            ("override_center", json::encode_point3(*override_center)),
            ("jog", json::encode_point3(*jog)),
        ]),
    }
}

fn decode_points(value: &Value) -> Result<DimensionPoints, PayloadError> {
    let mut reader = ObjectReader::new(value, "points")?;
    let points = match reader.string("kind")?.as_str() {
        "linear" => DimensionPoints::Linear {
            first: reader.point3("first")?,
            second: reader.point3("second")?,
            dimension_line: reader.point3("dimension_line")?,
        },
        "radial" => DimensionPoints::Radial {
            center: reader.point3("center")?,
            point_on_arc: reader.point3("point_on_arc")?,
            leader_length: reader.f64("leader_length")?,
        },
        "angular_2ln" => DimensionPoints::Angular2Ln {
            line1_start: reader.point3("line1_start")?,
            line1_end: reader.point3("line1_end")?,
            line2_start: reader.point3("line2_start")?,
            line2_end: reader.point3("line2_end")?,
            arc_point: reader.point3("arc_point")?,
        },
        "angular_3pt" => DimensionPoints::Angular3Pt {
            vertex: reader.point3("vertex")?,
            first: reader.point3("first")?,
            second: reader.point3("second")?,
            arc_point: reader.point3("arc_point")?,
        },
        "ordinate" => DimensionPoints::Ordinate {
            feature: reader.point3("feature")?,
            leader_end: reader.point3("leader_end")?,
            base: reader.point3("base")?,
        },
        "arc_length" => DimensionPoints::ArcLength {
            center: reader.point3("center")?,
            first_extension: reader.point3("first_extension")?,
            second_extension: reader.point3("second_extension")?,
            arc_point: reader.point3("arc_point")?,
            first_leader: reader.point3("first_leader")?,
            second_leader: reader.point3("second_leader")?,
        },
        "large_radial" => DimensionPoints::LargeRadial {
            definition: reader.point3("definition")?,
            chord: reader.point3("chord")?,
            override_center: reader.point3("override_center")?,
            jog: reader.point3("jog")?,
        },
        other => {
            return Err(PayloadError::new(format!(
                "definition.points.kind: unknown point set {other:?}"
            )));
        }
    };
    reader.finish()?;
    Ok(points)
}

// ---------------------------------------------------------------------------
// Style snapshot.
// ---------------------------------------------------------------------------

fn encode_style(style: &DimensionStyleValues) -> Value {
    let mut entries = vec![
        ("arrow_size", json::encode_f64(style.arrow_size)),
        ("ext_offset", json::encode_f64(style.ext_offset)),
        ("ext_beyond", json::encode_f64(style.ext_beyond)),
        ("text_height", json::encode_f64(style.text_height)),
        ("text_gap", json::encode_f64(style.text_gap)),
        ("center_mark", json::encode_f64(style.center_mark)),
        (
            "dim_line_increment",
            json::encode_f64(style.dim_line_increment),
        ),
        ("text_vertical", Value::from(style.text_vertical)),
        (
            "text_vertical_position",
            json::encode_f64(style.text_vertical_position),
        ),
        ("suppress_ext1", Value::Bool(style.suppress_ext1)),
        ("suppress_ext2", Value::Bool(style.suppress_ext2)),
        ("suppress_dim1", Value::Bool(style.suppress_dim1)),
        ("suppress_dim2", Value::Bool(style.suppress_dim2)),
        ("linear_factor", json::encode_f64(style.linear_factor)),
        ("decimals", Value::from(style.decimals)),
        ("rounding", json::encode_f64(style.rounding)),
        ("postfix", Value::String(style.postfix.clone())),
        ("zero_suppression", Value::from(style.zero_suppression)),
        ("linear_unit_format", Value::from(style.linear_unit_format)),
        ("decimal_separator", Value::from(style.decimal_separator)),
        (
            "text_style_name",
            Value::String(style.text_style_name.clone()),
        ),
        (
            "text_style",
            id_ref_value(IdKind::Style, style.text_style.0),
        ),
        (
            "text_font",
            style
                .text_font
                .as_ref()
                .map_or(Value::Null, |font| Value::String(font.clone())),
        ),
    ];
    // `.ymodel` minor 123: the text-format subset is written only when it
    // differs from the pinned metric-Standard default, so an ordinary document
    // keeps its lower minor and byte-identical payload.
    if !style.text_format.is_default() {
        entries.push(("text_format", encode_text_format(&style.text_format)));
    }
    fields(entries)
}

fn decode_style(value: &Value) -> Result<DimensionStyleValues, PayloadError> {
    let mut reader = ObjectReader::new(value, "style")?;
    let style = DimensionStyleValues {
        arrow_size: reader.f64("arrow_size")?,
        ext_offset: reader.f64("ext_offset")?,
        ext_beyond: reader.f64("ext_beyond")?,
        text_height: reader.f64("text_height")?,
        text_gap: reader.f64("text_gap")?,
        center_mark: reader.f64("center_mark")?,
        dim_line_increment: reader.f64("dim_line_increment")?,
        text_vertical: reader.i16("text_vertical")?,
        text_vertical_position: reader.f64("text_vertical_position")?,
        suppress_ext1: reader.bool("suppress_ext1")?,
        suppress_ext2: reader.bool("suppress_ext2")?,
        suppress_dim1: reader.bool("suppress_dim1")?,
        suppress_dim2: reader.bool("suppress_dim2")?,
        linear_factor: reader.f64("linear_factor")?,
        decimals: reader.usize("decimals")?,
        rounding: reader.f64("rounding")?,
        postfix: reader.string("postfix")?,
        zero_suppression: reader.i16("zero_suppression")?,
        linear_unit_format: reader.i16("linear_unit_format")?,
        decimal_separator: reader.i16("decimal_separator")?,
        text_style_name: reader.string("text_style_name")?,
        text_style: StyleId(reader.id_seq("text_style", IdKind::Style)?),
        text_font: reader.opt_string("text_font")?,
        text_format: match reader.raw_if_present("text_format") {
            Some(value) => decode_text_format(&value)?,
            None => DimensionTextFormat::default(),
        },
    };
    reader.finish()?;
    Ok(style)
}

/// Encode the text-format subset (minor 123, extended by minor 126). The object
/// is written only when at least one field is non-default. The pre-126 fields
/// are always written and required when the object is present; the two minor-126
/// layout keys (`tolerance_vertical`/`fraction_format`) are sparse inside the
/// object and written only when non-default, so a minor-123..=125 object keeps
/// its exact keys and minor.
fn encode_text_format(format: &DimensionTextFormat) -> Value {
    let mut entries = vec![
        (
            "text_fraction_scale",
            json::encode_f64(format.text_fraction_scale),
        ),
        (
            "display_alternate_units",
            Value::Bool(format.display_alternate_units),
        ),
        ("alt_unit_format", Value::from(format.alt_unit_format)),
        ("alt_decimals", Value::from(format.alt_decimals as u64)),
        ("alt_multiplier", json::encode_f64(format.alt_multiplier)),
        ("alt_round", json::encode_f64(format.alt_round)),
        ("alt_post", Value::String(format.alt_post.clone())),
        (
            "alt_zero_suppression",
            Value::from(format.alt_zero_suppression),
        ),
        ("tolerance_generate", Value::Bool(format.tolerance_generate)),
        ("tolerance_limits", Value::Bool(format.tolerance_limits)),
        (
            "tolerance_decimals",
            Value::from(format.tolerance_decimals as u64),
        ),
        ("tolerance_upper", json::encode_f64(format.tolerance_upper)),
        ("tolerance_lower", json::encode_f64(format.tolerance_lower)),
        (
            "tolerance_zero_suppression",
            Value::from(format.tolerance_zero_suppression),
        ),
        (
            "alt_tolerance_decimals",
            Value::from(format.alt_tolerance_decimals as u64),
        ),
        (
            "alt_tolerance_zero_suppression",
            Value::from(format.alt_tolerance_zero_suppression),
        ),
        (
            "angular_unit_format",
            Value::from(format.angular_unit_format),
        ),
        ("angular_decimals", Value::from(format.angular_decimals)),
        (
            "angular_zero_suppression",
            Value::from(format.angular_zero_suppression),
        ),
    ];
    // Minor 126: `DIMTOLJ`/`DIMFRAC` are sparse inside the object too, so a
    // minor-123..=125 text-format object keeps its exact keys (and minor) when
    // both remain at their pinned defaults. A present object with an old key
    // set and both new fields default is still exactly the minor-123 shape.
    if format.tolerance_vertical != 1 {
        entries.push(("tolerance_vertical", Value::from(format.tolerance_vertical)));
    }
    if format.fraction_format != 0 {
        entries.push(("fraction_format", Value::from(format.fraction_format)));
    }
    fields(entries)
}

/// Decode the text-format subset (minor 123, extended by minor 126 with the
/// sparse `tolerance_vertical`/`fraction_format` keys). The pre-123 fields are
/// required when the object is present; the two minor-126 keys may be absent
/// (an older object) and default to `DIMTOLJ 1` / `DIMFRAC 0`.
fn decode_text_format(value: &Value) -> Result<DimensionTextFormat, PayloadError> {
    let mut reader = ObjectReader::new(value, "style.text_format")?;
    let format = DimensionTextFormat {
        text_fraction_scale: reader.f64("text_fraction_scale")?,
        display_alternate_units: reader.bool("display_alternate_units")?,
        alt_unit_format: reader.i16("alt_unit_format")?,
        alt_decimals: reader.usize("alt_decimals")?,
        alt_multiplier: reader.f64("alt_multiplier")?,
        alt_round: reader.f64("alt_round")?,
        alt_post: reader.string("alt_post")?,
        alt_zero_suppression: reader.i16("alt_zero_suppression")?,
        tolerance_generate: reader.bool("tolerance_generate")?,
        tolerance_limits: reader.bool("tolerance_limits")?,
        tolerance_decimals: reader.usize("tolerance_decimals")?,
        tolerance_upper: reader.f64("tolerance_upper")?,
        tolerance_lower: reader.f64("tolerance_lower")?,
        tolerance_zero_suppression: reader.i16("tolerance_zero_suppression")?,
        alt_tolerance_decimals: reader.usize("alt_tolerance_decimals")?,
        alt_tolerance_zero_suppression: reader.i16("alt_tolerance_zero_suppression")?,
        angular_unit_format: reader.i16("angular_unit_format")?,
        angular_decimals: reader.i16("angular_decimals")?,
        angular_zero_suppression: reader.i16("angular_zero_suppression")?,
        tolerance_vertical: reader.i16_if_present("tolerance_vertical", 1)?,
        fraction_format: reader.i16_if_present("fraction_format", 0)?,
    };
    reader.finish()?;
    Ok(format)
}
