//! Dimension text-format composition: DIMTOL/DIMLIM tolerances and limits,
//! DIMALT alternate units, DIMPOST prefix/suffix, DIMRND, DIMZIN bits and the
//! DIMAUNIT/DIMADEC/DIMAZIN angular format (`.ymodel` minor 123), plus Round 59's
//! DIMTOLJ / DIMFRAC / DIMLUNIT-DIMALTU unit formats / feet-inch zero bits /
//! angular tolerance text (minor 126 for the two persisted layout keys).

#![allow(unused_imports, unused_macros)]
use super::*;

fn tolerance_style() -> DimensionStyleValues {
    let mut style = style();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_decimals = 4;
    style.text_format.tolerance_zero_suppression = 0;
    style
}

fn text(style: &DimensionStyleValues, measurement: f64) -> String {
    resolve_measurement_text(None, "", "", measurement, style)
}

#[test]
pub(crate) fn dimtol_symmetric_and_deviation_text_uses_the_official_signs() {
    let mut style = tolerance_style();
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    assert_eq!(text(&style, 10.0), "10.0000 ±0.0500");

    // Different allowances: upper deviation over lower, the lower is `-DIMTM`.
    style.text_format.tolerance_lower = 0.02;
    assert_eq!(text(&style, 10.0), "10.0000 +0.0500\n-0.0200");

    // DIMTM accepts signed values; the displayed lower is the negative of the
    // entered value, so a negative DIMTM shows a plus sign.
    style.text_format.tolerance_lower = -0.02;
    assert_eq!(text(&style, 10.0), "10.0000 +0.0500\n+0.0200");

    // A negative DIMTP shows its minus sign (no plus sign is added).
    style.text_format.tolerance_upper = -0.05;
    style.text_format.tolerance_lower = 0.02;
    assert_eq!(text(&style, 10.0), "10.0000 -0.0500\n-0.0200");

    // DIMTDEC precision and DIMTZIN trailing-zero suppression.
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.tolerance_decimals = 2;
    style.text_format.tolerance_zero_suppression = 8;
    assert_eq!(text(&style, 10.0), "10.0000 ±0.05");

    // DIMLFAC scales the primary measurement but not DIMTP/DIMTM.
    style.linear_factor = 2.0;
    style.text_format.tolerance_decimals = 4;
    style.text_format.tolerance_zero_suppression = 0;
    assert_eq!(text(&style, 10.0), "20.0000 ±0.0500");
}

#[test]
pub(crate) fn dimtfac_scopes_the_tolerance_and_limit_text_height() {
    let mut style = tolerance_style();
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.text_fraction_scale = 0.5;
    assert_eq!(text(&style, 10.0), "10.0000 {\\H0.5x;±0.0500}");

    style.text_format.tolerance_lower = 0.02;
    assert_eq!(
        text(&style, 10.0),
        "10.0000 {\\H0.5x;+0.0500}\n{\\H0.5x;-0.0200}"
    );

    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    assert_eq!(text(&style, 10.0), "{\\H0.5x;10.0500}\n{\\H0.5x;9.9800}");

    // The neutral DIMTFAC emits no control codes.
    style.text_format.text_fraction_scale = 1.0;
    assert_eq!(text(&style, 10.0), "10.0500\n9.9800");
}

#[test]
pub(crate) fn dimlim_maximum_over_minimum_and_lim_precedence() {
    let mut style = tolerance_style();
    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    // Maximum = nominal + DIMTP, minimum = nominal - DIMTM, over each other.
    assert_eq!(text(&style, 10.0), "10.0500\n9.9500");

    // A signed DIMTM moves the minimum the other way (nominal - (-0.02)).
    style.text_format.tolerance_lower = -0.02;
    assert_eq!(text(&style, 10.0), "10.0500\n10.0200");

    // DIMTZIN gets its own bit field: trailing zeros suppressed here.
    style.text_format.tolerance_lower = 0.05;
    style.text_format.tolerance_decimals = 2;
    style.text_format.tolerance_zero_suppression = 8;
    assert_eq!(text(&style, 10.0), "10.05\n9.95");

    // A stored style with both DIMTOL and DIMLIM set resolves as limits (the
    // commands keep them mutually exclusive; DIMLIM is the more specific text).
    style.text_format.tolerance_decimals = 4;
    style.text_format.tolerance_zero_suppression = 0;
    style.text_format.tolerance_generate = true;
    assert_eq!(text(&style, 10.0), "10.0500\n9.9500");
}

