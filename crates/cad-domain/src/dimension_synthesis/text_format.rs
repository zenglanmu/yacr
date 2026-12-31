#![allow(unused_imports, unused_macros)]
use super::*;
use crate::dimension::DimensionTextFormat;

/// The tolerance/limit layout chosen by a style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToleranceMode {
    /// No tolerance or limit text.
    None,
    /// `DIMTOL` with equal upper/lower allowances: one `±` expression.
    Symmetric,
    /// `DIMTOL` with differing allowances: upper deviation over lower.
    Deviation,
    /// `DIMLIM`: maximum over minimum, replacing the primary measurement.
    Limits,
}

/// Resolve the tolerance/limit mode. `DIMLIM` and `DIMTOL` are mutually
/// exclusive through the commands (setting one on turns the other off); a
/// stored pair with both set is resolved as limits, the more specific display.
fn tolerance_mode(format: &DimensionTextFormat) -> ToleranceMode {
    if format.tolerance_limits {
        ToleranceMode::Limits
    } else if format.tolerance_generate {
        if format.tolerance_upper == format.tolerance_lower {
            ToleranceMode::Symmetric
        } else {
            ToleranceMode::Deviation
        }
    } else {
        ToleranceMode::None
    }
}

/// Round `value` to the nearest multiple of `step` when `step` is positive and
/// finite; otherwise return it unchanged.
fn round_to_step(value: f64, step: f64) -> f64 {
    if step.is_finite() && step > 0.0 {
        (value / step).round() * step
    } else {
        value
    }
}

/// Format `value`'s magnitude with `decimals` digits, zero-suppression bits
/// (`4` leading zero, `8` trailing zeros — the `DIMZIN` decimal-bit meaning) and
/// the configured decimal separator. The feet/inch bits (`1`/`2`/`3`) are
/// declared no-ops because this build only renders decimal units.
fn format_decimal(value: f64, decimals: usize, zero_suppression: i16, separator: i16) -> String {
    let mut text = format!("{:.*}", decimals, value.abs());
    if zero_suppression & 8 != 0 && text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if zero_suppression & 4 != 0 {
        if let Some(rest) = text.strip_prefix("0.") {
            text = format!(".{rest}");
        }
    }
    if separator != 46 && separator != 0 {
        if let Some(separator) = char::from_u32(separator.max(0) as u32) {
            if separator != '.' {
                text = text.replace('.', &separator.to_string());
            }
        }
    }
    text
}

/// Format a signed value: the magnitude goes through [`format_decimal`] and a
/// leading `-` is added for negative values. `plus_positive` adds the explicit
/// `+` sign the deviation form requires for positive allowances.
fn format_signed(
    value: f64,
    decimals: usize,
    zero_suppression: i16,
    separator: i16,
    plus_positive: bool,
) -> String {
    let magnitude = format_decimal(value.abs(), decimals, zero_suppression, separator);
    if value > 0.0 && plus_positive {
        format!("+{magnitude}")
    } else if value < 0.0 {
        format!("-{magnitude}")
    } else {
        magnitude
    }
}

/// Scope a text run to `DIMTFAC * DIMTXT` with an MTEXT relative-height code
/// when `factor` is not the neutral `1.0`; the neutral value returns the text
/// unchanged so default documents keep byte-identical plain strings.
fn scoped_height(text: &str, factor: f64) -> String {
    if factor.is_finite() && factor > 0.0 && (factor - 1.0).abs() > 1e-12 {
        format!("{{\\H{}x;{text}}}", factor)
    } else {
        text.to_string()
    }
}

/// The angular precision: `DIMADEC` when `0..=8`, else `DIMDEC` for `-1`
/// (any other negative code follows `DIMDEC` as well, matching the field's
/// documented meaning).
fn angular_decimals(style: &DimensionStyleValues) -> usize {
    let code = style.text_format.angular_decimals;
    if code < 0 {
        style.decimals
    } else {
        code.clamp(0, 8) as usize
    }
}

/// `DIMAZIN` (`0..=3`: 1 leading, 2 trailing) mapped to the shared
/// `DIMZIN`-style bits (`4` leading, `8` trailing).
fn angular_zero_bits(style: &DimensionStyleValues) -> i16 {
    let bits = style.text_format.angular_zero_suppression;
    let mut mapped = 0;
    if bits & 1 != 0 {
        mapped |= 4;
    }
    if bits & 2 != 0 {
        mapped |= 8;
    }
    mapped
}

