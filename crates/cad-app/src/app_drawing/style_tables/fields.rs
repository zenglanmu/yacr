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
use cad_domain::{MLeaderPathType, MLeaderTextAngle};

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
        "dimscale" | "scale" => style.scale = positive(value, field)?,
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
        other => {
            return Err(format!(
                "dimstyle.unknown_field: '{other}' is not a stored DIMSTYLE variable; the \
                 writable set is the fields of cad_db::DimStyle"
            ))
        }
    }
    Ok(())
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
    text_style_known: impl Fn(&str) -> bool,
) -> Result<(), String> {
    let key = field.to_ascii_lowercase();
    match key.as_str() {
        "text_height" | "45" => style.text_height = positive(value, field)?,
        "arrowhead_size" | "44" => style.arrowhead_size = positive(value, field)?,
        "landing_gap" | "42" => style.landing_gap = non_negative(value, field)?,
        "dogleg_length" | "43" => style.dogleg_length = non_negative(value, field)?,
        "text_style" | "text_style_name" | "342" => {
            if !text_style_known(value) {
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
        other => {
            return Err(format!(
                "mleaderstyle.unknown_field: '{other}' is not a stored MLEADERSTYLE variable; the \
                 writable set is the fields of cad_db::MLeaderStyle"
            ))
        }
    }
    Ok(())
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
