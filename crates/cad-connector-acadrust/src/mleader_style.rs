//! Feed the source `MLEADERSTYLE` objects into the `cad-db` table (ADR 0019
//! decision D, P7c).
//!
//! `MLEADERSTYLE` records are DXF **objects** (they live in the
//! `ACAD_MLEADERSTYLE` dictionary, not a typed table), so the importer walks
//! `acad.objects` once and stores every record the model can represent. Before
//! P7c these records were read per entity (`style_object`) and then dropped once
//! the entity's resolved snapshot existed; now the table keeps them so a later
//! `MLEADER` creation on an imported drawing resolves the source style rather
//! than a constant.
//!
//! ## What is stored, and what is a declared limitation
//!
//! The row carries the eleven base fields plus the 22 minor-70 extended fields
//! (see [`cad_db::MLeaderStyle`]). Every DXF handle is resolved against the
//! imported tables: the linetype handle against LINETYPE, the arrowhead/block
//! handles against BLOCK_RECORD and the text-style handle against STYLE. An
//! unresolved non-null handle is stored as the declared default **and** reported
//! as an `import.mleader_style_*` diagnostic, never passed off as a resolved
//! name.
//!
//! The source fields the model does not carry (description, draw order, text
//! alignment, align space, block rotation, enable-dogleg, text attachment
//! direction, the R2013+ flag and the block-scale-enable flag) are reported as
//! `import.mleader_style_unmodelled_fields` when non-default; they are not
//! given invented homes. A non-uniform block scale is stored as its X value and
//! reported (`import.mleader_style_non_uniform_block_scale`); a non-positive or
//! non-finite scale is normalised to `1.0` and reported
//! (`import.mleader_style_invalid_scale`).

use cad_db::MLeaderStyle;
use cad_domain::{MLeaderColor, MLeaderPathType, MLeaderStyleId, MLeaderTextAngle};

use super::*;

