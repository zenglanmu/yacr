//! The round-25 BIM typed line: `PROJECTINFO LIST`, `PROJECTINFO SET <field>
//! <value...>` and `PROJECTINFO CLEAR <field>`.
//!
//! The line is split on whitespace; quotes are ordinary characters (they are
//! neither delimiters nor swallowed), so a value keeps every character the
//! user typed after the field token, with each whitespace run collapsed to
//! one space (the same `split_whitespace` + `join(" ")` rule the application
//! sees). The action is matched case-insensitively and normalized to
//! upper-case; the field token is matched case-insensitively against the
//! seven canonical fields (`name`, `number`, `client`, `address`, `status`,
//! `issue_date`, `author`) and passed through with its traced spelling; the
//! value is trimmed and must be `1..=256` characters without control
//! characters. Shape and grammar refusals are reported under
//! `projectinfo.argument`; the application still re-validates every field
//! (`projectinfo.field`/`projectinfo.value`) and owns the document write.

use cad_app::{ArchCommand, CommandId, CommandPayload, ProjectInfoInput};

/// The seven canonical project-information field tokens.
const PROJECT_INFO_FIELDS: [&str; 7] = [
    "name",
    "number",
    "client",
    "address",
    "status",
    "issue_date",
    "author",
];

/// Longest accepted project-information value, in characters (after trimming).
const PROJECT_INFO_VALUE_MAX_CHARS: usize = 256;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate one field token (ASCII case-insensitive against the seven
/// canonical fields) and return it with the spelling the user typed.
fn project_info_field(raw: &str) -> Result<String, String> {
    let field = raw.trim();
    if PROJECT_INFO_FIELDS
        .iter()
        .any(|known| field.eq_ignore_ascii_case(known))
    {
        return Ok(field.to_string());
    }
    Err(format!(
        "projectinfo.argument: unknown project information field {:?}; expected name, number, \
         client, address, status, issue_date or author",
        raw
    ))
}

/// Parse one `PROJECTINFO LIST|SET <field> <value...>|CLEAR <field>` line.
pub(crate) fn parse_project_info_argument(argument: &str) -> Result<CommandPayload, String> {
    if has_control_character(argument) {
        return Err(
            "projectinfo.argument: a PROJECTINFO line must not contain control characters"
                .to_string(),
        );
    }
    let parts: Vec<&str> = argument.split_whitespace().collect();
    let Some(first) = parts.first() else {
        return Err(
            "projectinfo.argument: expected LIST, SET <field> <value...> or CLEAR <field>"
                .to_string(),
        );
    };
    let action = first.to_ascii_uppercase();
    let input = match action.as_str() {
        "LIST" => {
            if parts.len() != 1 {
                return Err(format!(
                    "projectinfo.argument: PROJECTINFO LIST takes no arguments; got {:?}",
                    argument
                ));
            }
            ProjectInfoInput {
                action,
                field: None,
                value: None,
            }
        }
        "SET" => {
            if parts.len() < 3 {
                return Err(format!(
                    "projectinfo.argument: PROJECTINFO SET takes <field> <value...>; got {:?}",
                    argument
                ));
            }
            let field = project_info_field(parts[1])?;
            let value = parts[2..].join(" ");
            let value = value.trim();
            if value.is_empty() || value.chars().count() > PROJECT_INFO_VALUE_MAX_CHARS {
                return Err(format!(
                    "projectinfo.argument: the project information value must be 1..={} \
                     characters; got {:?}",
                    PROJECT_INFO_VALUE_MAX_CHARS, argument
                ));
            }
            ProjectInfoInput {
                action,
                field: Some(field),
                value: Some(value.to_string()),
            }
        }
        "CLEAR" => {
            if parts.len() != 2 {
                return Err(format!(
                    "projectinfo.argument: PROJECTINFO CLEAR takes one field; got {:?}",
                    argument
                ));
            }
            let field = project_info_field(parts[1])?;
            ProjectInfoInput {
                action,
                field: Some(field),
                value: None,
            }
        }
        _ => {
            return Err(format!(
                "projectinfo.argument: unknown PROJECTINFO action {:?}; expected LIST, SET or \
                 CLEAR",
                parts[0]
            ))
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::ProjectInfo(
        input,
    )))
}

impl super::super::CadSession {
    /// Apply one typed `PROJECTINFO LIST|SET|CLEAR ...` line.
    pub(crate) fn project_info_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        match parse_project_info_argument(argument) {
            Ok(payload) => self.dispatch_typed_argument(
                super::super::commands::PROJECTINFO_SELECTOR,
                CommandId::ProjectInfo,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
