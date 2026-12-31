//! Typed-argument forms of `DIMARC` and `DIMJOGGED`.
//!
//! * `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>` carries the
//!   circular arc directly; a bare `DIMARC` stays the selection form (one
//!   selected `ARC` entity).
//! * `DIMJOGGED <center_x> <center_y> <jog_x> <jog_y> [<angle_deg>]` is the
//!   selection form (one selected `CIRCLE`/`ARC`); the explicit form
//!   `DIMJOGGED <def_x> <def_y> <chord_x> <chord_y> <jog_x> <jog_y> <center_x>
//!   <center_y> [<angle_deg>]` carries every upstream point. The angle defaults
//!   to 45 degrees.
//!
//! The parser is syntax only (five / 4-5-8-9 plain signed decimals); the
//! application owns radius/sweep/degeneracy/selection refusals. An argument
//! outside the grammar is refused before IPC with
//! [`invalid_dimarc_argument_reason`] / [`invalid_dimjogged_argument_reason`]
//! and changes nothing.

use cad_app::{CommandId, CommandPayload, DimArcCommand, DimJoggedCommand, ExtendedCommandId};
use cad_domain::Point3;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// The arc-length dimension selector.
pub const DIMARC_SELECTOR: &str = "DIMARC";
/// The jogged large-radius dimension selector.
pub const DIMJOGGED_SELECTOR: &str = "DIMJOGGED";

/// Parse one whitespace-separated list of plain signed decimals.
fn parse_decimals(argument: &str) -> Option<Vec<f64>> {
    let mut values = Vec::new();
    for token in argument.split_whitespace() {
        values.push(super::commands::parse_signed_decimal(token)?);
    }
    Some(values)
}

/// Parse `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`.
pub fn parse_dimarc_argument(argument: &str) -> Option<DimArcCommand> {
    let values = parse_decimals(argument)?;
    if values.len() != 5 {
        return None;
    }
    Some(DimArcCommand {
        center: Point3 {
            x: values[0],
            y: values[1],
            z: 0.0,
        },
        radius: values[2],
        start_angle: values[3].to_radians(),
        end_angle: values[4].to_radians(),
    })
}

/// Parse the selection (`4`/`5` numbers) and explicit (`8`/`9` numbers)
/// `DIMJOGGED` forms. The angle is degrees and defaults to 45.
pub fn parse_dimjogged_argument(argument: &str) -> Option<DimJoggedCommand> {
    let values = parse_decimals(argument)?;
    let default_angle = 45.0_f64.to_radians();
    let point = |x: f64, y: f64| Point3 { x, y, z: 0.0 };
    match values.len() {
        4 | 5 => Some(DimJoggedCommand {
            definition: None,
            chord: None,
            override_center: point(values[0], values[1]),
            jog_point: point(values[2], values[3]),
            jog_angle: values.get(4).map_or(default_angle, |deg| deg.to_radians()),
        }),
        8 | 9 => Some(DimJoggedCommand {
            definition: Some(point(values[0], values[1])),
            chord: Some(point(values[2], values[3])),
            jog_point: point(values[4], values[5]),
            override_center: point(values[6], values[7]),
            jog_angle: values.get(8).map_or(default_angle, |deg| deg.to_radians()),
        }),
        _ => None,
    }
}

/// The stable refusal for a `DIMARC` argument outside the grammar.
pub fn invalid_dimarc_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (DIMARC needs five plain decimals: \
         `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`, or no argument to \
         dimension the one selected ARC; nothing was changed)",
        text.trim()
    )
}

/// The stable refusal for a `DIMJOGGED` argument outside the grammar.
pub fn invalid_dimjogged_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (DIMJOGGED needs `DIMJOGGED <center_x> <center_y> <jog_x> \
         <jog_y> [<angle_deg>]` with one selected CIRCLE/ARC, or `DIMJOGGED <def_x> <def_y> \
         <chord_x> <chord_y> <jog_x> <jog_y> <center_x> <center_y> [<angle_deg>]`; nothing was \
         changed)",
        text.trim()
    )
}

impl CadSession {
    /// Dispatch one typed `DIMARC` / `DIMJOGGED` line to its command payload.
    pub(super) fn dim_arc_jog_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let (id, payload) = if selector == DIMARC_SELECTOR {
            let Some(input) = parse_dimarc_argument(argument) else {
                return self.refuse_argument(invalid_dimarc_argument_reason(text));
            };
            (
                ExtendedCommandId::DimArc,
                CommandPayload::DimArc(Box::new(input)),
            )
        } else {
            let Some(input) = parse_dimjogged_argument(argument) else {
                return self.refuse_argument(invalid_dimjogged_argument_reason(text));
            };
            (
                ExtendedCommandId::DimJogged,
                CommandPayload::DimJogged(Box::new(input)),
            )
        };
        self.core.record_command(selector);
        match self.core.command(CommandId::Extended(id), payload) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }
}
