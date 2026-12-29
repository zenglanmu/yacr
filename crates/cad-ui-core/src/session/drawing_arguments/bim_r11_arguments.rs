//! The round-11 BIM typed lines: `OPENINGPROFILESLAB`, `SCHEDULE` and
//! `LEGEND`.
//!
//! * `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
//!   <CIRCLE|ELLIPSE>`: one case-insensitive host word, four finite signed
//!   decimals and one case-insensitive shape word. The host and shape tokens
//!   are stored upper-cased in the payload.
//! * `SCHEDULE <x> <y> [title]`: two finite signed decimals followed by an
//!   optional free-text title (the remaining tokens joined by single spaces;
//!   absent when no token follows the coordinates).
//! * `LEGEND <x> <y> [title]`: the same shape as `SCHEDULE`, for the static
//!   family/type legend.
//!
//! Every parser only gates the line shape; the host owns payload, selection,
//! range and title refusals.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, LegendInput, OpeningProfileSlabInput, ScheduleInput,
};

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

/// Parse one `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
/// <CIRCLE|ELLIPSE>` line.
pub(crate) fn parse_opening_profile_slab_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 6 {
        return Err(format!(
            "openingslabprofile.payload: OPENINGPROFILESLAB takes <FLOOR|ROOF> <x> <y> \
             <width> <depth> <CIRCLE|ELLIPSE>; got {text}"
        ));
    }
    let host_kind = match parts[0].to_ascii_uppercase().as_str() {
        "FLOOR" => "FLOOR",
        "ROOF" => "ROOF",
        _ => {
            return Err(format!(
                "openingslabprofile.payload: the host kind must be FLOOR or ROOF, got {:?}",
                parts[0]
            ))
        }
    };
    let x = number(parts[1], 1, "openingslabprofile")?;
    let y = number(parts[2], 2, "openingslabprofile")?;
    let width = number(parts[3], 3, "openingslabprofile")?;
    let depth = number(parts[4], 4, "openingslabprofile")?;
    let shape = match parts[5].to_ascii_uppercase().as_str() {
        "CIRCLE" => "CIRCLE",
        "ELLIPSE" => "ELLIPSE",
        _ => {
            return Err(format!(
                "openingslabprofile.payload: the shape must be CIRCLE or ELLIPSE, got {:?}",
                parts[5]
            ))
        }
    };
    Ok(CommandPayload::Architecture(
        ArchCommand::OpeningProfileSlab(OpeningProfileSlabInput {
            host_kind: host_kind.to_string(),
            x,
            y,
            width,
            depth,
            shape: shape.to_string(),
        }),
    ))
}

/// Parse one `SCHEDULE <x> <y> [title]` line.
pub(crate) fn parse_schedule_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(format!(
            "schedule.payload: SCHEDULE takes <x> <y> [title]; got {text}"
        ));
    }
    let x = number(parts[0], 0, "schedule")?;
    let y = number(parts[1], 1, "schedule")?;
    let title = if parts.len() > 2 {
        Some(parts[2..].join(" "))
    } else {
        None
    };
    Ok(CommandPayload::Architecture(ArchCommand::Schedule(
        ScheduleInput { x, y, title },
    )))
}

/// Parse one `LEGEND <x> <y> [title]` line.
pub(crate) fn parse_legend_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(format!(
            "legend.payload: LEGEND takes <x> <y> [title]; got {text}"
        ));
    }
    let x = number(parts[0], 0, "legend")?;
    let y = number(parts[1], 1, "legend")?;
    let title = if parts.len() > 2 {
        Some(parts[2..].join(" "))
    } else {
        None
    };
    Ok(CommandPayload::Architecture(ArchCommand::Legend(
        LegendInput { x, y, title },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `OPENINGPROFILESLAB` line.
    pub(crate) fn opening_profile_slab_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_opening_profile_slab_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "OPENINGPROFILESLAB",
                CommandId::OpeningProfileSlab,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SCHEDULE` line.
    pub(crate) fn schedule_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_schedule_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SCHEDULE", CommandId::Schedule, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `LEGEND` line.
    pub(crate) fn legend_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_legend_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("LEGEND", CommandId::Legend, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
