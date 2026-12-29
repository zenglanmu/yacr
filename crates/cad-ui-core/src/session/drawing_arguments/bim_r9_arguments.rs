//! The round-9 BIM worksharing typed lines: `WORKSETS <name> [ASSIGN]`, `SYNC`
//! and `RELOADLATEST`.
//!
//! `WORKSETS` takes a name that may contain internal spaces plus an optional
//! trailing `ASSIGN` (case-insensitive). Without `ASSIGN` the whole trimmed
//! remainder is the name; with it the trailing token is removed and the
//! remaining tokens are joined by one space. The host owns the name bounds,
//! control-character check, selection resolution and the worksets write.
//! `SYNC` and `RELOADLATEST` are bare and carry their unit `ArchCommand`
//! variants; a non-empty tail is refused before any host call.

use cad_app::{ArchCommand, CommandId, CommandPayload, WorksetsInput};

/// Parse one `WORKSETS <name> [ASSIGN]` line.
pub(crate) fn parse_worksets_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let (name, assign) = match tokens.split_last() {
        Some((last, rest)) if last.eq_ignore_ascii_case("ASSIGN") => {
            (rest.join(" "), true)
        }
        _ => (argument.trim().to_string(), false),
    };
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(format!(
            "worksets.name: WORKSETS needs a non-empty workset name; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::Worksets(
        WorksetsInput { name, assign },
    )))
}

/// Parse one bare `SYNC` line: only an empty argument is accepted.
pub(crate) fn parse_sync_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    if argument.trim().is_empty() {
        Ok(CommandPayload::Architecture(ArchCommand::Sync))
    } else {
        Err(format!(
            "sync.payload: SYNC takes no arguments; got {text}"
        ))
    }
}

/// Parse one bare `RELOADLATEST` line: only an empty argument is accepted.
pub(crate) fn parse_reload_latest_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    if argument.trim().is_empty() {
        Ok(CommandPayload::Architecture(ArchCommand::ReloadLatest))
    } else {
        Err(format!(
            "reloadlatest.payload: RELOADLATEST takes no arguments; got {text}"
        ))
    }
}

impl super::super::CadSession {
    /// Apply one typed `WORKSETS <name> [ASSIGN]` line.
    pub(crate) fn worksets_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_worksets_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("WORKSETS", CommandId::Worksets, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SYNC` line.
    pub(crate) fn sync_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_sync_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SYNC", CommandId::Sync, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `RELOADLATEST` line.
    pub(crate) fn reload_latest_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_reload_latest_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("RELOADLATEST", CommandId::ReloadLatest, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