#[test]
pub(crate) fn dimalt_appends_a_bracketed_second_line() {
    let mut style = style();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.text_format.display_alternate_units = true;
    style.text_format.alt_multiplier = 25.4;
    style.text_format.alt_decimals = 4;
    style.text_format.alt_zero_suppression = 0;
    assert_eq!(text(&style, 10.0), "10.0000\n[254.0000]");

    // DIMAPOST is the alternate-only prefix/suffix template (inside the
    // brackets); DIMPOST is the primary template.
    style.text_format.alt_post = " mm".to_string();
    style.postfix = " cm".to_string();
    assert_eq!(text(&style, 10.0), "10.0000 cm\n[254.0000 mm]");
    style.text_format.alt_post = "X<>Y".to_string();
    assert_eq!(text(&style, 10.0), "10.0000 cm\n[X254.0000Y]");

    // DIMALTRND alternate rounding (alternate multiplier 1, two decimals).
    style.postfix = String::new();
    style.text_format.alt_post = String::new();
    style.text_format.alt_zero_suppression = 0;
    style.text_format.alt_multiplier = 1.0;
    style.text_format.alt_decimals = 2;
    style.text_format.alt_round = 0.25;
    assert_eq!(text(&style, 10.1), "10.1000\n[10.00]");

    // DIMALTZ trailing-zero suppression.
    style.text_format.alt_round = 0.0;
    style.text_format.alt_multiplier = 25.4;
    style.text_format.alt_decimals = 4;
    style.text_format.alt_zero_suppression = 8;
    assert_eq!(text(&style, 10.0), "10.0000\n[254]");

    // DIMALTF converts the DIMLFAC-scaled primary nominal.
    style.text_format.alt_round = 0.0;
    style.text_format.alt_decimals = 4;
    style.text_format.alt_zero_suppression = 0;
    style.text_format.alt_multiplier = 25.4;
    style.linear_factor = 2.0;
    assert_eq!(text(&style, 10.0), "20.0000\n[508.0000]");
}

#[test]
pub(crate) fn dimalt_with_tolerance_uses_the_alternate_tolerance_fields() {
    let mut style = tolerance_style();
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.display_alternate_units = true;
    style.text_format.alt_multiplier = 25.4;
    style.text_format.alt_decimals = 4;
    style.text_format.alt_zero_suppression = 0;
    style.text_format.alt_post = " mm".to_string();
    style.text_format.alt_tolerance_decimals = 4;
    style.text_format.alt_tolerance_zero_suppression = 0;
    assert_eq!(
        text(&style, 10.0),
        "10.0000 ±0.0500\n[254.0000 mm ±1.2700 mm]"
    );

    // Deviation alternate block: upper over lower, each bracketed, with the
    // DIMALTF-scaled and DIMALTTD-formatted allowances.
    style.text_format.tolerance_lower = 0.02;
    style.text_format.alt_tolerance_decimals = 3;
    assert_eq!(
        text(&style, 10.0),
        "10.0000 +0.0500\n-0.0200\n[254.0000 mm +1.270 mm]\n[-0.508 mm]"
    );

    // Limits alternate block uses the alternate rounding and tolerance
    // precision.
    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.alt_decimals = 2;
    style.text_format.alt_tolerance_decimals = 2;
    style.text_format.alt_post = String::new();
    assert_eq!(text(&style, 10.0), "10.0500\n9.9500\n[255.27]\n[252.73]");
}

#[test]
pub(crate) fn dimpost_prefix_suffix_reset_and_tolerance_suffix() {
    let mut style = style();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.postfix = "L=<> mm".to_string();
    assert_eq!(text(&style, 10.0), "L=10.0000 mm");

    // A user override substitutes the posted measurement into `<>`.
    assert_eq!(
        resolve_measurement_text(Some("X<>Y"), "", "", 10.0, &style),
        "XL=10.0000 mmY"
    );

    // No `<>` template is the official suffix form; `.` resets it.
    style.postfix = " mm".to_string();
    assert_eq!(text(&style, 10.0), "10.0000 mm");
    style.postfix = ".".to_string();
    assert_eq!(text(&style, 10.0), "10.0000");

    // With tolerances the suffix is applied to each tolerance value; the
    // prefix belongs to the main measurement only.
    style.postfix = "L=<> mm".to_string();
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_decimals = 4;
    style.text_format.tolerance_zero_suppression = 0;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    assert_eq!(text(&style, 10.0), "L=10.0000 mm ±0.0500 mm");

    // Limits apply the full template to each limit line.
    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    assert_eq!(text(&style, 10.0), "L=10.0500 mm\nL=9.9500 mm");
}

