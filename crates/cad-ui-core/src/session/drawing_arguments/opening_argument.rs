//! `OPENING`: one leaf-less rectangular hosted opening.
//!
//! Syntax:
//! * `OPENING <offset> <width> <height> <sill>` — wall host;
//! * `OPENING FLOOR <x> <y> <width> <depth>` — floor slab host;
//! * `OPENING ROOF <x> <y> <width> <depth>` — roof slab host.
//!
//! The host owns every semantic refusal (host category, bounds, negative sizes,
//! modeler capability, busy boolean): this parser is only the shape gate. Any
//! extra token (for example a profile keyword) is refused here by marker rather
//! than silently reinterpreted as a rectangle.

use cad_app::{ArchCommand, CommandId, CommandPayload, HostedOpeningInput, SlabOpeningInput};

fn four_decimals(parts: [&str; 4]) -> Result<[f64; 4], String> {
    let mut values = [0.0f64; 4];
    for (index, value) in values.iter_mut().enumerate() {
        *value = parts[index].parse::<f64>().map_err(|_| {
            format!(
                "opening.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    Ok(values)
}

/// Parse the wall-form decimals or the explicit `FLOOR`/`ROOF` host form;
/// range, host and payload-kind checks stay with the host (`opening.*`).
pub(crate) fn parse_opening_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if let Some(host) = parts.first().copied().filter(|token| {
        token.eq_ignore_ascii_case("FLOOR") || token.eq_ignore_ascii_case("ROOF")
    }) {
        let values: [&str; 4] = parts
            .get(1..)
            .and_then(|rest| <[&str; 4]>::try_from(rest).ok())
            .ok_or_else(|| {
                format!(
                    "opening.payload: OPENING {host} takes <x> <y> <width> <depth> (rectangular \
                     slab-hosted openings only; shaped and freestanding openings are not \
                     modelled); got {text}"
                )
            })?;
        let [center_x, center_y, width, depth] = four_decimals(values)?;
        let input = SlabOpeningInput {
            center_x,
            center_y,
            width,
            depth,
        };
        let payload = if host.eq_ignore_ascii_case("FLOOR") {
            ArchCommand::FloorOpening(input)
        } else {
            ArchCommand::RoofOpening(input)
        };
        return Ok(CommandPayload::Architecture(payload));
    }
    let values: [&str; 4] = <[&str; 4]>::try_from(parts.as_slice()).map_err(|_| {
            format!(
                "opening.payload: OPENING takes <offset> <width> <height> <sill> (wall host), \
                 OPENING FLOOR <x> <y> <width> <depth> (floor host) or OPENING ROOF <x> <y> \
                 <width> <depth> (roof host); rectangular hosted openings only, shaped, \
                 freestanding and anchored openings are not modelled; got {text}"
            )
        })?;
    let [offset, width, height, sill] = four_decimals(values)?;
    Ok(CommandPayload::Architecture(ArchCommand::Opening(
        HostedOpeningInput {
            offset,
            width,
            height,
            sill,
        },
    )))
}

impl super::super::CadSession {
    /// `OPENING ...`: dispatch the typed opening.
    pub(crate) fn opening_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_opening_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("OPENING", CommandId::Opening, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
