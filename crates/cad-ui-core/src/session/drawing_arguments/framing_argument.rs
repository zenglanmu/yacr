//! Typed structural-framing command lines.
//!
//! * `BEAM|BRACE <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]` — one
//!   straight rectangular member between two world points; the optional name is
//!   the whole remainder (spaces preserved).
//! * `COLUMN <height> [name]` — the selected closed profile extruded up by
//!   `height`; a bare `COLUMN` uses the command's declared default.

use cad_app::{ArchCommand, ColumnInput, CommandId, CommandPayload, MemberInput};
use cad_domain::Point3;

impl super::super::CadSession {
    /// `BEAM`/`BRACE`: eight numeric values then an optional name.
    pub(crate) fn member_argument(
        &self,
        argument: &str,
        text: &str,
        brace: bool,
    ) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let selector = if brace { "BRACE" } else { "BEAM" };
        if parts.len() < 8 {
            return self.refuse_argument(format!(
                "{}.payload: {selector} takes <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> \
                 [name]; got {text}",
                selector.to_ascii_lowercase()
            ));
        }
        let mut values = [0.0f64; 8];
        for (index, value) in values.iter_mut().enumerate() {
            *value = parts[index].parse::<f64>().map_err(|_| {
                format!(
                    "{}.payload: value {} is not a number: {}",
                    selector.to_ascii_lowercase(),
                    index + 1,
                    parts[index]
                )
            })?;
        }
        let name = (parts.len() > 8).then(|| parts[8..].join(" "));
        let input = MemberInput {
            start: Point3 {
                x: values[0],
                y: values[1],
                z: values[2],
            },
            end: Point3 {
                x: values[3],
                y: values[4],
                z: values[5],
            },
            width: values[6],
            height: values[7],
            name,
        };
        self.dispatch_typed_argument(
            selector,
            if brace {
                CommandId::Brace
            } else {
                CommandId::Beam
            },
            CommandPayload::Architecture(if brace {
                ArchCommand::Brace(input)
            } else {
                ArchCommand::Beam(input)
            }),
        )
    }

    /// `COLUMN [height] [name]`: the height is the first token when present.
    pub(crate) fn column_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let trimmed = argument.trim();
        let (height, name) = if trimmed.is_empty() {
            (None, None)
        } else {
            let mut parts = trimmed.splitn(2, char::is_whitespace);
            let first = parts.next().unwrap_or("");
            let height = first.parse::<f64>().map_err(|_| {
                format!("column.payload: the height is not a number: {first} in {text}")
            })?;
            let rest = parts.next().unwrap_or("").trim();
            (Some(height), (!rest.is_empty()).then(|| rest.to_string()))
        };
        let payload = match height {
            Some(height) => {
                CommandPayload::Architecture(ArchCommand::Column(ColumnInput { height, name }))
            }
            None => CommandPayload::None,
        };
        self.dispatch_typed_argument("COLUMN", CommandId::Column, payload)
    }
}