#[test]
pub(crate) fn dimrnd_rounds_the_nominal_of_the_new_paths() {
    let mut style = tolerance_style();
    style.rounding = 0.5;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    // 42.3 rounds to 42.5; the tolerances are not rounded by DIMRND.
    assert_eq!(text(&style, 42.3), "42.5000 ±0.0500");

    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    assert_eq!(text(&style, 42.3), "42.5500\n42.4500");

    let mut alt = style.clone();
    alt.text_format.tolerance_limits = false;
    alt.text_format.tolerance_generate = false;
    alt.text_format.display_alternate_units = true;
    alt.text_format.alt_multiplier = 1.0;
    alt.text_format.alt_decimals = 2;
    alt.text_format.alt_zero_suppression = 0;
    assert_eq!(text(&alt, 42.3), "42.5000\n[42.50]");
}

#[test]
pub(crate) fn dimzin_decimal_bits_suppress_leading_and_trailing_zeros() {
    let mut style = style();
    style.decimals = 4;
    for (bits, expected) in [
        (0, "0.5000"),
        (4, ".5000"),
        (8, "0.5"),
        (12, ".5"),
        // The feet/inch bits do not change a decimal render.
        (1, "0.5000"),
        (3, "0.5000"),
    ] {
        style.zero_suppression = bits;
        assert_eq!(text(&style, 0.5), expected, "DIMZIN {bits}");
    }
    style.zero_suppression = 8;
    assert_eq!(text(&style, 12.5), "12.5");
    style.zero_suppression = 12;
    assert_eq!(text(&style, 12.5), "12.5");
}

#[test]
pub(crate) fn angular_dimaunit_dimadec_dimazin_format_the_text() {
    let mut style = style();
    style.decimals = 2;
    style.zero_suppression = 0;
    style.text_format.angular_unit_format = 0;
    style.text_format.angular_decimals = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.50°"
    );

    // DIMAZIN: 1 leading, 2 trailing, 3 both (independent from DIMZIN).
    style.text_format.angular_zero_suppression = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.5°"
    );
    style.text_format.angular_zero_suppression = 1;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 0.5, &style),
        ".50°"
    );
    style.text_format.angular_zero_suppression = 3;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 0.5, &style),
        ".5°"
    );

    // DIMADEC -1 follows DIMDEC; 0 shows integer degrees.
    style.text_format.angular_zero_suppression = 0;
    style.text_format.angular_decimals = -1;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.50°"
    );
    style.text_format.angular_decimals = 0;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.25, &style),
        "45°"
    );

    // DIMLFAC and DIMRND do not apply to angular dimensions.
    style.linear_factor = 2.0;
    style.rounding = 0.5;
    style.text_format.angular_decimals = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.50°"
    );
}

#[test]
pub(crate) fn angular_degrees_minutes_seconds_format_and_carry() {
    let mut style = style();
    style.zero_suppression = 0;
    style.text_format.angular_unit_format = 1;
    style.text_format.angular_decimals = 0;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0\""
    );

    style.text_format.angular_decimals = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0.00\""
    );

    // 45.9999 degrees rounds to the next degree at zero decimal seconds.
    style.text_format.angular_decimals = 0;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.9999, &style),
        "46°0'0\""
    );

    // DIMAZIN is a decimal-degree suppression; DMS keeps its zero parts.
    style.text_format.angular_zero_suppression = 3;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0\""
    );

    // DIMPOST wraps the complete DMS value.
    style.postfix = " deg".to_string();
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0\" deg"
    );
}

