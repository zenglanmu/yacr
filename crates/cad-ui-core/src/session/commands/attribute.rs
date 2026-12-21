//! Typed command lines for the block-attribute family (ADR-0055 M3).
//!
//! The parsers are pure syntax: they return the same [`cad_app`] payload the
//! command layer validates, or `None` outside the grammar. The application is
//! always the semantic authority (unknown block/tag, constants, locked
//! positions, the selection and every limit are re-checked there).
//!
//! Grammar summary:
//!
//! * `ATTDEF` / `-ATTDEF` / `ATTREDEF`
//!   <block> <tag> <default> [PROMPT <text>] [POSITION <x> <y> [<z>]]
//!   [HEIGHT <h>] [ROTATION <degrees>] [STYLE <name>]
//!   [JUSTIFY <left|center|right> <baseline|bottom|middle|top>] [ORDER <n>]
//!   [WIDTH <factor>] [WRAP <width>] [OBLIQUE <degrees>] [CONSTANT]
//!   [INVISIBLE] [VERIFY] [PRESET] [LOCK] [ANNOTATIVE] [BACKWARDS]
//!   [UPSIDE_DOWN] [MULTILINE ON|OFF]`
//!
//!   `MULTI`/`MULTILINE` without a boolean operand also enables the
//!   multi-line flag. `-ATTDEF` and `ATTREDEF` share this grammar. The
//!   multi-line content is the default/value (`\P` separates lines) and the
//!   existing `WIDTH`/`WRAP`/`HEIGHT`/`STYLE`/`JUSTIFY` options style the
//!   embedded MTEXT layout.
//! * `ATTEDIT` / `-ATTEDIT` / `ATTIPEDIT` / `GATTE <block> <tag> <value>`
//! * `EATTEDIT <block> <tag>=<value> [<tag>=<value> ...]
//!   [POSITION <x> <y> [<z>]] [HEIGHT <h>] [ROTATION <degrees>]
//!   [STYLE <name>] [JUSTIFY <h> <v>] [WIDTH <factor>]
//!   [OBLIQUE <degrees>] [WRAP <width>] [ANNOTATIVE ON|OFF]
//!   [BACKWARDS ON|OFF] [UPSIDE_DOWN ON|OFF]
//!   [LAYER <name>] [COLOR <token>] [LINETYPE <token>] [LINEWEIGHT <token>]`
//! * `ATTSYNC <block>`
//! * `BATTORDER <block> <tag>,<tag>,...`
//! * `BATTMAN EDIT <block> <tag> [TAG <new-tag>] [PROMPT <text>]
//!   [DEFAULT <text>] [MODES <mode>[,<mode>...]]` and
//!   `BATTMAN REMOVE <block> <tag>`, `BATTMAN APPLY <block>` and
//!   `BATTMAN SETTINGS APPLY ON|OFF`
//! * `ATTDISP NORMAL|ON|OFF`
//!
//! Blocks, tags and values may be double-quoted when they contain whitespace;
//! an unbalanced quote is outside the grammar.

use cad_app::{
    AttributeAssignment, AttributeCommand, AttributeDefinitionCommand, AttributeDisplayMode,
    AttributeEditCommand, AttributeEditScope, AttributeManagerApplyCommand,
    AttributeManagerEditCommand, AttributeManagerRemoveCommand, AttributeOrderCommand,
    AttributeSyncCommand,
};
use cad_domain::{AttributeFlags, Point3, TextAlignH, TextAlignV};

pub const ATTDEF_SELECTOR: &str = "ATTDEF";
pub const DASH_ATTDEF_SELECTOR: &str = "-ATTDEF";
pub const ATTEDIT_SELECTOR: &str = "ATTEDIT";
pub const DASH_ATTEDIT_SELECTOR: &str = "-ATTEDIT";
pub const EATTEDIT_SELECTOR: &str = "EATTEDIT";
pub const ATTIPEDIT_SELECTOR: &str = "ATTIPEDIT";
pub const GATTE_SELECTOR: &str = "GATTE";
pub const ATTSYNC_SELECTOR: &str = "ATTSYNC";
pub const ATTREDEF_SELECTOR: &str = "ATTREDEF";
pub const BATTORDER_SELECTOR: &str = "BATTORDER";
/// `BATTMAN EDIT|REMOVE|APPLY|SETTINGS ...`: the typed manager writes and the
/// session switch. A bare `BATTMAN` stays the read-only report and the chrome's
/// manager dialog.
pub const BATTMAN_SELECTOR: &str = "BATTMAN";
pub const ATTDISP_SELECTOR: &str = "ATTDISP";
/// `ATTOUT <path.csv>`: export the selected `INSERT`s' attribute values.
pub const ATTOUT_SELECTOR: &str = "ATTOUT";
/// `ATTIN <path.csv>`: import attribute values from one CSV file.
pub const ATTIN_SELECTOR: &str = "ATTIN";

