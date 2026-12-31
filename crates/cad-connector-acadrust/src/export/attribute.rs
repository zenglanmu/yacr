//! `ATTDEF` / `ATTRIB` reverse mapping (ADR-0055 M2).
//!
//! A block definition's `ATTDEF` members are written through the normal member
//! path like every other entity; a reference's concrete values are attached to
//! the `INSERT` record, which makes acadrust write group `66`, the `ATTRIB`
//! records and the terminating `SEQEND`. Tags, flags, placement and the stored
//! appearance are carried; a field the DXF record cannot express is named in the
//! export report instead of being invented.
//!
//! Submodule of [`crate::export`].

use acadrust::entities::attribute_definition::{
    HorizontalAlignment as DxfHAlign, MTextFlag as DxfMTextFlag, VerticalAlignment as DxfVAlign,
};
use acadrust::entities::{
    AttachmentPoint, AttributeDefinition as DxfAttributeDefinition, AttributeEntity,
    DrawingDirection, LineSpacingStyle, MText,
};
use acadrust::types::{Color, LineWeight, Vector3};
use acadrust::Transparency;
use cad_db::{
    sanitize_linetype_scale, DbEntity, EntityColor, EntityLineType, EntityLineWeight,
    EntityTransparency,
};
use cad_domain::*;

use super::accumulator::ExportAccumulator;
use super::common::{common_for, linetype_from_pattern, v3, with_reasons, BY_LAYER_LINETYPE};
use super::entity::EntityContext;
use super::report::MappingOutcome;

/// Map the domain's named attribute flags onto acadrust's flag bits.
fn flags_to_dxf(flags: AttributeFlags) -> acadrust::entities::AttributeFlags {
    acadrust::entities::AttributeFlags {
        invisible: flags.invisible,
        constant: flags.constant,
        verify: flags.verify,
        preset: flags.preset,
        locked_position: flags.locked_position,
        annotative: flags.annotative,
    }
}

fn h_align_to_dxf(align: TextAlignH) -> DxfHAlign {
    match align {
        TextAlignH::Left => DxfHAlign::Left,
        TextAlignH::Center => DxfHAlign::Center,
        TextAlignH::Right => DxfHAlign::Right,
    }
}

fn v_align_to_dxf(align: TextAlignV) -> DxfVAlign {
    match align {
        TextAlignV::Baseline => DxfVAlign::Baseline,
        TextAlignV::Bottom => DxfVAlign::Bottom,
        TextAlignV::Middle => DxfVAlign::Middle,
        TextAlignV::Top => DxfVAlign::Top,
    }
}

/// Encode the two modelled DXF group-71 generation bits.
///
/// `2` is "backward" (mirror in X) and `4` is "upside down" (mirror in Y); the
/// importer decodes exactly these bits back into [`AttributeText`].
fn text_generation_flags(text: &AttributeText) -> i16 {
    (if text.backwards { 0x2 } else { 0x0 }) | (if text.upside_down { 0x4 } else { 0x0 })
}

/// The text style name a placement resolves through.
fn style_name(ctx: &EntityContext, style: StyleId) -> String {
    ctx.database
        .style(style)
        .map(|style| style.name.clone())
        .unwrap_or_else(|| "Standard".to_string())
}

/// The embedded-MTEXT attachment point for a text alignment pair.
fn attachment_for(h_align: TextAlignH, v_align: TextAlignV) -> AttachmentPoint {
    match (h_align, v_align) {
        (TextAlignH::Left, TextAlignV::Top) => AttachmentPoint::TopLeft,
        (TextAlignH::Center, TextAlignV::Top) => AttachmentPoint::TopCenter,
        (TextAlignH::Right, TextAlignV::Top) => AttachmentPoint::TopRight,
        (TextAlignH::Left, TextAlignV::Middle) => AttachmentPoint::MiddleLeft,
        (TextAlignH::Center, TextAlignV::Middle) => AttachmentPoint::MiddleCenter,
        (TextAlignH::Right, TextAlignV::Middle) => AttachmentPoint::MiddleRight,
        (TextAlignH::Left, TextAlignV::Baseline | TextAlignV::Bottom) => {
            AttachmentPoint::BottomLeft
        }
        (TextAlignH::Center, TextAlignV::Baseline | TextAlignV::Bottom) => {
            AttachmentPoint::BottomCenter
        }
        (TextAlignH::Right, TextAlignV::Baseline | TextAlignV::Bottom) => {
            AttachmentPoint::BottomRight
        }
    }
}

