//! The round-16 BIM typed lines: `GLOBALPARAM ...`,
//! `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`, `SCOPECROP <name...>` and
//! `ROOMTAG <x> <y> <name...>`.
//!
//! * `GLOBALPARAM` (and the bare selector) requests the report (`LIST`). Action
//!   words are case-insensitive and stored upper-cased. `ADD`/`SET` take at
//!   least three tokens: the action, the single-token name and the remaining
//!   formula tokens joined by one space. `DELETE` takes exactly two tokens.
//!   `LIST` takes no extra token (`globalparam.payload`). An unknown action
//!   refuses `globalparam.action`. The host owns the name/formula bounds and
//!   every evaluation refusal.
//! * `SECTIONBOX` takes exactly six signed decimals (`sectionbox.payload` for
//!   a count/number mismatch); the host owns the range and extent checks.
//! * `SCOPECROP` takes the remaining text trimmed as the scope-box name (it
//!   may contain spaces); empty, over-64-character or control-character names
//!   refuse `scopecrop.name`.
//! * `ROOMTAG` takes at least three tokens: signed-decimal `x` and `y` and the
//!   remaining name tokens joined by one space and trimmed (`roomtag.payload`
//!   for a count/number mismatch; `roomtag.name` for an empty, over-64-character
//!   or control-character name).
//!
//! The host owns every semantic check (coordinate range, positive extents,
//! absent parameters/scope boxes, view state, layer resolution and writes).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, GlobalParamInput, RoomTagInput, ScopeCropInput,
    SectionBoxInput,
};

/// Longest accepted scope-box/room name, in characters.
const NAME_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Parse one `GLOBALPARAM [ADD|SET|DELETE|LIST ...]` line.
pub(crate) fn parse_global_param_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(CommandPayload::Architecture(ArchCommand::GlobalParam(
            GlobalParamInput {
                action: "LIST".to_string(),
                name: None,
                formula: None,
            },
        )));
    }
    let action = parts[0].to_ascii_uppercase();
    match action.as_str() {
        "LIST" => {
            if parts.len() != 1 {
                return Err(format!(
                    "globalparam.payload: GLOBALPARAM LIST takes no arguments; got {text}"
                ));
            }
            Ok(CommandPayload::Architecture(ArchCommand::GlobalParam(
                GlobalParamInput {
                    action,
                    name: None,
                    formula: None,
                },
            )))
        }
        "DELETE" => {
            if parts.len() != 2 {
                return Err(format!(
                    "globalparam.payload: GLOBALPARAM DELETE takes exactly one parameter name; \
                     got {text}"
                ));
            }
            Ok(CommandPayload::Architecture(ArchCommand::GlobalParam(
                GlobalParamInput {
                    action,
                    name: Some(parts[1].to_string()),
                    formula: None,
                },
            )))
        }
        "ADD" | "SET" => {
            if parts.len() < 3 {
                return Err(format!(
                    "globalparam.payload: GLOBALPARAM {action} takes a parameter name and a \
                     formula; got {text}"
                ));
            }
            let name = parts[1].to_string();
            let formula = parts[2..].join(" ");
            Ok(CommandPayload::Architecture(ArchCommand::GlobalParam(
                GlobalParamInput {
                    action,
                    name: Some(name),
                    formula: Some(formula),
                },
            )))
        }
        _ => Err(format!(
            "globalparam.action: unknown GLOBALPARAM action {:?}; expected ADD, SET, DELETE or \
             LIST",
            parts[0]
        )),
    }
}

/// Parse one `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` line.
pub(crate) fn parse_section_box_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 6 {
        return Err(format!(
            "sectionbox.payload: SECTIONBOX takes six coordinates <x1> <y1> <z1> <x2> <y2> \
             <z2>; got {text}"
        ));
    }
    let mut values = [0.0f64; 6];
    for (index, part) in parts.iter().enumerate() {
        values[index] = super::super::commands::parse_signed_decimal(part).ok_or_else(|| {
            format!(
                "sectionbox.payload: coordinate {} is not a signed decimal: {}",
                index + 1,
                part
            )
        })?;
    }
    Ok(CommandPayload::Architecture(ArchCommand::SectionBox(
        SectionBoxInput {
            x1: values[0],
            y1: values[1],
            z1: values[2],
            x2: values[3],
            y2: values[4],
            z2: values[5],
        },
    )))
}

/// Parse one `SCOPECROP <name...>` line.
pub(crate) fn parse_scope_crop_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let name = argument.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX_CHARS || has_control_character(name) {
        return Err(format!(
            "scopecrop.name: the scope box name must be 1..={NAME_MAX_CHARS} characters without \
             control characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::ScopeCrop(
        ScopeCropInput {
            name: name.to_string(),
        },
    )))
}

/// Parse one `ROOMTAG <x> <y> <name...>` line.
pub(crate) fn parse_room_tag_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!(
            "roomtag.payload: ROOMTAG takes <x> <y> <name...>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "roomtag.payload: the x coordinate is not a signed decimal: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "roomtag.payload: the y coordinate is not a signed decimal: {}",
            parts[1]
        )
    })?;
    let name = parts[2..].join(" ");
    let name = name.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX_CHARS || has_control_character(name) {
        return Err(format!(
            "roomtag.name: the room name must be 1..={NAME_MAX_CHARS} characters without control \
             characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::RoomTag(
        RoomTagInput {
            x,
            y,
            name: name.to_string(),
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `GLOBALPARAM ...` line.
    pub(crate) fn global_param_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_global_param_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("GLOBALPARAM", CommandId::GlobalParam, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>` line.
    pub(crate) fn section_box_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_section_box_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("SECTIONBOX", CommandId::SectionBox, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SCOPECROP <name...>` line.
    pub(crate) fn scope_crop_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_scope_crop_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SCOPECROP", CommandId::ScopeCrop, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `ROOMTAG <x> <y> <name...>` line.
    pub(crate) fn room_tag_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_room_tag_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("ROOMTAG", CommandId::RoomTag, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
