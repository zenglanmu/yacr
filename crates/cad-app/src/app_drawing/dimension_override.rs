//! `DIMOVERRIDE`: the entity style-snapshot override.
//!
//! Split out of [`super::dimension_edit`] to keep that file inside the code-size
//! limit. The contract (the closed variable set and every refusal) lives in
//! [`crate::command_id::dimension_edit`] and the per-variable notes on
//! [`apply_dimension_override`].

use super::dimension_edit::{
    batch_payload, drawing_of, invalid, rebuild_dimension, resolve_selected_dimensions,
    unchanged_outcome, unsupported,
};
use super::*;
use cad_domain::DimensionStyleValues;

impl Application {
    /// `DIMOVERRIDE`: apply one closed variable to every selected dimension's
    /// style snapshot.
    pub(crate) fn dim_override(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match batch_payload(command, "dimoverride")? {
            DimensionBatchPayload::Override(request) => request.clone(),
            _ => {
                return Err(invalid(
                    "dimoverride.payload",
                    "DIMOVERRIDE takes <variable> <value>",
                ))
            }
        };
        let variable = request.variable.trim().to_ascii_uppercase();
        let references = session.selection.refs();
        if references.is_empty() {
            return Err(invalid(
                "dimoverride.selection",
                "DIMOVERRIDE needs at least one selected dimension",
            ));
        }
        let drawing = drawing_of(self, command)?;
        let selected = resolve_selected_dimensions(&drawing, command, references, "dimoverride")?;
        let mut changes = Vec::new();
        for target in selected {
            let mut style = target.dimension.style().clone();
            apply_dimension_override(&drawing, &mut style, &variable, &request.value)?;
            let after = rebuild_dimension(
                &target.dimension,
                target.dimension.definition().clone(),
                Some(style),
                target.dimension.text_override().map(str::to_string),
                target.dimension.text_h_align(),
            )
            .map_err(|error| {
                invalid(
                    "dimoverride.degenerate",
                    format!("the dimension has no synthesizable display: {error}"),
                )
            })?;
            let mut entity = target.entity.clone();
            entity.geometry = SemanticGeometry::Dimension(Box::new(after));
            if entity.geometry != target.entity.geometry {
                changes.push((target.entity, entity));
            }
        }
        if changes.is_empty() {
            return Ok(unchanged_outcome(
                "dimoverride.unchanged",
                &format!(
                    "DIMOVERRIDE: every selected dimension already stores {variable} at this value \
                     (no transaction)"
                ),
            ));
        }
        let count = changes.len();
        self.commit_dimension_changes(
            command,
            changes,
            "dimoverride",
            "dimoverride.applied",
            &format!(
                "DIMOVERRIDE: applied {variable} to the entity style snapshot of {count} \
                 dimension(s); the DIMSTYLE table was not changed"
            ),
        )
    }
}

