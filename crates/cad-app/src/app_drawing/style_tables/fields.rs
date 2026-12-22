//! The stored-field grammars of `DIMSTYLE MODIFY` and `MLEADERSTYLE MODIFY`.
//!
//! Every field here exists on the domain row the table stores
//! ([`cad_db::DimStyle`] / [`cad_db::MLeaderStyle`]); a name outside these lists
//! is refused by name instead of being ignored, and a value outside its grammar
//! is refused before any write. Nothing is clamped or defaulted: `DIMTXT 0`
//! fails, it does not become `2.5`.
//!
//! Field names are accepted in the two spellings the repository already uses:
//! the AutoCAD variable (`DIMTXT`) and the stored field (`text_height`), both
//! ASCII case-insensitive.

use cad_db::{DimStyle, MLeaderStyle};
use cad_domain::{MLeaderColor, MLeaderPathType, MLeaderTextAngle};

/// The drawing-table lookups the [`DimStyle`] field grammar needs.
///
/// The caller supplies them from the authoritative database, so a name write
/// can never store a dangling reference. Each closure returns either the
/// canonical stored token (`linetype`/`lineweight`) or the resolution verdict
/// (`text_style`/`block`).
pub(crate) struct DimStyleLookups<'a> {
    /// Whether a STYLE-table entry has this name.
    pub(crate) text_style: &'a dyn Fn(&str) -> bool,
    /// Canonicalize a linetype token: `ByLayer`/`ByBlock` or a table name.
    pub(crate) linetype: &'a dyn Fn(&str) -> Result<String, String>,
    /// Canonicalize a lineweight token: `ByLayer`/`ByBlock`/`Default` or a
    /// canonical millimetre value.
    pub(crate) lineweight: &'a dyn Fn(&str) -> Result<String, String>,
    /// Resolve a BLOCK-table name to its registered spelling (`None` when the
    /// table has no such block).
    pub(crate) block: &'a dyn Fn(&str) -> Option<String>,
}

/// The drawing-table lookups the [`MLeaderStyle`] field grammar needs.
///
/// The caller supplies them from the authoritative database, so a name write
/// can never store a dangling linetype, lineweight, block or text-style
/// reference. The rules mirror [`DimStyleLookups`].
pub(crate) struct MLeaderStyleLookups<'a> {
    /// Whether a STYLE-table entry has this name.
    pub(crate) text_style: &'a dyn Fn(&str) -> bool,
    /// Canonicalize a linetype token: `ByLayer`/`ByBlock` or a table name.
    pub(crate) linetype: &'a dyn Fn(&str) -> Result<String, String>,
    /// Canonicalize a lineweight token: `ByLayer`/`ByBlock`/`Default` or a
    /// canonical millimetre value.
    pub(crate) lineweight: &'a dyn Fn(&str) -> Result<String, String>,
    /// Resolve a BLOCK-table name to its registered spelling.
    pub(crate) block: &'a dyn Fn(&str) -> Option<String>,
}

