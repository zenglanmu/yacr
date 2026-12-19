//! The `STYLE SET` grammar of the text-style **extra fields**.
//!
//! `cad_db::Style` is the row (`id`, `name`, `resource_keys`); the font tokens,
//! the fixed height, the width factor, the oblique angle and the generation /
//! annotative flags live beside it in [`cad_db::StyleAttributes`]. This module is
//! the one place that turns one typed `<field> <value>` pair into those fields,
//! so the typed command line, the ribbon and the dialog all share one grammar and
//! one set of refusal codes.
//!
//! Every refusal happens while a **clone** of the staged row is being built, so a
//! refused `STYLE SET` writes nothing, bumps no revision and records no undo step
//! (the database batch is never reached).
//!
//! | field | stored in | value |
//! |---|---|---|
//! | `FONTNAME` / `FONT_NAME` / `FAMILY` | `font_name` | non-empty font token, `""` clears |
//! | `FONTSTYLE` / `FONT_STYLE` | `font_style` | non-empty token, `""` clears |
//! | `BIGFONT` / `BIG_FONT` | `big_font` | token (needs a font), `""` clears |
//! | `USE_BIG_FONT` / `USEBIGFONT` | `big_font` presence | boolean |
//! | `HEIGHT` | `height` | `0 .. 1e6` (`0` = not fixed) |
//! | `WIDTHFACTOR` / `WIDTH_FACTOR` / `WIDTH` | `width_factor` | `(0, 100]`, `1` = unchanged |
//! | `OBLIQUE` / `OBLIQUE_ANGLE` / `OBLIQUEANGLE` | `oblique_angle` | degrees, `±85` |
//! | `UPSIDEDOWN` / `UPSIDE_DOWN` | `upside_down` | boolean |
//! | `BACKWARDS` | `backwards` | boolean |
//! | `VERTICAL` | `vertical` | boolean |
//! | `ANNOTATIVE` | `annotative` | boolean |
//! | `MATCHORIENTATION` / `MATCH_ORIENTATION` | `match_orientation` | boolean, annotative only |
//!
//! `FONT`, `KEYS`, `ADDKEY` and `REMOVEKEY` keep their historical meaning (the
//! logical font **resource keys** of [`cad_db::Style::resource_keys`]) and are
//! matched before this module is consulted.

use super::*;
use cad_db::{StyleAttributes, FONT_TOKEN_MAX, HEIGHT_MAX, OBLIQUE_ANGLE_MAX, WIDTH_FACTOR_MAX};

/// The writable text-style field names, in refusal order of mention.
pub(crate) const TEXT_STYLE_FIELDS: &str =
    "NAME, FONT, KEYS, ADDKEY, REMOVEKEY, FONTNAME, FONTSTYLE, BIGFONT, USE_BIG_FONT, HEIGHT, \
     WIDTHFACTOR, OBLIQUE, UPSIDEDOWN, BACKWARDS, VERTICAL, ANNOTATIVE, MATCHORIENTATION";

fn invalid(code: &str, message: String) -> CadError {
    CadError::InvalidInput(format!("{code}: {message}"))
}

/// Apply one `<field> <value>` pair of the extra-field grammar.
///
/// `field` is already lower-cased by the caller. An unknown name is refused with
/// the whole writable set named, so a typo never silently writes nothing.
pub(crate) fn apply_field(
    attributes: &mut StyleAttributes,
    field: &str,
    value: &str,
) -> Result<(), CadError> {
    match field {
        "fontname" | "font_name" | "family" => {
            attributes.font_name = font_token(value, "font")?;
        }
        "fontstyle" | "font_style" => {
            attributes.font_style = font_token(value, "font-style")?;
        }
        "bigfont" | "big_font" => {
            attributes.big_font = font_token(value, "big-font")?;
        }
        "use_big_font" | "usebigfont" => {
            let wanted = boolean(value, "USE_BIG_FONT")?;
            if wanted {
                if attributes.big_font.is_none() {
                    return Err(invalid(
                        "style.big_font_missing",
                        "USE_BIG_FONT ON needs a big-font token: set BIGFONT <name> first \
                         (nothing was changed)"
                            .into(),
                    ));
                }
            } else {
                attributes.big_font = None;
            }
        }
        "height" => {
            attributes.height = number(value, "HEIGHT")?;
        }
        "widthfactor" | "width_factor" | "width" => {
            attributes.width_factor = number(value, "WIDTHFACTOR")?;
        }
        "oblique" | "oblique_angle" | "obliqueangle" => {
            attributes.oblique_angle = number(value, "OBLIQUE")?;
        }
        "upsidedown" | "upside_down" => {
            attributes.upside_down = boolean(value, "UPSIDEDOWN")?;
        }
        "backwards" => {
            attributes.backwards = boolean(value, "BACKWARDS")?;
        }
        "vertical" => {
            attributes.vertical = boolean(value, "VERTICAL")?;
        }
        "annotative" => {
            attributes.annotative = boolean(value, "ANNOTATIVE")?;
        }
        "matchorientation" | "match_orientation" | "matchtextorientation" => {
            attributes.match_orientation = boolean(value, "MATCHORIENTATION")?;
        }
        other => {
            return Err(invalid(
                "style.unknown_field",
                format!(
                    "'{other}' is not a stored text-style field; the writable set is \
                     {TEXT_STYLE_FIELDS}"
                ),
            ))
        }
    }
    Ok(())
}

