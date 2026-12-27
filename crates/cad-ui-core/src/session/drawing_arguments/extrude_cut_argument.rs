//! `EXTRUDECUT [<depth> | SYMMETRIC <total>]`: the optional blind depth or
//! centred blind total width for the selected closed planar profile and target
//! solid body.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{
    parse_extrudecut_depth_argument, parse_extrudecut_symmetric_argument, EXTRUDECUT_SELECTOR,
    EXTRUDECUT_SYMMETRIC_TOKEN,
};

/// Parse one typed `EXTRUDECUT` argument into its dispatch payload.
///
/// The leading `SYMMETRIC` keyword (case-insensitive) selects the centred
/// total-width payload; every other argument goes through the plain blind
/// depth grammar unchanged.
pub(crate) fn parse_extrudecut_argument(argument: &str) -> Result<CommandPayload, String> {
    let symmetric = argument
        .split_whitespace()
        .next()
        .is_some_and(|token| token.eq_ignore_ascii_case(EXTRUDECUT_SYMMETRIC_TOKEN));
    if symmetric {
        return parse_extrudecut_symmetric_argument(argument)
            .map(CommandPayload::ExtrudeCutSymmetric);
    }
    parse_extrudecut_depth_argument(argument).map(CommandPayload::ExtrudeCutDepth)
}

impl super::super::CadSession {
    /// Parse one typed `EXTRUDECUT [<depth> | SYMMETRIC <total>]` line and
    /// dispatch the existing `ExtrudeCut` command with the blind depth or
    /// centred total-width payload. The selection, profile plane and
    /// target-body side stay host decisions; an argument outside the grammar is
    /// refused before IPC and changes nothing.
    pub(crate) fn extrudecut_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let payload = match parse_extrudecut_argument(argument) {
            Ok(payload) => payload,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            EXTRUDECUT_SELECTOR,
            CommandId::Extended(ExtendedCommandId::ExtrudeCut),
            payload,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symmetric_total(payload: CommandPayload) -> Option<f64> {
        match payload {
            CommandPayload::ExtrudeCutSymmetric(total) => Some(total),
            _ => None,
        }
    }

    fn blind_depth(payload: CommandPayload) -> Option<f64> {
        match payload {
            CommandPayload::ExtrudeCutDepth(depth) => Some(depth),
            _ => None,
        }
    }

    #[test]
    fn the_leading_symmetric_keyword_dispatches_the_symmetric_payload() {
        for (argument, expected) in [
            ("SYMMETRIC 10", 10.0),
            ("symmetric 2.5", 2.5),
            ("  Symmetric +0.5 ", 0.5),
            ("SYMMETRIC 1000000", 1_000_000.0),
        ] {
            let payload = parse_extrudecut_argument(argument)
                .unwrap_or_else(|error| panic!("`{argument}` must parse: {error}"));
            assert_eq!(
                symmetric_total(payload),
                Some(expected),
                "`{argument}` must dispatch ExtrudeCutSymmetric"
            );
        }
    }

    #[test]
    fn plain_depths_still_dispatch_the_blind_depth_payload() {
        for (argument, expected) in [("5", 5.0), ("2.5", 2.5), ("+0.5", 0.5)] {
            let payload = parse_extrudecut_argument(argument)
                .unwrap_or_else(|error| panic!("`{argument}` must parse: {error}"));
            assert_eq!(
                blind_depth(payload),
                Some(expected),
                "`{argument}` must dispatch ExtrudeCutDepth"
            );
        }
    }

    #[test]
    fn malformed_symmetric_arguments_keep_the_stable_refusal() {
        for argument in [
            "SYMMETRIC",
            "SYMMETRIC 0",
            "SYMMETRIC -1",
            "SYMMETRIC NaN",
            "SYMMETRIC inf",
            "SYMMETRIC abc",
            "SYMMETRIC 5 6",
            "SYMMETRIC 1000000.1",
            "MIDPLANE 5",
        ] {
            let error = parse_extrudecut_argument(argument)
                .err()
                .unwrap_or_else(|| panic!("`{argument}` must be refused"));
            assert!(
                error.starts_with("extrudecut.depth_invalid:"),
                "`{argument}` gave {error}"
            );
        }
    }
}
