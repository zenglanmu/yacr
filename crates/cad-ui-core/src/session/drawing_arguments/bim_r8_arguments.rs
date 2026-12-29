//! The round-8 BIM command lines: `CORNERCUT`, `COPE`, `CONNECTION`,
//! `MODIFYCONNECTION`, `STRUCTURALCONNECTION`, `STEELAUTOMATION`, `COPYMONITOR`,
//! `COORDINATIONREVIEW` and `COLORSCHEME`.
//!
//! Every numeric token is a finite signed decimal; the host owns the semantic
//! range and selection checks. Optional names are the whole remainder (spaces
//! preserved). `COORDINATIONREVIEW` is bare: it accepts only an empty argument
//! and still carries the typed `ArchCommand::CoordinationReview` payload.
//! `COLORSCHEME` takes a label that may contain internal spaces: the last three
//! tokens are `min`, `max` and `color`, and the remaining tokens joined by one
//! space form the label. The color accepts `#RRGGBB` or `RRGGBB` in either case
//! and is normalized to uppercase `#RRGGBB`.

use cad_app::{
    ArchCommand, ColorSchemeInput, CommandId, CommandPayload, ConnectionInput, CopeInput,
    CopyMonitorInput, CornerCutInput, ModifyConnectionInput, SteelAutomationInput,
    StructuralConnectionInput,
};

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

fn steel_end(token: &str, marker: &str) -> Result<String, String> {
    match token.to_ascii_uppercase().as_str() {
        "START" => Ok("START".to_string()),
        "END" => Ok("END".to_string()),
        other => Err(format!(
            "{marker}.payload: the end must be START or END, got {other:?}"
        )),
    }
}

/// Parse one `CORNERCUT <START|END> <leg>` line, refusing a malformed value
/// with `cornercut.payload`.
pub(crate) fn parse_corner_cut_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "cornercut.payload: CORNERCUT takes <START|END> <leg>; got {text}"
        ));
    }
    let end = steel_end(parts[0], "cornercut")?;
    let leg = number(parts[1], 1, "cornercut")?;
    Ok(CommandPayload::Architecture(ArchCommand::CornerCut(
        CornerCutInput { end, leg },
    )))
}

/// Parse one `COPE <START|END> <depth> <length>` line, refusing a malformed
/// value with `cope.payload`.
pub(crate) fn parse_cope_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "cope.payload: COPE takes <START|END> <depth> <length>; got {text}"
        ));
    }
    let end = steel_end(parts[0], "cope")?;
    let depth = number(parts[1], 1, "cope")?;
    let length = number(parts[2], 2, "cope")?;
    Ok(CommandPayload::Architecture(ArchCommand::Cope(CopeInput {
        end,
        depth,
        length,
    })))
}

/// Parse one `CONNECTION <type> <width> <height> <thickness> [name]` line,
/// refusing a malformed value with `connection.payload`.
pub(crate) fn parse_connection_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "connection.payload: CONNECTION takes <type> <width> <height> <thickness> [name]; got {text}"
        ));
    }
    let connection_type = parts[0].to_string();
    let width = number(parts[1], 1, "connection")?;
    let height = number(parts[2], 2, "connection")?;
    let thickness = number(parts[3], 3, "connection")?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Connection(
        ConnectionInput {
            connection_type,
            width,
            height,
            thickness,
            name,
        },
    )))
}

/// Parse one `MODIFYCONNECTION <width> <height> <thickness>` line, refusing a
/// malformed value with `modifyconnection.payload`.
pub(crate) fn parse_modify_connection_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "modifyconnection.payload: MODIFYCONNECTION takes <width> <height> <thickness>; got {text}"
        ));
    }
    let width = number(parts[0], 0, "modifyconnection")?;
    let height = number(parts[1], 1, "modifyconnection")?;
    let thickness = number(parts[2], 2, "modifyconnection")?;
    Ok(CommandPayload::Architecture(ArchCommand::ModifyConnection(
        ModifyConnectionInput {
            width,
            height,
            thickness,
        },
    )))
}

/// Parse one `STRUCTURALCONNECTION <type> [name]` line, refusing a malformed
/// value with `structuralconnection.payload`.
pub(crate) fn parse_structural_connection_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "structuralconnection.payload: STRUCTURALCONNECTION takes <type> [name]; got {text}"
        ));
    }
    let connection_type = parts[0].to_string();
    let name = (parts.len() > 1).then(|| parts[1..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::StructuralConnection(StructuralConnectionInput {
            connection_type,
            name,
        }),
    ))
}