/// The closed `DIMOVERRIDE` variable set, applied to the entity style snapshot.
///
/// Every value is validated (never clamped); a variable the snapshot cannot
/// carry is a named capability refusal. See
/// [`crate::command_id::dimension_edit`] for the set and its boundaries.
fn apply_dimension_override(
    drawing: &DrawingDatabase,
    style: &mut DimensionStyleValues,
    variable: &str,
    value: &str,
) -> CadResult<()> {
    let value = value.trim();
    match variable {
        "DIMTXT" => style.text_height = positive(variable, value)?,
        "DIMASZ" => style.arrow_size = positive(variable, value)?,
        "DIMEXO" => style.ext_offset = non_negative(variable, value)?,
        "DIMEXE" => style.ext_beyond = non_negative(variable, value)?,
        "DIMGAP" => style.text_gap = non_negative(variable, value)?,
        "DIMCEN" => style.center_mark = finite(variable, value)?,
        "DIMDLI" => style.dim_line_increment = positive(variable, value)?,
        "DIMTAD" => {
            style.text_vertical = bounded_integer(variable, value, 0, 4)?;
        }
        "DIMTVP" => style.text_vertical_position = finite(variable, value)?,
        "DIMLFAC" => style.linear_factor = positive(variable, value)?,
        "DIMDEC" => style.decimals = precision(variable, value)?,
        "DIMRND" => style.rounding = non_negative(variable, value)?,
        "DIMPOST" => {
            if value.is_empty() {
                return Err(invalid(
                    "dimoverride.bad_value",
                    "DIMPOST needs a non-empty template; `<>` renders the bare measurement",
                ));
            }
            style.postfix = value.to_string();
        }
        "DIMZIN" => {
            // Bits 4/8 suppress leading/trailing decimal zeros; the low two bits
            // (0..=3) select the feet/inch zero mode consumed by the engineering
            // and architectural unit formats. The whole official bit field is
            // consumed, so the full 0..=15 range is admitted; a code outside it
            // is a value refusal, never a clamp or a mask.
            style.zero_suppression = bounded_integer(variable, value, 0, 15)?;
        }
        "DIMSE1" => style.suppress_ext1 = boolean(variable, value)?,
        "DIMSE2" => style.suppress_ext2 = boolean(variable, value)?,
        "DIMSD1" => style.suppress_dim1 = boolean(variable, value)?,
        "DIMSD2" => style.suppress_dim2 = boolean(variable, value)?,
        "DIMDSEP" => {
            let code = integer(variable, value)?;
            let admitted = code == 0 || code == 46 || (32..=126).contains(&code);
            if !admitted {
                return Err(invalid(
                    "dimoverride.bad_value",
                    format!(
                        "DIMDSEP must be 0, 46 or a printable ASCII code (32..=126), got {code}"
                    ),
                ));
            }
            style.decimal_separator = code;
        }
        "DIMLUNIT" => {
            // 1..=5 (scientific, decimal, engineering, architectural, fractional)
            // are the formats the synthesis renders. `6` (Windows desktop) is a
            // declared degradation and unknown codes are not formats, so neither
            // is stored in the snapshot: out-of-domain is a value refusal.
            style.linear_unit_format = bounded_integer(variable, value, 1, 5)?;
        }
        // ─── Text-format snapshot (`text_format`, consumed by the synthesis) ──
        // Every variable below is a DIMSTYLE field of `DimensionTextFormat`;
        // changing it changes the composed measurement text (or the fraction /
        // tolerance stack layout). Values use the official variable domains the
        // DIMSTYLE table grammar admits and are validated, never clamped.
        "DIMTFAC" => style.text_format.text_fraction_scale = positive(variable, value)?,
        "DIMTOL" => {
            let on = boolean(variable, value)?;
            // Official mutual exclusion: turning DIMTOL on turns DIMLIM off.
            if on {
                style.text_format.tolerance_limits = false;
            }
            style.text_format.tolerance_generate = on;
        }
        "DIMLIM" => {
            let on = boolean(variable, value)?;
            // Official mutual exclusion: turning DIMLIM on turns DIMTOL off.
            if on {
                style.text_format.tolerance_generate = false;
            }
            style.text_format.tolerance_limits = on;
        }
        "DIMTP" => style.text_format.tolerance_upper = finite(variable, value)?,
        "DIMTM" => style.text_format.tolerance_lower = finite(variable, value)?,
        "DIMTDEC" => style.text_format.tolerance_decimals = precision(variable, value)?,
        "DIMTZIN" => {
            style.text_format.tolerance_zero_suppression = bounded_integer(variable, value, 0, 15)?
        }
        "DIMTOLJ" => style.text_format.tolerance_vertical = bounded_integer(variable, value, 0, 2)?,
        "DIMFRAC" => style.text_format.fraction_format = bounded_integer(variable, value, 0, 4)?,
        "DIMALT" => style.text_format.display_alternate_units = boolean(variable, value)?,
        "DIMALTF" => style.text_format.alt_multiplier = positive(variable, value)?,
        "DIMALTD" => style.text_format.alt_decimals = precision(variable, value)?,
        "DIMALTRND" => style.text_format.alt_round = non_negative(variable, value)?,
        "DIMALTU" => style.text_format.alt_unit_format = bounded_integer(variable, value, 1, 7)?,
        "DIMALTZ" => {
            style.text_format.alt_zero_suppression = bounded_integer(variable, value, 0, 15)?
        }
        "DIMAPOST" => style.text_format.alt_post = value.to_string(),
        "DIMALTTD" => style.text_format.alt_tolerance_decimals = precision(variable, value)?,
        "DIMALTTZ" => {
            style.text_format.alt_tolerance_zero_suppression =
                bounded_integer(variable, value, 0, 15)?
        }
        "DIMAUNIT" => {
            style.text_format.angular_unit_format = bounded_integer(variable, value, 0, 3)?
        }
        "DIMADEC" => style.text_format.angular_decimals = bounded_integer(variable, value, -1, 8)?,
        "DIMAZIN" => {
            style.text_format.angular_zero_suppression = bounded_integer(variable, value, 0, 3)?
        }
        // DIMTXSTY names a TEXTSTYLE row; the snapshot carries the resolved
        // name/identity/font, so the override is honoured by the next synthesis
        // (the measurement text is rebuilt with that style). An unknown name is
        // a value refusal, never a silent fallback to Standard.
        "DIMTXSTY" => {
            let resolved = drawing.style_by_name(value).ok_or_else(|| {
                invalid(
                    "dimoverride.bad_value",
                    format!("the drawing has no text style named '{value}'"),
                )
            })?;
            style.text_style_name = resolved.name.clone();
            style.text_style = resolved.id;
            style.text_font = resolved.resource_keys.first().cloned();
        }
        // Recognised DIMSTYLE variables with no entity-snapshot slot: the
        // dimension synthesis never reads them from a dimension (per-primitive
        // colours, fitted text justification, arrow blocks, lineweights and
        // linetypes, `DIMSCALE` which is baked into the sizes at resolve time,
        // and the other stored-only table fields). A named capability refusal,
        // never an accepted-but-ignored override.
        "DIMSCALE" | "DIMCLRD" | "DIMCLRE" | "DIMCLRT" | "DIMJUST" | "DIMATFIT" | "DIMTIX"
        | "DIMTOFL" | "DIMTIH" | "DIMTOH" | "DIMDLE" | "DIMCONTINUEMODE" | "DIMLTYPE"
        | "DIMLWD" | "DIMLWE" | "DIMLTEX1" | "DIMLTEX2" | "DIMARCSYM" | "DIMBLK1" | "DIMBLK2"
        | "DIMLDRBLK" | "DIMFXLON" | "DIMFXL" | "DIMJOGANG" | "DIMTFILL" | "DIMTFILLCLR"
        | "DIMTXTDIRECTION" | "DIMSOXD" | "DIMTMOVE" | "DIMUPT" | "DIMANNO" | "DIMTMZF"
        | "DIMTMZS" | "DIMALTMZF" | "DIMALTMZS" => {
            return Err(unsupported(
                "dimoverride.unsupported_variable",
                format!(
                    "{variable} is a DIMSTYLE table variable that the entity style snapshot \
                     (cad_domain::DimensionStyleValues / DimensionTextFormat) does not carry; \
                     the dimension synthesis never reads it, so it cannot be overridden per \
                     dimension (set it on the table with DIMSTYLE MODIFY instead)"
                ),
            ))
        }
        _ => {
            return Err(invalid(
                "dimoverride.unknown_variable",
                format!(
                    "DIMOVERRIDE does not model '{variable}'; the admitted set is DIMTXT, DIMASZ, \
                     DIMEXO, DIMEXE, DIMGAP, DIMCEN, DIMDLI, DIMTAD, DIMTVP, DIMLFAC, DIMDEC, \
                     DIMRND, DIMPOST, DIMZIN, DIMSE1, DIMSE2, DIMSD1, DIMSD2, DIMDSEP, DIMLUNIT, \
                     DIMTXSTY, DIMTFAC, DIMTOL, DIMLIM, DIMTP, DIMTM, DIMTDEC, DIMTZIN, DIMTOLJ, \
                     DIMFRAC, DIMALT, DIMALTF, DIMALTD, DIMALTRND, DIMALTU, DIMALTZ, DIMAPOST, \
                     DIMALTTD, DIMALTTZ, DIMAUNIT, DIMADEC, DIMAZIN"
                ),
            ))
        }
    }
    Ok(())
}

