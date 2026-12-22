//! The style-table projections of `cad_status` (`textStyles`, `dimStyles`,
//! `mleaderStyles`).
//!
//! One row per stored `DIMSTYLE` / `MLEADERSTYLE` table entry; the values are
//! copied verbatim from the authoritative tables and the enum fields use their
//! canonical typed tokens. Nothing here derives a value or mutates a table.

use serde::Serialize;

/// One stored text-style row (`cad_status.textStyles[]`).
///
/// The stored name, the logical font resource keys, and the row's extra fields
/// (font tokens, fixed height, width factor, oblique angle, generation flags,
/// annotative/orientation). Every value is copied from the authoritative tables
/// — `cad_db::Style` plus `cad_db::StyleAttributes` — and nothing is derived
/// here, so the dialog edits exactly what the database holds.
///
/// This build has no current text-style variable of its own, so no `current`
/// flag is invented; the session token is projected separately as
/// `currentProperties.textStyle`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTextStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether any stored entity references this text style.
    pub in_use: bool,
    /// Number of stored entity records referencing this text style (model
    /// space, paper layouts and block definitions each counted once; never
    /// expanded per `INSERT`). `0` means unused.
    pub usage_count: usize,
    /// The stored font resource keys, in table order.
    pub resource_keys: Vec<String>,
    /// The primary font file/family token (`None` when the row declares none).
    pub font_name: Option<String>,
    /// The font style token (`Regular`, `Bold`, …); storage-only for DXF.
    pub font_style: Option<String>,
    /// The big-font token, or `None` when the row uses no big font.
    pub big_font: Option<String>,
    /// Whether the row asks for a big font — the dialog's Use Big Font state.
    pub use_big_font: bool,
    /// The style's fixed cap height; `0.0` means "not fixed".
    pub height: f64,
    /// Glyph width factor (`1.0` = unchanged).
    pub width_factor: f64,
    /// Glyph slant in degrees (`0.0` = upright).
    pub oblique_angle: f64,
    /// Text runs backwards (DXF group `71` bit `2`).
    pub backwards: bool,
    /// Text is upside down (DXF group `71` bit `4`).
    pub upside_down: bool,
    /// Vertical text (DXF group `70` bit `4`).
    pub vertical: bool,
    /// The style is annotative.
    pub annotative: bool,
    /// Match text orientation to layout (only ever set on an annotative row).
    pub match_orientation: bool,
}

impl CadTextStyleStatus {
    /// Project one stored text style and its extra fields verbatim.
    pub(crate) fn from_style(
        style: &cad_db::Style,
        attributes: &cad_db::StyleAttributes,
        usage_count: usize,
    ) -> Self {
        Self {
            name: style.name.clone(),
            in_use: usage_count > 0,
            usage_count,
            resource_keys: style.resource_keys.clone(),
            font_name: attributes.font_name.clone(),
            font_style: attributes.font_style.clone(),
            big_font: attributes.big_font.clone(),
            use_big_font: attributes.uses_big_font(),
            height: attributes.height,
            width_factor: attributes.width_factor,
            oblique_angle: attributes.oblique_angle,
            backwards: attributes.backwards,
            upside_down: attributes.upside_down,
            vertical: attributes.vertical,
            annotative: attributes.annotative,
            match_orientation: attributes.match_orientation,
        }
    }
}

