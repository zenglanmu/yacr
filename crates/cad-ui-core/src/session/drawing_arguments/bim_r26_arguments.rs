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
/// <depth> [PANEL <thickness>]` line.
///
/// Exactly eight signed decimals, followed optionally by the ASCII
/// case-insensitive `PANEL` keyword and one signed decimal thickness. A
/// missing token, a non-numeric token, a `PANEL` without a value, a second
/// keyword or any other extra token reports `curtaingrid.payload`. The host
/// owns the coordinate/positive-size bounds (`curtaingrid.x/y/z/size`), the
/// positive thickness bound (`curtaingrid.panel`) and the frame cap
/// (`curtaingrid.count`), so a zero/negative thickness token is passed through
/// as `panel: Some(value)`; there is no name token.
pub(crate) fn parse_curtaingrid_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 8 && parts.len() != 10 {
        return Err(format!(
            "curtaingrid.payload: CURTAINGRID takes <x> <y> <z> <width> <height> <spacing> <mullion> <depth> [PANEL <thickness>]; got {text}"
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
    let panel = if parts.len() == 10 {
        if !parts[8].eq_ignore_ascii_case("PANEL") {
            return Err(format!(
                "curtaingrid.payload: expected PANEL after the eighth value, got: {}",
                parts[8]
            ));
        }
        Some(
            super::super::commands::parse_signed_decimal(parts[9]).ok_or_else(|| {
                format!(
                    "curtaingrid.payload: panel thickness is not a number: {}",
                    parts[9]
                )
            })?,
        )
    } else {
        None
    };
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
    /// <mullion> <depth> [PANEL <thickness>]` line.
    pub(crate) fn curtaingrid_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_curtaingrid_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("CURTAINGRID", CommandId::CurtainGrid, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
