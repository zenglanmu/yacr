//! Block attribute conversion (`ATTDEF` definitions and `ATTRIB` values).
//!
//! ADR-0055 M2: an `ATTDEF` is a block **member entity** of class
//! [`SemanticGeometry::AttributeDefinition`]; the concrete values a reference
//! carries live on [`SemanticGeometry::Insert::attributes`] in the same
//! block-local frame. This module maps acadrust's typed entities onto that
//! model. It never flattens an `ATTDEF` into a `TEXT` (that was the pre-M2
//! behaviour) and never guesses an owner for a standalone `ATTRIB`.
//!
//! Submodule of [`crate::entity`].

use super::*;

use acadrust::entities::attribute_definition::{
    HorizontalAlignment as DxfHAlign, MTextFlag as DxfMTextFlag, VerticalAlignment as DxfVAlign,
};

/// Why an attribute text placement could not be stored verbatim.
const ATTRIBUTE_HEIGHT_DEGENERATE: &str = "attribute.height_degenerate";
const ATTRIBUTE_TEXT_NONFINITE: &str = "attribute.text_nonfinite";
const ATTRIBUTE_WIDTH_FACTOR_DEGENERATE: &str = "attribute.width_factor_degenerate";
const ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE: &str = "attribute.instance_transform_degenerate";
/// DXF group 71 bits other than `2` (backward) and `4` (upside down) have no
/// domain field; the known bits are stored, the rest is reported.
const ATTRIBUTE_GENERATION_FLAG_REASON: &str = "attribute.generation_flags_unmodelled";
/// The embedded MTEXT of a multi-line attribute carries layout fields the
/// domain does not model (background, columns, drawing direction, ...); the
/// flag and the modelled text/width/height/style/line-spacing are kept and the
/// rest is reported instead of silently dropped.
const ATTRIBUTE_MULTILINE_UNMODELLED: &str = "attribute.multiline_layout_unmodelled";
/// The embedded MTEXT line-spacing factor cannot be stored (non-positive or
/// non-finite); the neutral factor is used and reported.
const ATTRIBUTE_LINE_SPACING_DEGENERATE: &str = "attribute.line_spacing_factor_degenerate";

/// Map acadrust's `ATTDEF`/`ATTRIB` flags onto the domain's named flags.
///
/// acadrust exposes two lock-position carriers: the group-70 flag bit
/// (`flags.locked_position`) and the separate R2007+ field `lock_position`
/// (DXF group 280; read/written independently from the flag bits). The domain
/// model stores one `locked_position` flag, so either carrier locks it; the
/// export writes both from that flag. No other flag is mixed with the separate
/// field.
fn map_attribute_flags(
    flags: acadrust::entities::AttributeFlags,
    lock_position: bool,
    multiple_lines: bool,
) -> AttributeFlags {
    AttributeFlags {
        invisible: flags.invisible,
        constant: flags.constant,
        verify: flags.verify,
        preset: flags.preset,
        locked_position: flags.locked_position || lock_position,
        annotative: flags.annotative,
        multiple_lines,
    }
}

/// Whether an acadrust `ATTDEF`/`ATTRIB` is a multi-line attribute.
///
/// The R2018+ embedded MTEXT flag (`mtext_flag` non-single) and the derived
/// `is_multiline` flag both count; a bare embedded MTEXT object also makes the
/// attribute multi-line even if the source forgot the flag bit.
fn is_multiline_attribute(
    flag: DxfMTextFlag,
    is_multiline: bool,
    embedded_mtext: Option<&acadrust::entities::MText>,
) -> bool {
    is_multiline || !matches!(flag, DxfMTextFlag::SingleLine) || embedded_mtext.is_some()
}