/// Formats `degrees` as degrees/minutes/seconds with `decimals` fractional
/// seconds digits. The total is rounded at the seconds precision first so a
/// value like 59.999 seconds carries into the next minute/degree.
fn format_dms(degrees: f64, decimals: usize, separator: i16) -> String {
    let scale = 10f64.powi(decimals as i32);
    let total_seconds = (degrees.abs() * 3600.0 * scale).round() / scale;
    let degree_part = (total_seconds / 3600.0).floor();
    let rest = total_seconds - degree_part * 3600.0;
    let minute_part = (rest / 60.0).floor();
    let second_part = rest - minute_part * 60.0;
    let seconds = format_decimal(second_part, decimals, 0, separator);
    format!("{degree_part:.0}\u{00B0}{minute_part:.0}'{seconds}\"")
}

/// Format an angular measurement with `DIMAUNIT`/`DIMADEC`/`DIMAZIN`.
///
/// Returns `(text, append_kind_suffix)`: decimal degrees returns the numeric
/// text and lets the caller append the `°` kind suffix (so `DIMPOST` stays
/// between the number and the degree sign, as before); degrees/minutes/seconds
/// carries its own unit symbols and returns `false`.
///
/// `DIMAUNIT` 2 (gradians) and 3 (radians) are a declared degradation to
/// decimal degrees (reported through
/// [`DimensionStyleValues::angular_unit_degradation`]).
fn format_angular(measurement: f64, style: &DimensionStyleValues) -> (String, bool) {
    match style.text_format.angular_unit_format {
        1 => (
            format_dms(
                measurement,
                angular_decimals(style),
                style.decimal_separator,
            ),
            false,
        ),
        _ => (
            format_decimal(
                measurement,
                angular_decimals(style),
                angular_zero_bits(style),
                style.decimal_separator,
            ),
            true,
        ),
    }
}

/// Format a measurement with `DIMRND` rounding, `DIMDEC` decimals, `DIMZIN`
/// leading/trailing zero suppression and the `DIMDSEP` decimal separator.
///
/// `DIMPOST` prefix/suffix and tolerances/limits/alternate units are applied
/// by [`resolve_measurement_text`], not here, because a user text override
/// substitutes the fully-posted value into `<>`.
pub fn format_measurement(value: f64, style: &DimensionStyleValues) -> String {
    let rounded = round_to_step(value, style.rounding);
    format_decimal(
        rounded,
        style.decimals,
        style.zero_suppression,
        style.decimal_separator,
    )
}

/// Apply the `DIMPOST`/`DIMAPOST` template: `<>` is the measurement
/// placeholder, a template without `<>` is the official suffix form (set
/// `DIMPOST` to `mm` to append `mm`), and a single `.` resets the template to
/// no prefix/suffix (official "turn it off" value).
pub(crate) fn apply_postfix(value: &str, postfix: &str) -> String {
    if postfix.is_empty() || postfix == "<>" || postfix == "." {
        value.to_string()
    } else if postfix.contains("<>") {
        postfix.replace("<>", value)
    } else {
        format!("{value}{postfix}")
    }
}

/// Apply only the **suffix** part of a `DIMPOST`/`DIMAPOST` template to a
/// tolerance value. AutoCAD's variable page says the suffix is applied to the
/// tolerances as well as to the main dimension; the prefix belongs to the main
/// measurement only. A template without `<>` is the official suffix form, and
/// `.` resets the template.
fn apply_postfix_suffix(value: &str, postfix: &str) -> String {
    if postfix.is_empty() || postfix == "<>" || postfix == "." {
        return value.to_string();
    }
    if let Some(index) = postfix.find("<>") {
        let suffix = &postfix[index + 2..];
        if suffix.is_empty() {
            value.to_string()
        } else {
            format!("{value}{suffix}")
        }
    } else {
        format!("{value}{postfix}")
    }
}

