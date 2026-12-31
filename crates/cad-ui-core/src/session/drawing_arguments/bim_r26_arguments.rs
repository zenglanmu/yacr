//! The round-31/36 BIM typed lines:
//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]` and
//! `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`.
//!
//! Every numeric token is a finite signed decimal (the same
//! `parse_signed_decimal` shape `ZOOM`/`SNAPUNIT` use: no exponent, no bare
//! `.`/`5.`); the host owns the coordinate/positive-size bounds and reports
//! `mullion.x`/`mullion.y`/`mullion.z`/`mullion.size`. The remaining tokens
//! join with one space and trim into the optional name; the host owns the
//! `mullion.name` validation (`1..=64` characters, no control characters),
//! while the name tokens are passed through unchanged.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, CurtainGridInput, MullionHInput, MullionInput,
};

/// Parse one `MULLION <x> <y> <z> <height> <width> <depth> [name...]` line.
pub(crate) fn parse_mullion_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "mullion.payload: MULLION takes <x> <y> <z> <height> <width> <depth> [name...]; got {text}"
        ));
    }
    let mut values = [0.0f64; 6];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "mullion.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Mullion(
        MullionInput {
            x: values[0],
            y: values[1],
            z: values[2],
            height: values[3],
            width: values[4],
            depth: values[5],
            name,
        },
    )))
}

/// Parse one `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`
/// line.
pub(crate) fn parse_mullion_h_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "mullionh.payload: MULLIONH takes <x> <y> <z> <length> <height> <depth> [name...]; got {text}"
        ));
    }
    let mut values = [0.0f64; 6];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "mullionh.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::MullionH(
        MullionHInput {
            x: values[0],
            y: values[1],
            z: values[2],
            length: values[3],
            height: values[4],
            depth: values[5],
            name,
        },
    )))
}