/// Apply one `<field> <value>` pair to a stored dimension style.
///
/// The lookups answer whether a text-style/block name resolves in the drawing's
/// table and canonicalize a linetype/lineweight token; the caller passes the
/// table's own resolvers so a name write can never store a dangling reference.
pub(crate) fn apply_dim_style_field(
    style: &mut DimStyle,
    field: &str,
    value: &str,
    lookups: &DimStyleLookups<'_>,
) -> Result<(), String> {
    let key = field.to_ascii_lowercase();
    match key.as_str() {
        "dimtxt" | "text_height" => style.text_height = positive(value, field)?,
        "dimasz" | "arrow_size" => style.arrow_size = positive(value, field)?,
        "dimexo" | "ext_offset" => style.ext_offset = non_negative(value, field)?,
        "dimexe" | "ext_beyond" => style.ext_beyond = non_negative(value, field)?,
        // A negative DIMGAP is the official "draw frame around text" flag; keep
        // the sign in the stored style (the display side decides how it renders).
        "dimgap" | "text_gap" => style.text_gap = finite(value, field)?,
        "dimtad" | "text_vertical" => {
            let parsed = integer(value, field)?;
            if !(0..=4).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=4, got {value}"
                ));
            }
            style.text_vertical = parsed;
        }
        "dimtvp" | "text_vertical_position" => style.text_vertical_position = finite(value, field)?,
        // `DIMSCALE 0` is the official "scale dimensions to layout" setting;
        // negative values are refused, never clamped.
        "dimscale" | "scale" | "40" => style.scale = non_negative(value, field)?,
        "dimdec" | "decimals" => {
            let parsed = integer(value, field)?;
            if !(0..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=8, got {value}"
                ));
            }
            style.decimals = parsed;
        }
        "dimzin" | "zero_suppression" => style.zero_suppression = integer(value, field)?,
        "dimlfac" | "linear_factor" => {
            let parsed = finite(value, field)?;
            if parsed == 0.0 {
                return Err(format!(
                    "dimstyle.value_range: {field} must be non-zero, got {value}"
                ));
            }
            style.linear_factor = parsed;
        }
        "dimrnd" | "rounding" => style.rounding = non_negative(value, field)?,
        "dimpost" | "postfix" => style.postfix = value.to_string(),
        "dimcen" | "center_mark" => style.center_mark = finite(value, field)?,
        "dimtxsty" | "text_style" | "text_style_name" => {
            if !(lookups.text_style)(value) {
                return Err(format!(
                    "dimstyle.unknown_text_style: the drawing has no text style named '{value}'"
                ));
            }
            style.text_style_name = value.trim().to_string();
        }
        "dimse1" | "suppress_ext1" => style.suppress_ext1 = boolean(value, field)?,
        "dimse2" | "suppress_ext2" => style.suppress_ext2 = boolean(value, field)?,
        "dimsd1" | "suppress_dim1" => style.suppress_dim1 = boolean(value, field)?,
        "dimsd2" | "suppress_dim2" => style.suppress_dim2 = boolean(value, field)?,
        "dimlunit" | "linear_unit_format" => style.linear_unit_format = integer(value, field)?,
        "dimdsep" | "decimal_separator" => style.decimal_separator = integer(value, field)?,
        "dimjust" | "text_justification" => style.text_justification = integer(value, field)?,
        "dimtih" | "text_inside_horizontal" => {
            style.text_inside_horizontal = boolean(value, field)?
        }
        "dimtoh" | "text_outside_horizontal" => {
            style.text_outside_horizontal = boolean(value, field)?
        }
        "dimatfit" | "text_fit" => style.text_fit = integer(value, field)?,
        "dimtix" | "text_inside_extensions" => {
            style.text_inside_extensions = boolean(value, field)?
        }
        "dimtofl" | "text_outside_flow_line" => {
            style.text_outside_flow_line = boolean(value, field)?
        }
        "dimclrd" | "dim_line_color" => style.dim_line_color = integer(value, field)?,
        "dimclre" | "ext_line_color" => style.ext_line_color = integer(value, field)?,
        "dimclrt" | "text_color" => style.text_color = integer(value, field)?,
        "dimdle" | "dim_line_extension" => style.dim_line_extension = non_negative(value, field)?,
        "dimdli" | "dim_line_increment" => style.dim_line_increment = positive(value, field)?,
        "dimcontinuemode" | "continue_mode" => style.continue_mode = boolean(value, field)?,
        // ─── Extended 2026 variables ───
        "dimltype" | "dim_line_linetype" => {
            style.dim_line_linetype = (lookups.linetype)(value)?;
        }
        "dimlwd" | "dim_line_lineweight" => {
            style.dim_line_lineweight = (lookups.lineweight)(value)?;
        }
        "dimlwe" | "ext_line_lineweight" => {
            style.ext_line_lineweight = (lookups.lineweight)(value)?;
        }
        "dimtfac" | "text_fraction_scale" => {
            style.text_fraction_scale = positive(value, field)?;
        }
        "dimfrac" | "fraction_format" => {
            let parsed = integer(value, field)?;
            if !(0..=4).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=4, got {value}"
                ));
            }
            style.fraction_format = parsed;
        }
        "dimarcsym" | "arc_length_symbol" => {
            let parsed = integer(value, field)?;
            if !(0..=2).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=2, got {value}"
                ));
            }
            style.arc_length_symbol = parsed;
        }
        "dimblk1" | "arrow_block_1" => {
            style.arrow_block_1 = arrow_block_name(value, field, lookups.block)?;
        }
        "dimblk2" | "arrow_block_2" => {
            style.arrow_block_2 = arrow_block_name(value, field, lookups.block)?;
        }
        "dimldrblk" | "leader_arrow_block" => {
            style.leader_arrow_block = arrow_block_name(value, field, lookups.block)?;
        }
        // ─── Stored-only Batch A1 variables (minor 71): variable name, field
        // name and DXF group-code aliases. Out-of-range values are refused by
        // name, never clamped, so the stored row keeps the grammar's range ───
        "dimfxlon" | "fixed_length_ext" | "290" => {
            style.fixed_length_ext = boolean(value, field)?;
        }
        "dimfxl" | "fixed_length_ext_length" | "49" => {
            style.fixed_length_ext_length = positive(value, field)?;
        }
        "dimjogang" | "radius_jog_angle" | "50" => {
            let parsed = finite(value, field)?;
            if !(5.0..=90.0).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an angle in 5..=90 degrees, got \
                     {value}"
                ));
            }
            style.radius_jog_angle = parsed;
        }
        "dimtfill" | "text_fill" | "69" => {
            let parsed = integer(value, field)?;
            if !(0..=2).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be 0 (none), 1 (drawing background) or \
                     2 (custom colour), got {value}"
                ));
            }
            style.text_fill = parsed;
        }
        "dimtfillclr" | "text_fill_color" | "70" => {
            let parsed = integer(value, field)?;
            if !(0..=256).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an ACI colour index in 0..=256, got \
                     {value}"
                ));
            }
            style.text_fill_color = parsed;
        }
        "dimtxtdirection" | "text_direction" | "295" | "294" => {
            style.text_direction = boolean(value, field)?;
        }
        "dimsoxd" | "suppress_outside_arrows" | "175" => {
            style.suppress_outside_arrows = boolean(value, field)?;
        }
        "dimtmove" | "text_move" | "279" => {
            let parsed = integer(value, field)?;
            if !(0..=2).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be 0 (beside), 1 (over with leader) or \
                     2 (over without leader), got {value}"
                ));
            }
            style.text_move = parsed;
        }
        "dimupt" | "place_text_manually" | "288" => {
            style.place_text_manually = boolean(value, field)?;
        }
        "dimaunit" | "angular_unit_format" | "275" => {
            let parsed = integer(value, field)?;
            if !(0..=3).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be 0..=3 (decimal degrees, deg/min/sec, \
                     gradians, radians), got {value}"
                ));
            }
            style.angular_unit_format = parsed;
        }
        "dimadec" | "angular_decimals" | "179" => {
            let parsed = integer(value, field)?;
            if !(-1..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be -1 (follow DIMDEC) or 0..=8, got \
                     {value}"
                ));
            }
            style.angular_decimals = parsed;
        }
        "dimazin" | "angular_zero_suppression" | "79" => {
            let parsed = integer(value, field)?;
            if !(0..=3).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be 0 (none), 1 (leading), 2 (trailing) \
                     or 3 (both), got {value}"
                ));
            }
            style.angular_zero_suppression = parsed;
        }
        // ─── Stored-only Batch A2 variables (minor 73): Alternate Units +
        // Tolerances. Variable name, field name and DXF group-code aliases;
        // invalid values are refused by name, never clamped ───
        "dimalt" | "display_alternate_units" | "170" => {
            style.display_alternate_units = boolean(value, field)?;
        }
        "dimaltu" | "alt_unit_format" | "273" => {
            let parsed = integer(value, field)?;
            if !(1..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an alternate unit format in 1..=8, \
                     got {value}"
                ));
            }
            style.alt_unit_format = parsed;
        }
        "dimaltd" | "alt_decimals" | "171" => {
            let parsed = integer(value, field)?;
            if !(0..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=8, got {value}"
                ));
            }
            style.alt_decimals = parsed;
        }
        "dimaltf" | "alt_multiplier" | "143" => {
            style.alt_multiplier = positive(value, field)?;
        }
        "dimaltrnd" | "alt_round" | "148" => {
            style.alt_round = non_negative(value, field)?;
        }
        "dimapost" | "alt_post" | "4" => style.alt_post = value.to_string(),
        "dimaltz" | "alt_zero_suppression" | "285" => {
            let parsed = integer(value, field)?;
            if !(0..=15).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be a zero-suppression bit field in \
                     0..=15, got {value}"
                ));
            }
            style.alt_zero_suppression = parsed;
        }
        "dimtol" | "tolerance_generate" | "71" => {
            style.tolerance_generate = boolean(value, field)?;
        }
        "dimlim" | "tolerance_limits" | "72" => {
            style.tolerance_limits = boolean(value, field)?;
        }
        "dimtdec" | "tolerance_decimals" | "272" => {
            let parsed = integer(value, field)?;
            if !(0..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=8, got {value}"
                ));
            }
            style.tolerance_decimals = parsed;
        }
        "dimtp" | "tolerance_upper" | "47" => {
            style.tolerance_upper = finite(value, field)?;
        }
        "dimtm" | "tolerance_lower" | "48" => {
            style.tolerance_lower = finite(value, field)?;
        }
        "dimtolj" | "tolerance_vertical" | "283" => {
            let parsed = integer(value, field)?;
            if !(0..=2).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be 0 (bottom), 1 (middle) or 2 (top), \
                     got {value}"
                ));
            }
            style.tolerance_vertical = parsed;
        }
        "dimtzin" | "tolerance_zero_suppression" | "284" => {
            let parsed = integer(value, field)?;
            if !(0..=15).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be a zero-suppression bit field in \
                     0..=15, got {value}"
                ));
            }
            style.tolerance_zero_suppression = parsed;
        }
        "dimalttd" | "alt_tolerance_decimals" | "274" => {
            let parsed = integer(value, field)?;
            if !(0..=8).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be an integer in 0..=8, got {value}"
                ));
            }
            style.alt_tolerance_decimals = parsed;
        }
        "dimalttz" | "alt_tolerance_zero_suppression" | "286" => {
            let parsed = integer(value, field)?;
            if !(0..=15).contains(&parsed) {
                return Err(format!(
                    "dimstyle.value_range: {field} must be a zero-suppression bit field in \
                     0..=15, got {value}"
                ));
            }
            style.alt_tolerance_zero_suppression = parsed;
        }
        // ─── Stored-only Batch A3 variables (minor 75): Annotative,
        // extension-line linetypes and sub-units. Variable name and stored-field
        // name aliases (plus the DXF group codes for the linetypes); invalid
        // values are refused by name, never clamped ───
        "dimanno" | "annotative" => {
            style.annotative = boolean(value, field)?;
        }
        "dimltex1" | "ext_line1_linetype" | "346" => {
            style.ext_line1_linetype = linetype_token((lookups.linetype)(value)?, field)?;
        }
        "dimltex2" | "ext_line2_linetype" | "347" => {
            style.ext_line2_linetype = linetype_token((lookups.linetype)(value)?, field)?;
        }
        "dimtmzf" | "sub_units_factor" => {
            style.sub_units_factor = positive(value, field)?;
        }
        "dimtmzs" | "sub_unit_suffix" => {
            style.sub_unit_suffix = text_value(value, field)?;
        }
        "dimaltmzf" | "alt_sub_units_factor" => {
            style.alt_sub_units_factor = positive(value, field)?;
        }
        "dimaltmzs" | "alt_sub_unit_suffix" => {
            style.alt_sub_unit_suffix = text_value(value, field)?;
        }
        other => {
            return Err(format!(
                "dimstyle.unknown_field: '{other}' is not a stored DIMSTYLE variable; the \
                 writable set is the fields of cad_db::DimStyle"
            ))
        }
    }
    Ok(())
}