/// The expected embedded-MTEXT attachment point for a text alignment pair.
fn expected_attachment(
    h_align: TextAlignH,
    v_align: TextAlignV,
) -> acadrust::entities::AttachmentPoint {
    use acadrust::entities::AttachmentPoint;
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

/// Map the `ATTDEF`/`ATTRIB` horizontal alignment onto the text vocabulary.
fn map_attribute_h_align(align: DxfHAlign) -> TextAlignH {
    match align {
        DxfHAlign::Center | DxfHAlign::Middle => TextAlignH::Center,
        DxfHAlign::Right => TextAlignH::Right,
        // Aligned/Fit still start at the left point; no stretch is invented.
        DxfHAlign::Left | DxfHAlign::Aligned | DxfHAlign::Fit => TextAlignH::Left,
    }
}

/// Map the `ATTDEF`/`ATTRIB` vertical alignment onto the text vocabulary.
fn map_attribute_v_align(align: DxfVAlign) -> TextAlignV {
    match align {
        DxfVAlign::Baseline => TextAlignV::Baseline,
        DxfVAlign::Bottom => TextAlignV::Bottom,
        DxfVAlign::Middle => TextAlignV::Middle,
        DxfVAlign::Top => TextAlignV::Top,
    }
}

impl<'a> ImporterBuilder<'a> {
    /// The text placement of one `ATTDEF`/`ATTRIB`, sanitised for storage.
    ///
    /// The rotation/oblique/normal are applied through the shared OCS rule the
    /// TEXT path uses (`text_ocs_placement`). A value the write validator would
    /// reject (non-finite position, non-positive height, a degenerate width
    /// factor) is replaced by the neutral value and named in `losses`; it is never
    /// stored as a value that cannot be drawn.
    #[allow(clippy::too_many_arguments)]
    fn attribute_text_fields(
        &mut self,
        style: &str,
        normal: acadrust::types::Vector3,
        insertion_point: acadrust::types::Vector3,
        alignment_point: acadrust::types::Vector3,
        height: f64,
        rotation: f64,
        width_factor: f64,
        oblique: f64,
        h_align: DxfHAlign,
        v_align: DxfVAlign,
        text_generation_flags: i16,
        multiline: bool,
        embedded_mtext: Option<&acadrust::entities::MText>,
    ) -> (AttributeText, Vec<String>) {
        let mut losses = Vec::new();
        let h = map_attribute_h_align(h_align);
        let v = map_attribute_v_align(v_align);
        // DXF places aligned text at group 11 when the alignment is not the
        // left/baseline default (exactly the TEXT rule).
        let raw_position = if (h, v) != (TextAlignH::Left, TextAlignV::Baseline) {
            alignment_point
        } else {
            insertion_point
        };
        let p = p3(raw_position);
        let raw_rotation = rotation;
        let (position, rotation) = text_ocs_placement(p3(normal), p, rotation);
        let position = if position.x.is_finite() && position.y.is_finite() && position.z.is_finite()
        {
            position
        } else {
            losses.push(ATTRIBUTE_TEXT_NONFINITE.to_string());
            Point3::default()
        };
        let mut height = if height.is_finite() && height > 0.0 {
            height
        } else {
            losses.push(ATTRIBUTE_HEIGHT_DEGENERATE.to_string());
            1.0
        };
        let mut wrap_width = None;
        let mut line_spacing = TextLineSpacing::default();
        let mut style_id = self.style_id(style);
        let mut font = self.style_font(style);
        if multiline {
            if let Some(mtext) = embedded_mtext {
                // The embedded MTEXT is the authoritative layout for a
                // multi-line attribute: its height, rectangle width, style and
                // line spacing are the fields the domain stores (the content
                // is already the adopted `default_value`/`value`).
                if mtext.height.is_finite() && mtext.height > 0.0 {
                    height = mtext.height;
                } else if mtext.height != 0.0 {
                    losses.push(ATTRIBUTE_HEIGHT_DEGENERATE.to_string());
                }
                if mtext.rectangle_width.is_finite() && mtext.rectangle_width > 0.0 {
                    wrap_width = Some(mtext.rectangle_width);
                } else if mtext.rectangle_width != 0.0 {
                    losses.push(ATTRIBUTE_MULTILINE_UNMODELLED.to_string());
                }
                if !mtext.style.trim().is_empty() {
                    style_id = self.style_id(&mtext.style);
                    font = self.style_font(&mtext.style);
                }
                let (spacing, degenerate) = super::map_mtext_line_spacing(
                    mtext.line_spacing_factor,
                    mtext.line_spacing_style,
                );
                line_spacing = spacing;
                if degenerate {
                    losses.push(ATTRIBUTE_LINE_SPACING_DEGENERATE.to_string());
                }
                // The domain has no embedded-MTEXT background, columns,
                // drawing-direction, rectangle-height or extents fields, and
                // the embedded insertion point / rotation / attachment / normal
                // are derived from the attribute's own fields. Report a source
                // that differs instead of silently dropping it.
                let position_differs = (mtext.insertion_point.x - p.x).abs() > 1e-9
                    || (mtext.insertion_point.y - p.y).abs() > 1e-9
                    || (mtext.insertion_point.z - p.z).abs() > 1e-9;
                let rotation_differs = (mtext.rotation - raw_rotation).abs() > 1e-9;
                let attachment_differs = mtext.attachment_point != expected_attachment(h, v);
                let unmodelled = position_differs
                    || rotation_differs
                    || attachment_differs
                    || mtext.normal != acadrust::types::Vector3::UNIT_Z
                    || mtext.drawing_direction
                        != acadrust::entities::mtext::DrawingDirection::LeftToRight
                    || mtext.background_fill_flags != 0
                    || mtext.background_scale != 1.5
                    || mtext.rectangle_height.is_some()
                    || mtext.extents_width != 0.0
                    || mtext.extents_height != 0.0
                    || mtext.column_data.column_type != 0;
                if unmodelled {
                    losses.push(ATTRIBUTE_MULTILINE_UNMODELLED.to_string());
                }
            }
        }
        let width_factor = match text_width_factor_from_dxf(width_factor) {
            Some(factor) => factor,
            None => {
                losses.push(ATTRIBUTE_WIDTH_FACTOR_DEGENERATE.to_string());
                DEFAULT_TEXT_WIDTH_FACTOR
            }
        };
        let rotation = if rotation.is_finite() { rotation } else { 0.0 };
        let oblique = if oblique.is_finite() { oblique } else { 0.0 };
        // DXF group 71: 2 = backward (mirror in X), 4 = upside down (mirror in
        // Y). Both are whole-run transforms. Any other bit has no field here
        // and is reported rather than discarded silently.
        let backwards = text_generation_flags & 0x2 != 0;
        let upside_down = text_generation_flags & 0x4 != 0;
        if text_generation_flags & !0x6 != 0 {
            losses.push(ATTRIBUTE_GENERATION_FLAG_REASON.to_string());
        }
        (
            AttributeText {
                position,
                height,
                rotation,
                style: style_id,
                width_factor,
                h_align: h,
                v_align: v,
                wrap_width,
                line_spacing,
                font,
                oblique,
                backwards,
                upside_down,
            },
            losses,
        )
    }

    /// Convert one `ATTDEF` into its block-member definition geometry.
    ///
    /// The ordering key is a monotonically increasing import ordinal: it keeps
    /// the source order within a block (the only order a reader can observe
    /// there) without pretending the source handle is an order.
    pub(crate) fn attribute_definition_semantics(
        &mut self,
        a: &acadrust::entities::AttributeDefinition,
    ) -> (SemanticGeometry, Completeness) {
        let multiline =
            is_multiline_attribute(a.mtext_flag, a.is_multiline, a.embedded_mtext.as_deref());
        let (text, losses) = self.attribute_text_fields(
            &a.text_style,
            a.normal,
            a.insertion_point,
            a.alignment_point,
            a.height,
            a.rotation,
            a.width_factor,
            a.oblique_angle,
            a.horizontal_alignment,
            a.vertical_alignment,
            a.text_generation_flags,
            multiline,
            a.embedded_mtext.as_deref(),
        );
        let order = self.next_attribute_order;
        self.next_attribute_order += 1;
        let default_value = match (multiline, a.embedded_mtext.as_deref()) {
            (true, Some(mtext)) if !mtext.value.is_empty() => mtext.value.clone(),
            _ => a.default_value.clone(),
        };
        let definition = AttributeDefinition {
            tag: a.tag.clone(),
            prompt: a.prompt.clone(),
            default_value,
            flags: map_attribute_flags(a.flags, a.lock_position, multiline),
            order,
            text,
            source_handle: Some(format!("{:X}", a.common.handle.value())),
        };
        let geometry = SemanticGeometry::AttributeDefinition(Box::new(definition));
        let mut completeness = attribute_completeness(
            &mut self.reported_reasons,
            &mut self.diagnostics,
            losses,
            a.common.handle.value(),
        );
        if let Some(field_completeness) =
            self.field_text_host("ATTDEF", a.common.handle, &a.default_value)
        {
            completeness = completeness.combine(field_completeness);
        }
        (geometry, completeness)
    }

    /// Convert an `ATTRIB` text placement from the file's world frame into the
    /// owning reference's block-local frame.
    ///
    /// A DXF/DWG `ATTRIB` is a separate entity whose group-10 point, rotation
    /// and height are stored in the coordinate system it is drawn in (world or
    /// the containing block's space), while [`AttributeValue::text`] is defined
    /// in the same block-local frame as the `ATTDEF` it mirrors. Storing the
    /// world placement verbatim would make the representation apply the
    /// reference transform a second time.
    ///
    /// The inverse affine map is applied to the point; the baseline direction
    /// (through the inverse linear part) gives the local rotation, and the
    /// height is divided by the world length of the local glyph-up vector. That
    /// is exact for the placements this importer builds (rotation × per-axis
    /// scale, no shear) and remains well-defined for a non-uniform scale. A
    /// singular or non-finite transform is refused by name instead of storing an
    /// invented placement.
    fn attribute_text_to_block_local(
        text: &mut AttributeText,
        transform: &Transform3,
    ) -> Option<&'static str> {
        let Some(inverse) = transform.inverse() else {
            return Some(ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE);
        };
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
        let local_baseline = inverse.apply_vector(baseline);
        let local_up = inverse.apply_vector(up);
        let baseline_len = local_baseline.x.hypot(local_baseline.y);
        let inverse_up_len = local_up.x.hypot(local_up.y);
        if !baseline_len.is_finite()
            || baseline_len <= 1e-12
            || !inverse_up_len.is_finite()
            || inverse_up_len <= 1e-12
        {
            return Some(ATTRIBUTE_INSTANCE_TRANSFORM_DEGENERATE);
        }
        let position = inverse.apply_point(text.position);
        if !position.x.is_finite() || !position.y.is_finite() || !position.z.is_finite() {
            return Some(ATTRIBUTE_TEXT_NONFINITE);
        }
        text.position = position;
        text.rotation = local_baseline.y.atan2(local_baseline.x);
        // |L^-1 * world_up| = 1 / (world length of the local height vector), so
        // multiplying by it is dividing by the instance's height scale.
        text.height *= inverse_up_len;
        // The multi-line embedded-MTEXT reference width is in the same frame as
        // the height, so it follows the same scale.
        text.wrap_width = text.wrap_width.map(|width| width * inverse_up_len);
        None
    }

    /// Convert one `ATTRIB` carried by an `INSERT` into a block-local value.
    ///
    /// The acadrust reader already attached the value to its reference, so no
    /// owner is guessed. Duplicate tags stay allowed: the vector keeps every
    /// value in source order, exactly as the model permits. `transform` is the
    /// owning reference's cell placement (block base included); the file stores
    /// the value's placement in world space, so it is mapped back into the
    /// block frame here.
    pub(crate) fn attribute_value(
        &mut self,
        a: &acadrust::entities::AttributeEntity,
        transform: &Transform3,
    ) -> (AttributeValue, Completeness) {
        let multiline =
            is_multiline_attribute(a.mtext_flag, a.is_multiline, a.embedded_mtext.as_deref());
        let (mut text, mut losses) = self.attribute_text_fields(
            &a.text_style,
            a.normal,
            a.insertion_point,
            a.alignment_point,
            a.height,
            a.rotation,
            a.width_factor,
            a.oblique_angle,
            a.horizontal_alignment,
            a.vertical_alignment,
            a.text_generation_flags,
            multiline,
            a.embedded_mtext.as_deref(),
        );
        if let Some(reason) = Self::attribute_text_to_block_local(&mut text, transform) {
            losses.push(reason.to_string());
        }
        let layer = self
            .layer_ids
            .get(&a.common.layer)
            .copied()
            .unwrap_or_else(|| self.layer_ids.get("0").copied().unwrap_or(LayerId(0)));
        let value = AttributeValue {
            tag: a.tag.clone(),
            value: match (multiline, a.embedded_mtext.as_deref()) {
                (true, Some(mtext)) if !mtext.value.is_empty() => mtext.value.clone(),
                _ => a.value.clone(),
            },
            flags: map_attribute_flags(a.flags, a.lock_position, multiline),
            text,
            layer,
            appearance: self.attribute_appearance(&a.common),
            source_handle: Some(format!("{:X}", a.common.handle.value())),
        };
        let mut completeness = attribute_completeness(
            &mut self.reported_reasons,
            &mut self.diagnostics,
            losses,
            a.common.handle.value(),
        );
        if let Some(field_completeness) = self.field_text_host("ATTRIB", a.common.handle, &a.value)
        {
            completeness = completeness.combine(field_completeness);
        }
        (value, completeness)
    }

    /// The draw appearance of one attribute value, preserving symbolic provenance.
    ///
    /// The rules are the same ones an entity row uses: `ByLayer` stays symbolic
    /// (the representation resolves it against the value's own layer), `ByBlock`
    /// stays symbolic (the representation resolves it against the containing
    /// INSERT), and a concrete value is stored byte-identically.
    fn attribute_appearance(&self, common: &EntityCommon) -> AttributeAppearance {
        let handle_name = common
            .linetype_handle
            .filter(|h| !h.is_null())
            .and_then(|h| self.linetype_names_by_handle.get(&h.value()).cloned());
        let source_linetype: String = if is_bylayer_linetype(&common.linetype) {
            match handle_name {
                Some(name) => name,
                None => common.linetype.clone(),
            }
        } else {
            common.linetype.clone()
        };
        let named_key = source_linetype.trim().to_ascii_lowercase();
        let named_pattern =
            if is_bylayer_linetype(&source_linetype) || is_byblock_linetype(&source_linetype) {
                None
            } else {
                self.linetype_patterns.get(&named_key).cloned()
            };
        AttributeAppearance {
            transparency: resolve_entity_transparency(common.transparency),
            color: resolve_entity_color(common.color),
            lineweight: resolve_entity_lineweight(common.line_weight),
            linetype: resolve_entity_linetype(
                &source_linetype,
                common.linetype_scale,
                named_pattern,
            ),
            linetype_scale: sanitize_linetype_scale(common.linetype_scale),
        }
    }
}

