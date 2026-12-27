//! The typed `EXTRUDECUT [<depth> | SYMMETRIC <total>]` grammar.
//!
//! A bare `EXTRUDECUT` keeps the host's through-all cut (no payload). One plain
//! decimal token selects a blind cut from the profile plane at that finite,
//! positive depth, bounded by the solid seam's `MAX_EXTRUDE_DISTANCE`.
//! `EXTRUDECUT SYMMETRIC <total>` (the keyword is case-insensitive) selects a
//! blind cut centred about the profile plane whose total width is that finite,
//! positive value.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection split, profile plane, target-body side, kernel calls,
//! transaction and the applied-history row stay command-level concerns in
//! `cad-app`; an argument outside the grammar is refused before IPC with the
//! stable `extrudecut.depth_invalid` code and changes nothing.

use super::parse_signed_decimal;

/// The `EXTRUDECUT` selector (shared with the bare through-all command).
pub const EXTRUDECUT_SELECTOR: &str = "EXTRUDECUT";
/// Largest accepted blind depth, matching the solid seam's extrude bound.
pub const EXTRUDECUT_MAX_DEPTH: f64 = 1_000_000.0;
/// The case-insensitive keyword selecting the centred blind-cut form.
pub const EXTRUDECUT_SYMMETRIC_TOKEN: &str = "SYMMETRIC";

/// Parse one finite positive decimal token inside the seam bound.
fn parse_depth_token(token: &str) -> Result<f64, String> {
    let Some(value) = parse_signed_decimal(token) else {
        return Err(format!(
            "extrudecut.depth_invalid: the depth must be a finite positive number, got `{token}`"
        ));
    };
    if !(value.is_finite() && value > 0.0 && value <= EXTRUDECUT_MAX_DEPTH) {
        return Err(format!(
            "extrudecut.depth_invalid: the depth must be finite, positive and at most \
             {EXTRUDECUT_MAX_DEPTH}, got {value}"
        ));
    }
    Ok(value)
}

/// Parse one `EXTRUDECUT` depth argument.
///
/// Exactly one plain decimal token is accepted. Zero, negative, non-finite and
/// oversized values, non-numbers, and a second token are the stable
/// `extrudecut.depth_invalid` refusal.
pub fn parse_extrudecut_depth_argument(argument: &str) -> Result<f64, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() != 1 {
        return Err(format!(
            "extrudecut.depth_invalid: EXTRUDECUT takes at most one positive depth value; got \
             `{}`",
            argument.trim()
        ));
    }
    parse_depth_token(tokens[0])
}

/// Parse one `EXTRUDECUT SYMMETRIC <total>` argument.
///
/// The keyword `SYMMETRIC` is case-insensitive and must be followed by exactly
/// one plain decimal token for the total width, finite, strictly positive and
/// at most `EXTRUDECUT_MAX_DEPTH`. Anything else is refused with the stable
/// `extrudecut.depth_invalid` code naming the symmetric total-width contract.
pub fn parse_extrudecut_symmetric_argument(argument: &str) -> Result<f64, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    if tokens.len() != 2 || !tokens[0].eq_ignore_ascii_case(EXTRUDECUT_SYMMETRIC_TOKEN) {
        return Err(format!(
            "extrudecut.depth_invalid: EXTRUDECUT SYMMETRIC takes exactly one positive total \
             width value (SYMMETRIC <total>); got `{}`",
            argument.trim()
        ));
    }
    let token = tokens[1];
    let Some(value) = parse_signed_decimal(token) else {
        return Err(format!(
            "extrudecut.depth_invalid: the symmetric total width must be a finite positive \
             number, got `{token}`"
        ));
    };
    if !(value.is_finite() && value > 0.0 && value <= EXTRUDECUT_MAX_DEPTH) {
        return Err(format!(
            "extrudecut.depth_invalid: the symmetric total width must be finite, positive and \
             at most {EXTRUDECUT_MAX_DEPTH}, got {value}"
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::super::ARGUMENT_SELECTORS;
    use super::*;

    #[test]
    fn extrudecut_is_the_admitted_argument_selector() {
        assert!(ARGUMENT_SELECTORS.contains(&EXTRUDECUT_SELECTOR));
    }

    #[test]
    fn one_positive_depth_is_accepted() {
        assert_eq!(parse_extrudecut_depth_argument("5"), Ok(5.0));
        assert_eq!(parse_extrudecut_depth_argument(" 2.5 "), Ok(2.5));
        assert_eq!(parse_extrudecut_depth_argument("+0.5"), Ok(0.5));
        assert_eq!(
            parse_extrudecut_depth_argument("1000000"),
            Ok(EXTRUDECUT_MAX_DEPTH)
        );
    }

    #[test]
    fn symmetric_total_width_is_accepted_case_insensitively() {
        assert_eq!(
            parse_extrudecut_symmetric_argument("SYMMETRIC 10"),
            Ok(10.0)
        );
        assert_eq!(
            parse_extrudecut_symmetric_argument("symmetric 2.5"),
            Ok(2.5)
        );
        assert_eq!(
            parse_extrudecut_symmetric_argument("  Symmetric +0.5 "),
            Ok(0.5)
        );
        assert_eq!(
            parse_extrudecut_symmetric_argument("SYMMETRIC 1000000"),
            Ok(EXTRUDECUT_MAX_DEPTH)
        );
    }

    #[test]
    fn malformed_symmetric_forms_are_refused() {
        for argument in [
            "SYMMETRIC",
            "SYMMETRIC 5 6",
            "SYMMETRIC 0",
            "SYMMETRIC -1",
            "SYMMETRIC NaN",
            "SYMMETRIC inf",
            "SYMMETRIC abc",
            "SYMMETRIC 1000000.1",
            "MIDPLANE 5",
            "SYMMETRIC 1e3",
            "",
        ] {
            let error = parse_extrudecut_symmetric_argument(argument)
                .expect_err(&format!("`{argument}` must be refused"));
            assert!(
                error.starts_with("extrudecut.depth_invalid:"),
                "`{argument}` gave {error}"
            );
            assert!(
                error.contains("symmetric") || error.contains("SYMMETRIC"),
                "`{argument}` must name the symmetric total-width contract: {error}"
            );
        }
    }

    #[test]
    fn the_symmetric_keyword_does_not_change_the_plain_depth_grammar() {
        let error = parse_extrudecut_depth_argument("SYMMETRIC 5")
            .expect_err("the plain depth grammar still takes exactly one token");
        assert!(error.starts_with("extrudecut.depth_invalid:"), "{error}");
        let error = parse_extrudecut_symmetric_argument("5")
            .expect_err("the symmetric grammar requires the SYMMETRIC keyword");
        assert!(error.starts_with("extrudecut.depth_invalid:"), "{error}");
    }

    #[test]
    fn zero_negative_non_finite_and_malformed_depths_are_refused() {
        for argument in [
            "0",
            "-1",
            "NaN",
            "inf",
            "-inf",
            "abc",
            "5 6",
            "5,6",
            "1000000.1",
            "1e3",
            "",
        ] {
            let error = parse_extrudecut_depth_argument(argument)
                .expect_err(&format!("`{argument}` must be refused"));
            assert!(
                error.starts_with("extrudecut.depth_invalid:"),
                "`{argument}` gave {error}"
            );
        }
    }
}