/// Build the R2018+ embedded MTEXT payload of a multi-line attribute.
///
/// The content is the existing `default_value`/`value` (`\P` line breaks) and
/// the layout reuses the stored [`AttributeText`]: `wrap_width` is the MTEXT
/// reference rectangle width, and height/style/rotation/alignment/line spacing
/// are the text fields. The acadrust writer emits the embedded object for an
/// R2018 target and down-saves it through the `ACAD_MLATT` record for older
/// DXF targets.
fn multiline_mtext(text: &AttributeText, value: &str, style: String) -> MText {
    let mut mtext = MText::with_value(value.to_string(), v3(text.position));
    mtext.height = text.height;
    mtext.rectangle_width = text.wrap_width.unwrap_or(0.0);
    mtext.rotation = text.rotation;
    mtext.style = style;
    mtext.attachment_point = attachment_for(text.h_align, text.v_align);
    mtext.drawing_direction = DrawingDirection::LeftToRight;
    mtext.line_spacing_factor = text.line_spacing.factor;
    mtext.line_spacing_style = match text.line_spacing.style {
        cad_domain::TextLineSpacingStyle::AtLeast => LineSpacingStyle::AtLeast,
        cad_domain::TextLineSpacingStyle::Exactly => LineSpacingStyle::Exactly,
    };
    mtext
}

/// The `mtext_flag` an `ATTDEF`/`ATTRIB` record carries for its multi-line state.
fn mtext_flag(multiple_lines: bool, constant: bool, definition: bool) -> DxfMTextFlag {
    if !multiple_lines {
        return DxfMTextFlag::SingleLine;
    }
    if definition && constant {
        DxfMTextFlag::ConstantMultiLine
    } else {
        DxfMTextFlag::MultiLine
    }
}

/// The reasons a DXF `ATTDEF`/`ATTRIB` cannot carry this placement.
///
/// A multi-line attribute writes its wrap width and line spacing through the
/// embedded MTEXT, so those two are only losses for a single-line attribute
/// (which has no embedded object to carry them).
fn text_losses(text: &AttributeText, multiple_lines: bool) -> Vec<String> {
    let mut reasons = Vec::new();
    if !multiple_lines && text.wrap_width.is_some() {
        reasons
            .push("attribute text has no width boundary in DXF (wrap width is not written)".into());
    }
    if !multiple_lines && !text.line_spacing.is_default() {
        reasons.push(
            "attribute text has no line-spacing groups (DXF 44/73); the stored factor and style \
             are not written"
                .into(),
        );
    }
    reasons
}

/// Write one `ATTDEF` member through the normal entity member path.
pub(super) fn emit_definition(
    doc: &mut acadrust::CadDocument,
    entity: &DbEntity,
    definition: &AttributeDefinition,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
) -> CadResult<()> {
    let (common, mut reasons) = common_for(doc, entity, ctx);
    let mut dxf = DxfAttributeDefinition::new(
        definition.tag.clone(),
        definition.prompt.clone(),
        definition.default_value.clone(),
    );
    dxf.insertion_point = v3(definition.text.position);
    dxf.alignment_point = v3(definition.text.position);
    dxf.height = definition.text.height;
    dxf.rotation = definition.text.rotation;
    dxf.width_factor = definition.text.width_factor;
    dxf.oblique_angle = definition.text.oblique;
    dxf.text_style = style_name(ctx, definition.text.style);
    dxf.horizontal_alignment = h_align_to_dxf(definition.text.h_align);
    dxf.vertical_alignment = v_align_to_dxf(definition.text.v_align);
    dxf.flags = flags_to_dxf(definition.flags);
    dxf.text_generation_flags = text_generation_flags(&definition.text);
    let multiple_lines = definition.flags.multiple_lines;
    dxf.mtext_flag = mtext_flag(multiple_lines, definition.flags.constant, true);
    dxf.is_multiline = multiple_lines;
    dxf.line_count = if multiple_lines {
        definition.default_value.matches("\\P").count() as i16 + 1
    } else {
        1
    };
    dxf.embedded_mtext = if multiple_lines {
        Some(Box::new(multiline_mtext(
            &definition.text,
            &definition.default_value,
            style_name(ctx, definition.text.style),
        )))
    } else {
        None
    };
    // The separate R2007+ lock-position field (DXF group 280) is written from
    // the domain's one `locked_position` flag alongside the group-70 bit; the
    // reader maps either carrier back into that flag.
    dxf.lock_position = definition.flags.locked_position;
    // Minor 116: the stored DXF group-1 single-line value (kept beside a
    // multi-line value) is written back; `None` keeps the writer's previous
    // value-derived group 1.
    dxf.single_line_value = definition.single_line_value.clone();
    dxf.normal = Vector3::UNIT_Z;
    dxf.common = common;
    reasons.extend(text_losses(&definition.text, multiple_lines));
    acc.push(acadrust::EntityType::AttributeDefinition(dxf), ctx)?;
    acc.record(
        Some(entity.object.id),
        "attribute_definition",
        with_reasons(MappingOutcome::Exact, reasons),
    );
    Ok(())
}