/// One stored `DIMSTYLE` table row (`cad_status.dimStyles[]`).
///
/// The subset the Dimension Style Manager reads and edits: the display-driving
/// variables exposed in its modify form plus the current-style flag. Every
/// value is copied from `cad_db::DimStyle`; nothing is derived.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDimStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether the session's current dimension style resolves to this row.
    pub current: bool,
    /// Whether any stored dimension references this style.
    pub in_use: bool,
    /// Number of stored entities whose dimension snapshot names this style
    /// (model space, paper layouts and block definitions each counted once).
    pub usage_count: usize,
    /// `DIMTXT`: measurement text height.
    pub text_height: f64,
    /// `DIMASZ`: arrowhead size.
    pub arrow_size: f64,
    /// `DIMEXO`: extension-line offset from the origin.
    pub ext_offset: f64,
    /// `DIMEXE`: extension-line extension past the dimension line.
    pub ext_beyond: f64,
    /// `DIMGAP`: gap between dimension line and measurement text.
    pub text_gap: f64,
    /// `DIMSCALE`: overall size scale.
    pub scale: f64,
    /// `DIMDEC`: primary-unit decimal places.
    pub decimals: i16,
    /// `DIMCEN`: centre mark/line size.
    pub center_mark: f64,
    /// `DIMLFAC`: linear measurement scale factor.
    pub linear_factor: f64,
    /// `DIMRND`: distance rounding.
    pub rounding: f64,
    /// `DIMTXSTY`: resolved text-style name.
    pub text_style_name: String,
    /// `DIMTAD`: vertical text position (`0..=4`).
    pub text_vertical: i16,
    /// `DIMPOST`: measurement prefix/suffix template.
    pub postfix: String,
    /// `DIMSE1`: suppress the first extension line.
    pub suppress_ext1: bool,
    /// `DIMSE2`: suppress the second extension line.
    pub suppress_ext2: bool,
    /// `DIMSD1`: suppress the first dimension line and arrow.
    pub suppress_dim1: bool,
    /// `DIMSD2`: suppress the second dimension line and arrow.
    pub suppress_dim2: bool,
    /// `DIMTVP`: text vertical offset as a fraction of text height.
    pub text_vertical_position: f64,
    /// `DIMZIN`: zero-suppression bit field.
    pub zero_suppression: i16,
    /// `DIMLUNIT`: linear unit format code.
    pub linear_unit_format: i16,
    /// `DIMDSEP`: decimal separator character code.
    pub decimal_separator: i16,
    /// `DIMJUST`: horizontal text justification code.
    pub text_justification: i16,
    /// `DIMTIH`: text inside extensions is horizontal.
    pub text_inside_horizontal: bool,
    /// `DIMTOH`: text outside extensions is horizontal.
    pub text_outside_horizontal: bool,
    /// `DIMATFIT`: text/arrow fit code.
    pub text_fit: i16,
    /// `DIMTIX`: force text inside extension lines.
    pub text_inside_extensions: bool,
    /// `DIMTOFL`: draw dimension line inside even when text is outside.
    pub text_outside_flow_line: bool,
    /// `DIMCLRD`: dimension-line colour ACI.
    pub dim_line_color: i16,
    /// `DIMCLRE`: extension-line colour ACI.
    pub ext_line_color: i16,
    /// `DIMCLRT`: text colour ACI.
    pub text_color: i16,
    /// `DIMDLE`: dimension-line extension past the arrows.
    pub dim_line_extension: f64,
    /// `DIMDLI`: baseline spacing.
    pub dim_line_increment: f64,
    /// `DIMCONTINUEMODE`: continue-dimension mode flag.
    pub continue_mode: bool,
    /// `DIMLTYPE`: dimension-line linetype token (`ByBlock` by default).
    pub dim_line_linetype: String,
    /// `DIMLWD`: dimension-line lineweight token (`ByBlock` by default).
    pub dim_line_lineweight: String,
    /// `DIMLWE`: extension-line lineweight token (`ByBlock` by default).
    pub ext_line_lineweight: String,
    /// `DIMTFAC`: fraction/tolerance text height scale (`1.0` by default).
    pub text_fraction_scale: f64,
    /// `DIMFRAC`: stacked-fraction format code (`0..=4`).
    pub fraction_format: i16,
    /// `DIMARCSYM`: arc-length symbol position code (`0..=2`).
    pub arc_length_symbol: i16,
    /// `DIMBLK1`: first arrowhead block name (`""` = built-in arrow).
    pub arrow_block_1: String,
    /// `DIMBLK2`: second arrowhead block name (`""` = built-in arrow).
    pub arrow_block_2: String,
    /// `DIMLDRBLK`: leader arrowhead block name (`""` = built-in arrow).
    pub leader_arrow_block: String,
    // ── Batch A1 stored-only fields (minor 71): every value is copied verbatim
    // from `cad_db::DimStyle`; `DimStyle::resolved` does not consume them yet
    // (stored and round-tripped only, no synthesized display change) ──
    /// `DIMFXLON`: fixed-length extension lines enabled.
    pub fixed_length_ext: bool,
    /// `DIMFXL`: fixed extension-line length (`1.0` by default).
    pub fixed_length_ext_length: f64,
    /// `DIMJOGANG`: radius jog angle in degrees (`5..=90`, `45` by default).
    pub radius_jog_angle: f64,
    /// `DIMTFILL`: text background fill mode (`0..=2`).
    pub text_fill: i16,
    /// `DIMTFILLCLR`: text background fill ACI colour (`0..=256`).
    pub text_fill_color: i16,
    /// `DIMTXTDIRECTION`: text view direction (`false` left-to-right).
    pub text_direction: bool,
    /// `DIMSOXD`: suppress arrows when they do not fit.
    pub suppress_outside_arrows: bool,
    /// `DIMTMOVE`: text movement mode (`0..=2`).
    pub text_move: i16,
    /// `DIMUPT`: user-positioned text.
    pub place_text_manually: bool,
    /// `DIMAUNIT`: angular unit format (`0..=3`).
    pub angular_unit_format: i16,
    /// `DIMADEC`: angular precision (`-1..=8`).
    pub angular_decimals: i16,
    /// `DIMAZIN`: angle zero suppression (`0..=3`).
    pub angular_zero_suppression: i16,
    // ── Batch A2 stored-only fields (minor 73): Alternate Units + Tolerances;
    // every value is copied verbatim from `cad_db::DimStyle` and
    // `DimStyle::resolved` does not consume them yet ──
    /// `DIMALT`: display alternate units.
    pub display_alternate_units: bool,
    /// `DIMALTU`: alternate unit format (`1..=8`).
    pub alt_unit_format: i16,
    /// `DIMALTD`: alternate unit precision (`0..=8`).
    pub alt_decimals: i16,
    /// `DIMALTF`: alternate unit multiplier.
    pub alt_multiplier: f64,
    /// `DIMALTRND`: alternate distance rounding.
    pub alt_round: f64,
    /// `DIMAPOST`: alternate prefix/suffix template.
    pub alt_post: String,
    /// `DIMALTZ`: alternate zero-suppression bit field (`0..=15`).
    pub alt_zero_suppression: i16,
    /// `DIMTOL`: generate tolerance values.
    pub tolerance_generate: bool,
    /// `DIMLIM`: generate limit dimensions.
    pub tolerance_limits: bool,
    /// `DIMTDEC`: tolerance precision (`0..=8`).
    pub tolerance_decimals: i16,
    /// `DIMTP`: upper tolerance value.
    pub tolerance_upper: f64,
    /// `DIMTM`: lower tolerance value.
    pub tolerance_lower: f64,
    /// `DIMTOLJ`: tolerance vertical position (`0..=2`).
    pub tolerance_vertical: i16,
    /// `DIMTZIN`: tolerance zero-suppression bit field (`0..=15`).
    pub tolerance_zero_suppression: i16,
    /// `DIMALTTD`: alternate tolerance precision (`0..=8`).
    pub alt_tolerance_decimals: i16,
    /// `DIMALTTZ`: alternate tolerance zero-suppression bit field (`0..=15`).
    pub alt_tolerance_zero_suppression: i16,
    // ── Batch A3 stored-only fields (minor 75): every value is copied verbatim
    // from `cad_db::DimStyle`; `DimStyle::resolved` does not consume them yet ──
    /// `DIMANNO`: annotative style flag (stored only; no annotation scaling is
    /// claimed by this build).
    pub annotative: bool,
    /// `DIMLTEX1`: extension-line 1 linetype token (`ByBlock` by default).
    pub ext_line_linetype1: String,
    /// `DIMLTEX2`: extension-line 2 linetype token (`ByBlock` by default).
    pub ext_line_linetype2: String,
    /// `DIMTMZF`: primary sub-unit factor (`100.0` by default).
    pub sub_units_factor: f64,
    /// `DIMTMZS`: primary sub-unit suffix (empty by default).
    pub sub_unit_suffix: String,
    /// `DIMALTMZF`: alternate sub-unit factor (`100.0` by default).
    pub alt_sub_units_factor: f64,
    /// `DIMALTMZS`: alternate sub-unit suffix (empty by default).
    pub alt_sub_unit_suffix: String,
}