impl ImporterBuilder<'_> {
    /// Read every source `MLEADERSTYLE` object into the `cad-db` table.
    ///
    /// The id is the source order (the `read_dim_styles` precedent); a source
    /// `Standard` replaces the builder's pinned constant row by name in place, so
    /// the table never carries two `Standard` rows.
    pub(crate) fn read_mleader_styles(&mut self) -> CadResult<()> {
        let source: Vec<acadrust::objects::MultiLeaderStyle> = self
            .acad
            .objects
            .values()
            .filter_map(|object| match object {
                acadrust::objects::ObjectType::MultiLeaderStyle(style) => {
                    Some(style.as_ref().clone())
                }
                _ => None,
            })
            .filter(|style| !style.name.trim().is_empty())
            .collect();
        for (index, style) in source.into_iter().enumerate() {
            let name = style.name.clone();
            let mut diagnostics: Vec<(&'static str, String)> = Vec::new();
            let leader_linetype = match style.line_type_handle.filter(|h| !h.is_null()) {
                None => "ByBlock".to_string(),
                Some(handle) => match self.linetype_name_for_handle(handle) {
                    Some(name) => name,
                    None => {
                        diagnostics.push((
                            "import.mleader_style_unresolved_linetype",
                            format!(
                                "multileader style '{name}': line-type handle {} does not \
                                 resolve in the LINETYPE table; the declared `ByBlock` default is \
                                 stored",
                                handle.value()
                            ),
                        ));
                        "ByBlock".to_string()
                    }
                },
            };
            let arrowhead_block = match style.arrowhead_handle.filter(|h| !h.is_null()) {
                None => String::new(),
                Some(handle) => match self.block_name_for_handle(handle) {
                    Some(name) => name,
                    None => {
                        diagnostics.push((
                            "import.mleader_style_unresolved_arrowhead",
                            format!(
                                "multileader style '{name}': arrowhead handle {} does not \
                                 resolve in the BLOCK_RECORD table; the built-in arrow default is \
                                 stored",
                                handle.value()
                            ),
                        ));
                        String::new()
                    }
                },
            };
            let block_name = match style.block_content_handle.filter(|h| !h.is_null()) {
                None => String::new(),
                Some(handle) => match self.block_name_for_handle(handle) {
                    Some(name) => name,
                    None => {
                        diagnostics.push((
                            "import.mleader_style_unresolved_block",
                            format!(
                                "multileader style '{name}': block-content handle {} does not \
                                 resolve in the BLOCK_RECORD table; the empty block name is \
                                 stored",
                                handle.value()
                            ),
                        ));
                        String::new()
                    }
                },
            };
            let text_style_name = match style.text_style_handle.filter(|h| !h.is_null()) {
                None => "Standard".to_string(),
                Some(handle) => match self.text_style_name_for_handle(handle) {
                    Some(name) => name,
                    None => {
                        diagnostics.push((
                            "import.mleader_style_unresolved_text_style",
                            format!(
                                "multileader style '{name}': text-style handle {} does not \
                                 resolve in the STYLE table; the `Standard` default is stored",
                                handle.value()
                            ),
                        ));
                        "Standard".to_string()
                    }
                },
            };
            let (scale_factor, block_scale) =
                self.mleader_style_scales(&style, &name, &mut diagnostics);
            let unmodelled = mleader_unmodelled_source_fields(&style);
            if !unmodelled.is_empty() {
                diagnostics.push((
                    "import.mleader_style_unmodelled_fields",
                    format!(
                        "multileader style '{name}': the source carries fields this build does \
                         not store ({}); they are not round-tripped",
                        unmodelled.join(", ")
                    ),
                ));
            }
            let row = MLeaderStyle {
                id: MLeaderStyleId(index as u128 + 1),
                name: style.name.clone(),
                path_type: domain_path_type(style.path_type),
                content_type: style.content_type as i16,
                text_height: style.text_height,
                arrowhead_size: style.arrowhead_size,
                landing_gap: style.landing_gap,
                dogleg_length: style.landing_distance,
                text_style_name,
                left_attachment: style.text_left_attachment as i16,
                text_angle_type: domain_text_angle(style.text_angle_type as i16),
                leader_color: domain_color(style.line_color),
                leader_linetype,
                leader_lineweight: lineweight_token(style.line_weight.value()),
                arrowhead_block,
                break_size: style.break_gap_size,
                max_leader_points: style.max_leader_points,
                first_segment_angle: style.first_segment_angle,
                second_segment_angle: style.second_segment_angle,
                enable_landing: style.enable_landing,
                annotative: style.is_annotative,
                scale_factor,
                default_text: style.default_text.clone(),
                text_color: domain_color(style.text_color),
                text_always_left: style.text_always_left,
                text_frame: style.text_frame,
                right_attachment: style.text_right_attachment as i16,
                top_attachment: style.text_top_attachment as i16,
                bottom_attachment: style.text_bottom_attachment as i16,
                block_name,
                block_connection: style.block_content_connection as i16,
                block_color: domain_color(style.block_content_color),
                block_scale,
            };
            for (code, message) in diagnostics {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: code.into(),
                    message,
                });
            }
            self.builder.insert_mleader_style(row)?;
        }
        Ok(())
    }

    /// The positive scale fields of one style, with the non-uniform/non-positive
    /// source states reported instead of silently collapsed.
    fn mleader_style_scales(
        &self,
        style: &acadrust::objects::MultiLeaderStyle,
        name: &str,
        diagnostics: &mut Vec<(&'static str, String)>,
    ) -> (f64, f64) {
        let scale_factor = if style.scale_factor.is_finite() && style.scale_factor > 0.0 {
            style.scale_factor
        } else {
            diagnostics.push((
                "import.mleader_style_invalid_scale",
                format!(
                    "multileader style '{name}': scale 142 is {:?}, which this build cannot \
                     consume; it is stored as the pinned 1.0 default",
                    style.scale_factor
                ),
            ));
            1.0
        };
        let (x, y, z) = (
            style.block_content_scale_x,
            style.block_content_scale_y,
            style.block_content_scale_z,
        );
        let uniform = (x - y).abs() < 1e-12 && (y - z).abs() < 1e-12;
        let block_scale = if x.is_finite() && x > 0.0 {
            if !uniform {
                diagnostics.push((
                    "import.mleader_style_non_uniform_block_scale",
                    format!(
                        "multileader style '{name}': block scale is ({x}, {y}, {z}); the single \
                         stored value keeps the X factor {x}"
                    ),
                ));
            }
            x
        } else {
            diagnostics.push((
                "import.mleader_style_invalid_scale",
                format!(
                    "multileader style '{name}': block scale X is {x:?}; it is stored as the \
                     pinned 1.0 default"
                ),
            ));
            1.0
        };
        (scale_factor, block_scale)
    }

    /// The source linetype name a non-null handle points at.
    fn linetype_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        self.acad
            .line_types
            .iter()
            .find(|linetype| linetype.handle.value() == handle.value())
            .map(|linetype| linetype.name.clone())
    }

    /// The source block name a non-null handle points at.
    fn block_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        self.acad
            .block_records
            .iter()
            .find(|record| record.handle.value() == handle.value())
            .map(|record| record.name.clone())
    }
}

