//! `GRIDLINE <x1> <y1> <x2> <y2> [name]`.
//!
//! `GRID` itself is the display-grid toggle, so the architecture datum uses the
//! stable `GRIDLINE` selector instead of shadowing it.

use cad_app::{CommandId, CommandPayload, GridInput};
use cad_domain::Point3;

impl super::super::CadSession {
    pub(crate) fn gridline_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() < 4 {
            return self.refuse_argument(format!(
                "grid.payload: GRIDLINE takes <x1> <y1> <x2> <y2> [name]; got {text}"
            ));
        }
        let mut values = [0.0f64; 4];
        for (index, value) in values.iter_mut().enumerate() {
            *value = parts[index].parse::<f64>().map_err(|_| {
                format!(
                    "grid.payload: value {} is not a number: {}",
                    index + 1,
                    parts[index]
                )
            })?;
        }
        let name = (parts.len() > 4).then(|| parts[4..].join(" "));
        let input = GridInput {
            start: Point3 {
                x: values[0],
                y: values[1],
                z: 0.0,
            },
            end: Point3 {
                x: values[2],
                y: values[3],
                z: 0.0,
            },
            name,
        };
        self.dispatch_typed_argument(
            "GRIDLINE",
            CommandId::GridLine,
            CommandPayload::Architecture(cad_app::ArchCommand::Grid(input)),
        )
    }
}
