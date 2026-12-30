//! The round-15 BIM typed lines: `VIEWFILTER ...`, `ROOMSEPARATOR <x1> <y1>
//! <x2> <y2>`, `AREABOUNDARY <x1> <y1> <x2> <y2>`, `PROPERTYLINE <x> <y>
//! <width> <height>` and `KEYNOTE <x> <y> <key>`.
//!
//! * `VIEWFILTER` (and the bare selector) requests the report (`LIST`). Action
//!   words are case-insensitive and stored upper-cased. `ADD` takes
//!   `<name> <category>` (at least three tokens: the action, the name tokens
//!   joined by one space and the trailing single-token category), optionally
//!   followed by `PARAM <parameter> <value...>`: the `PARAM` token is
//!   case-insensitive, at least two tokens must precede it (`name` and
//!   `category`, with the last token before `PARAM` the category), and after
//!   it the first token is the single-token `parameter` and every remaining
//!   token is joined with one space as `value` (which may contain spaces).
//!   A second `PARAM` token or fewer than two tokens after the first one is a
//!   `viewfilter.payload` refusal. The name/category must be `1..=64`
//!   characters without control characters (`viewfilter.name` /
//!   `viewfilter.category`); the parameter must be one token of `1..=64`
//!   characters (`viewfilter.parameter`) and the value `1..=128` characters
//!   (`viewfilter.value`), both without control characters. `DELETE`/`APPLY`
//!   join every remaining token as the name (`viewfilter.name` when missing or
//!   invalid). `CLEAR`/`LIST` take no extra token (`viewfilter.payload`). An
//!   unknown action refuses `viewfilter.action`.
//! * `ROOMSEPARATOR`/`AREABOUNDARY`/`PROPERTYLINE` take exactly four signed
//!   decimals (`roomseparator.payload` / `areaboundary.payload` /
//!   `propertyline.payload`).
//! * `KEYNOTE` takes exactly three tokens: signed-decimal `x` and `y` and one
//!   key token trimmed to `1..=64` characters without control characters
//!   (`keynote.payload` for a non-number/count mismatch, `keynote.key` for the
//!   key).
//!
//! The host owns every semantic check (coordinate range, positive sizes,
//! duplicate/absent filters, layer and selection resolution, document writes).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, KeynoteInput, LineInput, RectInput, ViewFilterInput,
};

/// Longest accepted view-filter name/category/parameter and keynote key, in
/// characters.
const TEXT_MAX_CHARS: usize = 64;
/// Longest accepted view-filter value, in characters.
const VIEW_FILTER_VALUE_MAX_CHARS: usize = 128;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate one view-filter name (trimmed `1..=64` characters, no control
/// characters); a refusal carries `viewfilter.name`.
fn view_filter_name(raw: &str, text: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > TEXT_MAX_CHARS || has_control_character(name) {
        return Err(format!(
            "viewfilter.name: the filter name must be 1..={TEXT_MAX_CHARS} characters without \
             control characters; got {text}"
        ));
    }
    Ok(name.to_string())
}

/// Validate one view-filter category (trimmed `1..=64` characters, no control
/// characters, one token); a refusal carries `viewfilter.category`.
fn view_filter_category(raw: &str, text: &str) -> Result<String, String> {
    let category = raw.trim();
    if category.is_empty()
        || category.chars().count() > TEXT_MAX_CHARS
        || has_control_character(category)
        || category.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "viewfilter.category: the filter category must be one token of 1..={TEXT_MAX_CHARS} \
             characters without control characters; got {text}"
        ));
    }
    Ok(category.to_string())
}

/// Validate one view-filter parameter (trimmed `1..=64` characters, no control
/// characters, one token); a refusal carries `viewfilter.parameter`.
fn view_filter_parameter(raw: &str, text: &str) -> Result<String, String> {
    let parameter = raw.trim();
    if parameter.is_empty()
        || parameter.chars().count() > TEXT_MAX_CHARS
        || has_control_character(parameter)
        || parameter.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "viewfilter.parameter: the filter parameter must be one token of 1..={TEXT_MAX_CHARS} \
             characters without control characters; got {text}"
        ));
    }
    Ok(parameter.to_string())
}

