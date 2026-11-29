#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable mode name MOCORO reports in its attribution diagnostic.
pub(crate) fn mocoro_label(operation: MocoroCommand) -> &'static str {
    match operation {
        MocoroCommand::Move { .. } => "MOVE",
        MocoroCommand::Copy { .. } => "COPY",
        MocoroCommand::Rotate { .. } => "ROTATE",
        MocoroCommand::Scale { .. } => "SCALE",
    }
}
/// Validate every MOCORO number before the delegated command can write.
pub(crate) fn validate_mocoro(operation: MocoroCommand) -> CadResult<()> {
    match operation {
        MocoroCommand::Move { delta } | MocoroCommand::Copy { delta } => {
            if !is_finite_point(delta) {
                return Err(refusal(
                    "mocoro.invalid_delta",
                    format!("the MOCORO displacement must be finite, got {delta:?}"),
                ));
            }
        }
        MocoroCommand::Rotate { base, degrees } => {
            if !is_finite_point(base) {
                return Err(refusal(
                    "mocoro.invalid_base",
                    format!("the MOCORO base point must be finite, got {base:?}"),
                ));
            }
            if !degrees.is_finite() {
                return Err(refusal(
                    "mocoro.invalid_angle",
                    format!("the MOCORO rotation must be a finite angle, got {degrees}"),
                ));
            }
        }
        MocoroCommand::Scale { base, factor } => {
            if !is_finite_point(base) {
                return Err(refusal(
                    "mocoro.invalid_base",
                    format!("the MOCORO base point must be finite, got {base:?}"),
                ));
            }
            if !factor.is_finite() || factor <= 0.0 {
                return Err(refusal(
                    "mocoro.invalid_factor",
                    format!("the MOCORO scale factor must be finite and positive, got {factor}"),
                ));
            }
        }
    }
    Ok(())
}
