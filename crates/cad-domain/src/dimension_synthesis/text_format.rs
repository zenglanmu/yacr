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

/// The linear unit format the text composition renders (`DIMLUNIT` /
/// `DIMALTU`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LengthKind {
    Scientific,
    Decimal,
    Engineering,
    Architectural,
    Fractional,
}

/// How a fractional part is written (`DIMFRAC` for primary units; the
/// `DIMALTU` stacked/non-stacked codes for alternate units).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FractionStyle {
    /// `DIMFRAC 0` / `DIMALTU 4` / `DIMALTU 5`: horizontal stacked bar.
    Horizontal,
    /// `DIMFRAC 1`: diagonal stacked bar.
    Diagonal,
    /// `DIMFRAC 2` / `DIMALTU 6` / `DIMALTU 7`: `num/den` inline.
    NotStacked,
}

/// The primary unit format from `DIMLUNIT`: `1..=5` render their official
/// formats; `6` (Windows desktop) and unknown codes fall back to decimal and
/// are reported by `DimensionStyleValues::measurement_unit_degradation`.
fn primary_length_kind(code: i16) -> LengthKind {
    match code {
        1 => LengthKind::Scientific,
        3 => LengthKind::Engineering,
        4 => LengthKind::Architectural,
        5 => LengthKind::Fractional,
        _ => LengthKind::Decimal,
    }
}

/// The fraction style from `DIMFRAC` for the primary architectural/fractional
/// formats: `0` horizontal stacked, `1` diagonal stacked, `2` not stacked; an
/// out-of-range code falls back to not stacked (reported as a degradation).
fn primary_fraction_style(format: &DimensionTextFormat) -> FractionStyle {
    match format.fraction_format {
        0 => FractionStyle::Horizontal,
        1 => FractionStyle::Diagonal,
        _ => FractionStyle::NotStacked,
    }
}

/// The alternate unit format from `DIMALTU` and its fraction style: `1`
/// scientific, `2` decimal, `3` engineering, `4` architectural stacked, `5`
/// fractional stacked, `6` architectural, `7` fractional, `8` Windows desktop
/// decimal (rendered as decimal with a degradation), unknown codes fall back
/// to decimal. `DIMFRAC` does not apply to alternate units: the `DIMALTU`
/// stacked codes use horizontal stacks and the non-stacked codes use
/// `num/den`.
fn alternate_length_format(format: &DimensionTextFormat) -> (LengthKind, FractionStyle) {
    match format.alt_unit_format {
        1 => (LengthKind::Scientific, FractionStyle::NotStacked),
        3 => (LengthKind::Engineering, FractionStyle::NotStacked),
        4 => (LengthKind::Architectural, FractionStyle::Horizontal),
        5 => (LengthKind::Fractional, FractionStyle::Horizontal),
        6 => (LengthKind::Architectural, FractionStyle::NotStacked),
        7 => (LengthKind::Fractional, FractionStyle::NotStacked),
        _ => (LengthKind::Decimal, FractionStyle::NotStacked),
    }
}

/// Replace the decimal point with `DIMDSEP` when the stored code is a usable
/// non-period character.
fn replace_decimal_separator(text: String, separator: i16) -> String {
    if separator != 46 && separator != 0 {
        if let Some(separator) = char::from_u32(separator.max(0) as u32) {
            if separator != '.' {
                return text.replace('.', &separator.to_string());
            }
        }
    }
    text
}

/// Format `value`'s magnitude with `decimals` digits, zero-suppression bits
/// (`4` leading zero, `8` trailing zeros — the `DIMZIN` decimal-bit meaning) and
/// the configured decimal separator.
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
    replace_decimal_separator(text, separator)
}

