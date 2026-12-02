//! `THICKEN <distance>`: offset one planar sheet body into a closed solid.

use cad_app::{CommandId, CommandPayload};

impl super::super::CadSession {
    /// `THICKEN <distance>`: one positive finite wall thickness.
    pub(crate) fn thicken_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        let [value] = parts.as_slice() else {
            return self.refuse_argument(format!(
                "thicken.invalid_payload: THICKEN takes one distance; got {text}"
            ));
        };
        let distance = value
            .parse::<f64>()
            .map_err(|_| format!("thicken.distance: not a number: {value}"))?;
        if !(distance.is_finite() && distance > 0.0 && distance <= 1_000_000.0) {
            return self.refuse_argument(
                "thicken.distance: the distance must be finite and within (0, 1000000]".to_string(),
            );
        }
        self.dispatch_typed_argument(
            "THICKEN",
            CommandId::Extended(cad_app::ExtendedCommandId::Thicken),
            CommandPayload::Thicken(distance),
        )
    }
}