/// One stored `MLEADERSTYLE` table row (`cad_status.mleaderStyles[]`).
///
/// The subset the Multileader Style Manager reads and edits, copied verbatim
/// from `cad_db::MLeaderStyle` with the enum fields projected to their canonical
/// typed tokens.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadMLeaderStyleStatus {
    /// The stored style name.
    pub name: String,
    /// Whether the session's current multileader style resolves to this row.
    pub current: bool,
    /// Whether any stored multileader references this style.
    pub in_use: bool,
    /// Number of stored multileaders that name this style (model space, paper
    /// layouts and block definitions each counted once; never expanded per
    /// `INSERT`). `0` means unused.
    pub usage_count: usize,
    /// `INVISIBLE`, `STRAIGHT` or `SPLINE`.
    pub path_type: String,
    /// Stored content type code (`0..=3`).
    pub content_type: i16,
    /// Annotation text height.
    pub text_height: f64,
    /// Arrowhead size.
    pub arrowhead_size: f64,
    /// Gap between dogleg end and content.
    pub landing_gap: f64,
    /// Dogleg (landing) length.
    pub dogleg_length: f64,
    /// Resolved text-style name.
    pub text_style_name: String,
    /// Left text attachment (`0..=10`).
    pub left_attachment: i16,
    /// `PARALLEL`, `HORIZONTAL` or `OPTIMIZED`.
    pub text_angle_type: String,
    // ── Extended fields (stored-only unless the creation snapshot consumes
    // them; every value is copied verbatim from `cad_db::MLeaderStyle`).
    /// Leader-line colour token (`ByBlock`, `ByLayer`, ACI or `#rrggbb`).
    pub leader_color: String,
    /// Leader-line linetype token (`ByBlock` by default).
    pub leader_linetype: String,
    /// Leader-line lineweight token (`ByBlock` by default).
    pub leader_lineweight: String,
    /// Arrowhead block name (`""` = built-in arrow).
    pub arrowhead_block: String,
    /// Leader break gap size (`0.125` by default).
    pub break_size: f64,
    /// Maximum leader points (`2` by default).
    pub max_leader_points: i32,
    /// First segment angle constraint.
    pub first_segment_angle: f64,
    /// Second segment angle constraint.
    pub second_segment_angle: f64,
    /// Automatically include landing (`enable_landing`, DXF `290`).
    pub auto_landing: bool,
    /// Annotative flag (stored-only; no annotation-scaling behaviour yet).
    pub annotative: bool,
    /// Scale factor for the specify-scale control (stored-only).
    pub scale_factor: f64,
    /// Default MText contents.
    pub default_text: String,
    /// Text colour token (`ByBlock`, `ByLayer`, ACI or `#rrggbb`).
    pub text_color: String,
    /// Always left justify.
    pub always_left_justify: bool,
    /// Frame text.
    pub frame_text: bool,
    /// Right text attachment (`0..=10`).
    pub right_attachment: i16,
    /// Top text attachment (`0..=10`; stored-only with the Horizontal default).
    pub top_attachment: i16,
    /// Bottom text attachment (`0..=10`; stored-only with the Horizontal default).
    pub bottom_attachment: i16,
    /// Block content name (`""` = none).
    pub block_name: String,
    /// Block content connection (`0` extents, `1` insertion point).
    pub block_connection: i16,
    /// Block content colour token.
    pub block_color: String,
    /// Block content scale (single value written to all three axes).
    pub block_scale: f64,
}

