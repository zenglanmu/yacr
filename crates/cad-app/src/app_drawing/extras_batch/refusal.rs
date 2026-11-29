#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// Re-issue the same command envelope with another id/payload.
pub(crate) fn rerouted(command: &Command, id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: command.schema_version,
        id,
        document: command.document,
        viewport: command.viewport,
        payload,
    }
}
