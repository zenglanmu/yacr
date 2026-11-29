#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dimdsep_replaces_the_decimal_separator() {
    let mut style = style();
    style.decimals = 2;
    style.decimal_separator = 44; // ','
    assert_eq!(
        resolve_measurement_text(None, "", "", 42.0, &style),
        "42,00"
    );
}
#[test]
pub(crate) fn dimzin_bit_two_suppresses_the_leading_zero() {
    let mut style = style();
    style.decimals = 4;
    style.zero_suppression = 4;
    assert_eq!(
        resolve_measurement_text(None, "", "", 0.5, &style),
        ".5000",
        "DIMZIN bit 2 drops the leading zero"
    );
}
#[test]
pub(crate) fn dimlunit_other_than_decimal_is_a_declared_degradation() {
    // ADR 0017 F.4: a non-decimal unit format must be declared unimplemented,
    // not silently rendered as decimal.
    let mut style = style();
    style.decimals = 2;
    assert!(style.measurement_unit_degradation().is_none());
    for code in [1_i16, 3, 4, 5] {
        style.linear_unit_format = code;
        let reason = style
            .measurement_unit_degradation()
            .unwrap_or_else(|| panic!("DIMLUNIT {code} must be declared unimplemented"));
        assert!(
            reason.contains("not implemented") && reason.contains(&code.to_string()),
            "the declaration must name the format: {reason}"
        );
        // The render is the declared decimal fallback, not a silent success.
        assert_eq!(
            resolve_measurement_text(None, "", "", 42.0, &style),
            "42.00"
        );
    }
    style.linear_unit_format = 2;
    assert!(style.measurement_unit_degradation().is_none());
}