#[test]
pub(crate) fn text_format_degradations_are_named() {
    let mut style = style();
    assert!(style.angular_unit_degradation().is_none());
    assert!(style.alternate_unit_degradation().is_none());
    style.text_format.angular_unit_format = 2;
    assert!(style
        .angular_unit_degradation()
        .expect("gradians degrade")
        .contains("gradians"));
    style.text_format.angular_unit_format = 3;
    assert!(style
        .angular_unit_degradation()
        .expect("radians degrade")
        .contains("radians"));
    style.text_format.angular_unit_format = 1;
    assert!(style.angular_unit_degradation().is_none());

    // DIMALT off: a desktop/unknown DIMALTU changes nothing.
    style.text_format.alt_unit_format = 8;
    assert!(style.alternate_unit_degradation().is_none());
    style.text_format.display_alternate_units = true;
    assert!(style
        .alternate_unit_degradation()
        .expect("DIMALTU 8 degrades")
        .contains("DIMALTU 8"));
    // DIMALTU 1..=7 render their official formats without a degradation.
    for code in 1..=7 {
        style.text_format.alt_unit_format = code;
        assert!(
            style.alternate_unit_degradation().is_none(),
            "DIMALTU {code} is implemented"
        );
    }
    style.text_format.alt_unit_format = 9;
    assert!(style
        .alternate_unit_degradation()
        .expect("an unknown DIMALTU degrades")
        .contains("DIMALTU 9"));
    style.text_format.alt_unit_format = 2;
    assert!(style.alternate_unit_degradation().is_none());

    // DIMLUNIT 1..=5 are implemented; 6 (Windows desktop) and unknown codes
    // fall back to decimal with a named degradation.
    for code in 1..=5 {
        style.linear_unit_format = code;
        assert!(
            style.measurement_unit_degradation().is_none(),
            "DIMLUNIT {code} is implemented"
        );
    }
    style.linear_unit_format = 6;
    assert!(style
        .measurement_unit_degradation()
        .expect("DIMLUNIT 6 degrades")
        .contains("DIMLUNIT 6"));
    style.linear_unit_format = 9;
    assert!(style
        .measurement_unit_degradation()
        .expect("an unknown DIMLUNIT degrades")
        .contains("DIMLUNIT 9"));
    style.linear_unit_format = 2;

    // DIMFRAC only matters for the fraction-bearing primary formats (4/5);
    // codes outside 0..=2 degrade to not stacked there and nowhere else.
    style.linear_unit_format = 4;
    style.text_format.fraction_format = 0;
    assert!(style.fraction_format_degradation().is_none());
    style.text_format.fraction_format = 2;
    assert!(style.fraction_format_degradation().is_none());
    style.text_format.fraction_format = 3;
    assert!(style
        .fraction_format_degradation()
        .expect("DIMFRAC 3 degrades")
        .contains("DIMFRAC 3"));
    style.linear_unit_format = 5;
    style.text_format.fraction_format = 4;
    assert!(style
        .fraction_format_degradation()
        .expect("DIMFRAC 4 degrades")
        .contains("DIMFRAC 4"));
    style.linear_unit_format = 2;
    assert!(style.fraction_format_degradation().is_none());
    style.text_format.fraction_format = 0;
}

#[test]
pub(crate) fn dimtolj_bottom_moves_the_lower_deviation_to_the_nominal_row() {
    let mut style = tolerance_style();
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.02;

    // Default DIMTOLJ 1 (middle): the pre-126 two-row layout is byte-identical.
    assert_eq!(style.text_format.tolerance_vertical, 1);
    assert_eq!(text(&style, 10.0), "10.0000 +0.0500\n-0.0200");

    // Top (2) shares the default approximation: the stack's upper row shares
    // the nominal's row (declared text-model boundary).
    style.text_format.tolerance_vertical = 2;
    assert_eq!(text(&style, 10.0), "10.0000 +0.0500\n-0.0200");

    // Bottom (0): the lower deviation shares the nominal's row.
    style.text_format.tolerance_vertical = 0;
    assert_eq!(text(&style, 10.0), "+0.0500\n10.0000 -0.0200");

    // A negative DIMTM still shows a plus sign on the lower deviation.
    style.text_format.tolerance_lower = -0.02;
    assert_eq!(text(&style, 10.0), "+0.0500\n10.0000 +0.0200");

    // DIMTOLJ has no effect unless DIMTOL is on: DIMLIM limits stay untouched.
    style.text_format.tolerance_lower = 0.02;
    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    assert_eq!(text(&style, 10.0), "10.0500\n9.9800");
    style.text_format.tolerance_vertical = 1;

    // Symmetric (one line) is unaffected by DIMTOLJ.
    style.text_format.tolerance_limits = false;
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.tolerance_vertical = 0;
    assert_eq!(text(&style, 10.0), "10.0000 ±0.0500");
}

