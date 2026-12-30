//! The round-14 BIM typed lines: `DESIGNOPTIONS <name> [ASSIGN]`,
//! `PROJECTBASEPOINT <x> <y> <z>`, `SURVEYPOINT <x> <y> <z>` and
//! `SCOPEBOX <x1> <y1> <x2> <y2> [name]`.
//!
//! * `DESIGNOPTIONS` takes a design option name that may contain internal
//!   spaces plus an optional trailing `ASSIGN` (case-insensitive): with it the
//!   trailing token is removed and the remaining tokens are joined by one
//!   space; without it the whole trimmed remainder is the name. An empty name
//!   is refused locally with `designoptions.name` (the same style as
//!   `WORKSETS`).
//! * `PROJECTBASEPOINT`/`SURVEYPOINT` take exactly three signed decimals; a
//!   wrong count or a non-number refuses `projectbasepoint.payload` /
//!   `surveypoint.payload`.
//! * `SCOPEBOX` takes at least four tokens whose first four are signed
//!   decimals followed by an optional name (the remaining tokens joined by one
//!   space; omitted uses the host's auto name); malformed input refuses
//!   `scopebox.payload`.
//!
//! The host owns every semantic check (name bounds/control characters,
//! coordinate range, selection resolution and the document writes).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, DatumPointInput, DesignOptionsInput, ScopeBoxInput,
};

/// Parse one `DESIGNOPTIONS <name> [ASSIGN]` line.
pub(crate) fn parse_design_options_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let tokens: Vec<&str> = argument.split_whitespace().collect();
    let (name, assign) = match tokens.split_last() {
        Some((last, rest)) if last.eq_ignore_ascii_case("ASSIGN") => (rest.join(" "), true),
        _ => (argument.trim().to_string(), false),
    };
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(format!(
            "designoptions.name: DESIGNOPTIONS needs a non-empty design option name; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::DesignOptions(
        DesignOptionsInput { name, assign },
    )))
}

fn parse_signed_values<const N: usize>(
    parts: &[&str],
    marker: &str,
    command: &str,
    shape: &str,
    text: &str,
) -> Result<[f64; N], String> {
    if parts.len() < N {
        return Err(format!(
            "{marker}.payload: {command} takes {shape}; got {text}"
        ));
    }
    let mut values = [0.0f64; N];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "{marker}.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    Ok(values)
}

fn parse_datum_point_argument(
    argument: &str,
    text: &str,
    marker: &str,
    command: &str,
) -> Result<(f64, f64, f64), String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!(
            "{marker}.payload: {command} takes <x> <y> <z>; got {text}"
        ));
    }
    let values = parse_signed_values::<3>(&parts, marker, command, "<x> <y> <z>", text)?;
    Ok((values[0], values[1], values[2]))
}

/// Parse one `PROJECTBASEPOINT <x> <y> <z>` line.
pub(crate) fn parse_project_base_point_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let (x, y, z) =
        parse_datum_point_argument(argument, text, "projectbasepoint", "PROJECTBASEPOINT")?;
    Ok(CommandPayload::Architecture(ArchCommand::ProjectBasePoint(
        DatumPointInput { x, y, z },
    )))
}

/// Parse one `SURVEYPOINT <x> <y> <z>` line.
pub(crate) fn parse_survey_point_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let (x, y, z) = parse_datum_point_argument(argument, text, "surveypoint", "SURVEYPOINT")?;
    Ok(CommandPayload::Architecture(ArchCommand::SurveyPoint(
        DatumPointInput { x, y, z },
    )))
}

/// Parse one `SCOPEBOX <x1> <y1> <x2> <y2> [name]` line.
pub(crate) fn parse_scope_box_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    let values = parse_signed_values::<4>(
        &parts,
        "scopebox",
        "SCOPEBOX",
        "<x1> <y1> <x2> <y2> [name]",
        text,
    )?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::ScopeBox(
        ScopeBoxInput {
            x1: values[0],
            y1: values[1],
            x2: values[2],
            y2: values[3],
            name,
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `DESIGNOPTIONS <name> [ASSIGN]` line.
    pub(crate) fn design_options_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_design_options_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("DESIGNOPTIONS", CommandId::DesignOptions, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `PROJECTBASEPOINT <x> <y> <z>` line.
    pub(crate) fn project_base_point_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_project_base_point_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "PROJECTBASEPOINT",
                CommandId::ProjectBasePoint,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SURVEYPOINT <x> <y> <z>` line.
    pub(crate) fn survey_point_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_survey_point_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("SURVEYPOINT", CommandId::SurveyPoint, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SCOPEBOX <x1> <y1> <x2> <y2> [name]` line.
    pub(crate) fn scope_box_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_scope_box_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SCOPEBOX", CommandId::ScopeBox, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
