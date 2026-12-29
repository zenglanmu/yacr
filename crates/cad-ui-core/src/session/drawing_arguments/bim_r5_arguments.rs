//! The round-5 BIM element command lines: `PRECASTELEMENT`, `PRECASTREBAR`,
//! `PRECASTCONNECTION`, `PRECASTSEGMENT` and `SITESPLIT`.
//!
//! Every numeric token is a finite signed decimal (the host owns the semantic
//! range checks); the segment count is a positive unsigned integer; optional
//! names are the whole remainder (spaces preserved).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, PrecastConnectionInput, PrecastElementInput,
    PrecastSegmentInput, RebarInput, SiteSplitInput,
};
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

/// Parse one `PRECASTELEMENT` line, refusing a malformed value with
/// `precastelement.payload`.
pub(crate) fn parse_precast_element_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "precastelement.payload: PRECASTELEMENT takes <x1> <y1> <x2> <y2> <thickness> \
             <height> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<6>(&parts, "precastelement")?;
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::PrecastElement(
        PrecastElementInput {
            first: point(v[0], v[1], 0.0),
            second: point(v[2], v[3], 0.0),
            thickness: v[4],
            height: v[5],
            name,
        },
    )))
}

/// Parse one `PRECASTREBAR` line, refusing a malformed value with
/// `precastrebar.payload`.
pub(crate) fn parse_precast_rebar_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "precastrebar.payload: PRECASTREBAR takes <x1> <y1> <z1> <x2> <y2> <z2> \
             <diameter> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<7>(&parts, "precastrebar")?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::PrecastRebar(
        RebarInput {
            start: point(v[0], v[1], v[2]),
            end: point(v[3], v[4], v[5]),
            diameter: v[6],
            name,
        },
    )))
}

/// Parse one `PRECASTCONNECTION` line, refusing a malformed value with
/// `precastconnection.payload`.
pub(crate) fn parse_precast_connection_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "precastconnection.payload: PRECASTCONNECTION takes <x> <y> <z> <size> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<4>(&parts, "precastconnection")?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::PrecastConnection(PrecastConnectionInput {
            center: point(v[0], v[1], v[2]),
            size: v[3],
            name,
        }),
    ))
}

/// Parse one `PRECASTSEGMENT` line, refusing a malformed value with
/// `precastsegment.payload`.
pub(crate) fn parse_precast_segment_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "precastsegment.payload: PRECASTSEGMENT takes <x1> <y1> <x2> <y2> <count> \
             <thickness> <height> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<4>(&parts, "precastsegment")?;
    let token = parts[4];
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "precastsegment.payload: the segment count is not a positive integer: {token}"
        ));
    }
    let count: usize = token.parse().map_err(|_| {
        format!("precastsegment.payload: the segment count is out of range: {token}")
    })?;
    if count == 0 {
        return Err(format!(
            "precastsegment.payload: the segment count must be positive: {token}"
        ));
    }
    let thickness = number(parts[5], 5, "precastsegment")?;
    let height = number(parts[6], 6, "precastsegment")?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::PrecastSegment(
        PrecastSegmentInput {
            start: point(v[0], v[1], 0.0),
            end: point(v[2], v[3], 0.0),
            count,
            thickness,
            height,
            name,
        },
    )))
}

/// Parse one `SITESPLIT` line, refusing a malformed value with
/// `sitesplit.payload`.
pub(crate) fn parse_site_split_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "sitesplit.payload: SITESPLIT takes <x1> <y1> <x2> <y2> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<4>(&parts, "sitesplit")?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::SiteSplit(
        SiteSplitInput {
            first: point(v[0], v[1], 0.0),
            second: point(v[2], v[3], 0.0),
            name,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn precast_element_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_precast_element_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("PRECASTELEMENT", CommandId::PrecastElement, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn precast_rebar_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_precast_rebar_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("PRECASTREBAR", CommandId::PrecastRebar, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn precast_connection_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_precast_connection_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "PRECASTCONNECTION",
                CommandId::PrecastConnection,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn precast_segment_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_precast_segment_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("PRECASTSEGMENT", CommandId::PrecastSegment, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn site_split_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_site_split_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SITESPLIT", CommandId::SiteSplit, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