#[test]
pub(crate) fn dimlunit_scientific_and_engineering_formats() {
    let mut style = style();
    style.decimals = 2;
    style.zero_suppression = 0;

    // DIMLUNIT 1: scientific mantissa with DIMDEC digits and a signed,
    // zero-padded exponent.
    style.linear_unit_format = 1;
    assert_eq!(text(&style, 1234.5), "1.23E+03");
    assert_eq!(text(&style, 0.5), "5.00E-01");
    // DIMZIN decimal bits apply to the mantissa.
    style.zero_suppression = 8;
    assert_eq!(text(&style, 0.5), "5E-01");
    style.zero_suppression = 0;

    // DIMLUNIT 3: feet and decimal inches; the drawing value is inches.
    style.linear_unit_format = 3;
    assert_eq!(text(&style, 25.4), "2'-1.40\"");
    assert_eq!(text(&style, 14.5), "1'-2.50\"");
    // Zero feet suppressed by DIMZIN 0.
    assert_eq!(text(&style, 6.0), "6.00\"");
    style.zero_suppression = 1;
    assert_eq!(text(&style, 6.0), "0'-6.00\"");
    assert_eq!(text(&style, 24.0), "2'-0.00\"");
    // DIMZIN 2: include zero feet, suppress zero inches.
    style.zero_suppression = 2;
    assert_eq!(text(&style, 6.0), "0'-6.00\"");
    assert_eq!(text(&style, 24.0), "2'");
    // DIMZIN 3: suppress zero feet, include zero inches.
    style.zero_suppression = 3;
    assert_eq!(text(&style, 6.0), "6.00\"");
    assert_eq!(text(&style, 24.0), "2'-0.00\"");
    // Both zero feet and zero inches suppressed by DIMZIN 0 for a zero value.
    style.zero_suppression = 0;
    assert_eq!(text(&style, 0.0), "0");
}

#[test]
pub(crate) fn dimlunit_architectural_and_fractional_use_dimfrac_and_dimzin() {
    let mut style = style();
    style.decimals = 2; // denominator exponent: 2^2 = 4 (1/4")
    style.zero_suppression = 0;

    // DIMLUNIT 4: feet and fractional inches.
    style.linear_unit_format = 4;
    style.text_format.fraction_format = 0;
    assert_eq!(text(&style, 25.5), "2'-1 \\S1#2;\"");
    style.text_format.fraction_format = 1;
    assert_eq!(text(&style, 25.5), "2'-1 \\S1/2;\"");
    style.text_format.fraction_format = 2;
    assert_eq!(text(&style, 25.5), "2'-1 1/2\"");
    // A whole number of inches has no fraction.
    assert_eq!(text(&style, 24.0), "2'");
    // DIMZIN low bits control zero feet / zero inches.
    style.zero_suppression = 1;
    assert_eq!(text(&style, 24.0), "2'-0\"");
    assert_eq!(text(&style, 6.0), "0'-6\"");
    style.zero_suppression = 2;
    assert_eq!(text(&style, 24.0), "2'");
    assert_eq!(text(&style, 6.0), "0'-6\"");
    style.zero_suppression = 3;
    assert_eq!(text(&style, 6.0), "6\"");
    // A fraction with zero whole inches: the 0 inch is suppressed unless
    // zero inches are included.
    style.zero_suppression = 0;
    assert_eq!(text(&style, 0.5), "1/2\"");
    style.zero_suppression = 1;
    assert_eq!(text(&style, 0.5), "0'-0 1/2\"");
    style.zero_suppression = 0;

    // DIMLUNIT 5: fractional units without feet.
    style.linear_unit_format = 5;
    style.text_format.fraction_format = 0;
    assert_eq!(text(&style, 2.5), "2 \\S1#2;");
    style.text_format.fraction_format = 1;
    assert_eq!(text(&style, 2.5), "2 \\S1/2;");
    style.text_format.fraction_format = 2;
    assert_eq!(text(&style, 2.5), "2 1/2");
    assert_eq!(text(&style, 2.0), "2");
    // DIMTFAC scopes the stacked-fraction digits when it differs from 1.0.
    style.text_format.fraction_format = 1;
    style.text_format.text_fraction_scale = 0.5;
    assert_eq!(text(&style, 2.5), "2 {\\H0.5x;\\S1/2;}");
    style.text_format.text_fraction_scale = 1.0;
}

