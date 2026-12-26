//! The typed `REVISION ADD|DELETE|CLEAR` lines.
//!
//! `ADD` takes the description with optional trailing `DATE <token>` and
//! `APPROVED <token>` pairs: at most one of each, in either order, stripped only
//! when the keyword is directly followed by one value token. Anything else stays
//! description text (so a description ending in `MOVE DATE` is kept verbatim).
//! Inner spaces of the description are kept. `DELETE` takes one label token,
//! normalized to upper case; `CLEAR` takes no further words. The session rejects
//! only syntax and control characters (`drawing.revision_argument` /
//! `drawing.revision_description` / `drawing.revision_date` /
//! `drawing.revision_approved`); whether the label exists, whether a token is
//! too long, whether the document is at the row cap and whether `CLEAR` is a
//! no-op stay host decisions (`drawing.revision.*`).

use cad_app::{CommandId, CommandPayload, RevisionInput};

/// Split off a trailing `keyword value` pair.
///
/// The last whitespace-delimited token is the value and the token directly
/// before it must equal `keyword` (ASCII case-insensitive). Returns the value
/// token and the remaining text before the keyword; `None` when the text has
/// fewer than two tokens or the preceding token is not the keyword.
fn trailing_keyword_pair<'a>(text: &'a str, keyword: &str) -> Option<(&'a str, &'a str)> {
    let trimmed = text.trim_end();
    let boundary = trimmed
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())?;
    let head = trimmed[..boundary.0].trim_end();
    if head.is_empty() {
        return None;
    }
    let keyword_start = head
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())
        .map_or(0, |(index, ch)| index + ch.len_utf8());
    if !head[keyword_start..].eq_ignore_ascii_case(keyword) {
        return None;
    }
    Some((trimmed[boundary.0..].trim(), &head[..keyword_start]))
}

impl super::super::CadSession {
    /// `REVISION ADD <description> [DATE <date>] [APPROVED <name>]` /
    /// `REVISION DELETE <label>` / `REVISION CLEAR`: one document-level
    /// revision-row edit.
    pub(crate) fn revision_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let trimmed = argument.trim_start();
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (action, rest) = trimmed.split_at(end);
        let action = action.to_ascii_uppercase();
        let rest = rest.trim();
        let mut date: Option<String> = None;
        let mut approved: Option<String> = None;
        let (action, value) = match action.as_str() {
            "ADD" => {
                let mut body = rest;
                loop {
                    let date_pair = if date.is_none() {
                        trailing_keyword_pair(body, "DATE")
                    } else {
                        None
                    };
                    if let Some((value, remaining)) = date_pair {
                        if value.chars().any(char::is_control) {
                            return self.refuse_argument(
                                "drawing.revision_date: the revision date must be printable \
                                 text"
                                    .to_string(),
                            );
                        }
                        date = Some(value.to_string());
                        body = remaining;
                        continue;
                    }
                    let approved_pair = if approved.is_none() {
                        trailing_keyword_pair(body, "APPROVED")
                    } else {
                        None
                    };
                    if let Some((value, remaining)) = approved_pair {
                        if value.chars().any(char::is_control) {
                            return self.refuse_argument(
                                "drawing.revision_approved: the revision approver must be \
                                 printable text"
                                    .to_string(),
                            );
                        }
                        approved = Some(value.to_string());
                        body = remaining;
                        continue;
                    }
                    break;
                }
                let description = body.trim();
                if description.is_empty() {
                    return self.refuse_argument(format!(
                        "drawing.revision_description: REVISION ADD needs a description; got {text}"
                    ));
                }
                if description.chars().any(char::is_control) {
                    return self.refuse_argument(
                        "drawing.revision_description: the revision description must be printable \
                         text"
                            .to_string(),
                    );
                }
                ("ADD", description.to_string())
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
                date,
                approved,
            }),
        )
    }
}
