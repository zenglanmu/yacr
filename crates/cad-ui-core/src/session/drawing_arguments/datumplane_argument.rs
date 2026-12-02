//! `DATUMPLANE <X|Y|Z> <offset> [name]`: one named reference plane.

use cad_app::{CommandId, CommandPayload};

impl super::super::CadSession {
    /// `DATUMPLANE <X|Y|Z> <offset> [name]`: the axis is a world plane, the
    /// offset is a signed world-unit distance, and the optional name is the
    /// whole remainder (spaces preserved).
    pub(crate) fn datumplane_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() < 2 {
            return self.refuse_argument(format!(
                "datum.payload: DATUMPLANE takes <X|Y|Z> <offset> [name]; got {text}"
            ));
        }
        let axis = match parts[0].to_ascii_uppercase().as_str() {
            "X" | "Y" | "Z" => parts[0].to_ascii_uppercase(),
            other => {
                return self
                    .refuse_argument(format!("datum.axis: expected X, Y or Z, got {other:?}"))
            }
        };
        let offset = parts[1]
            .parse::<f64>()
            .map_err(|_| format!("datum.offset: the offset is not a number: {}", parts[1]))?;
        if !(offset.is_finite() && offset.abs() <= 1_000_000.0) {
            return self.refuse_argument(
                "datum.offset: the offset must be finite and at most 1000000 in magnitude"
                    .to_string(),
            );
        }
        let name = (parts.len() > 2).then(|| parts[2..].join(" "));
        self.dispatch_typed_argument(
            "DATUMPLANE",
            CommandId::DatumPlane,
            CommandPayload::DatumPlane(cad_app::DatumPlaneInput { axis, offset, name }),
        )
    }
}