/// The non-default source fields that have no stored column in this build.
fn mleader_unmodelled_source_fields(
    style: &acadrust::objects::MultiLeaderStyle,
) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if !style.description.trim().is_empty() {
        fields.push("description");
    }
    if !style.enable_dogleg {
        fields.push("enable_dogleg (291)");
    }
    if style.text_attachment_direction as i16 != 0 {
        fields.push("text_attachment_direction (271)");
    }
    if style.text_alignment as i16 != 0 {
        fields.push("text_alignment (176)");
    }
    if style.leader_draw_order as i16 != 0 {
        fields.push("leader_draw_order (172)");
    }
    if style.multileader_draw_order as i16 != 0 {
        fields.push("multileader_draw_order (171)");
    }
    if style.align_space != 0.0 {
        fields.push("align_space (46)");
    }
    if style.block_content_rotation != 0.0 {
        fields.push("block_content_rotation (141)");
    }
    if style.enable_block_scale {
        fields.push("enable_block_scale (293)");
    }
    if style.enable_block_rotation {
        fields.push("enable_block_rotation (294)");
    }
    if style.property_changed {
        fields.push("property_changed (295)");
    }
    if style.unknown_flag_298 {
        fields.push("unknown_flag_298 (298)");
    }
    fields
}

/// A source colour as the domain's raw ACI/true-colour pair.
fn domain_color(color: acadrust::types::Color) -> MLeaderColor {
    MLeaderColor {
        index: color.index(),
        true_color: color.to_true_color_value(),
    }
}

/// A DXF lineweight code as the token the `MLEADERSTYLE` grammar stores.
fn lineweight_token(code: i16) -> String {
    match code {
        -3 => "Default".to_string(),
        -2 => "ByBlock".to_string(),
        -1 => "ByLayer".to_string(),
        value if value >= 0 => format!("{:.2}", f64::from(value) / 100.0),
        _ => "ByBlock".to_string(),
    }
}

/// The domain mirror of the style object's path type.
fn domain_path_type(path_type: acadrust::objects::MultiLeaderPathType) -> MLeaderPathType {
    match path_type {
        acadrust::objects::MultiLeaderPathType::Invisible => MLeaderPathType::Invisible,
        acadrust::objects::MultiLeaderPathType::StraightLineSegments => {
            MLeaderPathType::StraightLineSegments
        }
        acadrust::objects::MultiLeaderPathType::Spline => MLeaderPathType::Spline,
    }
}

/// The domain mirror of the style object's text angle type (`175`).
///
/// The cast to `i16` is the group's own code, so an unknown source code reads as
/// the same default the entity reader and acadrust use.
pub(crate) fn domain_text_angle(value: i16) -> MLeaderTextAngle {
    MLeaderTextAngle::from_dxf(value)
}
