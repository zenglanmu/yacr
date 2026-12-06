//! `WINDOW <offset> <width> <height> <sill>`: one hosted window opening.

use cad_app::{ArchCommand, CommandId, CommandPayload, HostedOpeningInput};

impl super::super::CadSession {
    pub(crate) fn window_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 4 {
            return self.refuse_argument(format!(
                "window.payload: WINDOW takes <offset> <width> <height> <sill>; got {text}"
            ));
        }
        let mut values = [0.0f64; 4];
        for (index, value) in values.iter_mut().enumerate() {
            *value = parts[index].parse::<f64>().map_err(|_| {
                format!(
                    "window.payload: value {} is not a number: {}",
                    index + 1,
                    parts[index]
                )
            })?;
        }
        self.dispatch_typed_argument(
            "WINDOW",
            CommandId::Window,
            CommandPayload::Architecture(ArchCommand::Window(HostedOpeningInput {
                offset: values[0],
                width: values[1],
                height: values[2],
                sill: values[3],
            })),
        )
    }
}