/// Resolve the displayed text: a user override with `<>` substituted, or the
/// subtype's default prefix/suffix around the composed measurement text.
///
/// The composed text follows AutoCAD's documented semantics:
/// - `DIMPOST` wraps the primary measurement **and** every tolerance/limit
///   value (the prefix/suffix applies to tolerances as well);
/// - `DIMTOL` with `DIMTP == DIMTM` appends a single `±<tolerance>` expression
///   (`DIMTP` is the value; `DIMTDEC` precision, `DIMTZIN` zero suppression);
/// - `DIMTOL` with differing allowances stacks the upper deviation over the
///   lower (`+` on a positive `DIMTP`; the lower shows `-DIMTM`, so a negative
///   `DIMTM` shows `+`);
/// - `DIMLIM` replaces the primary measurement by maximum
///   (`nominal + DIMTP`) over minimum (`nominal - DIMTM`) using `DIMTDEC` and
///   `DIMTZIN`; when a stored style sets both `DIMTOL` and `DIMLIM`, limits
///   take precedence (the commands keep them mutually exclusive);
/// - `DIMTFAC` wraps the tolerance/limit runs in an MTEXT `{\H<factor>x;…}`
///   relative-height scope when it differs from `1.0` (the neutral factor
///   emits no control code);
/// - `DIMALT` appends the alternate-unit block on the next line as
///   `[<DIMAPOST-wrapped value>]` using `DIMALTF`, `DIMALTD`, `DIMALTZ`,
///   `DIMALTU` (decimal) and `DIMALTRND`; with tolerances/limits the alternate
///   block repeats them with `DIMALTTD`/`DIMALTTZ` and the `DIMALTF`-scaled
///   allowances;
/// - angular text uses `DIMAUNIT` (decimal degrees or degrees/minutes/seconds),
///   `DIMADEC` (`-1` follows `DIMDEC`) and `DIMAZIN`; `DIMALT` and
///   tolerances/limits are not applied to angular dimensions in this build
///   (declared boundary, reported as `Partial` by the connector);
/// - `DIMLFAC` and `DIMRND` do not apply to angular dimensions
///   (`DIMRND` also never rounds the tolerance allowances themselves).
///
/// `prefix`/`suffix` are the kind affixes (`R`, `Ø`, `°`). A `°` suffix selects
/// the angular format; the degree suffix is appended after the `DIMPOST`
/// substitution for decimal degrees.
pub fn resolve_measurement_text(
    text_override: Option<&str>,
    prefix: &str,
    suffix: &str,
    measurement: f64,
    style: &DimensionStyleValues,
) -> String {
    let angular = suffix == "\u{00B0}";
    let format = &style.text_format;

    // The posted measurement text: what a user override's `<>` substitutes.
    let (primary_base, angular_suffix) = if angular {
        let (numeric, include_suffix) = format_angular(measurement, style);
        (apply_postfix(&numeric, &style.postfix), include_suffix)
    } else {
        let scaled = measurement * style.linear_factor;
        let numeric = format_measurement(scaled, style);
        (apply_postfix(&numeric, &style.postfix), true)
    };

    if let Some(template) = text_override {
        return if template.contains("<>") {
            template.replace("<>", &primary_base)
        } else {
            template.to_string()
        };
    }

    if angular {
        return if angular_suffix {
            format!("{prefix}{primary_base}{suffix}")
        } else {
            format!("{prefix}{primary_base}")
        };
    }

    let main_text = format!("{prefix}{primary_base}{suffix}");
    let nominal = round_to_step(measurement * style.linear_factor, style.rounding).abs();
    let mode = tolerance_mode(format);
    let mut lines: Vec<String> = Vec::new();

    match mode {
        ToleranceMode::Limits => {
            let upper = format_signed(
                nominal + format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                style.decimal_separator,
                false,
            );
            let lower = format_signed(
                nominal - format.tolerance_lower,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                style.decimal_separator,
                false,
            );
            let upper = format!("{prefix}{}{suffix}", apply_postfix(&upper, &style.postfix));
            let lower = format!("{prefix}{}{suffix}", apply_postfix(&lower, &style.postfix));
            lines.push(scoped_height(&upper, format.text_fraction_scale));
            lines.push(scoped_height(&lower, format.text_fraction_scale));
        }
        ToleranceMode::Symmetric => {
            let value = format_signed(
                format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                style.decimal_separator,
                false,
            );
            let tolerance = format!("\u{00B1}{}", apply_postfix_suffix(&value, &style.postfix));
            let tolerance = scoped_height(&tolerance, format.text_fraction_scale);
            lines.push(format!("{main_text} {tolerance}"));
        }
        ToleranceMode::Deviation => {
            let upper = format_signed(
                format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                style.decimal_separator,
                true,
            );
            let lower = format_signed(
                -format.tolerance_lower,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                style.decimal_separator,
                true,
            );
            let upper = scoped_height(
                &apply_postfix_suffix(&upper, &style.postfix),
                format.text_fraction_scale,
            );
            let lower = scoped_height(
                &apply_postfix_suffix(&lower, &style.postfix),
                format.text_fraction_scale,
            );
            lines.push(format!("{main_text} {upper}"));
            lines.push(lower);
        }
        ToleranceMode::None => {
            lines.push(main_text);
        }
    }

    if format.display_alternate_units {
        lines.extend(alternate_text_lines(measurement, style, format, mode));
    }

    lines.join("\n")
}