/// Whether a field spelling addresses the stored annotative flag (`DIMANNO`).
pub(crate) fn is_annotative_field(field: &str) -> bool {
    matches!(
        field.to_ascii_lowercase().as_str(),
        "dimanno" | "annotative"
    )
}

/// Whether a field spelling addresses `DIMSCALE` (`DIMSCALE`/`scale`/group 40).
pub(crate) fn is_scale_field(field: &str) -> bool {
    matches!(
        field.to_ascii_lowercase().as_str(),
        "dimscale" | "scale" | "40"
    )
}

/// One stored linetype token from a resolved linetype-table lookup: refused
/// when it cannot satisfy the row codec's strict token rules (empty, padded or
/// control-bearing, or longer than 255 characters).
fn linetype_token(token: String, field: &str) -> Result<String, String> {
    let valid = !token.is_empty()
        && token.trim() == token
        && token.chars().count() <= 255
        && !token.chars().any(char::is_control);
    if !valid {
        return Err(format!(
            "dimstyle.value_text: {field} resolved to a linetype token this build cannot \
             store ('{token}')"
        ));
    }
    Ok(token)
}

/// One free-text DIMSTYLE value (the sub-unit suffixes): empty allowed,
/// control characters and values over 255 characters refused.
fn text_value(value: &str, field: &str) -> Result<String, String> {
    if value.chars().count() > 255 || value.chars().any(char::is_control) {
        return Err(format!(
            "dimstyle.value_text: {field} must be at most 255 characters and cannot contain \
             control characters"
        ));
    }
    Ok(value.to_string())
}

