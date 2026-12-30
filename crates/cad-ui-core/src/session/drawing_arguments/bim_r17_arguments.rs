//! The round-18 BIM typed lines: `KEYNOTEKEY ADD|DELETE|LIST`,
//! `SETTYPE <family> <type>` and `SPOTCOORDINATE <x> <y>`.
//!
//! * `KEYNOTEKEY` (also the bare selector) requests the report (`LIST`) when
//!   there is no argument. `ADD <key> <text...>` takes at least three tokens:
//!   the key is one token (trimmed `1..=64` characters without control
//!   characters or internal whitespace, `keynotekey.key`) and the remaining
//!   tokens joined by one space form the text (trimmed `1..=128` characters
//!   without control characters, `keynotekey.text`). `DELETE <key>` takes
//!   exactly two tokens (`keynotekey.key`). `LIST` takes no extra token
//!   (`keynotekey.payload`). Actions are case-insensitive; an unknown action
//!   refuses `keynotekey.action`. Key and text case is preserved.
//! * `SETTYPE <family> <type>` reuses `cad_app`'s two-field quoted grammar
//!   (identical to `FAMILYTYPEEDIT`: double quotes with `\"`/`\\` escapes,
//!   whitespace-separated fields, exactly two fields). A grammar refusal is
//!   reported under `settype.argument`; each trimmed field must be `1..=64`
//!   characters without control characters (`settype.family` / `settype.type`).
//!   Field case is preserved.
//! * `SPOTCOORDINATE <x> <y>` takes exactly two signed decimals; a count or
//!   number mismatch refuses `spotcoordinate.payload`.
//!
//! The host owns every semantic check (coordinate range, selection, family row
//! lookup, layer resolution and writes).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, KeynoteKeyInput, SetTypeInput, SpotCoordinateInput,
};

/// Longest accepted keynote key, in characters (after trimming).
const KEYNOTEKEY_KEY_MAX_CHARS: usize = 64;
/// Longest accepted keynote text, in characters (after trimming).
const KEYNOTEKEY_TEXT_MAX_CHARS: usize = 128;
/// Longest accepted `SETTYPE` family/type selector, in characters (trimmed).
const SETTYPE_FIELD_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate one keynote-library key: one token of `1..=64` characters without
/// control characters or internal whitespace; a refusal carries
/// `keynotekey.key`.
fn keynote_key_token(raw: &str, text: &str) -> Result<String, String> {
    let key = raw.trim();
    if key.is_empty()
        || key.chars().count() > KEYNOTEKEY_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "keynotekey.key: the key must be one token of 1..={KEYNOTEKEY_KEY_MAX_CHARS} \
             characters without control characters; got {text}"
        ));
    }
    Ok(key.to_string())
}

/// Validate one keynote-library display text: `1..=128` characters after
/// trimming, without control characters; a refusal carries `keynotekey.text`.
fn keynote_key_text(raw: &str, text: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty()
        || value.chars().count() > KEYNOTEKEY_TEXT_MAX_CHARS
        || has_control_character(value)
    {
        return Err(format!(
            "keynotekey.text: the text must be 1..={KEYNOTEKEY_TEXT_MAX_CHARS} characters \
             without control characters; got {text}"
        ));
    }
    Ok(value.to_string())
}

/// Parse one `KEYNOTEKEY [ADD <key> <text...>|DELETE <key>|LIST]` line.
pub(crate) fn parse_keynote_key_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(CommandPayload::Architecture(ArchCommand::KeynoteKey(
            KeynoteKeyInput {
                action: "LIST".to_string(),
                key: None,
                text: None,
            },
        )));
    }
    let action = parts[0].to_ascii_uppercase();
    let input = match action.as_str() {
        "ADD" => {
            if parts.len() < 3 {
                return Err(format!(
                    "keynotekey.payload: KEYNOTEKEY ADD takes <key> <text>; got {text}"
                ));
            }
            let key = keynote_key_token(parts[1], text)?;
            let value = keynote_key_text(&parts[2..].join(" "), text)?;
            KeynoteKeyInput {
                action,
                key: Some(key),
                text: Some(value),
            }
        }
        "DELETE" => {
            if parts.len() != 2 {
                return Err(format!(
                    "keynotekey.payload: KEYNOTEKEY DELETE takes exactly one key; got {text}"
                ));
            }
            let key = keynote_key_token(parts[1], text)?;
            KeynoteKeyInput {
                action,
                key: Some(key),
                text: None,
            }
        }
        "LIST" => {
            if parts.len() != 1 {
                return Err(format!(
                    "keynotekey.payload: KEYNOTEKEY LIST takes no argument; got {text}"
                ));
            }
            KeynoteKeyInput {
                action,
                key: None,
                text: None,
            }
        }
        _ => {
            return Err(format!(
                "keynotekey.action: unknown KEYNOTEKEY action {:?}; expected ADD, DELETE or LIST",
                parts[0]
            ))
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::KeynoteKey(input)))
}

/// Parse one `SETTYPE <family> <type>` line.
///
/// The two-field quoted grammar is `cad_app`'s exported parser (the same one
/// `FAMILYTYPEEDIT` uses for its fields); a grammar refusal is reported under
/// `settype.argument`. Each field is trimmed and validated to `1..=64`
/// characters without control characters (`settype.family` / `settype.type`).
pub(crate) fn parse_set_type_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let input = cad_app::parse_set_type_argument(argument)
        .map_err(|error| format!("settype.argument: {error}"))?;
    let family = set_type_field("family", &input.family, "settype.family", text)?;
    let type_name = set_type_field("type", &input.type_name, "settype.type", text)?;
    Ok(CommandPayload::Architecture(ArchCommand::SetType(
        SetTypeInput { family, type_name },
    )))
}

/// Validate one `SETTYPE` selector field (trimmed `1..=64` characters, no
/// control characters); a refusal carries `settype.family`/`settype.type`.
fn set_type_field(field: &str, raw: &str, marker: &str, text: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.chars().any(char::is_control)
        || value.is_empty()
        || value.chars().count() > SETTYPE_FIELD_MAX_CHARS
    {
        return Err(format!(
            "{marker}: the {field} must be 1..={SETTYPE_FIELD_MAX_CHARS} characters without \
             control characters; got {text}"
        ));
    }
    Ok(value.to_string())
}

/// Parse one `SPOTCOORDINATE <x> <y>` line.
pub(crate) fn parse_spot_coordinate_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "spotcoordinate.payload: SPOTCOORDINATE takes exactly two tokens <x> <y>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "spotcoordinate.payload: the x coordinate is not a number: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "spotcoordinate.payload: the y coordinate is not a number: {}",
            parts[1]
        )
    })?;
    Ok(CommandPayload::Architecture(ArchCommand::SpotCoordinate(
        SpotCoordinateInput { x, y },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `KEYNOTEKEY ...` line.
    pub(crate) fn keynote_key_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_keynote_key_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("KEYNOTEKEY", CommandId::KeynoteKey, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SETTYPE <family> <type>` line.
    pub(crate) fn set_type_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_set_type_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SETTYPE", CommandId::SetType, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SPOTCOORDINATE <x> <y>` line.
    pub(crate) fn spot_coordinate_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_spot_coordinate_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("SPOTCOORDINATE", CommandId::SpotCoordinate, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
