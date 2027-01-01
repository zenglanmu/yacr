pub use attribute_csv::{
    attribute_file_path_reason, parse_attribute_csv, parse_attribute_file_argument,
    write_attribute_csv, AttributeCsvError, AttributeCsvRow, ATTRIBUTE_CSV_HEADER,
};
pub use attribute_extract::{
    attribute_extract_block_properties, parse_attribute_extract_template,
    parse_attribute_extraction_argument, write_attribute_cdf_default, write_attribute_dxf_default,
    write_attribute_extraction, AttributeExtractBlockProperties, AttributeExtractField,
    AttributeExtractFieldKind, AttributeExtractFormat, AttributeExtractInsert,
    AttributeExtractRequest, AttributeExtractTemplate, ATTRIBUTE_EXTRACT_MAX_FIELDS,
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

#[allow(dead_code)]
pub fn parse_battman_edit(argument: &str) -> Option<AttributeManagerEditCommand> {
    let tokens = split_quoted_tokens(argument)?;
    parse_battman_edit_tokens(&tokens)
}

#[allow(dead_code)]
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