mod attribute_csv;
pub use attribute_csv::{
    attribute_file_path_reason, parse_attribute_csv, parse_attribute_file_argument,
    write_attribute_csv, AttributeCsvError, AttributeCsvRow, ATTRIBUTE_CSV_HEADER,
};

/// Parse the definition grammar shared by `ATTDEF`, `-ATTDEF` and `ATTREDEF`.
pub fn parse_attribute_definition(argument: &str) -> Option<AttributeDefinitionCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() < 3 {
        return None;
    }
    let mut payload = AttributeDefinitionCommand {
        block: tokens[0].clone(),
        tag: tokens[1].clone(),
        default_value: tokens[2].clone(),
        ..AttributeDefinitionCommand::default()
    };
    if payload.block.trim().is_empty() || payload.tag.trim().is_empty() {
        return None;
    }
    let mut index = 3;
    while index < tokens.len() {
        let keyword = tokens[index].to_ascii_uppercase();
        index += 1;
        match keyword.as_str() {
            "PROMPT" => {
                payload.prompt = tokens.get(index)?.clone();
                index += 1;
            }
            "POSITION" => {
                let x = parse_number(tokens.get(index)?)?;
                let y = parse_number(tokens.get(index + 1)?)?;
                index += 2;
                let z = if index < tokens.len() && !is_option(&tokens[index]) {
                    let z = parse_number(&tokens[index])?;
                    index += 1;
                    z
                } else {
                    0.0
                };
                payload.position = Point3 { x, y, z };
            }
            "HEIGHT" => {
                payload.height = parse_number(tokens.get(index)?)?;
                index += 1;
            }
            "ROTATION" => {
                payload.rotation = parse_number(tokens.get(index)?)?.to_radians();
                index += 1;
            }
            "ORDER" => {
                payload.order = Some(tokens.get(index)?.parse::<u32>().ok()?);
                index += 1;
            }
            "WIDTH" => {
                payload.width_factor = parse_number(tokens.get(index)?)?;
                index += 1;
            }
            "WRAP" => {
                payload.wrap_width = Some(parse_number(tokens.get(index)?)?);
                index += 1;
            }
            "OBLIQUE" => {
                payload.oblique = parse_number(tokens.get(index)?)?.to_radians();
                index += 1;
            }
            "BACKWARDS" => {
                payload.backwards = true;
            }
            "UPSIDE_DOWN" | "UPSIDEDOWN" => {
                payload.upside_down = true;
            }
            "MULTILINE" | "MULTI" => {
                // Bare `MULTILINE` or explicit `MULTILINE ON|OFF`.
                if let Some(next) = tokens.get(index) {
                    if let Some(value) = parse_boolean(next) {
                        payload.flags.multiple_lines = value;
                        index += 1;
                        continue;
                    }
                }
                payload.flags.multiple_lines = true;
            }
            "STYLE" => {
                let name = tokens.get(index)?.clone();
                if name.trim().is_empty() {
                    return None;
                }
                payload.style = Some(name);
                index += 1;
            }
            "JUSTIFY" => {
                payload.h_align = parse_align_h(tokens.get(index)?)?;
                payload.v_align = parse_align_v(tokens.get(index + 1)?)?;
                index += 2;
            }
            "CONSTANT" => payload.flags.constant = true,
            "INVISIBLE" => payload.flags.invisible = true,
            "VERIFY" => payload.flags.verify = true,
            "PRESET" => payload.flags.preset = true,
            "LOCK" | "LOCKPOSITION" => payload.flags.locked_position = true,
            "ANNOTATIVE" => payload.flags.annotative = true,
            _ => return None,
        }
    }
    if !(payload.height.is_finite() && payload.height > 0.0) {
        return None;
    }
    if !(payload.width_factor.is_finite() && payload.width_factor > 0.0) {
        return None;
    }
    if let Some(width) = payload.wrap_width {
        if !(width.is_finite() && width > 0.0) {
            return None;
        }
    }
    if !(payload.position.x.is_finite()
        && payload.position.y.is_finite()
        && payload.position.z.is_finite()
        && payload.rotation.is_finite()
        && payload.oblique.is_finite())
    {
        return None;
    }
    Some(payload)
}

/// Parse one simple value edit (`<block> <tag> <value>`).
pub fn parse_attribute_edit(
    argument: &str,
    scope: AttributeEditScope,
) -> Option<AttributeEditCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() != 3 {
        return None;
    }
    if tokens[0].trim().is_empty() || tokens[1].trim().is_empty() {
        return None;
    }
    Some(AttributeEditCommand {
        block: tokens[0].clone(),
        assignments: vec![AttributeAssignment {
            tag: tokens[1].clone(),
            value: tokens[2].clone(),
        }],
        scope,
        ..AttributeEditCommand::default()
    })
}

