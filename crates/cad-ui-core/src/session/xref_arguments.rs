//! The typed `-XREF DETACH|UNLOAD|RELOAD|PATH` line: the runtime
//! external-reference write grammar.
//!
//! `-XREF` stays the canonical selector; `DETACH`, `UNLOAD`, `RELOAD` and
//! `PATH` are argument forms, never new commands. A bare `-XREF` keeps its
//! read-only report (it never reaches this module). The grammar is quote-aware:
//! `-XREF RELOAD "SITE PLAN" OTHER` yields the names `SITE PLAN` and `OTHER`,
//! and `-XREF PATH "SITE PLAN" "refs\new.dwg"` yields the name and new path.
//! Unbalanced quotes, a missing option keyword, an unknown option, an empty
//! name/path or extra tokens after a PATH pair are refused before IPC with the
//! stable `xref.detach_invalid_argument` reason and write nothing. The keywords
//! are case-insensitive and may be abbreviated to their first letter (`D`, `U`,
//! `R`, `P`), like the classic command-line prompt. Every semantic refusal
//! (unknown/ambiguous/already/nested/locked/cycle/...) stays in the application
//! layer.
//!
//! `RELOAD` and `PATH` need the host's external-reference read policy and the
//! open drawing's own path; both come from the host strategy and travel in the
//! typed payload. The session never touches the filesystem.

use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, XrefRuntimeAction, XrefRuntimeCommand,
};

use super::commands::split_quoted_tokens;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The `-XREF ...` selector (an argument form of `-XREF`).
pub const DASH_XREF_SELECTOR: &str = "-XREF";

/// One parsed `-XREF` write argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DashXrefArgument {
    /// `-XREF DETACH <name...>` (or the `D` abbreviation).
    Detach(Vec<String>),
    /// `-XREF UNLOAD <name...>` (or the `U` abbreviation).
    Unload(Vec<String>),
    /// `-XREF RELOAD <name...>` (or the `R` abbreviation).
    Reload(Vec<String>),
    /// `-XREF PATH <name> <newpath>` (or the `P` abbreviation).
    Path { name: String, path: String },
}

/// Parse `-XREF DETACH|UNLOAD|RELOAD|PATH ...` (case-insensitive keywords,
/// first-letter abbreviations included).
///
/// Returns the names in the order typed; duplicate names are kept and the
/// application applies each reference once. `None` means the argument is
/// outside the grammar.
pub fn parse_dash_xref_argument(argument: &str) -> Option<DashXrefArgument> {
    let tokens = split_quoted_tokens(argument.trim())?;
    let option = tokens.first()?.trim();
    let detach = option.eq_ignore_ascii_case("DETACH") || option.eq_ignore_ascii_case("D");
    let unload = option.eq_ignore_ascii_case("UNLOAD") || option.eq_ignore_ascii_case("U");
    let reload = option.eq_ignore_ascii_case("RELOAD") || option.eq_ignore_ascii_case("R");
    let path = option.eq_ignore_ascii_case("PATH") || option.eq_ignore_ascii_case("P");
    if !detach && !unload && !reload && !path {
        return None;
    }
    if path {
        if tokens.len() != 3 {
            return None;
        }
        let name = tokens[1].trim();
        let new_path = tokens[2].trim();
        if name.is_empty() || new_path.is_empty() {
            return None;
        }
        return Some(DashXrefArgument::Path {
            name: name.to_string(),
            path: new_path.to_string(),
        });
    }
    let names: Vec<String> = tokens[1..].to_vec();
    if names.is_empty() || names.iter().any(|name| name.trim().is_empty()) {
        return None;
    }
    Some(if unload {
        DashXrefArgument::Unload(names)
    } else if reload {
        DashXrefArgument::Reload(names)
    } else {
        DashXrefArgument::Detach(names)
    })
}

/// The stable refusal for a `-XREF` argument outside the grammar.
pub fn invalid_dash_xref_argument_reason(text: &str) -> String {
    format!(
        "xref.detach_invalid_argument: -XREF takes DETACH <name...>, UNLOAD <name...>, RELOAD \
         <name...> or PATH <name> <newpath>; got `{}`. Nothing was changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `-XREF DETACH|UNLOAD|RELOAD|PATH ...` line.
    pub(super) fn dash_xref_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let payload = match parse_dash_xref_argument(argument) {
            Some(DashXrefArgument::Detach(names)) => CommandPayload::XrefDetach(names),
            Some(DashXrefArgument::Unload(names)) => CommandPayload::XrefUnload(names),
            Some(DashXrefArgument::Reload(names)) => {
                CommandPayload::XrefRuntime(self.runtime_xref_payload(XrefRuntimeAction::Reload {
                    names,
                }))
            }
            Some(DashXrefArgument::Path { name, path }) => {
                CommandPayload::XrefRuntime(self.runtime_xref_payload(XrefRuntimeAction::Path {
                    name,
                    new_path: path,
                }))
            }
            None => return self.refuse_argument(invalid_dash_xref_argument_reason(text)),
        };
        self.core.record_command(DASH_XREF_SELECTOR);
        match self
            .core
            .command(CommandId::Extended(ExtendedCommandId::DashXRef), payload)
        {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                let text = cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Build the host-supplied runtime xref payload: the typed action plus the
    /// host's external-reference policy and the open drawing's own path.
    fn runtime_xref_payload(&self, action: XrefRuntimeAction) -> XrefRuntimeCommand {
        XrefRuntimeCommand {
            action,
            options: self.core.resources.xref_options(&self.core),
            host_path: self.core.opened_source_path(),
        }
    }
}