#[test]
pub(crate) fn dimaltu_renders_scientific_engineering_architectural_and_fractional() {
    let mut style = style();
    style.decimals = 4;
    style.zero_suppression = 0;
    style.text_format.display_alternate_units = true;
    style.text_format.alt_multiplier = 1.0;
    style.text_format.alt_decimals = 2;
    style.text_format.alt_zero_suppression = 0;
    style.text_format.alt_post = String::new();

    // DIMALTU 1 scientific.
    style.text_format.alt_unit_format = 1;
    assert_eq!(text(&style, 10.5), "10.5000\n[1.05E+01]");

    // DIMALTU 3 engineering.
    style.text_format.alt_unit_format = 3;
    assert_eq!(text(&style, 10.5), "10.5000\n[10.50\"]");

    // DIMALTU 4/5 stacked horizontal fractions (DIMFRAC does not apply).
    style.text_format.fraction_format = 2;
    style.text_format.alt_unit_format = 4;
    assert_eq!(text(&style, 10.5), "10.5000\n[10 \\S1#2;\"]");
    style.text_format.alt_unit_format = 5;
    assert_eq!(text(&style, 10.5), "10.5000\n[10 \\S1#2;]");

    // DIMALTU 6/7 non-stacked fractions.
    style.text_format.alt_unit_format = 6;
    assert_eq!(text(&style, 10.5), "10.5000\n[10 1/2\"]");
    style.text_format.alt_unit_format = 7;
    assert_eq!(text(&style, 10.5), "10.5000\n[10 1/2]");

    // DIMALTZ low bits apply to the feet/inch alternate formats.
    style.text_format.alt_unit_format = 3;
    style.text_format.alt_zero_suppression = 1;
    assert_eq!(text(&style, 10.5), "10.5000\n[0'-10.50\"]");

    // DIMALTU 8 (Windows desktop) renders decimal and reports a degradation.
    style.text_format.alt_unit_format = 8;
    style.text_format.alt_zero_suppression = 0;
    style.text_format.alt_decimals = 3;
    assert_eq!(text(&style, 10.5), "10.5000\n[10.500]");
    assert!(style
        .alternate_unit_degradation()
        .expect("DIMALTU 8 degrades")
        .contains("DIMALTU 8"));
    style.text_format.alt_unit_format = 2;
    style.text_format.alt_decimals = 3;
    assert!(style.alternate_unit_degradation().is_none());
}

#[test]
pub(crate) fn angular_tolerance_and_limit_text_use_the_angular_format() {
    let mut style = style();
    style.decimals = 2;
    style.zero_suppression = 0;
    style.text_format.angular_unit_format = 0;
    style.text_format.angular_decimals = 2;
    style.text_format.angular_zero_suppression = 0;
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_decimals = 2;
    style.text_format.tolerance_zero_suppression = 0;

    // Symmetric angular tolerance: decimal degrees with the degree sign.
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.50° ±0.05°"
    );

    // Deviation angular tolerance.
    style.text_format.tolerance_lower = 0.02;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45.50° +0.05°\n-0.02°"
    );
    // DIMTOLJ 0 moves the lower deviation onto the nominal's row.
    style.text_format.tolerance_vertical = 0;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "+0.05°\n45.50° -0.02°"
    );
    style.text_format.tolerance_vertical = 1;

    // Angular limits: maximum over minimum at the measurement precision.
    style.text_format.tolerance_generate = false;
    style.text_format.tolerance_limits = true;
    style.text_format.tolerance_upper = 0.5;
    style.text_format.tolerance_lower = 0.25;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.0, &style),
        "45.50°\n44.75°"
    );

    // Degrees/minutes/seconds primary with DMS tolerance values
    // (DIMTDEC fractional seconds): no degree suffix is appended by the caller.
    style.text_format.angular_unit_format = 1;
    style.text_format.angular_decimals = 0;
    style.text_format.tolerance_limits = false;
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    style.text_format.tolerance_vertical = 1;
    style.text_format.tolerance_decimals = 2;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0\" ±0°3'0.00\""
    );

    // DIMALT is not applied to angular dimensions.
    style.text_format.display_alternate_units = true;
    style.text_format.alt_multiplier = 1.0;
    style.text_format.alt_decimals = 2;
    style.text_format.alt_zero_suppression = 0;
    style.text_format.tolerance_upper = 0.05;
    style.text_format.tolerance_lower = 0.05;
    assert_eq!(
        resolve_measurement_text(None, "", "\u{00B0}", 45.5, &style),
        "45°30'0\" ±0°3'0.00\""
    );
    style.text_format.display_alternate_units = false;
}
