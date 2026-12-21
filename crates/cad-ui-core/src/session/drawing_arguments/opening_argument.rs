//! `OPENING <offset> <width> <height> <sill>`: one leaf-less rectangular hosted
//! opening cut into the selected wall.
//!
//! The syntax is the `WINDOW` shape because an opening has a sill (it starts
//! above the wall base). Shaped/arched/elliptical/custom profiles and
//! freestanding or anchored openings are not modelled: any extra token (for
//! example a profile keyword) is refused here by marker rather than silently
//! reinterpreted as a rectangle.

use cad_app::{ArchCommand, CommandId, CommandPayload, HostedOpeningInput};

/// Parse the four signed decimals of the hosted opening; range and host checks
/// stay with the host (`opening.width`/`opening.height`/`opening.sill`/
/// `opening.offset`/`opening.host`).
pub(crate) fn parse_opening_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!(
            "opening.payload: OPENING takes <offset> <width> <height> <sill> (rectangular hosted \
             openings only; shaped, freestanding and anchored openings are not modelled); got {text}"
        ));
    }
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
    Ok(CommandPayload::Architecture(ArchCommand::Opening(
        HostedOpeningInput {
            offset: values[0],
            width: values[1],
            height: values[2],
            sill: values[3],
        },
    )))
}

impl super::super::CadSession {
    /// `OPENING <offset> <width> <height> <sill>`: dispatch the typed opening.
    pub(crate) fn opening_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_opening_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("OPENING", CommandId::Opening, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
