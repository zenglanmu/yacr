//! Dimension text-format composition: DIMTOL/DIMLIM tolerances and limits,
//! DIMALT alternate units, DIMPOST prefix/suffix, DIMRND, DIMZIN bits and the
//! DIMAUNIT/DIMADEC/DIMAZIN angular format (`.ymodel` minor 123).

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

    // DIMALT off: a non-decimal DIMALTU changes nothing.
    style.text_format.alt_unit_format = 4;
    assert!(style.alternate_unit_degradation().is_none());
    style.text_format.display_alternate_units = true;
    assert!(style
        .alternate_unit_degradation()
        .expect("DIMALTU 4 degrades")
        .contains("DIMALTU 4"));
    style.text_format.alt_unit_format = 2;
    assert!(style.alternate_unit_degradation().is_none());
}