/// Format a value in scientific notation: `<mantissa>E±<exponent>` with
/// `decimals` mantissa digits (`DIMDEC`), the decimal zero-suppression bits on
/// the mantissa, and the configured decimal separator in the mantissa.
fn format_scientific(value: f64, decimals: usize, zero_suppression: i16, separator: i16) -> String {
    let formatted = format!("{:.*e}", decimals, value.abs());
    let (mantissa, exponent) = formatted
        .split_once('e')
        .unwrap_or((formatted.as_str(), "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let mut text = mantissa.to_string();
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
    let text = replace_decimal_separator(text, separator);
    format!("{text}E{exponent:+03}")
}

/// The feet/inch zero-suppression mode from the low two bits of a
/// `DIMZIN`-style field, following the official table: `0` suppress zero feet
/// and precisely zero inches, `1` include both, `2` include zero feet and
/// suppress zero inches, `3` suppress zero feet and include zero inches.
fn feet_inch_zero_mode(bits: i16) -> (bool, bool) {
    match bits & 3 {
        0 => (false, false),
        1 => (true, true),
        2 => (true, false),
        _ => (false, true),
    }
}

/// Engineering units: feet and decimal inches, e.g. `2'-1.4000"`. The drawing
/// value is taken as inches (official interpretation); `decimals` digits are
/// shown for the inches, and the low two `DIMZIN` bits decide whether zero feet
/// / zero inches are written.
fn format_engineering(
    value: f64,
    decimals: usize,
    zero_suppression: i16,
    separator: i16,
) -> String {
    let scale = 10f64.powi(decimals as i32);
    let total_units = (value.abs() * scale).round();
    let units_per_foot = 12.0 * scale;
    let feet = (total_units / units_per_foot).floor();
    let remaining = total_units - feet * units_per_foot;
    let (include_zero_feet, include_zero_inches) = feet_inch_zero_mode(zero_suppression);
    let show_feet = feet > 0.0 || include_zero_feet;
    let show_inches = remaining > 0.5 || include_zero_inches;
    let mut text = String::new();
    if show_feet {
        text.push_str(&format!("{feet:.0}'"));
    }
    if show_inches {
        if show_feet {
            text.push('-');
        }
        let inches = format_decimal(remaining / scale, decimals, zero_suppression, separator);
        text.push_str(&format!("{inches}\""));
    }
    if text.is_empty() {
        text.push('0');
    }
    text
}

/// Euclidean greatest common divisor for the fraction reduction.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

/// Render a reduced fraction `num/den` in the chosen style. Stacked fractions
/// use MTEXT control codes (`\S<num>#<den>;` horizontal bar, `\S<num>/<den>;`
/// diagonal bar) scoped to `DIMTFAC` with `{\H<factor>x;...}` when it differs
/// from `1.0`; the non-stacked style is plain `num/den`. The repository's
/// MTEXT layout draws `\S` fractions inline as `num<sep>den` (its existing
/// `STACKED_FRACTION_FLAT` issue), so the preview is flat while the exported
/// MTEXT keeps the stacked meaning.
fn fraction_piece(num: u64, den: u64, style: FractionStyle, height_scale: f64) -> String {
    if num == 0 || den == 0 {
        return String::new();
    }
    let divisor = gcd(num, den);
    let numerator = num / divisor;
    let denominator = den / divisor;
    match style {
        FractionStyle::NotStacked => format!("{numerator}/{denominator}"),
        FractionStyle::Diagonal => {
            scoped_height(&format!("\\S{numerator}/{denominator};"), height_scale)
        }
        FractionStyle::Horizontal => {
            scoped_height(&format!("\\S{numerator}#{denominator};"), height_scale)
        }
    }
}

/// Architectural units: feet and fractional inches, e.g. `2'-1 1/2"`.
/// `DIMDEC` is the exponent of the smallest fraction's denominator
/// (`2^DIMDEC`, `0` = whole inches, `4` = 1/16), and the low two `DIMZIN`
/// bits decide whether zero feet / zero inches are written.
fn format_architectural(
    value: f64,
    decimals: usize,
    zero_suppression: i16,
    _separator: i16,
    fraction: FractionStyle,
    fraction_scale: f64,
) -> String {
    let denominator = 1u64 << decimals.min(8) as u32;
    let den = denominator as f64;
    let total_units = (value.abs() * den).round();
    let units_per_foot = 12.0 * den;
    let feet = (total_units / units_per_foot).floor();
    let remaining = total_units - feet * units_per_foot;
    let inch_whole = (remaining / den).floor();
    let frac_units = (remaining - inch_whole * den).round() as u64;
    let (include_zero_feet, include_zero_inches) = feet_inch_zero_mode(zero_suppression);
    let zero_inches = inch_whole <= 0.0 && frac_units == 0;
    let show_feet = feet > 0.0 || include_zero_feet;
    let show_inches = !zero_inches || include_zero_inches;
    let mut text = String::new();
    if show_feet {
        text.push_str(&format!("{feet:.0}'"));
    }
    if show_inches {
        if show_feet {
            text.push('-');
        }
        let piece = fraction_piece(frac_units, denominator, fraction, fraction_scale);
        let inches = if piece.is_empty() {
            format!("{inch_whole:.0}\"")
        } else if inch_whole > 0.0 {
            format!("{inch_whole:.0} {piece}\"")
        } else if include_zero_inches {
            format!("0 {piece}\"")
        } else {
            format!("{piece}\"")
        };
        text.push_str(&inches);
    }
    if text.is_empty() {
        text.push('0');
    }
    text
}

/// Fractional units: a mixed fraction without feet, e.g. `15 1/2` or `5`.
/// `DIMDEC` is the denominator exponent (`2^DIMDEC`) and `DIMFRAC` selects the
/// fraction style.
fn format_fractional(
    value: f64,
    decimals: usize,
    fraction: FractionStyle,
    fraction_scale: f64,
) -> String {
    let denominator = 1u64 << decimals.min(8) as u32;
    let den = denominator as f64;
    let total_units = (value.abs() * den).round();
    let whole = (total_units / den).floor();
    let frac_units = (total_units - whole * den).round() as u64;
    let piece = fraction_piece(frac_units, denominator, fraction, fraction_scale);
    if piece.is_empty() {
        format!("{whole:.0}")
    } else if whole > 0.0 {
        format!("{whole:.0} {piece}")
    } else {
        piece
    }
}

/// Format `value`'s magnitude in the given linear unit format.
fn format_length_abs(
    value: f64,
    kind: LengthKind,
    fraction: FractionStyle,
    decimals: usize,
    zero_suppression: i16,
    separator: i16,
    fraction_scale: f64,
) -> String {
    match kind {
        LengthKind::Decimal => format_decimal(value, decimals, zero_suppression, separator),
        LengthKind::Scientific => format_scientific(value, decimals, zero_suppression, separator),
        LengthKind::Engineering => format_engineering(value, decimals, zero_suppression, separator),
        LengthKind::Architectural => format_architectural(
            value,
            decimals,
            zero_suppression,
            separator,
            fraction,
            fraction_scale,
        ),
        LengthKind::Fractional => format_fractional(value, decimals, fraction, fraction_scale),
    }
}

/// Format a signed length value in a unit format: the magnitude goes through
/// [`format_length_abs`] and a leading `-` is added for negative values.
/// `plus_positive` adds the explicit `+` sign the deviation form requires for
/// positive allowances.
fn format_signed_length(
    value: f64,
    decimals: usize,
    zero_suppression: i16,
    separator: i16,
    kind: LengthKind,
    fraction: FractionStyle,
    fraction_scale: f64,
    plus_positive: bool,
) -> String {
    let magnitude = format_length_abs(
        value.abs(),
        kind,
        fraction,
        decimals,
        zero_suppression,
        separator,
        fraction_scale,
    );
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

/// Format an angular allowance (a tolerance/limit deviation) at `precision`
/// fractional digits with `DIMTZIN`-style decimal bits `zero_bits`. Returns
/// `(text, needs_degree_suffix)`: degrees/minutes/seconds carries its own unit
/// symbols; decimal degrees returns the numeric text and needs the `°` sign.
fn format_angular_allowance(
    value: f64,
    style: &DimensionStyleValues,
    precision: usize,
    zero_bits: i16,
) -> (String, bool) {
    match style.text_format.angular_unit_format {
        1 => (format_dms(value, precision, style.decimal_separator), false),
        _ => (
            format_decimal(value.abs(), precision, zero_bits, style.decimal_separator),
            true,
        ),
    }
}

/// Format a signed angular allowance with `DIMTDEC`/`DIMTZIN`: `plus_positive`
/// adds `+` to a positive allowance (the deviation form). Decimal degrees gain
/// the `°` unit sign; degrees/minutes/seconds carries its own symbols.
fn format_angular_signed_allowance(
    value: f64,
    style: &DimensionStyleValues,
    precision: usize,
    zero_bits: i16,
    plus_positive: bool,
) -> String {
    let (magnitude, degree) = format_angular_allowance(value.abs(), style, precision, zero_bits);
    let signed = if value > 0.0 && plus_positive {
        format!("+{magnitude}")
    } else if value < 0.0 {
        format!("-{magnitude}")
    } else {
        magnitude
    };
    if degree {
        format!("{signed}\u{00B0}")
    } else {
        signed
    }
}

/// Append the deviation pair. `DIMTOLJ` `0` (bottom) puts the lower deviation
/// on the nominal's row (`upper` then `main lower`); the default middle (`1`)
/// and top (`2`) keep the pre-126 layout (`main upper` then `lower`) because
/// the plain multi-line text model has no half-line vertical offset — the
/// tolerance stack's top row shares the nominal's row.
fn push_deviation_lines(
    lines: &mut Vec<String>,
    main_text: &str,
    upper: String,
    lower: String,
    tolerance_vertical: i16,
) {
    if tolerance_vertical == 0 {
        lines.push(upper);
        lines.push(format!("{main_text} {lower}"));
    } else {
        lines.push(format!("{main_text} {upper}"));
        lines.push(lower);
    }
}

/// Format a measurement with `DIMRND` rounding, `DIMLUNIT` unit format,
/// `DIMDEC` decimals (fraction denominator exponent for architectural /
/// fractional units), `DIMZIN` zero suppression/foot-inch mode and the
/// `DIMDSEP` decimal separator.
///
/// `DIMPOST` prefix/suffix and tolerances/limits/alternate units are applied
/// by [`resolve_measurement_text`], not here, because a user text override
/// substitutes the fully-posted value into `<>`.
pub fn format_measurement(value: f64, style: &DimensionStyleValues) -> String {
    let rounded = round_to_step(value, style.rounding);
    let kind = primary_length_kind(style.linear_unit_format);
    let fraction = primary_fraction_style(&style.text_format);
    format_length_abs(
        rounded,
        kind,
        fraction,
        style.decimals,
        style.zero_suppression,
        style.decimal_separator,
        style.text_format.text_fraction_scale,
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
///   `DIMTM` shows `+`); `DIMTOLJ` `0` puts the lower deviation on the
///   nominal's row, `1`/`2` keep the default two-row layout (declared text
///   approximation, see the struct docs of `DimensionTextFormat`);
/// - `DIMLIM` replaces the primary measurement by maximum
///   (`nominal + DIMTP`) over minimum (`nominal - DIMTM`) using `DIMTDEC` and
///   `DIMTZIN`; when a stored style sets both `DIMTOL` and `DIMLIM`, limits
///   take precedence (the commands keep them mutually exclusive);
/// - `DIMTFAC` wraps the tolerance/limit runs in an MTEXT `{\H<factor>x;…}`
///   scope when it differs from `1.0` and scopes the stacked-fraction digits;
/// - the primary measurement renders `DIMLUNIT` `1..=5` (scientific, decimal,
///   engineering, architectural, fractional; `DIMDEC` is the fraction
///   denominator exponent for `4`/`5`), `DIMZIN` low two bits for the
///   feet/inch modes and bits `4`/`8` for decimal zeros, and `DIMFRAC` for the
///   fraction style of `DIMLUNIT 4/5`; out-of-range/desktop codes fall back to
///   decimal and are reported by the degradation helpers;
/// - `DIMALT` appends the alternate-unit block on the next line as
///   `[<DIMAPOST-wrapped value>]` using `DIMALTF`, `DIMALTD`, `DIMALTZ`,
///   `DIMALTU`, `DIMALTRND` and `DIMFRAC` (not applied to alternate units:
///   `DIMALTU 4`/`5` are stacked, `6`/`7` are not stacked); with tolerances or
///   limits it repeats them with `DIMALTTD`/`DIMALTTZ` and `DIMALTF`-scaled
///   allowances;
/// - angular text uses `DIMAUNIT`/`DIMADEC`/`DIMAZIN`; with `DIMTOL`/`DIMLIM`
///   the tolerances/limits are composed in the angular unit format (allowances
///   at `DIMTDEC`/`DIMTZIN`, limits at the measurement precision), `DIMTOLJ`
///   applies to angular deviations only, and `DIMALT` is not applicable;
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
    let separator = style.decimal_separator;

    // The posted measurement text: what a user override's `<>` substitutes.
    let (primary_base, append_suffix) = if angular {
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

    let main_text = if append_suffix {
        format!("{prefix}{primary_base}{suffix}")
    } else {
        format!("{prefix}{primary_base}")
    };
    let mode = tolerance_mode(format);
    let mut lines: Vec<String> = Vec::new();

    if angular {
        match mode {
            ToleranceMode::Limits => {
                let upper = measurement + format.tolerance_upper;
                let lower = measurement - format.tolerance_lower;
                for value in [upper, lower] {
                    let (numeric, include_suffix) = format_angular(value, style);
                    let numeric = apply_postfix(&numeric, &style.postfix);
                    let line = if include_suffix {
                        format!("{prefix}{numeric}{suffix}")
                    } else {
                        format!("{prefix}{numeric}")
                    };
                    lines.push(scoped_height(&line, format.text_fraction_scale));
                }
            }
            ToleranceMode::Symmetric => {
                let (magnitude, degree) = format_angular_allowance(
                    format.tolerance_upper.abs(),
                    style,
                    format.tolerance_decimals,
                    format.tolerance_zero_suppression,
                );
                let magnitude = if degree {
                    format!("{magnitude}\u{00B0}")
                } else {
                    magnitude
                };
                let tolerance = apply_postfix_suffix(&magnitude, &style.postfix);
                let tolerance =
                    scoped_height(&format!("\u{00B1}{tolerance}"), format.text_fraction_scale);
                lines.push(format!("{main_text} {tolerance}"));
            }
            ToleranceMode::Deviation => {
                let upper = format_angular_signed_allowance(
                    format.tolerance_upper,
                    style,
                    format.tolerance_decimals,
                    format.tolerance_zero_suppression,
                    true,
                );
                let lower = format_angular_signed_allowance(
                    -format.tolerance_lower,
                    style,
                    format.tolerance_decimals,
                    format.tolerance_zero_suppression,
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
                push_deviation_lines(
                    &mut lines,
                    &main_text,
                    upper,
                    lower,
                    format.tolerance_vertical,
                );
            }
            ToleranceMode::None => lines.push(main_text),
        }
        return lines.join("\n");
    }

    let kind = primary_length_kind(style.linear_unit_format);
    let fraction = primary_fraction_style(format);
    let fraction_scale = format.text_fraction_scale;
    let nominal = round_to_step(measurement * style.linear_factor, style.rounding).abs();

    match mode {
        ToleranceMode::Limits => {
            let upper = format_signed_length(
                nominal + format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                separator,
                kind,
                fraction,
                fraction_scale,
                false,
            );
            let lower = format_signed_length(
                nominal - format.tolerance_lower,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                separator,
                kind,
                fraction,
                fraction_scale,
                false,
            );
            let upper = format!("{prefix}{}{suffix}", apply_postfix(&upper, &style.postfix));
            let lower = format!("{prefix}{}{suffix}", apply_postfix(&lower, &style.postfix));
            lines.push(scoped_height(&upper, fraction_scale));
            lines.push(scoped_height(&lower, fraction_scale));
        }
        ToleranceMode::Symmetric => {
            let value = format_signed_length(
                format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                separator,
                kind,
                fraction,
                fraction_scale,
                false,
            );
            let tolerance = format!("\u{00B1}{}", apply_postfix_suffix(&value, &style.postfix));
            let tolerance = scoped_height(&tolerance, fraction_scale);
            lines.push(format!("{main_text} {tolerance}"));
        }
        ToleranceMode::Deviation => {
            let upper = format_signed_length(
                format.tolerance_upper,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                separator,
                kind,
                fraction,
                fraction_scale,
                true,
            );
            let lower = format_signed_length(
                -format.tolerance_lower,
                format.tolerance_decimals,
                format.tolerance_zero_suppression,
                separator,
                kind,
                fraction,
                fraction_scale,
                true,
            );
            let upper = scoped_height(
                &apply_postfix_suffix(&upper, &style.postfix),
                fraction_scale,
            );
            let lower = scoped_height(
                &apply_postfix_suffix(&lower, &style.postfix),
                fraction_scale,
            );
            push_deviation_lines(
                &mut lines,
                &main_text,
                upper,
                lower,
                format.tolerance_vertical,
            );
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
/// `DIMALTU`/`DIMALTTD`/`DIMALTTZ`.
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
    let (kind, fraction) = alternate_length_format(format);
    let scale = format.text_fraction_scale;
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
                &format_signed_length(
                    maximum,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    kind,
                    fraction,
                    scale,
                    false,
                ),
                post,
            );
            let minimum = apply_postfix(
                &format_signed_length(
                    minimum,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    kind,
                    fraction,
                    scale,
                    false,
                ),
                post,
            );
            vec![
                scoped_height(&format!("[{maximum}]"), scale),
                scoped_height(&format!("[{minimum}]"), scale),
            ]
        }
        ToleranceMode::Symmetric => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_length_abs(
                    value,
                    kind,
                    fraction,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                    scale,
                ),
                post,
            );
            let tolerance = apply_postfix_suffix(
                &format_signed_length(
                    format.tolerance_upper * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    kind,
                    fraction,
                    scale,
                    false,
                ),
                post,
            );
            let tolerance = scoped_height(&format!("\u{00B1}{tolerance}"), scale);
            vec![format!("[{main} {tolerance}]")]
        }
        ToleranceMode::Deviation => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_length_abs(
                    value,
                    kind,
                    fraction,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                    scale,
                ),
                post,
            );
            let upper = apply_postfix_suffix(
                &format_signed_length(
                    format.tolerance_upper * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    kind,
                    fraction,
                    scale,
                    true,
                ),
                post,
            );
            let lower = apply_postfix_suffix(
                &format_signed_length(
                    -format.tolerance_lower * multiplier,
                    format.alt_tolerance_decimals,
                    format.alt_tolerance_zero_suppression,
                    separator,
                    kind,
                    fraction,
                    scale,
                    true,
                ),
                post,
            );
            let upper = scoped_height(&upper, scale);
            let lower = scoped_height(&lower, scale);
            vec![format!("[{main} {upper}]"), format!("[{lower}]")]
        }
        ToleranceMode::None => {
            let value = round_to_step(nominal * multiplier, format.alt_round);
            let main = apply_postfix(
                &format_length_abs(
                    value,
                    kind,
                    fraction,
                    format.alt_decimals,
                    format.alt_zero_suppression,
                    separator,
                    scale,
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