/// Validate one view-filter value (trimmed `1..=128` characters, no control
/// characters); a refusal carries `viewfilter.value`.
fn view_filter_value(raw: &str, text: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty()
        || value.chars().count() > VIEW_FILTER_VALUE_MAX_CHARS
        || has_control_character(value)
    {
        return Err(format!(
            "viewfilter.value: the filter value must be 1..={VIEW_FILTER_VALUE_MAX_CHARS} \
             characters without control characters; got {text}"
        ));
    }
    Ok(value.to_string())
}

/// Parse one `VIEWFILTER [ADD|DELETE|APPLY|CLEAR|LIST ...]` line.
pub(crate) fn parse_view_filter_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(CommandPayload::Architecture(ArchCommand::ViewFilter(
            ViewFilterInput {
                action: "LIST".to_string(),
                name: None,
                category: None,
                parameter: None,
                value: None,
            },
        )));
    }
    let action = parts[0].to_ascii_uppercase();
    match action.as_str() {
        "ADD" => {
            let param_index = parts
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, part)| part.eq_ignore_ascii_case("PARAM"))
                .map(|(index, _)| index);
            if let Some(index) = param_index {
                if index < 3 {
                    return Err(format!(
                        "viewfilter.payload: VIEWFILTER ADD takes <name> <category> before \
                         PARAM; got {text}"
                    ));
                }
                let after = &parts[index + 1..];
                if after.iter().any(|part| part.eq_ignore_ascii_case("PARAM")) {
                    return Err(format!(
                        "viewfilter.payload: VIEWFILTER ADD takes at most one PARAM; got {text}"
                    ));
                }
                if after.len() < 2 {
                    return Err(format!(
                        "viewfilter.payload: VIEWFILTER ADD PARAM takes <parameter> <value>; got \
                         {text}"
                    ));
                }
                let raw_name = parts[1..index - 1].join(" ");
                let raw_category = parts[index - 1];
                let name = view_filter_name(&raw_name, text)?;
                let category = view_filter_category(raw_category, text)?;
                let parameter = view_filter_parameter(after[0], text)?;
                let value = view_filter_value(&after[1..].join(" "), text)?;
                return Ok(CommandPayload::Architecture(ArchCommand::ViewFilter(
                    ViewFilterInput {
                        action,
                        name: Some(name),
                        category: Some(category),
                        parameter: Some(parameter),
                        value: Some(value),
                    },
                )));
            }
            if parts.len() < 3 {
                return Err(format!(
                    "viewfilter.payload: VIEWFILTER ADD takes <name> <category>; got {text}"
                ));
            }
            let raw_name = parts[1..parts.len() - 1].join(" ");
            let raw_category = parts[parts.len() - 1];
            let name = view_filter_name(&raw_name, text)?;
            let category = view_filter_category(raw_category, text)?;
            Ok(CommandPayload::Architecture(ArchCommand::ViewFilter(
                ViewFilterInput {
                    action,
                    name: Some(name),
                    category: Some(category),
                    parameter: None,
                    value: None,
                },
            )))
        }
        "DELETE" | "APPLY" => {
            if parts.len() < 2 {
                return Err(format!(
                    "viewfilter.name: VIEWFILTER {action} needs a filter name; got {text}"
                ));
            }
            let name = view_filter_name(&parts[1..].join(" "), text)?;
            Ok(CommandPayload::Architecture(ArchCommand::ViewFilter(
                ViewFilterInput {
                    action,
                    name: Some(name),
                    category: None,
                    parameter: None,
                    value: None,
                },
            )))
        }
        "CLEAR" | "LIST" => {
            if parts.len() != 1 {
                return Err(format!(
                    "viewfilter.payload: VIEWFILTER {action} takes no argument; got {text}"
                ));
            }
            Ok(CommandPayload::Architecture(ArchCommand::ViewFilter(
                ViewFilterInput {
                    action,
                    name: None,
                    category: None,
                    parameter: None,
                    value: None,
                },
            )))
        }
        _ => Err(format!(
            "viewfilter.action: unknown VIEWFILTER action {:?}; expected ADD, DELETE, APPLY, \
             CLEAR or LIST",
            parts[0]
        )),
    }
}