/// Check the staged row against every range this build writes.
///
/// Runs after the whole assignment list, because two pairs can depend on each
/// other (`FONTNAME ""` must be able to clear a big font in the same command, in
/// either order).
pub(crate) fn validate_staged(attributes: &StyleAttributes) -> Result<(), CadError> {
    if attributes.height.is_finite() && attributes.height >= HEIGHT_MAX {
        return Err(invalid(
            "style.height_range",
            format!("HEIGHT must be smaller than {HEIGHT_MAX} (nothing was changed)"),
        ));
    }
    if !attributes.height.is_finite() {
        return Err(invalid(
            "style.height_invalid",
            "HEIGHT must be a finite number (nothing was changed)".into(),
        ));
    }
    if attributes.height < 0.0 {
        return Err(invalid(
            "style.height_range",
            "HEIGHT must not be negative; use 0 for 'not fixed' (nothing was changed)".into(),
        ));
    }
    if !attributes.width_factor.is_finite() || attributes.width_factor <= 0.0 {
        return Err(invalid(
            "style.width_factor_range",
            "WIDTHFACTOR must be greater than 0 (nothing was changed)".into(),
        ));
    }
    if attributes.width_factor > WIDTH_FACTOR_MAX {
        return Err(invalid(
            "style.width_factor_range",
            format!("WIDTHFACTOR must not exceed {WIDTH_FACTOR_MAX} (nothing was changed)"),
        ));
    }
    if !attributes.oblique_angle.is_finite() || attributes.oblique_angle.abs() > OBLIQUE_ANGLE_MAX {
        return Err(invalid(
            "style.oblique_range",
            format!(
                "OBLIQUE must be a finite angle inside +/-{OBLIQUE_ANGLE_MAX} degrees \
                 (nothing was changed)"
            ),
        ));
    }
    if attributes.big_font.is_some() && attributes.font_name.is_none() {
        return Err(invalid(
            "style.big_font_requires_font",
            "a big font needs a primary font: set FONTNAME <name> before BIGFONT, or clear \
             BIGFONT first (nothing was changed)"
                .into(),
        ));
    }
    if attributes.match_orientation && !attributes.annotative {
        return Err(invalid(
            "style.match_orientation_requires_annotative",
            "MATCHORIENTATION needs an annotative style: set ANNOTATIVE ON first, or switch \
             MATCHORIENTATION OFF (nothing was changed)"
                .into(),
        ));
    }
    Ok(())
}

/// One font token: trimmed, non-empty after trimming, control-free, bounded, and
/// never a path (`/`, `\`) — `cad-db` stores a token, not a resolved file.
fn font_token(value: &str, what: &str) -> Result<Option<String>, CadError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.len() > FONT_TOKEN_MAX {
        return Err(invalid(
            "style.font_invalid",
            format!("a {what} token must be at most {FONT_TOKEN_MAX} characters"),
        ));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(invalid(
            "style.font_invalid",
            format!("a {what} token must not contain control characters"),
        ));
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        return Err(invalid(
            "style.font_invalid",
            format!("a {what} token is a name, not a path (no '/' or '\\')"),
        ));
    }
    Ok(Some(trimmed.to_string()))
}

/// A finite number or the value's own refusal.
fn number(value: &str, what: &str) -> Result<f64, CadError> {
    let trimmed = value.trim();
    let parsed: f64 = trimmed.parse().map_err(|_| {
        invalid(
            format!("style.{}_invalid", what.to_ascii_lowercase()).as_str(),
            format!("{what} must be a number, not '{trimmed}'"),
        )
    })?;
    if !parsed.is_finite() {
        return Err(invalid(
            format!("style.{}_invalid", what.to_ascii_lowercase()).as_str(),
            format!("{what} must be a finite number"),
        ));
    }
    Ok(parsed)
}

/// One boolean token: `1`/`0`, `TRUE`/`FALSE`, `YES`/`NO`, `ON`/`OFF`.
fn boolean(value: &str, what: &str) -> Result<bool, CadError> {
    match value.trim().to_ascii_uppercase().as_str() {
        "1" | "TRUE" | "YES" | "ON" => Ok(true),
        "0" | "FALSE" | "NO" | "OFF" => Ok(false),
        other => Err(invalid(
            "style.flag_invalid",
            format!("{what} takes 1/0, TRUE/FALSE, YES/NO or ON/OFF, not '{other}'"),
        )),
    }
}
