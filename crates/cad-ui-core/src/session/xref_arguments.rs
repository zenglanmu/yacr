//! The typed `-XREF DETACH|UNLOAD <name...>` line: the runtime
//! external-reference write grammar.
//!
//! `-XREF` stays the canonical selector; `DETACH` is an argument form, never a
//! new command; `UNLOAD` is its sibling write form. A bare `-XREF` keeps its
//! read-only report (it never reaches this module). The grammar is quote-aware:
//! `-XREF DETACH "SITE PLAN" OTHER` yields the names `SITE PLAN` and `OTHER`,
//! and `-XREF UNLOAD "SITE PLAN" OTHER` yields the same names for unload.
//! Unbalanced quotes, a missing `DETACH`/`UNLOAD` keyword, an unknown option or
//! an empty name are refused before IPC with the stable
//! `xref.detach_invalid_argument` reason and write nothing. `DETACH` may be
//! abbreviated to its first letter (`D`) and `UNLOAD` to `U`, like the classic
//! command-line prompt. Every semantic refusal (unknown/ambiguous/already/
//! nested/locked) stays in the application layer.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::commands::split_quoted_tokens;
use super::diagnostics::cad_error_text;
use super::CadSession;

/// The `-XREF DETACH <name...>` selector (an argument form of `-XREF`).
pub const DASH_XREF_SELECTOR: &str = "-XREF";

/// One parsed `-XREF` write argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DashXrefArgument {
    /// `-XREF DETACH <name...>` (or the `D` abbreviation).
    Detach(Vec<String>),
    /// `-XREF UNLOAD <name...>` (or the `U` abbreviation).
    Unload(Vec<String>),
}

/// Parse `-XREF DETACH|UNLOAD <name...>` (the `D`/`U` abbreviations included).
///
/// Returns the names in the order typed; duplicate names are kept and the
/// application applies each reference once. `None` means the argument is
/// outside the grammar.
pub fn parse_dash_xref_argument(argument: &str) -> Option<DashXrefArgument> {
    let tokens = split_quoted_tokens(argument.trim())?;
    let option = tokens.first()?.trim();
    let detach = option.eq_ignore_ascii_case("DETACH") || option.eq_ignore_ascii_case("D");
    let unload = option.eq_ignore_ascii_case("UNLOAD") || option.eq_ignore_ascii_case("U");
    if !detach && !unload {
        return None;
    }
    let names: Vec<String> = tokens[1..].to_vec();
    if names.is_empty() || names.iter().any(|name| name.trim().is_empty()) {
        return None;
    }
    Some(if unload {
        DashXrefArgument::Unload(names)
    } else {
        DashXrefArgument::Detach(names)
    })
}

/// The stable refusal for a `-XREF` argument outside the grammar.
pub fn invalid_dash_xref_argument_reason(text: &str) -> String {
    format!(
        "xref.detach_invalid_argument: -XREF takes DETACH <name...> or UNLOAD <name...>; got \
         `{}`. Nothing was changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `-XREF DETACH|UNLOAD <name...>` line.
    pub(super) fn dash_xref_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let payload = match parse_dash_xref_argument(argument) {
            Some(DashXrefArgument::Detach(names)) => CommandPayload::XrefDetach(names),
            Some(DashXrefArgument::Unload(names)) => CommandPayload::XrefUnload(names),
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
}