/// Fold text-placement losses into a verdict and report each reason once.
fn attribute_completeness(
    reported: &mut BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
    losses: Vec<String>,
    handle: u64,
) -> Completeness {
    if losses.is_empty() {
        return Completeness::Complete;
    }
    for reason in &losses {
        if reported.insert(reason.clone()) {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.attribute_partial".into(),
                message: if reason == ATTRIBUTE_GENERATION_FLAG_REASON {
                    format!(
                        "attribute (handle {handle:X}) has DXF group-71 generation-flag bits this \
                         build does not model; the backwards and upside-down bits were kept"
                    )
                } else if reason == ATTRIBUTE_MULTILINE_UNMODELLED {
                    format!(
                        "attribute (handle {handle:X}) has embedded-MTEXT layout this build does \
                         not model; the multi-line flag and the text/width/height/style/\
                         line-spacing fields were kept"
                    )
                } else if reason == ATTRIBUTE_LINE_SPACING_DEGENERATE {
                    format!(
                        "attribute (handle {handle:X}) has a degenerate embedded-MTEXT \
                         line-spacing factor; the neutral factor is used instead"
                    )
                } else {
                    format!(
                        "attribute (handle {handle:X}) has a {reason} placement; the neutral value \
                         is used instead"
                    )
                },
            });
        }
    }
    Completeness::Partial(losses)
}
