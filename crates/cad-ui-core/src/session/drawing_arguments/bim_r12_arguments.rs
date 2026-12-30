//! The round-12/13 BIM typed line: `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` and
//! `VIEWTEMPLATE [LIST]`.
//!
//! * The action word is case-insensitive and stored upper-cased in the payload.
//! * `LIST` (and the empty/bare form) carries no name; a trailing name after
//!   `LIST` refuses `viewtemplate.payload`.
//! * `SAVE`/`APPLY`/`DELETE` require a non-empty remaining name segment, which
//!   is the whole trimmed remainder (internal spaces preserved); a missing name
//!   refuses `viewtemplate.payload`.
//! * An unknown action word refuses `viewtemplate.action`.
//!
//! The parser only gates the line shape; the host owns the name validation
//! (`viewtemplate.name`), the template lookup (`viewtemplate.not_found`) and
//! every write.

use cad_app::{ArchCommand, CommandId, CommandPayload, ViewTemplateInput};

/// Parse one `VIEWTEMPLATE ...` line.
pub(crate) fn parse_view_template_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let trimmed = argument.trim();
    if trimmed.is_empty() {
        return Ok(CommandPayload::Architecture(ArchCommand::ViewTemplate(
            ViewTemplateInput {
                action: "LIST".to_string(),
                name: None,
            },
        )));
    }
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let action_token = parts.next().unwrap_or("").trim();
    let rest = parts.next().unwrap_or("").trim();
    let action = action_token.to_ascii_uppercase();
    match action.as_str() {
        "LIST" => {
            if !rest.is_empty() {
                return Err(format!(
                    "viewtemplate.payload: VIEWTEMPLATE LIST takes no template name; got {text}"
                ));
            }
            Ok(CommandPayload::Architecture(ArchCommand::ViewTemplate(
                ViewTemplateInput { action, name: None },
            )))
        }
        "SAVE" | "APPLY" | "DELETE" => {
            if rest.is_empty() {
                return Err(format!(
                    "viewtemplate.payload: VIEWTEMPLATE {action} takes a template name; got {text}"
                ));
            }
            Ok(CommandPayload::Architecture(ArchCommand::ViewTemplate(
                ViewTemplateInput {
                    action,
                    name: Some(rest.to_string()),
                },
            )))
        }
        _ => Err(format!(
            "viewtemplate.action: unknown VIEWTEMPLATE action {action_token:?}; expected SAVE, \
             APPLY, DELETE or LIST"
        )),
    }
}

impl super::super::CadSession {
    /// Apply one typed `VIEWTEMPLATE` line.
    pub(crate) fn view_template_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_view_template_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("VIEWTEMPLATE", CommandId::ViewTemplate, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
