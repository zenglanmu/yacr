//! The typed `EXTRUDECUT [<depth>]` grammar.
//!
//! A bare `EXTRUDECUT` keeps the host's through-all cut (no payload). One plain
//! decimal token selects a blind cut from the profile plane at that finite,
//! positive depth, bounded by the solid seam's `MAX_EXTRUDE_DISTANCE`.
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
    let token = tokens[0];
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