/// Parse one `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion>
/// <depth> [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...]
/// [MATERIAL <material...>] [NAME <name...>]` line.
///
/// Eight signed decimals, optionally followed in that fixed order by the
/// ASCII case-insensitive `PANEL` keyword with one signed decimal thickness,
/// then optional `XPOS` and `ZPOS` groups of one or more signed decimal
/// grid-line positions each, then the optional `MATERIAL` keyword whose
/// tokens collect until the ASCII case-insensitive `NAME` keyword or the end
/// (at least one; tokens that look like `PANEL`, `XPOS`, `ZPOS` or
/// `MATERIAL` stay material text), and finally the optional `NAME` keyword
/// whose remaining tokens must be at least one: material and name tokens
/// join with one space and trim. Because `NAME` must be the last keyword,
/// every token after it belongs to the name text even when it looks like
/// `PANEL`, `XPOS`, `ZPOS`, `MATERIAL` or `NAME`; the material/name tokens
/// are passed through unchanged (the host owns the `curtaingrid.material`
/// and `curtaingrid.name` length/control validation). Every numeric value
/// uses `parse_signed_decimal`, so zero and negative positions pass through
/// unchanged as `x_positions`/`z_positions` (the host validates range,
/// increasing order and count). A control character, a missing token, a
/// non-numeric token, a keyword without a value, a keyword used as a value, a
/// duplicate/out-of-order/unknown keyword or any other extra token reports
/// `curtaingrid.payload`. The host owns the coordinate/positive-size bounds
/// (`curtaingrid.x/y/z/size`), the positive thickness bound
/// (`curtaingrid.panel`), the explicit position bounds/order/count
/// (`curtaingrid.positions`), the material validation
/// (`curtaingrid.material`), the group-name validation
/// (`curtaingrid.name`) and the frame cap (`curtaingrid.count`), so a
/// zero/negative thickness token is passed through as `panel: Some(value)`.
pub(crate) fn parse_curtaingrid_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    if argument.chars().any(char::is_control) {
        return Err(format!(
            "curtaingrid.payload: control characters are not allowed: {text}"
        ));
    }
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 8 {
        return Err(format!(
            "curtaingrid.payload: CURTAINGRID takes <x> <y> <z> <width> <height> <spacing> <mullion> <depth> [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>] [NAME <name...>]; got {text}"
        ));
    }
    let mut values = [0.0f64; 8];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "curtaingrid.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let keyword = |token: &str| -> &'static str {
        if token.eq_ignore_ascii_case("PANEL") {
            "PANEL"
        } else if token.eq_ignore_ascii_case("XPOS") {
            "XPOS"
        } else if token.eq_ignore_ascii_case("ZPOS") {
            "ZPOS"
        } else if token.eq_ignore_ascii_case("MATERIAL") {
            "MATERIAL"
        } else if token.eq_ignore_ascii_case("NAME") {
            "NAME"
        } else {
            ""
        }
    };
    let decimal = |index: usize| -> Result<f64, String> {
        super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "curtaingrid.payload: value is not a number: {}",
                parts[index]
            )
        })
    };
    let mut panel = None;
    let mut x_positions = Vec::new();
    let mut z_positions = Vec::new();
    let mut material = None;
    let mut name = None;
    let mut index = 8;
    while index < parts.len() {
        let token = parts[index];
        match keyword(token) {
            "PANEL" => {
                if panel.is_some()
                    || !x_positions.is_empty()
                    || !z_positions.is_empty()
                    || material.is_some()
                {
                    return Err(format!(
                        "curtaingrid.payload: PANEL must appear once before XPOS/ZPOS/MATERIAL, got: {token}"
                    ));
                }
                index += 1;
                let value = *parts.get(index).ok_or_else(|| {
                    format!("curtaingrid.payload: PANEL requires a thickness value: {text}")
                })?;
                panel = Some(
                    super::super::commands::parse_signed_decimal(value).ok_or_else(|| {
                        format!("curtaingrid.payload: panel thickness is not a number: {value}")
                    })?,
                );
                index += 1;
            }
            "XPOS" => {
                if !x_positions.is_empty() || !z_positions.is_empty() || material.is_some() {
                    return Err(format!(
                        "curtaingrid.payload: XPOS must appear once before ZPOS/MATERIAL, got: {token}"
                    ));
                }
                index += 1;
                let start = index;
                while index < parts.len() && keyword(parts[index]).is_empty() {
                    x_positions.push(decimal(index)?);
                    index += 1;
                }
                if index == start {
                    return Err(format!(
                        "curtaingrid.payload: XPOS requires at least one position: {text}"
                    ));
                }
            }
            "ZPOS" => {
                if !z_positions.is_empty() || material.is_some() {
                    return Err(format!(
                        "curtaingrid.payload: ZPOS must appear once before MATERIAL, got: {token}"
                    ));
                }
                index += 1;
                let start = index;
                while index < parts.len() && keyword(parts[index]).is_empty() {
                    z_positions.push(decimal(index)?);
                    index += 1;
                }
                if index == start {
                    return Err(format!(
                        "curtaingrid.payload: ZPOS requires at least one position: {text}"
                    ));
                }
            }
            "MATERIAL" => {
                if material.is_some() {
                    return Err(format!(
                        "curtaingrid.payload: MATERIAL must appear once, got: {token}"
                    ));
                }
                index += 1;
                let start = index;
                while index < parts.len() && keyword(parts[index]) != "NAME" {
                    index += 1;
                }
                if index == start {
                    return Err(format!(
                        "curtaingrid.payload: MATERIAL requires at least one material token: {text}"
                    ));
                }
                material = Some(parts[start..index].join(" ").trim().to_string());
            }
            "NAME" => {
                let name_parts = &parts[index + 1..];
                if name_parts.is_empty() {
                    return Err(format!(
                        "curtaingrid.payload: NAME requires at least one name token: {text}"
                    ));
                }
                name = Some(name_parts.join(" "));
                break;
            }
            _ => {
                return Err(format!(
                    "curtaingrid.payload: expected PANEL, XPOS, ZPOS, MATERIAL or NAME after the eighth value, got: {token}"
                ));
            }
        }
    }
    Ok(CommandPayload::Architecture(ArchCommand::CurtainGrid(
        CurtainGridInput {
            x: values[0],
            y: values[1],
            z: values[2],
            width: values[3],
            height: values[4],
            spacing: values[5],
            mullion: values[6],
            depth: values[7],
            panel,
            x_positions,
            z_positions,
            material,
            name,
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `MULLION <x> <y> <z> <height> <width> <depth> [name...]`
    /// line.
    pub(crate) fn mullion_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_mullion_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("MULLION", CommandId::Mullion, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `MULLIONH <x> <y> <z> <length> <height> <depth>
    /// [name...]` line.
    pub(crate) fn mullion_h_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_mullion_h_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("MULLIONH", CommandId::MullionH, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `CURTAINGRID <x> <y> <z> <width> <height> <spacing>
    /// <mullion> <depth> [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...]
    /// [MATERIAL <material...>] [NAME <name...>]` line.
    pub(crate) fn curtaingrid_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_curtaingrid_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("CURTAINGRID", CommandId::CurtainGrid, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
