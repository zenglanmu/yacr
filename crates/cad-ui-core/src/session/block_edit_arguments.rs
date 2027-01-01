//! The typed `BEDIT <block-name>` / `-BEDIT <block-name>`, `BCLOSE
//! SAVE|DISCARD` and `BSAVEAS <new-name>` lines: the bounded block-definition
//! editor's command-line forms.
//!
//! `BEDIT`/`-BEDIT` are typed argument forms of the canonical selectors: the
//! tail is one trimmed, single-line block name whose spelling is preserved
//! (`CASE_PRESERVING_ARGUMENTS` in the chrome carries the block name's case to
//! the host). `BSAVEAS <new-name>` takes one new block name in the same name
//! grammar (the application owns the duplicate-name and base-point rules). `BCLOSE
//! SAVE|DISCARD` is the option form of its selector; the grammar is
//! case-insensitive and deliberately small. An argument outside the grammar is
//! the stable `bedit.invalid_name` / `bclose.invalid_option` /
//! `bsaveas.invalid_name` refusal, recorded in the session's error and
//! dispatched nowhere (nothing is written). A bare `BEDIT` is the application's
//! `bedit.needs_block` refusal; a bare `BCLOSE` is `bclose.needs_option`; a bare
//! `BSAVEAS` is `bsaveas.needs_name`.
//!
//! The command layer owns every semantic refusal (`bedit.*` / `bclose.*`,
//! including name resolution against the authoritative drawing); this module
//! only turns the typed words into the typed [`CommandPayload`].

use cad_app::{BCloseOption, CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{
    parse_block_name_argument, BCLOSE_SELECTOR, BEDIT_SELECTOR, BSAVEAS_SELECTOR,
    DASH_BEDIT_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;

/// Parse the block name of `BEDIT <block-name>` / `-BEDIT <block-name>`.
///
/// One trimmed, non-empty, single-line name (the command layer resolves it
/// against the block table row: exact matches first, then ASCII-case-insensitive
/// ones, and refuses unknown/ambiguous names by name).
pub fn parse_bedit_name_argument(argument: &str) -> Option<String> {
    parse_block_name_argument(argument)
}

/// Parse the new block name of `BSAVEAS <new-name>`.
///
/// The same grammar as `BEDIT`: one trimmed, non-empty, single-line name (the
/// command layer re-validates it, refuses duplicate names by name and owns the
/// `bsaveas.*` refusals).
pub fn parse_bsaveas_name_argument(argument: &str) -> Option<String> {
    parse_block_name_argument(argument)
}

/// Parse one `BCLOSE` option (`SAVE` / `DISCARD`, ASCII case-insensitive).
pub fn parse_bclose_option(argument: &str) -> Option<BCloseOption> {
    match argument.trim() {
        value if value.eq_ignore_ascii_case("SAVE") => Some(BCloseOption::Save),
        value if value.eq_ignore_ascii_case("DISCARD") => Some(BCloseOption::Discard),
        _ => None,
    }
}

/// The stable refusal for a `BEDIT` argument outside the grammar.
pub fn invalid_bedit_name_reason(text: &str) -> String {
    format!(
        "bedit.invalid_name: BEDIT takes one trimmed, single-line block name; got `{}`. \
         Nothing was changed.",
        text.trim()
    )
}

/// The stable refusal for a `BCLOSE` argument outside the grammar.
pub fn invalid_bclose_option_reason(text: &str) -> String {
    format!(
        "bclose.invalid_option: BCLOSE takes SAVE or DISCARD; got `{}`. Nothing was changed.",
        text.trim()
    )
}

/// The stable refusal for a `BSAVEAS` argument outside the grammar.
pub fn invalid_bsaveas_name_reason(text: &str) -> String {
    format!(
        "bsaveas.invalid_name: BSAVEAS takes one trimmed, single-line new block name; got `{}`. \
         Nothing was changed.",
        text.trim()
    )
}

impl CadSession {
    /// Apply one typed `BEDIT <block-name>` / `-BEDIT <block-name>` line.
    pub(super) fn bedit_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(name) = parse_bedit_name_argument(argument) else {
            return self.refuse_argument(invalid_bedit_name_reason(text));
        };
        self.core.record_command(selector);
        let id = if selector == DASH_BEDIT_SELECTOR {
            CommandId::DashBlockEdit
        } else {
            debug_assert_eq!(selector, BEDIT_SELECTOR);
            CommandId::BlockEdit
        };
        match self.core.command(id, CommandPayload::BEdit(name)) {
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

    /// Apply one typed `BCLOSE SAVE|DISCARD` line.
    pub(super) fn bclose_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(option) = parse_bclose_option(argument) else {
            return self.refuse_argument(invalid_bclose_option_reason(text));
        };
        self.core.record_command(BCLOSE_SELECTOR);
        match self
            .core
            .command(CommandId::BlockEditorClose, CommandPayload::BClose(option))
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

    /// Apply one typed `BSAVEAS <new-name>` line.
    pub(super) fn bsaveas_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(name) = parse_bsaveas_name_argument(argument) else {
            return self.refuse_argument(invalid_bsaveas_name_reason(text));
        };
        self.core.record_command(BSAVEAS_SELECTOR);
        match self.core.command(
            CommandId::Extended(ExtendedCommandId::BSaveAs),
            CommandPayload::BSaveAs(name),
        ) {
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