/// Parse one `STEELAUTOMATION <width> <height> <thickness> <tolerance>` line,
/// refusing a malformed value with `steelautomation.payload`.
pub(crate) fn parse_steel_automation_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!(
            "steelautomation.payload: STEELAUTOMATION takes <width> <height> <thickness> <tolerance>; got {text}"
        ));
    }
    let width = number(parts[0], 0, "steelautomation")?;
    let height = number(parts[1], 1, "steelautomation")?;
    let thickness = number(parts[2], 2, "steelautomation")?;
    let tolerance = number(parts[3], 3, "steelautomation")?;
    Ok(CommandPayload::Architecture(ArchCommand::SteelAutomation(
        SteelAutomationInput {
            width,
            height,
            thickness,
            tolerance,
        },
    )))
}

/// Parse one `COPYMONITOR <dx> <dy> <dz>` line, refusing a malformed value
/// with `copymonitor.payload`.
pub(crate) fn parse_copy_monitor_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "copymonitor.payload: COPYMONITOR takes <dx> <dy> <dz>; got {text}"
        ));
    }
    let dx = number(parts[0], 0, "copymonitor")?;
    let dy = number(parts[1], 1, "copymonitor")?;
    let dz = number(parts[2], 2, "copymonitor")?;
    Ok(CommandPayload::Architecture(ArchCommand::CopyMonitor(
        CopyMonitorInput { dx, dy, dz },
    )))
}

/// Parse one bare `COORDINATIONREVIEW` line. Any non-empty argument is refused
/// with `coordinationreview.payload`; the bare command still carries the typed
/// `ArchCommand::CoordinationReview` payload.
pub(crate) fn parse_coordination_review_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    if !argument.trim().is_empty() {
        return Err(format!(
            "coordinationreview.payload: COORDINATIONREVIEW takes no argument; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(
        ArchCommand::CoordinationReview,
    ))
}

/// Parse one `COLORSCHEME <label> <min> <max> <color>` line. The label may
/// contain internal spaces (the last three tokens are min, max and color);
/// the color accepts `#RRGGBB` or `RRGGBB` in either case and is normalized to
/// uppercase `#RRGGBB`. A malformed value is refused with `colorscheme.payload`.
pub(crate) fn parse_color_scheme_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "colorscheme.payload: COLORSCHEME takes <label> <min> <max> <color>; got {text}"
        ));
    }
    let split = parts.len() - 3;
    let label = parts[..split].join(" ");
    if label.is_empty() {
        return Err(format!(
            "colorscheme.payload: COLORSCHEME needs a non-empty label; got {text}"
        ));
    }
    let min = number(parts[split], split, "colorscheme")?;
    let max = number(parts[split + 1], split + 1, "colorscheme")?;
    let raw_color = parts[split + 2];
    let hex = raw_color.strip_prefix('#').unwrap_or(raw_color);
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!(
            "colorscheme.payload: the color must be #RRGGBB or RRGGBB, got {raw_color:?}"
        ));
    }
    let color = format!("#{}", hex.to_ascii_uppercase());
    Ok(CommandPayload::Architecture(ArchCommand::ColorScheme(
        ColorSchemeInput {
            label,
            min,
            max,
            color,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn corner_cut_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_corner_cut_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("CORNERCUT", CommandId::CornerCut, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn cope_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_cope_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("COPE", CommandId::Cope, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn connection_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_connection_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("CONNECTION", CommandId::Connection, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn modify_connection_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_modify_connection_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "MODIFYCONNECTION",
                CommandId::ModifyConnection,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn structural_connection_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_structural_connection_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "STRUCTURALCONNECTION",
                CommandId::StructuralConnection,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn steel_automation_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_steel_automation_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("STEELAUTOMATION", CommandId::SteelAutomation, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn copy_monitor_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_copy_monitor_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("COPYMONITOR", CommandId::CopyMonitor, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn coordination_review_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_coordination_review_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "COORDINATIONREVIEW",
                CommandId::CoordinationReview,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn color_scheme_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_color_scheme_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("COLORSCHEME", CommandId::ColorScheme, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