/// Name the one placement loss the reference transform can cause: a collapsed
/// instance scale leaves no defined world height for the value.
const ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE: &str =
    "attribute value text cannot be mapped to world coordinates: the reference transform \
     collapses an axis";

/// Apply the reference placement to a stored block-local text placement.
///
/// The model keeps [`AttributeValue::text`] in the referenced block's local
/// frame, while each `ATTRIB` record a DXF writer emits is in the frame the
/// reference is drawn in. The point is mapped directly; the baseline direction
/// gives the world rotation and the world length of the local glyph-up vector
/// gives the height scale (exactly the inverse of the import mapping).
fn attribute_text_to_world(
    text: &mut AttributeText,
    transform: &Transform3,
) -> Option<&'static str> {
    let (sin, cos) = text.rotation.sin_cos();
    let baseline = Point3 {
        x: cos,
        y: sin,
        z: 0.0,
    };
    let up = Point3 {
        x: -sin,
        y: cos,
        z: 0.0,
    };
    let world_baseline = transform.apply_vector(baseline);
    let world_up = transform.apply_vector(up);
    let baseline_len = world_baseline.x.hypot(world_baseline.y);
    let height_scale = world_up.x.hypot(world_up.y);
    if !baseline_len.is_finite()
        || baseline_len <= 1e-12
        || !height_scale.is_finite()
        || height_scale <= 1e-12
    {
        return Some(ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE);
    }
    let position = transform.apply_point(text.position);
    if !position.x.is_finite() || !position.y.is_finite() || !position.z.is_finite() {
        return Some(ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE);
    }
    text.position = position;
    text.rotation = world_baseline.y.atan2(world_baseline.x);
    text.height *= height_scale;
    text.wrap_width = text.wrap_width.map(|width| width * height_scale);
    None
}