/// One `DIMBLK1`/`DIMBLK2`/`DIMLDRBLK` value: the empty name is the built-in
/// arrow, anything else must resolve in the drawing's BLOCK table.
fn arrow_block_name(
    value: &str,
    field: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let name = value.trim();
    if name.is_empty() {
        return Ok(String::new());
    }
    resolve(name).ok_or_else(|| {
        format!("dimstyle.unknown_block: {field}: the drawing has no block named '{name}'")
    })
}

/// Apply one `<field> <value>` pair to a stored multileader style.
pub(crate) fn apply_mleader_style_field(
    style: &mut MLeaderStyle,
    field: &str,
    value: &str,
    lookups: &MLeaderStyleLookups<'_>,
) -> Result<(), String> {
    let key = field.to_ascii_lowercase();
    match key.as_str() {
        "text_height" | "45" => style.text_height = positive(value, field)?,
        "arrowhead_size" | "44" => style.arrowhead_size = positive(value, field)?,
        "landing_gap" | "42" => style.landing_gap = non_negative(value, field)?,
        "dogleg_length" | "43" => style.dogleg_length = non_negative(value, field)?,
        "text_style" | "text_style_name" | "342" => {
            if !(lookups.text_style)(value) {
                return Err(format!(
                    "mleaderstyle.unknown_text_style: the drawing has no text style named \
                     '{value}'"
                ));
            }
            style.text_style_name = value.trim().to_string();
        }
        "path_type" | "173" => {
            style.path_type = if value.eq_ignore_ascii_case("INVISIBLE")
                || value.eq_ignore_ascii_case("NONE")
                || value == "0"
            {
                MLeaderPathType::Invisible
            } else if value.eq_ignore_ascii_case("STRAIGHT")
                || value.eq_ignore_ascii_case("SEGMENTS")
                || value == "1"
            {
                MLeaderPathType::StraightLineSegments
            } else if value.eq_ignore_ascii_case("SPLINE") || value == "2" {
                MLeaderPathType::Spline
            } else {
                return Err(format!(
                    "mleaderstyle.value_range: path_type must be INVISIBLE, STRAIGHT or SPLINE, \
                     got {value}"
                ));
            };
        }
        "content_type" | "170" => {
            let parsed = integer(value, field)?;
            if !(0..=3).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: content_type must be 0..=3, got {value}"
                ));
            }
            style.content_type = parsed;
        }
        "left_attachment" | "174" => {
            let parsed = integer(value, field)?;
            if !(0..=10).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: left_attachment must be 0..=10, got {value}"
                ));
            }
            style.left_attachment = parsed;
        }
        // DXF style `175` (the entity `174` mirror): a three-way mode, never a
        // rotation, so a number outside `0..=2` is refused rather than clamped.
        "text_angle_type" | "text_angle" | "175" => {
            style.text_angle_type = if value.eq_ignore_ascii_case("PARALLEL")
                || value.eq_ignore_ascii_case("LAST_SEGMENT")
                || value == "0"
            {
                MLeaderTextAngle::ParallelToLastLeaderLine
            } else if value.eq_ignore_ascii_case("HORIZONTAL") || value == "1" {
                MLeaderTextAngle::Horizontal
            } else if value.eq_ignore_ascii_case("OPTIMIZED") || value == "2" {
                MLeaderTextAngle::Optimized
            } else {
                return Err(format!(
                    "mleaderstyle.value_range: text_angle_type must be PARALLEL, HORIZONTAL or \
                     OPTIMIZED, got {value}"
                ));
            };
        }
        // ── Extended fields (minor 70): variable name and DXF code aliases ──
        "leader_color" | "91" => style.leader_color = mleader_color(value, field)?,
        "leader_linetype" | "340" => style.leader_linetype = (lookups.linetype)(value)?,
        "leader_lineweight" | "92" => style.leader_lineweight = (lookups.lineweight)(value)?,
        "arrowhead_block" | "341" => {
            style.arrowhead_block =
                block_or_builtin(value, field, lookups.block, "mleaderstyle.unknown_block")?;
        }
        "break_size" | "143" => style.break_size = non_negative(value, field)?,
        "max_leader_points" | "90" => style.max_leader_points = non_negative_i32(value, field)?,
        "first_segment_angle" | "40" => style.first_segment_angle = finite(value, field)?,
        "second_segment_angle" | "41" => style.second_segment_angle = finite(value, field)?,
        "enable_landing" | "auto_landing" | "290" => style.enable_landing = boolean(value, field)?,
        "annotative" | "296" => style.annotative = boolean(value, field)?,
        "scale_factor" | "142" => style.scale_factor = positive(value, field)?,
        "default_text" | "300" => style.default_text = plain_text(value, field)?,
        "text_color" | "93" => style.text_color = mleader_color(value, field)?,
        "text_always_left" | "always_left_justify" | "297" => {
            style.text_always_left = boolean(value, field)?
        }
        "text_frame" | "frame_text" | "292" => style.text_frame = boolean(value, field)?,
        "right_attachment" | "178" => style.right_attachment = attachment(value, field)?,
        "top_attachment" | "273" => style.top_attachment = attachment(value, field)?,
        "bottom_attachment" | "272" => style.bottom_attachment = attachment(value, field)?,
        "block_name" | "source_block" | "343" => {
            style.block_name =
                block_or_builtin(value, field, lookups.block, "mleaderstyle.unknown_block")?;
        }
        "block_connection" | "block_attachment" | "177" => {
            let parsed = integer(value, field)?;
            if !(0..=1).contains(&parsed) {
                return Err(format!(
                    "mleaderstyle.value_range: {field} must be 0 (block extents) or 1 \
                     (insertion point), got {value}"
                ));
            }
            style.block_connection = parsed;
        }
        "block_color" | "94" => style.block_color = mleader_color(value, field)?,
        "block_scale" | "47" => style.block_scale = positive(value, field)?,
        other => {
            return Err(format!(
                "mleaderstyle.unknown_field: '{other}' is not a stored MLEADERSTYLE variable; the \
                 writable set is the fields of cad_db::MLeaderStyle"
            ))
        }
    }
    Ok(())
}