/// Parse the enhanced (`EATTEDIT`) multi-assignment/placement grammar.
pub fn parse_eattedit(argument: &str) -> Option<AttributeEditCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() < 2 {
        return None;
    }
    let mut edit = AttributeEditCommand {
        block: tokens[0].clone(),
        assignments: Vec::new(),
        scope: AttributeEditScope::Selection,
        ..AttributeEditCommand::default()
    };
    if edit.block.trim().is_empty() {
        return None;
    }
    let mut index = 1;
    let mut saw_assignment = false;
    while index < tokens.len() {
        let token = &tokens[index];
        let upper = token.to_ascii_uppercase();
        match upper.as_str() {
            "POSITION" => {
                let x = parse_number(tokens.get(index + 1)?)?;
                let y = parse_number(tokens.get(index + 2)?)?;
                index += 3;
                let z = if index < tokens.len() && !is_option(&tokens[index]) {
                    let z = parse_number(&tokens[index])?;
                    index += 1;
                    z
                } else {
                    0.0
                };
                edit.position = Some(Point3 { x, y, z });
            }
            "HEIGHT" => {
                edit.height = Some(parse_number(tokens.get(index + 1)?)?);
                index += 2;
            }
            "ROTATION" => {
                edit.rotation = Some(parse_number(tokens.get(index + 1)?)?.to_radians());
                index += 2;
            }
            "STYLE" => {
                let name = tokens.get(index + 1)?.clone();
                if name.trim().is_empty() {
                    return None;
                }
                edit.style = Some(name);
                index += 2;
            }
            "JUSTIFY" => {
                edit.h_align = Some(parse_align_h(tokens.get(index + 1)?)?);
                edit.v_align = Some(parse_align_v(tokens.get(index + 2)?)?);
                index += 3;
            }
            "WIDTH" => {
                let width = parse_number(tokens.get(index + 1)?)?;
                if width <= 0.0 {
                    return None;
                }
                edit.width_factor = Some(width);
                index += 2;
            }
            "OBLIQUE" => {
                edit.oblique = Some(parse_number(tokens.get(index + 1)?)?.to_radians());
                index += 2;
            }
            "WRAP" => {
                let width = parse_number(tokens.get(index + 1)?)?;
                if width < 0.0 {
                    return None;
                }
                edit.wrap_width = Some(width);
                index += 2;
            }
            "ANNOTATIVE" => {
                edit.annotative = Some(parse_boolean(tokens.get(index + 1)?)?);
                index += 2;
            }
            "BACKWARDS" => {
                edit.backwards = Some(parse_boolean(tokens.get(index + 1)?)?);
                index += 2;
            }
            "UPSIDE_DOWN" | "UPSIDEDOWN" => {
                edit.upside_down = Some(parse_boolean(tokens.get(index + 1)?)?);
                index += 2;
            }
            "LAYER" => {
                let name = tokens.get(index + 1)?.clone();
                if name.trim().is_empty() {
                    return None;
                }
                edit.layer = Some(name);
                index += 2;
            }
            "COLOR" => {
                let token = tokens.get(index + 1)?.clone();
                if token.trim().is_empty() {
                    return None;
                }
                edit.color = Some(token);
                index += 2;
            }
            "LINETYPE" => {
                let token = tokens.get(index + 1)?.clone();
                if token.trim().is_empty() {
                    return None;
                }
                edit.linetype = Some(token);
                index += 2;
            }
            "LINEWEIGHT" => {
                let token = tokens.get(index + 1)?.clone();
                if token.trim().is_empty() {
                    return None;
                }
                edit.lineweight = Some(token);
                index += 2;
            }
            _ => {
                let (tag, value) = token.split_once('=')?;
                if tag.trim().is_empty() {
                    return None;
                }
                saw_assignment = true;
                edit.assignments.push(AttributeAssignment {
                    tag: tag.to_string(),
                    value: value.to_string(),
                });
                index += 1;
            }
        }
    }
    if !saw_assignment {
        return None;
    }
    if let Some(height) = edit.height {
        if !(height.is_finite() && height > 0.0) {
            return None;
        }
    }
    if edit.rotation.is_some_and(|rotation| !rotation.is_finite()) {
        return None;
    }
    Some(edit)
}

/// Parse `ATTSYNC <block>`.
pub fn parse_attribute_sync(argument: &str) -> Option<AttributeSyncCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() != 1 || tokens[0].trim().is_empty() {
        return None;
    }
    Some(AttributeSyncCommand {
        block: tokens[0].clone(),
    })
}

/// Parse `BATTORDER <block> <tag>,<tag>,...` (comma- and/or whitespace-separated).
pub fn parse_attribute_order(argument: &str) -> Option<AttributeOrderCommand> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() < 2 {
        return None;
    }
    let mut tags = Vec::new();
    for part in tokens[1..].join(" ").split(',') {
        let tag = part.trim();
        if tag.is_empty() {
            return None;
        }
        tags.push(tag.to_string());
    }
    if tags.is_empty() {
        return None;
    }
    Some(AttributeOrderCommand {
        block: tokens[0].clone(),
        tags,
    })
}