/// One stored multileader colour as the canonical token the dialog edits:
/// a packed true colour as `#rrggbb`, otherwise `ByBlock`/`ByLayer`/`None`/
/// the ACI index.
fn mleader_color_token(color: &cad_domain::MLeaderColor) -> String {
    if let Some(rgb) = color.true_color {
        return format!("#{:06x}", (rgb as u32) & 0x00ff_ffff);
    }
    match color.index {
        Some(0) => "ByBlock".to_string(),
        Some(256) => "ByLayer".to_string(),
        Some(257) => "None".to_string(),
        Some(index) => index.to_string(),
        None => "ByBlock".to_string(),
    }
}

impl CadMLeaderStyleStatus {
    /// Project one stored multileader style against the session's current name.
    pub(crate) fn from_style(
        style: &cad_db::MLeaderStyle,
        current_name: &str,
        usage_count: usize,
    ) -> Self {
        let path_type = match style.path_type {
            cad_domain::MLeaderPathType::Invisible => "INVISIBLE",
            cad_domain::MLeaderPathType::StraightLineSegments => "STRAIGHT",
            cad_domain::MLeaderPathType::Spline => "SPLINE",
        };
        Self {
            name: style.name.clone(),
            current: style.name.trim().eq_ignore_ascii_case(current_name.trim()),
            in_use: usage_count > 0,
            usage_count,
            path_type: path_type.to_string(),
            content_type: style.content_type,
            text_height: style.text_height,
            arrowhead_size: style.arrowhead_size,
            landing_gap: style.landing_gap,
            dogleg_length: style.dogleg_length,
            text_style_name: style.text_style_name.clone(),
            left_attachment: style.left_attachment,
            text_angle_type: style.text_angle_type.token().to_string(),
            leader_color: mleader_color_token(&style.leader_color),
            leader_linetype: style.leader_linetype.clone(),
            leader_lineweight: style.leader_lineweight.clone(),
            arrowhead_block: style.arrowhead_block.clone(),
            break_size: style.break_size,
            max_leader_points: style.max_leader_points,
            first_segment_angle: style.first_segment_angle,
            second_segment_angle: style.second_segment_angle,
            auto_landing: style.enable_landing,
            annotative: style.annotative,
            scale_factor: style.scale_factor,
            default_text: style.default_text.clone(),
            text_color: mleader_color_token(&style.text_color),
            always_left_justify: style.text_always_left,
            frame_text: style.text_frame,
            right_attachment: style.right_attachment,
            top_attachment: style.top_attachment,
            bottom_attachment: style.bottom_attachment,
            block_name: style.block_name.clone(),
            block_connection: style.block_connection,
            block_color: mleader_color_token(&style.block_color),
            block_scale: style.block_scale,
        }
    }
}

