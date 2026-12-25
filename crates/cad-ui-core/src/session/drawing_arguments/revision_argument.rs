//! The typed `REVISION ADD|DELETE|CLEAR` lines.
//!
//! `ADD` takes the whole remainder as the trimmed description (inner spaces are
//! kept); `DELETE` takes one label token, normalized to upper case; `CLEAR`
//! takes no further words. The session rejects only syntax and control
//! characters (`drawing.revision_argument` / `drawing.revision_description`);
//! whether the label exists, whether the document is at the row cap and whether
//! `CLEAR` is a no-op stay host decisions (`drawing.revision.*`).

use cad_app::{CommandId, CommandPayload, RevisionInput};

impl super::super::CadSession {
    /// `REVISION ADD <description>` / `REVISION DELETE <label>` /
    /// `REVISION CLEAR`: one document-level revision-row edit.
    pub(crate) fn revision_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let trimmed = argument.trim_start();
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (action, rest) = trimmed.split_at(end);
        let action = action.to_ascii_uppercase();
        let rest = rest.trim();
        let (action, value) = match action.as_str() {
            "ADD" => {
                if rest.is_empty() {
                    return self.refuse_argument(format!(
                        "drawing.revision_description: REVISION ADD needs a description; got {text}"
                    ));
                }
                if rest.chars().any(char::is_control) {
                    return self.refuse_argument(
                        "drawing.revision_description: the revision description must be printable \
                         text"
                            .to_string(),
                    );
                }
                ("ADD", rest.to_string())
            }
            "DELETE" => {
                let tokens: Vec<&str> = rest.split_whitespace().collect();
                if tokens.len() != 1 || tokens[0].chars().any(char::is_control) {
                    return self.refuse_argument(format!(
                        "drawing.revision_argument: REVISION DELETE takes one label; got {text}"
                    ));
                }
                ("DELETE", tokens[0].to_ascii_uppercase())
            }
            "CLEAR" => {
                if !rest.is_empty() {
                    return self.refuse_argument(format!(
                        "drawing.revision_argument: REVISION CLEAR takes no further words; got \
                         {text}"
                    ));
                }
                ("CLEAR", String::new())
            }
            _ => {
                return self.refuse_argument(format!(
                    "drawing.revision_argument: REVISION takes ADD, DELETE or CLEAR; got {text}"
                ))
            }
        };
        self.dispatch_typed_argument(
            "REVISION",
            CommandId::Revision,
            CommandPayload::Revision(RevisionInput {
                action: action.to_string(),
                text: value,
            }),
        )
    }
}