/// Parse `BATTMAN EDIT ...` / `BATTMAN REMOVE ...` / `BATTMAN APPLY ...`.
///
/// The bare selector keeps the report/dialog path; only the two subcommand
/// spellings plus `APPLY <block>` are typed payloads. `SETTINGS APPLY ON|OFF`
/// is the session switch and is parsed by [`parse_battman_settings`]; every
/// unmodelled option or mode token is outside the grammar (`None`), so it can
/// never reach a write.
pub fn parse_battman(argument: &str) -> Option<AttributeCommand> {
    let tokens = split_quoted_tokens(argument)?;
    let first = tokens.first()?;
    let rest = &tokens[1..];
    match first.to_ascii_uppercase().as_str() {
        "EDIT" => parse_battman_edit_tokens(rest).map(AttributeCommand::ManagerEdit),
        "REMOVE" => parse_battman_remove_tokens(rest).map(AttributeCommand::ManagerRemove),
        "APPLY" => parse_battman_apply_tokens(rest).map(AttributeCommand::ManagerApply),
        _ => None,
    }
}

/// Parse the session-only `BATTMAN SETTINGS APPLY ON|OFF` switch.
///
/// The switch gates `BATTMAN APPLY` (the manager's Apply action); `ATTSYNC`
/// deliberately ignores it. It is session state, not drawing data: no
/// document write, revision or undo step. `None` means the line is not this
/// exact form (including a malformed or unmodelled settings line).
pub fn parse_battman_settings(argument: &str) -> Option<bool> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() != 3 {
        return None;
    }
    if !tokens[0].eq_ignore_ascii_case("SETTINGS") || !tokens[1].eq_ignore_ascii_case("APPLY") {
        return None;
    }
    match tokens[2].to_ascii_uppercase().as_str() {
        "ON" => Some(true),
        "OFF" => Some(false),
        _ => None,
    }
}

/// Parse the subcommand part of `BATTMAN EDIT <block> <tag> [options]`.
pub fn parse_battman_edit(argument: &str) -> Option<AttributeManagerEditCommand> {
    let tokens = split_quoted_tokens(argument)?;
    parse_battman_edit_tokens(&tokens)
}

/// Parse `BATTMAN REMOVE <block> <tag>`.
pub fn parse_battman_remove(argument: &str) -> Option<AttributeManagerRemoveCommand> {
    let tokens = split_quoted_tokens(argument)?;
    parse_battman_remove_tokens(&tokens)
}

fn parse_battman_edit_tokens(tokens: &[String]) -> Option<AttributeManagerEditCommand> {
    if tokens.len() < 2 {
        return None;
    }
    if tokens[0].trim().is_empty() || tokens[1].trim().is_empty() {
        return None;
    }
    let mut edit = AttributeManagerEditCommand {
        block: tokens[0].clone(),
        tag: tokens[1].clone(),
        new_tag: None,
        prompt: None,
        default_value: None,
        flags: None,
    };
    let mut index = 2;
    let mut saw_field = false;
    while index < tokens.len() {
        let option = tokens[index].to_ascii_uppercase();
        index += 1;
        match option.as_str() {
            "TAG" => {
                if edit.new_tag.is_some() {
                    return None;
                }
                let tag = tokens.get(index)?.trim();
                if tag.is_empty() {
                    return None;
                }
                edit.new_tag = Some(tokens[index].clone());
                index += 1;
                saw_field = true;
            }
            "PROMPT" => {
                if edit.prompt.is_some() {
                    return None;
                }
                // An explicit `""` token clears the prompt; it is a real value,
                // not a missing one.
                edit.prompt = Some(tokens.get(index)?.clone());
                index += 1;
                saw_field = true;
            }
            "DEFAULT" => {
                if edit.default_value.is_some() {
                    return None;
                }
                edit.default_value = Some(tokens.get(index)?.clone());
                index += 1;
                saw_field = true;
            }
            "MODES" => {
                if edit.flags.is_some() {
                    return None;
                }
                edit.flags = Some(parse_attribute_modes(tokens.get(index)?)?);
                index += 1;
                saw_field = true;
            }
            _ => return None,
        }
    }
    saw_field.then_some(edit)
}

fn parse_battman_remove_tokens(tokens: &[String]) -> Option<AttributeManagerRemoveCommand> {
    if tokens.len() != 2 {
        return None;
    }
    if tokens[0].trim().is_empty() || tokens[1].trim().is_empty() {
        return None;
    }
    Some(AttributeManagerRemoveCommand {
        block: tokens[0].clone(),
        tag: tokens[1].clone(),
    })
}

