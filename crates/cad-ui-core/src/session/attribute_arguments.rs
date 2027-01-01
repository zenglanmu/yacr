//! Dispatch for the typed block-attribute command lines (ADR-0055 M3).
//!
//! `CadSession::attribute_argument` turns one admitted `SELECTOR <argument>`
//! line into the corresponding [`cad_app::CommandPayload`] and runs it through
//! the one command funnel. The parser owns syntax; the application re-validates
//! every semantic rule (unknown block/tag, constants, locked positions, the
//! selection) and either writes one transaction or refuses without writing.

use cad_app::{AttributeCommand, CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{
    invalid_attribute_argument_reason, parse_attribute_definition, parse_attribute_display,
    parse_attribute_edit, parse_attribute_order, parse_attribute_sync, parse_battman,
    parse_battman_settings, parse_eattedit, ATTDEF_SELECTOR, ATTDISP_SELECTOR, ATTEDIT_SELECTOR,
    ATTEXT_SELECTOR, ATTIN_SELECTOR, ATTIPEDIT_SELECTOR, ATTOUT_SELECTOR, ATTREDEF_SELECTOR,
    ATTSYNC_SELECTOR, BATTMAN_SELECTOR, BATTORDER_SELECTOR, DASH_ATTDEF_SELECTOR,
    DASH_ATTEDIT_SELECTOR, DASH_EATTEXT_SELECTOR, EATTEDIT_SELECTOR, EATTEXT_SELECTOR,
    GATTE_SELECTOR,
};
use super::diagnostics::cad_error_text;
use super::CadSession;

impl CadSession {
    /// Run one typed attribute line.
    pub(super) fn attribute_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        // `ATTOUT`/`ATTIN` and the extraction spellings carry a **host path**,
        // not an in-drawing payload, so they run their own read/write path (and
        // keep the session's one command funnel for the import's write).
        // `ATTEXT`/`-EATTEXT`/`EATTEXT` share the classic extraction lane. A
        // bare selector never reaches here: the shell admits only
        // `SELECTOR <argument>` lines, so an empty argument keeps the
        // application's stable bare-form refusal (`attout.unsupported` /
        // `attin.unsupported` / `attext.needs_path`).
        if matches!(
            selector,
            ATTOUT_SELECTOR
                | ATTIN_SELECTOR
                | ATTEXT_SELECTOR
                | DASH_EATTEXT_SELECTOR
                | EATTEXT_SELECTOR
        ) {
            return match selector {
                ATTOUT_SELECTOR => self.attout_argument(argument, text),
                ATTIN_SELECTOR => self.attin_argument(argument, text),
                _ => self.attext_argument(selector, argument, text),
            };
        }
        let refused = || invalid_attribute_argument_reason(selector, text);
        // `BATTMAN SETTINGS APPLY ON|OFF`: the session-only switch behind the
        // manager's "Apply changes to existing references" checkbox. It writes
        // no drawing data; the next status poll projects the new value.
        if selector == BATTMAN_SELECTOR {
            if let Some(enabled) = parse_battman_settings(argument) {
                self.attribute_apply_existing.set(enabled);
                self.core.record_command(selector);
                *self.error.borrow_mut() = None;
                return Ok(());
            }
        }
        let (ext, payload) = match selector {
            ATTDEF_SELECTOR => (
                ExtendedCommandId::AttDef,
                parse_attribute_definition(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Definition(payload)))
                    .ok_or_else(refused)?,
            ),
            DASH_ATTDEF_SELECTOR => (
                ExtendedCommandId::DashAttDef,
                parse_attribute_definition(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Definition(payload)))
                    .ok_or_else(refused)?,
            ),
            ATTREDEF_SELECTOR => (
                ExtendedCommandId::AttRedef,
                parse_attribute_definition(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Definition(payload)))
                    .ok_or_else(refused)?,
            ),
            ATTEDIT_SELECTOR => (
                ExtendedCommandId::AttEdit,
                parse_attribute_edit(argument, cad_app::AttributeEditScope::Selection)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Edit(payload)))
                    .ok_or_else(refused)?,
            ),
            DASH_ATTEDIT_SELECTOR => (
                ExtendedCommandId::DashAttEdit,
                parse_attribute_edit(argument, cad_app::AttributeEditScope::AllInstances)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Edit(payload)))
                    .ok_or_else(refused)?,
            ),
            ATTIPEDIT_SELECTOR => (
                ExtendedCommandId::AttIpEdit,
                parse_attribute_edit(argument, cad_app::AttributeEditScope::Selection)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Edit(payload)))
                    .ok_or_else(refused)?,
            ),
            GATTE_SELECTOR => (
                ExtendedCommandId::Gatte,
                parse_attribute_edit(argument, cad_app::AttributeEditScope::AllInstances)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Edit(payload)))
                    .ok_or_else(refused)?,
            ),
            EATTEDIT_SELECTOR => (
                ExtendedCommandId::EAttEdit,
                parse_eattedit(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Edit(payload)))
                    .ok_or_else(refused)?,
            ),
            ATTSYNC_SELECTOR => (
                ExtendedCommandId::AttSync,
                parse_attribute_sync(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Sync(payload)))
                    .ok_or_else(refused)?,
            ),
            BATTORDER_SELECTOR => (
                ExtendedCommandId::BattOrder,
                parse_attribute_order(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Order(payload)))
                    .ok_or_else(refused)?,
            ),
            // `BATTMAN EDIT ...` / `BATTMAN REMOVE ...` / `BATTMAN APPLY ...`:
            // the manager writes. The bare `BATTMAN` keeps its report/dialog
            // path. `APPLY` is the manager action gated by the session switch;
            // `ATTSYNC` ignores that switch.
            BATTMAN_SELECTOR => {
                let payload = parse_battman(argument).ok_or_else(refused)?;
                if matches!(payload, AttributeCommand::ManagerApply(_))
                    && !self.attribute_apply_existing.get()
                {
                    let reason = "attribute.apply_disabled: Apply changes to existing references \
                                  is OFF in this session; existing references were not changed. \
                                  Turn the setting on in Block Attribute Settings or run \
                                  ATTSYNC <block> to propagate once."
                        .to_string();
                    *self.error.borrow_mut() = Some(reason.clone());
                    return Err(reason);
                }
                (
                    ExtendedCommandId::BattMan,
                    CommandPayload::Attribute(payload),
                )
            }
            ATTDISP_SELECTOR => (
                ExtendedCommandId::AttDisp,
                parse_attribute_display(argument)
                    .map(|payload| CommandPayload::Attribute(AttributeCommand::Display(payload)))
                    .ok_or_else(refused)?,
            ),
            other => return self.refuse_argument(refused().replace(selector, other)),
        };
        // Echo the admitted selector name, never the typed value.
        self.core.record_command(selector);
        match self.core.command(CommandId::Extended(ext), payload) {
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