fn parse_number(variable: &str, value: &str) -> CadResult<f64> {
    value.parse::<f64>().map_err(|_| {
        invalid(
            "dimoverride.bad_value",
            format!("{variable} needs a finite number, got '{value}'"),
        )
    })
}

fn finite(variable: &str, value: &str) -> CadResult<f64> {
    let number = parse_number(variable, value)?;
    if !number.is_finite() {
        return Err(invalid(
            "dimoverride.bad_value",
            format!("{variable} needs a finite number, got '{value}'"),
        ));
    }
    Ok(number)
}

fn positive(variable: &str, value: &str) -> CadResult<f64> {
    let number = finite(variable, value)?;
    if number <= 0.0 {
        return Err(invalid(
            "dimoverride.bad_value",
            format!("{variable} must be strictly positive, got {number}"),
        ));
    }
    Ok(number)
}

fn non_negative(variable: &str, value: &str) -> CadResult<f64> {
    let number = finite(variable, value)?;
    if number < 0.0 {
        return Err(invalid(
            "dimoverride.bad_value",
            format!("{variable} must be non-negative, got {number}"),
        ));
    }
    Ok(number)
}

fn integer(variable: &str, value: &str) -> CadResult<i16> {
    value.parse::<i16>().map_err(|_| {
        invalid(
            "dimoverride.bad_value",
            format!("{variable} needs a whole number in i16, got '{value}'"),
        )
    })
}

/// One whole number in the variable's official code domain; out of range is a
/// value refusal, never a clamp.
fn bounded_integer(variable: &str, value: &str, min: i16, max: i16) -> CadResult<i16> {
    let code = integer(variable, value)?;
    if !(min..=max).contains(&code) {
        return Err(invalid(
            "dimoverride.bad_value",
            format!("{variable} must be an integer in {min}..={max}, got {code}"),
        ));
    }
    Ok(code)
}

/// A decimal-precision variable (`0..=8`), stored as `usize`.
fn precision(variable: &str, value: &str) -> CadResult<usize> {
    let code = bounded_integer(variable, value, 0, 8)?;
    Ok(code as usize)
}

fn boolean(variable: &str, value: &str) -> CadResult<bool> {
    match value.to_ascii_uppercase().as_str() {
        "ON" | "1" | "TRUE" => Ok(true),
        "OFF" | "0" | "FALSE" => Ok(false),
        _ => Err(invalid(
            "dimoverride.bad_value",
            format!("{variable} needs ON/OFF (or 1/0), got '{value}'"),
        )),
    }
}
