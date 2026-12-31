//! Typed-argument forms of `SPLINEDIT` (Round 58).
//!
//! `SPLINEDIT` was a Wave 4 named refusal (`splinedit.unsupported: this build
//! has no NURBS edit surface`). It is now a typed argument command over the one
//! selected model-space `SPLINE`:
//!
//! * `SPLINEDIT MOVE <index> <x> <y> [<z>]` — move control point `<index>`;
//! * `SPLINEDIT ADD <index> [<x> <y> [<z>]]` — insert a control point by exact
//!   knot insertion (with coordinates, place the inserted point there);
//! * `SPLINEDIT DELETE <index>` — delete control point `<index>`;
//! * `SPLINEDIT CLOSE` / `SPLINEDIT OPEN` — close or open the spline;
//! * `SPLINEDIT REVERSE` — reverse the control frame and knot vector;
//! * `SPLINEDIT WEIGHT <index> <w>` — set one control-point weight;
//! * `SPLINEDIT ELEVATE [<new_degree>]` — exact degree elevation of a clamped
//!   spline; the optional target degree is an integer in `2..=8` and a bare
//!   `ELEVATE` raises the current degree by one (the host owns the
//!   `splinedit.degree` / `splinedit.max_degree` / `splinedit.not_clamped` /
//!   `splinedit.point_budget` refusals);
//! * `SPLINEDIT FIT …` — admitted only to answer with the stable
//!   `splinedit.unsupported` reason (fit-data edits are not implemented).
//!
//! This module owns the **syntax** only; `cad-app::app_splinedit` owns the
//! selection/space rules, the NURBS algebra and every named refusal. A bare
//! `SPLINEDIT` never reaches the parser (the command layer keeps the named
//! `splinedit.argument` refusal); a malformed tail is refused before IPC with
//! [`invalid_splinedit_argument_reason`] and changes nothing.
//!
//! Index tokens are plain decimal integers (`0`, `12`); coordinates and the
//! weight are plain signed decimals (the same narrow shape every typed command
//! uses). The host validates the index range, point finiteness and the positive
//! weight.

use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, SplineEditCommand, SPLINE_ELEVATE_MAX_DEGREE,
    SPLINE_ELEVATE_MIN_DEGREE,
};
use cad_domain::Point3;

use super::diagnostics::cad_error_text;
use super::CadSession;

/// The typed spline-edit selector.
pub const SPLINEDIT_SELECTOR: &str = "SPLINEDIT";

fn parse_index(token: &str) -> Option<usize> {
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    token.parse().ok()
}

fn parse_point(tokens: &[&str]) -> Option<Point3> {
    if tokens.len() != 2 && tokens.len() != 3 {
        return None;
    }
    let x = super::commands::parse_signed_decimal(tokens[0])?;
    let y = super::commands::parse_signed_decimal(tokens[1])?;
    let z = match tokens.get(2) {
        Some(token) => super::commands::parse_signed_decimal(token)?,
        None => 0.0,
    };
    Some(Point3 { x, y, z })
}

/// Parse one typed `SPLINEDIT` argument into its payload option.
///
/// Returns `None` for an argument outside the typed grammar (wrong arity,
/// non-numeric index/coordinate, unknown keyword); the caller answers
/// [`invalid_splinedit_argument_reason`]. `ELEVATE` parses into the
/// [`SplineEditCommand::Elevate`] arm (the grammar itself bounds the target
/// degree to `SPLINE_ELEVATE_MIN_DEGREE..=SPLINE_ELEVATE_MAX_DEGREE`; whether
/// the target exceeds the selected spline's current degree is the host's call),
/// while `FIT` parses into [`SplineEditCommand::Unsupported`] so the host can
/// name the unimplemented option (`splinedit.unsupported: ...`).
pub fn parse_splinedit_argument(argument: &str) -> Option<SplineEditCommand> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let head = tokens.first()?.to_ascii_uppercase();
    let args = &tokens[1..];
    match head.as_str() {
        "MOVE" if args.len() == 3 || args.len() == 4 => Some(SplineEditCommand::Move {
            index: parse_index(args[0])?,
            point: parse_point(&args[1..])?,
        }),
        "ADD" if args.len() == 1 => Some(SplineEditCommand::Add {
            index: parse_index(args[0])?,
            point: None,
        }),
        "ADD" if args.len() == 3 || args.len() == 4 => Some(SplineEditCommand::Add {
            index: parse_index(args[0])?,
            point: Some(parse_point(&args[1..])?),
        }),
        "DELETE" if args.len() == 1 => Some(SplineEditCommand::Delete {
            index: parse_index(args[0])?,
        }),
        "CLOSE" if args.is_empty() => Some(SplineEditCommand::Close),
        "OPEN" if args.is_empty() => Some(SplineEditCommand::Open),
        "REVERSE" if args.is_empty() => Some(SplineEditCommand::Reverse),
        "WEIGHT" if args.len() == 2 => Some(SplineEditCommand::Weight {
            index: parse_index(args[0])?,
            weight: super::commands::parse_signed_decimal(args[1])?,
        }),
        "ELEVATE" if args.is_empty() => Some(SplineEditCommand::Elevate { degree: None }),
        "ELEVATE" if args.len() == 1 => {
            let target = parse_index(args[0]).and_then(|index| u32::try_from(index).ok())?;
            (SPLINE_ELEVATE_MIN_DEGREE..=SPLINE_ELEVATE_MAX_DEGREE)
                .contains(&target)
                .then_some(SplineEditCommand::Elevate {
                    degree: Some(target),
                })
        }
        "FIT" => Some(SplineEditCommand::Unsupported { option: "FIT" }),
        _ => None,
    }
}

/// The stable refusal for a `SPLINEDIT` argument outside the typed grammar.
pub fn invalid_splinedit_argument_reason(text: &str) -> String {
    format!(
        "splinedit.argument: `{}` is not a typed SPLINEDIT line; the forms are \
         `SPLINEDIT MOVE <index> <x> <y> [<z>]`, `SPLINEDIT ADD <index> [<x> <y> [<z>]]`, \
         `SPLINEDIT DELETE <index>`, `SPLINEDIT CLOSE`, `SPLINEDIT OPEN`, `SPLINEDIT REVERSE`, \
         `SPLINEDIT WEIGHT <index> <w>`, `SPLINEDIT ELEVATE [<new_degree>]` and \
         `SPLINEDIT FIT …`. The interactive prompts are not available; nothing was written",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `SPLINEDIT <option>` line on the current selection.
    ///
    /// A malformed line is refused before IPC; a valid option dispatches the
    /// typed payload to `cad-app`, which owns the selection rules, the NURBS
    /// edit and every semantic refusal. Only a successful dispatch records the
    /// selector and clears the session error.
    pub(super) fn splinedit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(input) = parse_splinedit_argument(argument) else {
            return self.refuse_argument(invalid_splinedit_argument_reason(text));
        };
        self.core.record_command(SPLINEDIT_SELECTOR);
        match self.core.command(
            CommandId::Extended(ExtendedCommandId::SplineEdit),
            CommandPayload::SplineEdit(input),
        ) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let message = cad_error_text(&error);
                *self.error.borrow_mut() = Some(message.clone());
                Err(message)
            }
        }
    }
}