/// The alternate-unit text block (`DIMALT`), appended as a second or later
/// line. The primary units are not repeated.
///
/// The primary nominal has already been through `DIMLFAC`/`DIMRND`; the
/// alternate value multiplies that nominal by `DIMALTF` and applies
/// `DIMALTRND` (`0` disables). Allowances are not scaled by `DIMLFAC`; the
/// alternate block converts them by `DIMALTF` and formats them with
/// `DIMALTTD`/`DIMALTTZ`.
fn alternate_text_lines(
    measurement: f64,
    style: &DimensionStyleValues,
    format: &DimensionTextFormat,
    mode: ToleranceMode,
) -> Vec<String> {
    let nominal = round_to_step(measurement * style.linear_factor, style.rounding).abs();
    let multiplier = format.alt_multiplier;
    let post = &format.alt_post;
    let separator = style.decimal_separator;
    match mode {
        ToleranceMode::Limits => {
            let maximum = round_to_step(
                (nominal + format.tolerance_upper) * multiplier,
                format.alt_round,
            );
            let minimum = round_to_step(
                (nominal - format.tolerance_lower) * multiplier,
                format.alt_round,
            );
            let maximum = apply_postfix(
                &format_signed(
                    maximum,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    false,
                ),
                post,
            );
            let minimum = apply_postfix(
                &format_signed(
                    minimum,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    false,
                ),
                post,
            );
            vec![
                scoped_height(&format!("[{maximum}]"), format.text_fraction_scale),
                scoped_height(&format!("[{minimum}]"), format.text_fraction_scale),
            ]
        }
        ToleranceMode::Symmetric => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_decimal(
                    value,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                ),
                post,
            );
            let tolerance = apply_postfix_suffix(
                &format_signed(
                    format.tolerance_upper * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    false,
                ),
                post,
            );
            let tolerance =
                scoped_height(&format!("\u{00B1}{tolerance}"), format.text_fraction_scale);
            vec![format!("[{main} {tolerance}]")]
        }
        ToleranceMode::Deviation => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_decimal(
                    value,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                ),
                post,
            );
            let upper = apply_postfix_suffix(
                &format_signed(
                    format.tolerance_upper * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    true,
                ),
                post,
            );
            let lower = apply_postfix_suffix(
                &format_signed(
                    -format.tolerance_lower * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    true,
                ),
                post,
            );
            let upper = scoped_height(&upper, format.text_fraction_scale);
            let lower = scoped_height(&lower, format.text_fraction_scale);
            vec![format!("[{main} {upper}]"), format!("[{lower}]")]
        }
        ToleranceMode::None => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_decimal(
                    value,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                ),
                post,
            );
            vec![format!("[{main}]")]
        }
    }
}

/// The subtype's default measurement prefix/suffix (`R`, `⌀`, `°`).
pub(crate) fn kind_affix(kind: DimensionKind) -> (&'static str, &'static str) {
    match kind {
        DimensionKind::Radius => ("R", ""),
        DimensionKind::Diameter => ("\u{2300}", ""),
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => ("", "\u{00B0}"),
        DimensionKind::LargeRadial { .. } => ("R", ""),
        _ => ("", ""),
    }
}