/// Parse exactly four signed decimals for one line/polyline reference command.
fn parse_four_signed(
    argument: &str,
    text: &str,
    marker: &str,
    command: &str,
    shape: &str,
) -> Result<[f64; 4], String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!(
            "{marker}.payload: {command} takes {shape}; got {text}"
        ));
    }
    let mut values = [0.0f64; 4];
    for (index, part) in parts.iter().enumerate() {
        values[index] = super::super::commands::parse_signed_decimal(part).ok_or_else(|| {
            format!(
                "{marker}.payload: value {} is not a number: {}",
                index + 1,
                part
            )
        })?;
    }
    Ok(values)
}

/// Parse one `ROOMSEPARATOR <x1> <y1> <x2> <y2>` line.
pub(crate) fn parse_room_separator_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let values = parse_four_signed(
        argument,
        text,
        "roomseparator",
        "ROOMSEPARATOR",
        "<x1> <y1> <x2> <y2>",
    )?;
    Ok(CommandPayload::Architecture(ArchCommand::RoomSeparator(
        LineInput {
            x1: values[0],
            y1: values[1],
            x2: values[2],
            y2: values[3],
        },
    )))
}

/// Parse one `AREABOUNDARY <x1> <y1> <x2> <y2>` line.
pub(crate) fn parse_area_boundary_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let values = parse_four_signed(
        argument,
        text,
        "areaboundary",
        "AREABOUNDARY",
        "<x1> <y1> <x2> <y2>",
    )?;
    Ok(CommandPayload::Architecture(ArchCommand::AreaBoundary(
        LineInput {
            x1: values[0],
            y1: values[1],
            x2: values[2],
            y2: values[3],
        },
    )))
}

/// Parse one `PROPERTYLINE <x> <y> <width> <height>` line.
pub(crate) fn parse_property_line_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let values = parse_four_signed(
        argument,
        text,
        "propertyline",
        "PROPERTYLINE",
        "<x> <y> <width> <height>",
    )?;
    Ok(CommandPayload::Architecture(ArchCommand::PropertyLine(
        RectInput {
            x: values[0],
            y: values[1],
            width: values[2],
            height: values[3],
        },
    )))
}

/// Parse one `KEYNOTE <x> <y> <key>` line.
pub(crate) fn parse_keynote_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "keynote.payload: KEYNOTE takes exactly three tokens <x> <y> <key>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "keynote.payload: the x coordinate is not a number: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "keynote.payload: the y coordinate is not a number: {}",
            parts[1]
        )
    })?;
    let key = parts[2].trim();
    if key.is_empty()
        || key.chars().count() > TEXT_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "keynote.key: the key must be one token of 1..={TEXT_MAX_CHARS} characters without \
             control characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::Keynote(
        KeynoteInput {
            x,
            y,
            key: key.to_string(),
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `VIEWFILTER ...` line.
    pub(crate) fn view_filter_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_view_filter_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("VIEWFILTER", CommandId::ViewFilter, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `ROOMSEPARATOR <x1> <y1> <x2> <y2>` line.
    pub(crate) fn room_separator_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_room_separator_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("ROOMSEPARATOR", CommandId::RoomSeparator, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `AREABOUNDARY <x1> <y1> <x2> <y2>` line.
    pub(crate) fn area_boundary_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_area_boundary_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("AREABOUNDARY", CommandId::AreaBoundary, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `PROPERTYLINE <x> <y> <width> <height>` line.
    pub(crate) fn property_line_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_property_line_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("PROPERTYLINE", CommandId::PropertyLine, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `KEYNOTE <x> <y> <key>` line.
    pub(crate) fn keynote_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_keynote_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("KEYNOTE", CommandId::Keynote, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