/// Build the `ATTRIB` children one reference carries.
///
/// The values are stored block-local (the model keeps them in the same frame as
/// the `ATTDEF` they mirror), so each placement is mapped through the
/// reference's `transform` before it is written; a DXF `ATTRIB`'s group-10
/// point and height are world-space. Returns the reference-level conversion
/// reasons: every placement/value field is written, so the only losses are the
/// text fields DXF cannot carry plus a collapsed reference transform.
pub(super) fn attributes_for(
    doc: &mut acadrust::CadDocument,
    values: &[AttributeValue],
    transform: &Transform3,
    ctx: &EntityContext,
) -> (Vec<AttributeEntity>, Vec<String>) {
    let mut output = Vec::with_capacity(values.len());
    let mut reasons = Vec::new();
    for value in values {
        let mut text = value.text.clone();
        if let Some(reason) = attribute_text_to_world(&mut text, transform) {
            reasons.push(reason.to_string());
        }
        let mut attrib = AttributeEntity::new(value.tag.clone(), value.value.clone());
        attrib.insertion_point = v3(text.position);
        attrib.alignment_point = v3(text.position);
        attrib.height = text.height;
        attrib.rotation = text.rotation;
        attrib.width_factor = text.width_factor;
        attrib.oblique_angle = text.oblique;
        attrib.text_style = style_name(ctx, text.style);
        attrib.horizontal_alignment = h_align_to_dxf(text.h_align);
        attrib.vertical_alignment = v_align_to_dxf(text.v_align);
        attrib.flags = flags_to_dxf(value.flags);
        attrib.text_generation_flags = text_generation_flags(&text);
        let multiple_lines = value.flags.multiple_lines;
        attrib.mtext_flag = mtext_flag(multiple_lines, value.flags.constant, false);
        attrib.is_multiline = multiple_lines;
        attrib.line_count = if multiple_lines {
            value.value.matches("\\P").count() as i16 + 1
        } else {
            1
        };
        attrib.embedded_mtext = if multiple_lines {
            Some(Box::new(multiline_mtext(
                &text,
                &value.value,
                style_name(ctx, text.style),
            )))
        } else {
            None
        };
        attrib.lock_position = value.flags.locked_position;
        // Minor 116: the stored DXF group-1 single-line value (kept beside a
        // multi-line value) is written back; `None` keeps the writer's previous
        // value-derived group 1.
        attrib.single_line_value = value.single_line_value.clone();
        attrib.normal = Vector3::UNIT_Z;
        attrib.common = common_for_appearance(doc, value, ctx);
        reasons.extend(text_losses(&text, multiple_lines));
        output.push(attrib);
    }
    (output, reasons)
}

/// The `EntityCommon` of one attribute value, from its stored appearance.
///
/// This is the same provenance rule as [`common_for`], but the appearance lives
/// on the [`AttributeValue`] rather than on an entity-render-attribute row.
fn common_for_appearance(
    doc: &mut acadrust::CadDocument,
    value: &AttributeValue,
    ctx: &EntityContext,
) -> acadrust::entities::EntityCommon {
    let appearance = &value.appearance;
    let mut common = acadrust::entities::EntityCommon::new();
    common.layer = ctx
        .database
        .layer(value.layer)
        .map(|layer| layer.name.clone())
        .unwrap_or_else(|| "0".to_string());
    common.color = match appearance.color {
        EntityColor::Explicit([r, g, b]) => Color::Rgb { r, g, b },
        EntityColor::ByBlock => Color::ByBlock,
        EntityColor::ByLayer => Color::ByLayer,
    };
    common.line_weight = match appearance.lineweight {
        EntityLineWeight::Explicit(mm) => {
            LineWeight::Value((mm * 100.0).round().clamp(0.0, 211.0) as i16)
        }
        EntityLineWeight::Default => LineWeight::Default,
        EntityLineWeight::ByBlock => LineWeight::ByBlock,
        EntityLineWeight::ByLayer => LineWeight::ByLayer,
    };
    common.transparency = match appearance.transparency {
        EntityTransparency::Explicit(opacity) => Transparency::Explicit(
            ((1.0 - opacity.clamp(0.0, 1.0)) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
        ),
        EntityTransparency::ByBlock => Transparency::ByBlock,
        EntityTransparency::ByLayer => Transparency::ByLayer,
    };
    common.linetype_scale = match &appearance.linetype {
        EntityLineType::Explicit { scale, .. } => *scale,
        EntityLineType::ByLayer | EntityLineType::ByBlock => {
            sanitize_linetype_scale(appearance.linetype_scale)
        }
    };
    common.linetype = match &appearance.linetype {
        EntityLineType::Explicit { name, pattern, .. } if !name.trim().is_empty() => {
            if name.trim().eq_ignore_ascii_case("BYLAYER") {
                BY_LAYER_LINETYPE.to_string()
            } else {
                if doc.line_types.get(name).is_none() {
                    doc.line_types
                        .add_or_replace(linetype_from_pattern(name, pattern));
                }
                name.clone()
            }
        }
        EntityLineType::Explicit { .. } => String::new(),
        EntityLineType::ByLayer => BY_LAYER_LINETYPE.to_string(),
        EntityLineType::ByBlock => "ByBlock".to_string(),
    };
    common
}