impl CadDimStyleStatus {
    /// Project one stored dimension style against the session's current name.
    pub(crate) fn from_style(
        style: &cad_db::DimStyle,
        current_name: &str,
        usage_count: usize,
    ) -> Self {
        Self {
            name: style.name.clone(),
            current: style.name.trim().eq_ignore_ascii_case(current_name.trim()),
            in_use: usage_count > 0,
            usage_count,
            text_height: style.text_height,
            arrow_size: style.arrow_size,
            ext_offset: style.ext_offset,
            ext_beyond: style.ext_beyond,
            text_gap: style.text_gap,
            scale: style.scale,
            decimals: style.decimals,
            center_mark: style.center_mark,
            linear_factor: style.linear_factor,
            rounding: style.rounding,
            text_style_name: style.text_style_name.clone(),
            text_vertical: style.text_vertical,
            postfix: style.postfix.clone(),
            suppress_ext1: style.suppress_ext1,
            suppress_ext2: style.suppress_ext2,
            suppress_dim1: style.suppress_dim1,
            suppress_dim2: style.suppress_dim2,
            text_vertical_position: style.text_vertical_position,
            zero_suppression: style.zero_suppression,
            linear_unit_format: style.linear_unit_format,
            decimal_separator: style.decimal_separator,
            text_justification: style.text_justification,
            text_inside_horizontal: style.text_inside_horizontal,
            text_outside_horizontal: style.text_outside_horizontal,
            text_fit: style.text_fit,
            text_inside_extensions: style.text_inside_extensions,
            text_outside_flow_line: style.text_outside_flow_line,
            dim_line_color: style.dim_line_color,
            ext_line_color: style.ext_line_color,
            text_color: style.text_color,
            dim_line_extension: style.dim_line_extension,
            dim_line_increment: style.dim_line_increment,
            continue_mode: style.continue_mode,
            dim_line_linetype: style.dim_line_linetype().to_string(),
            dim_line_lineweight: style.dim_line_lineweight().to_string(),
            ext_line_lineweight: style.ext_line_lineweight().to_string(),
            text_fraction_scale: style.text_fraction_scale(),
            fraction_format: style.fraction_format(),
            arc_length_symbol: style.arc_length_symbol(),
            arrow_block_1: style.arrow_block_1().to_string(),
            arrow_block_2: style.arrow_block_2().to_string(),
            leader_arrow_block: style.leader_arrow_block().to_string(),
            fixed_length_ext: style.fixed_length_ext,
            fixed_length_ext_length: style.fixed_length_ext_length,
            radius_jog_angle: style.radius_jog_angle,
            text_fill: style.text_fill,
            text_fill_color: style.text_fill_color,
            text_direction: style.text_direction,
            suppress_outside_arrows: style.suppress_outside_arrows,
            text_move: style.text_move,
            place_text_manually: style.place_text_manually,
            angular_unit_format: style.angular_unit_format,
            angular_decimals: style.angular_decimals,
            angular_zero_suppression: style.angular_zero_suppression,
            display_alternate_units: style.display_alternate_units,
            alt_unit_format: style.alt_unit_format,
            alt_decimals: style.alt_decimals,
            alt_multiplier: style.alt_multiplier,
            alt_round: style.alt_round,
            alt_post: style.alt_post.clone(),
            alt_zero_suppression: style.alt_zero_suppression,
            tolerance_generate: style.tolerance_generate,
            tolerance_limits: style.tolerance_limits,
            tolerance_decimals: style.tolerance_decimals,
            tolerance_upper: style.tolerance_upper,
            tolerance_lower: style.tolerance_lower,
            tolerance_vertical: style.tolerance_vertical,
            tolerance_zero_suppression: style.tolerance_zero_suppression,
            alt_tolerance_decimals: style.alt_tolerance_decimals,
            alt_tolerance_zero_suppression: style.alt_tolerance_zero_suppression,
            annotative: style.annotative,
            ext_line_linetype1: style.ext_line1_linetype.clone(),
            ext_line_linetype2: style.ext_line2_linetype.clone(),
            sub_units_factor: style.sub_units_factor,
            sub_unit_suffix: style.sub_unit_suffix.clone(),
            alt_sub_units_factor: style.alt_sub_units_factor,
            alt_sub_unit_suffix: style.alt_sub_unit_suffix.clone(),
        }
    }
}
