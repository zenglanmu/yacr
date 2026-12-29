//! The round-3 BIM element command lines: `PLATE`, `BOLTS` and `WELDS`.
//!
//! Every numeric token is a finite signed decimal (the host owns the semantic
//! range checks); the bolt count is a positive unsigned integer; optional names
//! are the whole remainder (spaces preserved). `CHECKSYSTEMS` and
//! `SYSTEMBROWSER` take no arguments and therefore carry no selector here.

use cad_app::{ArchCommand, BoltsInput, CommandId, CommandPayload, PlateInput, WeldsInput};
use cad_domain::Point3;

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

fn parse_numbers<const N: usize>(parts: &[&str], marker: &str) -> Result<[f64; N], String> {
    let mut values = [0.0f64; N];
    for (index, value) in values.iter_mut().enumerate() {
        *value = number(parts[index], index, marker)?;
    }
    Ok(values)
}

/// Parse one `PLATE` line, refusing a malformed value with `plate.payload`.
pub(crate) fn parse_plate_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(format!(
            "plate.payload: PLATE takes <x1> <y1> <x2> <y2> <thickness> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<5>(&parts, "plate")?;
    let name = (parts.len() > 5).then(|| parts[5..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Plate(
        PlateInput {
            first: point(v[0], v[1], 0.0),
            second: point(v[2], v[3], 0.0),
            thickness: v[4],
            name,
        },
    )))
}

/// Parse one `BOLTS` line, refusing a malformed value with `bolts.payload`.
pub(crate) fn parse_bolts_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 8 {
        return Err(format!(
            "bolts.payload: BOLTS takes <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> \
             [name]; got {text}"
        ));
    }
    let v = parse_numbers::<7>(&parts, "bolts")?;
    let token = parts[7];
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "bolts.payload: the bolt count is not a positive integer: {token}"
        ));
    }
    let count: usize = token
        .parse()
        .map_err(|_| format!("bolts.payload: the bolt count is out of range: {token}"))?;
    if count == 0 {
        return Err(format!(
            "bolts.payload: the bolt count must be positive: {token}"
        ));
    }
    let name = (parts.len() > 8).then(|| parts[8..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Bolts(
        BoltsInput {
            start: point(v[0], v[1], v[4]),
            end: point(v[2], v[3], v[4]),
            diameter: v[5],
            length: v[6],
            count,
            name,
        },
    )))
}

/// Parse one `WELDS` line, refusing a malformed value with `welds.payload`.
pub(crate) fn parse_welds_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "welds.payload: WELDS takes <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<7>(&parts, "welds")?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Welds(
        WeldsInput {
            start: point(v[0], v[1], v[2]),
            end: point(v[3], v[4], v[5]),
            leg: v[6],
            name,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn plate_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_plate_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("PLATE", CommandId::Plate, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn bolts_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_bolts_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("BOLTS", CommandId::Bolts, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn welds_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_welds_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("WELDS", CommandId::Welds, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
