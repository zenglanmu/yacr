//! `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`.

use cad_app::{CommandId, CommandPayload, WallInput};
use cad_domain::Point3;

impl super::super::CadSession {
    /// The two baseline points are world XY coordinates (the base elevation is
    /// the active work plane, resolved by the command), then the thickness and
    /// height; the optional name is the whole remainder (spaces preserved).
    pub(crate) fn wall_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() < 6 {
            return self.refuse_argument(format!(
                "wall.payload: WALL takes <x1> <y1> <x2> <y2> <thickness> <height> [name]; \
                 got {text}"
            ));
        }
        let mut values = [0.0f64; 6];
        for (index, value) in values.iter_mut().enumerate() {
            *value = parts[index].parse::<f64>().map_err(|_| {
                format!(
                    "wall.payload: value {} is not a number: {}",
                    index + 1,
                    parts[index]
                )
            })?;
        }
        let name = (parts.len() > 6).then(|| parts[6..].join(" "));
        let input = WallInput {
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
            thickness: values[4],
            height: values[5],
            name,
        };
        self.dispatch_typed_argument(
            "WALL",
            CommandId::Wall,
            CommandPayload::Architecture(cad_app::ArchCommand::Wall(input)),
        )
    }
}
