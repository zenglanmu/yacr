//! The round-6 BIM command lines: `COVER`, `WALLBYFACE`, `ROOFBYFACE`,
//! `WORKPLANESET` and `WORKPLANESHOW`.
//!
//! Every numeric token is a finite signed decimal; the host owns the semantic
//! range checks. Optional names are the whole remainder (spaces preserved).
//! `WORKPLANESHOW`'s bare form parses as `Toggle`, so the session dispatches the
//! same typed payload whether the mode is explicit or omitted.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, RebarCoverInput, RoofByFaceInput, WallByFaceInput,
    WorkPlaneSetInput, WorkPlaneShowInput,
};

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

/// Parse one `COVER <distance> [name]` line, refusing a malformed value with
/// `cover.payload`.
pub(crate) fn parse_rebar_cover_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "cover.payload: COVER takes <distance> [name]; got {text}"
        ));
    }
    let distance = number(parts[0], 0, "cover")?;
    let name = (parts.len() > 1).then(|| parts[1..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::RebarCover(
        RebarCoverInput { distance, name },
    )))
}

/// Parse one `WALLBYFACE <thickness> [name]` line, refusing a malformed value
/// with `wallbyface.payload`.
pub(crate) fn parse_wall_by_face_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "wallbyface.payload: WALLBYFACE takes <thickness> [name]; got {text}"
        ));
    }
    let thickness = number(parts[0], 0, "wallbyface")?;
    let name = (parts.len() > 1).then(|| parts[1..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::WallByFace(
        WallByFaceInput { thickness, name },
    )))
}

/// Parse one `ROOFBYFACE <thickness> [name]` line, refusing a malformed value
/// with `roofbyface.payload`.
pub(crate) fn parse_roof_by_face_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "roofbyface.payload: ROOFBYFACE takes <thickness> [name]; got {text}"
        ));
    }
    let thickness = number(parts[0], 0, "roofbyface")?;
    let name = (parts.len() > 1).then(|| parts[1..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::RoofByFace(
        RoofByFaceInput { thickness, name },
    )))
}

/// Parse one `WORKPLANESET <X|Y|Z> <offset>` line. A bad/missing axis is
/// `workplaneset.argument`; a bad/missing offset is `workplaneset.offset`.
pub(crate) fn parse_work_plane_set_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "workplaneset.argument: WORKPLANESET takes <X|Y|Z> <offset>; got {text}"
        ));
    }
    let axis = match parts[0].to_ascii_uppercase().as_str() {
        "X" => "X",
        "Y" => "Y",
        "Z" => "Z",
        other => {
            return Err(format!(
                "workplaneset.argument: the axis must be X, Y or Z, got {other:?}"
            ));
        }
    };
    if parts.len() < 2 {
        return Err(format!(
            "workplaneset.offset: WORKPLANESET takes a signed decimal offset; got {text}"
        ));
    }
    if parts.len() > 2 {
        return Err(format!(
            "workplaneset.argument: WORKPLANESET takes <X|Y|Z> <offset>; got {text}"
        ));
    }
    let offset = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "workplaneset.offset: the offset is not a number: {}",
            parts[1]
        )
    })?;
    Ok(CommandPayload::Architecture(ArchCommand::WorkPlaneSet(
        WorkPlaneSetInput {
            axis: axis.to_string(),
            offset,
        },
    )))
}

/// Parse one `WORKPLANESHOW [ON|OFF|TOGGLE]` line. A bare selector is `Toggle`.
pub(crate) fn parse_work_plane_show_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let trimmed = argument.trim();
    let mode = if trimmed.is_empty() {
        WorkPlaneShowInput::Toggle
    } else {
        match trimmed.to_ascii_uppercase().as_str() {
            "ON" => WorkPlaneShowInput::On,
            "OFF" => WorkPlaneShowInput::Off,
            "TOGGLE" => WorkPlaneShowInput::Toggle,
            _ => {
                return Err(format!(
                    "workplaneshow.argument: WORKPLANESHOW takes ON, OFF or TOGGLE; got {text}"
                ));
            }
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::WorkPlaneShow(
        mode,
    )))
}

impl super::super::CadSession {
    pub(crate) fn cover_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_rebar_cover_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("COVER", CommandId::RebarCover, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn wall_by_face_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_wall_by_face_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("WALLBYFACE", CommandId::WallByFace, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn roof_by_face_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_roof_by_face_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("ROOFBYFACE", CommandId::RoofByFace, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn work_plane_set_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_work_plane_set_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("WORKPLANESET", CommandId::WorkPlaneSet, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn work_plane_show_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_work_plane_show_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("WORKPLANESHOW", CommandId::WorkPlaneShow, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
