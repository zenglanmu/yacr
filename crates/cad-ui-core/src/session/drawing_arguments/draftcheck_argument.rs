//! `DRAFTCHECK <X|Y|Z> [<min-deg>]`: pull direction and minimum draft angle.

use cad_app::{CommandId, CommandPayload};

impl super::super::CadSession {
    /// `DRAFTCHECK <X|Y|Z> [<min-deg>]`: the minimum defaults to one degree.
    pub(crate) fn draftcheck_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.is_empty() || parts.len() > 2 {
            return self.refuse_argument(format!(
                "draftcheck.invalid_payload: DRAFTCHECK takes <X|Y|Z> [<min-deg>]; got {text}"
            ));
        }
        let axis = match parts[0].to_ascii_uppercase().as_str() {
            "X" | "Y" | "Z" => parts[0].to_ascii_uppercase(),
            other => {
                return self.refuse_argument(format!(
                    "draftcheck.axis: expected X, Y or Z, got {other:?}"
                ))
            }
        };
        let min_angle = if parts.len() == 2 {
            let value = parts[1].parse::<f64>().map_err(|_| {
                format!(
                    "draftcheck.angle: the minimum is not a number: {}",
                    parts[1]
                )
            })?;
            if !(value.is_finite() && (0.0..=90.0).contains(&value)) {
                return self.refuse_argument(
                    "draftcheck.angle: the minimum must be finite and within [0, 90] degrees"
                        .to_string(),
                );
            }
            value
        } else {
            1.0
        };
        self.dispatch_typed_argument(
            "DRAFTCHECK",
            CommandId::DraftCheck,
            CommandPayload::DraftCheck(cad_app::DraftCheckInput { axis, min_angle }),
        )
    }
}