/// Parse `BATTMAN APPLY <block>`: exactly one non-empty block name.
fn parse_battman_apply_tokens(tokens: &[String]) -> Option<AttributeManagerApplyCommand> {
    if tokens.len() != 1 || tokens[0].trim().is_empty() {
        return None;
    }
    Some(AttributeManagerApplyCommand {
        block: tokens[0].clone(),
    })
}

/// Decode the complete `MODES` list into the seven real flag bits.
///
/// `NONE` alone clears every mode; otherwise the listed modes are exactly the
/// ones set. `MULTILINE`/`MULTIPLE` set the minor-74 multi-line flag; any
/// unmodelled token is outside the grammar and refused.
fn parse_attribute_modes(list: &str) -> Option<AttributeFlags> {
    let parts: Vec<&str> = list.split(',').map(str::trim).collect();
    if parts.is_empty() || parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    if parts.len() == 1 && parts[0].eq_ignore_ascii_case("NONE") {
        return Some(AttributeFlags::default());
    }
    let mut flags = AttributeFlags::default();
    for part in parts {
        match part.to_ascii_uppercase().as_str() {
            "INVISIBLE" => flags.invisible = true,
            "CONSTANT" => flags.constant = true,
            "VERIFY" => flags.verify = true,
            "PRESET" => flags.preset = true,
            "LOCK" | "LOCKPOSITION" => flags.locked_position = true,
            "ANNOTATIVE" => flags.annotative = true,
            "MULTILINE" | "MULTIPLE" | "MULTI" => flags.multiple_lines = true,
            _ => return None,
        }
    }
    Some(flags)
}

/// Parse `ATTDISP NORMAL|ON|OFF`.
pub fn parse_attribute_display(argument: &str) -> Option<AttributeDisplayMode> {
    match argument.trim().to_ascii_uppercase().as_str() {
        "NORMAL" | "N" => Some(AttributeDisplayMode::Normal),
        "ON" => Some(AttributeDisplayMode::On),
        "OFF" => Some(AttributeDisplayMode::Off),
        _ => None,
    }
}

/// The stable rejection reason for an attribute command line outside its grammar.
pub fn invalid_attribute_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported or malformed {selector} argument in `{}`; type the documented `{selector}` \
         form and nothing was changed",
        text.trim()
    )
}