/// One finite non-negative `i32` (the maximum leader-points count).
fn non_negative_i32(value: &str, field: &str) -> Result<i32, String> {
    let parsed = value.trim().parse::<i32>().map_err(|_| {
        format!(
            "mleaderstyle.value_integer: {field} must be an integer that fits i32, got '{value}'"
        )
    })?;
    if parsed < 0 {
        return Err(format!(
            "mleaderstyle.value_range: {field} must be >= 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One text attachment index (`0..=10`), refused rather than clamped.
fn attachment(value: &str, field: &str) -> Result<i16, String> {
    let parsed = integer(value, field)?;
    if !(0..=10).contains(&parsed) {
        return Err(format!(
            "mleaderstyle.value_range: {field} must be an integer in 0..=10, got {value}"
        ));
    }
    Ok(parsed)
}

/// One free-text style value: empty allowed, control characters refused.
fn plain_text(value: &str, field: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err(format!(
            "mleaderstyle.value_text: {field} cannot contain control characters"
        ));
    }
    Ok(value.to_string())
}

/// A block name where the empty string means the built-in/absent entry; any
/// other name must resolve in the drawing's BLOCK table.
fn block_or_builtin(
    value: &str,
    field: &str,
    resolve: &dyn Fn(&str) -> Option<String>,
    code: &str,
) -> Result<String, String> {
    let name = value.trim();
    if name.is_empty() {
        return Ok(String::new());
    }
    resolve(name).ok_or_else(|| format!("{code}: {field}: the drawing has no block named '{name}'"))
}

/// One MLEADERSTYLE colour token: `ByBlock` (`0`), `ByLayer` (`256`), `None`
/// (`257`), an ACI index `1..=255`, or `#rrggbb` (packed true colour).
fn mleader_color(value: &str, field: &str) -> Result<MLeaderColor, String> {
    let token = value.trim();
    let describe = || {
        format!(
            "mleaderstyle.value_color: {field} must be ByBlock, ByLayer, None, an ACI index \
             1..=255 or #rrggbb, got '{value}'"
        )
    };
    if token.eq_ignore_ascii_case("BYBLOCK") || token == "0" {
        return Ok(MLeaderColor {
            index: Some(0),
            true_color: None,
        });
    }
    if token.eq_ignore_ascii_case("BYLAYER") || token == "256" {
        return Ok(MLeaderColor {
            index: Some(256),
            true_color: None,
        });
    }
    if token.eq_ignore_ascii_case("NONE") || token == "257" {
        return Ok(MLeaderColor {
            index: Some(257),
            true_color: None,
        });
    }
    if let Some(hex) = token.strip_prefix('#') {
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let rgb = u32::from_str_radix(hex, 16).map_err(|_| describe())?;
            return Ok(MLeaderColor {
                index: None,
                true_color: Some(rgb as i32),
            });
        }
        return Err(describe());
    }
    if let Ok(index) = token.parse::<i64>() {
        if (1..=255).contains(&index) {
            return Ok(MLeaderColor {
                index: Some(index as u16),
                true_color: None,
            });
        }
    }
    Err(describe())
}

/// One finite decimal (plain or exponent) for a size/offset field.
fn finite(value: &str, field: &str) -> Result<f64, String> {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite())
        .ok_or_else(|| {
            format!("dimstyle.value_number: {field} must be a finite decimal, got '{value}'")
        })
}

/// One strictly positive finite decimal.
fn positive(value: &str, field: &str) -> Result<f64, String> {
    let parsed = finite(value, field)?;
    if parsed <= 0.0 {
        return Err(format!(
            "dimstyle.value_range: {field} must be > 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One finite, non-negative decimal.
fn non_negative(value: &str, field: &str) -> Result<f64, String> {
    let parsed = finite(value, field)?;
    if parsed < 0.0 {
        return Err(format!(
            "dimstyle.value_range: {field} must be >= 0, got {value}"
        ));
    }
    Ok(parsed)
}

/// One `i16` integer.
fn integer(value: &str, field: &str) -> Result<i16, String> {
    value.trim().parse::<i16>().map_err(|_| {
        format!("dimstyle.value_integer: {field} must be an integer that fits i16, got '{value}'")
    })
}

/// One ON/OFF-style boolean (`ON`/`OFF`, `TRUE`/`FALSE`, `YES`/`NO`, `1`/`0`).
fn boolean(value: &str, field: &str) -> Result<bool, String> {
    if ["ON", "TRUE", "YES", "1"]
        .iter()
        .any(|word| value.eq_ignore_ascii_case(word))
    {
        return Ok(true);
    }
    if ["OFF", "FALSE", "NO", "0"]
        .iter()
        .any(|word| value.eq_ignore_ascii_case(word))
    {
        return Ok(false);
    }
    Err(format!(
        "dimstyle.value_boolean: {field} must be ON/OFF (or TRUE/FALSE, YES/NO, 1/0), got \
         '{value}'"
    ))
}
