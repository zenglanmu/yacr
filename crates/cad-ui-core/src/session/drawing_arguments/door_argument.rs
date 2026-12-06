//! `DOOR <offset> <width> <height>`: one hosted door opening.

use cad_app::{ArchCommand, CommandId, CommandPayload, HostedOpeningInput};

impl super::super::CadSession {
    pub(crate) fn door_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 3 {
            return self.refuse_argument(format!(
                "door.payload: DOOR takes <offset> <width> <height>; got {text}"
            ));
        }
        let mut values = [0.0f64; 3];
        for (index, value) in values.iter_mut().enumerate() {
            *value = parts[index].parse::<f64>().map_err(|_| {
                format!(
                    "door.payload: value {} is not a number: {}",
                    index + 1,
                    parts[index]
                )
            })?;
        }
        self.dispatch_typed_argument(
            "DOOR",
            CommandId::Door,
            CommandPayload::Architecture(ArchCommand::Door(HostedOpeningInput {
                offset: values[0],
                width: values[1],
                height: values[2],
                sill: 0.0,
            })),
        )
    }
}