fn parse_number(text: &str) -> Option<f64> {
    let value = text.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

fn parse_boolean(text: &str) -> Option<bool> {
    match text.to_ascii_uppercase().as_str() {
        "ON" | "TRUE" | "1" | "YES" => Some(true),
        "OFF" | "FALSE" | "0" | "NO" => Some(false),
        _ => None,
    }
}

fn parse_align_h(text: &str) -> Option<TextAlignH> {
    match text.to_ascii_uppercase().as_str() {
        "LEFT" | "L" => Some(TextAlignH::Left),
        "CENTER" | "CENTRE" | "CENTERED" | "C" => Some(TextAlignH::Center),
        "RIGHT" | "R" => Some(TextAlignH::Right),
        _ => None,
    }
}

fn parse_align_v(text: &str) -> Option<TextAlignV> {
    match text.to_ascii_uppercase().as_str() {
        "BASELINE" | "BASE" | "B" => Some(TextAlignV::Baseline),
        "BOTTOM" => Some(TextAlignV::Bottom),
        "MIDDLE" | "MID" | "M" => Some(TextAlignV::Middle),
        "TOP" | "T" => Some(TextAlignV::Top),
        _ => None,
    }
}

/// Whether a token starts an option rather than an optional coordinate.
fn is_option(token: &str) -> bool {
    matches!(
        token.to_ascii_uppercase().as_str(),
        "PROMPT"
            | "POSITION"
            | "HEIGHT"
            | "ROTATION"
            | "ORDER"
            | "WIDTH"
            | "WRAP"
            | "OBLIQUE"
            | "BACKWARDS"
            | "UPSIDE_DOWN"
            | "UPSIDEDOWN"
            | "MULTILINE"
            | "MULTI"
            | "STYLE"
            | "JUSTIFY"
            | "ANNOTATIVE"
            | "LAYER"
            | "COLOR"
            | "LINETYPE"
            | "LINEWEIGHT"
            | "CONSTANT"
            | "INVISIBLE"
            | "VERIFY"
            | "PRESET"
            | "LOCK"
            | "LOCKPOSITION"
    )
}

use super::arguments::split_quoted_tokens;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_definition_grammar_parses_options_and_quotes() {
        let payload = parse_attribute_definition(
            "TITLE ROOM \"A 101\" PROMPT \"Room?\" POSITION 1 2 3 HEIGHT 2.5 ROTATION 90 ORDER 4 CONSTANT LOCK",
        )
        .expect("grammar");
        assert_eq!(payload.block, "TITLE");
        assert_eq!(payload.tag, "ROOM");
        assert_eq!(payload.default_value, "A 101");
        assert_eq!(payload.prompt, "Room?");
        assert_eq!(
            payload.position,
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            }
        );
        assert_eq!(payload.height, 2.5);
        assert!((payload.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(payload.order, Some(4));
        assert!(payload.flags.constant);
        assert!(payload.flags.locked_position);
        assert!(!payload.flags.invisible);
        assert!(!payload.flags.multiple_lines);

        let multiline = parse_attribute_definition("TITLE ROOM \"A\\P B\" MULTILINE ON WRAP 10")
            .expect("grammar");
        assert!(multiline.flags.multiple_lines);
        assert_eq!(multiline.wrap_width, Some(10.0));
        assert!(
            parse_attribute_definition("TITLE ROOM A MULTI")
                .expect("bare MULTI")
                .flags
                .multiple_lines
        );
        assert!(
            !parse_attribute_definition("TITLE ROOM A MULTILINE OFF")
                .expect("MULTILINE OFF")
                .flags
                .multiple_lines
        );
    }

    #[test]
    fn attribute_definition_grammar_rejects_malformed_lines() {
        for text in [
            "",
            "TITLE",
            "TITLE ROOM",
            "TITLE ROOM A HEIGHT 0",
            "TITLE ROOM A HEIGHT -1",
            "TITLE ROOM A POSITION 1",
            "TITLE ROOM A UNKNOWN",
            "TITLE ROOM A ORDER x",
        ] {
            assert_eq!(parse_attribute_definition(text), None, "{text}");
        }
    }

    #[test]
    fn attribute_edit_grammars_bind_the_selector_scope() {
        let edit = parse_attribute_edit("TITLE ROOM \"B 2\"", AttributeEditScope::Selection)
            .expect("simple edit");
        assert_eq!(edit.scope, AttributeEditScope::Selection);
        assert_eq!(edit.assignments[0].value, "B 2");
        let global = parse_attribute_edit("TITLE ROOM B", AttributeEditScope::AllInstances)
            .expect("global edit");
        assert_eq!(global.scope, AttributeEditScope::AllInstances);
        assert!(parse_attribute_edit("TITLE ROOM", AttributeEditScope::Selection).is_none());
        let enhanced = parse_eattedit("TITLE ROOM=B FLOOR=2 POSITION 1 2 HEIGHT 3 ROTATION 45")
            .expect("enhanced");
        assert_eq!(enhanced.assignments.len(), 2);
        assert_eq!(
            enhanced.position,
            Some(Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0
            })
        );
        assert_eq!(enhanced.height, Some(3.0));
        assert!(enhanced.rotation.is_some());
        assert!(parse_eattedit("TITLE ROOM").is_none());
    }

    #[test]
    fn attribute_report_grammars_and_display_modes() {
        assert_eq!(parse_attribute_sync("TITLE").expect("sync").block, "TITLE");
        assert_eq!(
            parse_attribute_order("TITLE B,A").expect("order").tags,
            vec!["B".to_string(), "A".to_string()]
        );
        assert_eq!(
            parse_attribute_order("TITLE B, A").expect("order").tags,
            vec!["B".to_string(), "A".to_string()]
        );
        assert_eq!(parse_attribute_order("TITLE"), None);
        assert_eq!(parse_attribute_order("TITLE B,,A"), None);
        assert_eq!(
            parse_attribute_display("normal"),
            Some(AttributeDisplayMode::Normal)
        );
        assert_eq!(
            parse_attribute_display("ON"),
            Some(AttributeDisplayMode::On)
        );
        assert_eq!(
            parse_attribute_display("off"),
            Some(AttributeDisplayMode::Off)
        );
        assert_eq!(parse_attribute_display("maybe"), None);
    }

    #[test]
    fn attribute_selectors_are_admitted_argument_rows() {
        for selector in [
            ATTDEF_SELECTOR,
            DASH_ATTDEF_SELECTOR,
            ATTEDIT_SELECTOR,
            DASH_ATTEDIT_SELECTOR,
            EATTEDIT_SELECTOR,
            ATTIPEDIT_SELECTOR,
            GATTE_SELECTOR,
            ATTSYNC_SELECTOR,
            ATTREDEF_SELECTOR,
            BATTORDER_SELECTOR,
            BATTMAN_SELECTOR,
            ATTDISP_SELECTOR,
            ATTOUT_SELECTOR,
            ATTIN_SELECTOR,
        ] {
            assert!(
                crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
                "{selector}"
            );
        }
    }

    #[test]
    fn attdef_style_justify_and_eattedit_text_options_parse_into_the_payload() {
        let definition = parse_attribute_definition(
            "TITLE ROOM A STYLE Header JUSTIFY CENTER MIDDLE POSITION 1 2 STYLE Header",
        )
        .expect("definition grammar");
        assert_eq!(definition.style.as_deref(), Some("Header"));
        assert_eq!(definition.h_align, TextAlignH::Center);
        assert_eq!(definition.v_align, TextAlignV::Middle);
        assert_eq!(
            definition.position.z, 0.0,
            "a following option is not a z coordinate"
        );

        let edit = parse_eattedit(
            "TITLE ROOM=B STYLE Header JUSTIFY RIGHT TOP HEIGHT 3.5 ROTATION 45 WIDTH 0.8 \
             OBLIQUE 15 WRAP 10 ANNOTATIVE ON LAYER DETAIL COLOR #ff0000 LINETYPE DASHED \
             LINEWEIGHT 0.35 BACKWARDS ON UPSIDE_DOWN OFF",
        )
        .expect("enhanced grammar");
        assert_eq!(edit.style.as_deref(), Some("Header"));
        assert_eq!(edit.h_align, Some(TextAlignH::Right));
        assert_eq!(edit.v_align, Some(TextAlignV::Top));
        assert_eq!(edit.height, Some(3.5));
        assert!((edit.rotation.expect("rotation") - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert_eq!(edit.width_factor, Some(0.8));
        assert!((edit.oblique.expect("oblique") - 15.0_f64.to_radians()).abs() < 1e-12);
        assert_eq!(edit.wrap_width, Some(10.0));
        assert_eq!(edit.annotative, Some(true));
        assert_eq!(edit.layer.as_deref(), Some("DETAIL"));
        assert_eq!(edit.color.as_deref(), Some("#ff0000"));
        assert_eq!(edit.linetype.as_deref(), Some("DASHED"));
        assert_eq!(edit.lineweight.as_deref(), Some("0.35"));
        assert_eq!(edit.backwards, Some(true));
        assert_eq!(edit.upside_down, Some(false));
        assert!(edit.has_option_edits());

        // WRAP 0 is the documented clear form; the parser accepts it.
        assert_eq!(
            parse_eattedit("TITLE ROOM=B WRAP 0").and_then(|edit| edit.wrap_width),
            Some(0.0)
        );
        // Unknown justification, missing values and non-positive metrics are
        // outside the grammar.
        for text in [
            "TITLE ROOM=B JUSTIFY SIDEWAYS MIDDLE",
            "TITLE ROOM=B JUSTIFY CENTER SIDEWAYS",
            "TITLE ROOM=B STYLE",
            "TITLE ROOM=B WIDTH 0",
            "TITLE ROOM=B WRAP -1",
            "TITLE ROOM=B ANNOTATIVE MAYBE",
            "TITLE ROOM=B LAYER",
            "TITLE ROOM=B COLOR",
            "TITLE ROOM=B LINETYPE",
            "TITLE ROOM=B LINEWEIGHT",
            "TITLE ROOM=B BACKWARDS",
            "TITLE ROOM=B BACKWARDS MAYBE",
            "TITLE ROOM=B UPSIDE_DOWN",
            "TITLE ROOM=B UPSIDE_DOWN MAYBE",
            "TITLE ROOM=B UPSIDEDOWN MAYBE",
        ] {
            assert_eq!(parse_eattedit(text), None, "{text}");
        }
        // Both generation-flag spellings parse an ON/OFF boolean.
        let generation = parse_eattedit("TITLE ROOM=B BACKWARDS OFF UPSIDEDOWN ON")
            .expect("generation-flag grammar");
        assert_eq!(generation.backwards, Some(false));
        assert_eq!(generation.upside_down, Some(true));
        assert!(generation.has_option_edits());
        let definition_generation =
            parse_attribute_definition("TITLE ROOM A BACKWARDS UPSIDE_DOWN")
                .expect("definition generation flags");
        assert!(definition_generation.backwards);
        assert!(definition_generation.upside_down);
        assert_eq!(
            parse_attribute_definition("TITLE ROOM A JUSTIFY SIDEWAYS MIDDLE"),
            None
        );
        assert_eq!(parse_attribute_definition("TITLE ROOM A STYLE"), None);
    }

    #[test]
    fn battman_edit_and_remove_grammars_decode_the_definition_patch() {
        let edit = parse_battman_edit(
            "TITLE ROOM TAG \"ROOM NAME\" PROMPT \"Which room?\" DEFAULT \"A 101\" \
             MODES INVISIBLE,VERIFY,LOCK,ANNOTATIVE",
        )
        .expect("edit grammar");
        assert_eq!(edit.block, "TITLE");
        assert_eq!(edit.tag, "ROOM");
        assert_eq!(edit.new_tag.as_deref(), Some("ROOM NAME"));
        assert_eq!(edit.prompt.as_deref(), Some("Which room?"));
        assert_eq!(edit.default_value.as_deref(), Some("A 101"));
        let flags = edit.flags.expect("modes decoded");
        assert!(flags.invisible && flags.verify && flags.locked_position && flags.annotative);
        assert!(!flags.constant && !flags.preset);
        assert!(!flags.multiple_lines);
        let multiline = parse_battman_edit("TITLE ROOM MODES INVISIBLE,MULTILINE").expect("modes");
        assert!(multiline.flags.expect("modes").multiple_lines);

        // Explicit empty prompt/default clear the stored text; `MODES NONE`
        // clears every flag.
        let cleared = parse_battman_edit("TITLE ROOM PROMPT \"\" DEFAULT \"\" MODES NONE")
            .expect("clearing grammar");
        assert_eq!(cleared.prompt.as_deref(), Some(""));
        assert_eq!(cleared.default_value.as_deref(), Some(""));
        assert_eq!(cleared.flags, Some(AttributeFlags::default()));
        assert_eq!(cleared.new_tag, None);

        let remove = parse_battman_remove("TITLE \"ROOM NAME\"").expect("remove grammar");
        assert_eq!(remove.block, "TITLE");
        assert_eq!(remove.tag, "ROOM NAME");
        assert!(matches!(
            parse_battman("REMOVE TITLE ROOM"),
            Some(AttributeCommand::ManagerRemove(_))
        ));
        assert!(matches!(
            parse_battman("EDIT TITLE ROOM TAG ROOM2"),
            Some(AttributeCommand::ManagerEdit(_))
        ));
        // `BATTMAN APPLY <block>`: the manager's Apply action.
        let apply = parse_battman("APPLY TITLE").expect("apply grammar");
        assert!(
            matches!(
                apply,
                AttributeCommand::ManagerApply(ref payload) if payload.block == "TITLE"
            ),
            "{apply:?}"
        );
        let spaced = parse_battman("APPLY \"My Block\"").expect("quoted apply grammar");
        assert!(matches!(
            spaced,
            AttributeCommand::ManagerApply(ref payload) if payload.block == "My Block"
        ));
        // `BATTMAN SETTINGS APPLY ON|OFF`: the session-only switch. It is not a
        // command payload (nothing is written to the drawing).
        assert_eq!(parse_battman_settings("SETTINGS APPLY ON"), Some(true));
        assert_eq!(parse_battman_settings("settings apply off"), Some(false));
        assert_eq!(parse_battman_settings("settings APPLY On"), Some(true));
        assert_eq!(parse_battman("SETTINGS APPLY ON"), None);
    }

    #[test]
    fn battman_grammar_refuses_unmodelled_or_malformed_forms() {
        for text in [
            "",
            "EDIT",
            "EDIT TITLE",
            "EDIT TITLE ROOM",
            "EDIT \"\" ROOM TAG X",
            "EDIT TITLE ROOM TAG",
            "EDIT TITLE \"\" TAG X",
            "EDIT TITLE ROOM TAG A TAG B",
            "EDIT TITLE ROOM PROMPT A PROMPT B",
            "EDIT TITLE ROOM MODES",
            "EDIT TITLE ROOM MODES NONE,VERIFY",
            "EDIT TITLE ROOM MULTILINE",
            "EDIT TITLE ROOM UNKNOWN X",
            "REMOVE",
            "REMOVE TITLE",
            "REMOVE TITLE ROOM EXTRA",
            "REMOVE \"\" ROOM",
            "REMOVE TITLE \"\"",
            "APPLY",
            "APPLY TITLE EXTRA",
            "APPLY \"\"",
            "SETTINGS",
            "SETTINGS APPLY",
            "SETTINGS APPLY MAYBE",
            "SETTINGS APPLY ON EXTRA",
            "SETTINGS NOPE ON",
            "SETTINGS APPLY ON,OFF",
            "LIST TITLE ROOM",
        ] {
            assert_eq!(parse_battman(text), None, "{text}");
            assert_eq!(parse_battman_settings(text), None, "{text}");
        }
        // An unbalanced quote is outside every grammar.
        assert_eq!(parse_battman("EDIT TITLE ROOM PROMPT \"oops"), None);
        assert_eq!(parse_battman_settings("SETTINGS APPLY \"ON"), None);
    }

    #[test]
    fn battman_typed_lines_reach_the_argument_splitter_while_bare_battman_stays_name_only() {
        // The selector is admitted as an argument-taking base name; the tail
        // (including subcommand case) reaches `parse_battman` verbatim.
        assert_eq!(
            crate::session::typed_command_argument("BATTMAN EDIT TITLE ROOM TAG ROOM2"),
            Some(("BATTMAN", "EDIT TITLE ROOM TAG ROOM2"))
        );
        assert_eq!(
            crate::session::typed_command_argument("battman REMOVE title room"),
            Some(("BATTMAN", "REMOVE title room"))
        );
        assert_eq!(
            crate::session::typed_command_argument("BATTMAN APPLY TITLE"),
            Some(("BATTMAN", "APPLY TITLE"))
        );
        assert_eq!(
            crate::session::typed_command_argument("battman SETTINGS APPLY OFF"),
            Some(("BATTMAN", "SETTINGS APPLY OFF"))
        );
        // The bare selector stays the report/dialog path, never an argument.
        assert_eq!(crate::session::typed_command_argument("BATTMAN"), None);
    }
}
