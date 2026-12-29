//! The round-10 BIM typed lines: `OPENINGPROFILE`, `OPENINGFREE` and
//! `FAMILYTYPEEDIT`.
//!
//! * `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`:
//!   four finite signed decimals plus one case-insensitive profile word.
//! * `OPENINGFREE <x> <y> <z> <width> <depth> <height>`: six finite signed
//!   decimals.
//! * `FAMILYTYPEEDIT <family> <type> <parameter> <value>`: four whitespace-
//!   separated fields, each an unquoted run or a double-quoted field with
//!   `\"`/`\\` escapes. The field grammar is the one `cad-app` exports so the
//!   argument layer and the application cannot drift apart.
//!
//! Every parser only gates the line shape; the host owns selection, payload
//! and range refusals.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, FamilyTypeEditInput, OpeningFreeInput,
    OpeningProfileInput,
};

fn number(token: &str, index: usize, marker: &str) -> Result<f64, String> {
    super::super::commands::parse_signed_decimal(token).ok_or_else(|| {
        format!(
            "{marker}.payload: value {} is not a number: {token}",
            index + 1
        )
    })
}

/// Parse one `OPENINGPROFILE <offset> <width> <height> <sill>
/// <CIRCLE|ELLIPSE|ARCH>` line.
pub(crate) fn parse_opening_profile_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(format!(
            "openingprofile.payload: OPENINGPROFILE takes <offset> <width> <height> <sill> \
             <CIRCLE|ELLIPSE|ARCH>; got {text}"
        ));
    }
    let offset = number(parts[0], 0, "openingprofile")?;
    let width = number(parts[1], 1, "openingprofile")?;
    let height = number(parts[2], 2, "openingprofile")?;
    let sill = number(parts[3], 3, "openingprofile")?;
    let shape = match parts[4].to_ascii_uppercase().as_str() {
        "CIRCLE" => "CIRCLE",
        "ELLIPSE" => "ELLIPSE",
        "ARCH" => "ARCH",
        other => {
            return Err(format!(
                "openingprofile.payload: the shape must be CIRCLE, ELLIPSE or ARCH, got {other:?}"
            ))
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::OpeningProfile(
        OpeningProfileInput {
            offset,
            width,
            height,
            sill,
            shape: shape.to_string(),
        },
    )))
}

/// Parse one `OPENINGFREE <x> <y> <z> <width> <depth> <height>` line.
pub(crate) fn parse_opening_free_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 6 {
        return Err(format!(
            "openingfree.payload: OPENINGFREE takes <x> <y> <z> <width> <depth> <height>; \
             got {text}"
        ));
    }
    let x = number(parts[0], 0, "openingfree")?;
    let y = number(parts[1], 1, "openingfree")?;
    let z = number(parts[2], 2, "openingfree")?;
    let width = number(parts[3], 3, "openingfree")?;
    let depth = number(parts[4], 4, "openingfree")?;
    let height = number(parts[5], 5, "openingfree")?;
    Ok(CommandPayload::Architecture(ArchCommand::OpeningFree(
        OpeningFreeInput {
            x,
            y,
            z,
            width,
            depth,
            height,
        },
    )))
}

/// Parse one `FAMILYTYPEEDIT <family> <type> <parameter> <value>` line.
///
/// The four-field quoted grammar lives in `cad-app`; a refusal is reported
/// under the `familytypeedit.argument` marker with the parser's own message.
pub(crate) fn parse_family_type_edit_argument(
    argument: &str,
    _text: &str,
) -> Result<CommandPayload, String> {
    match cad_app::parse_family_type_edit_argument(argument) {
        Ok(input) => Ok(CommandPayload::Architecture(ArchCommand::FamilyTypeEdit(
            FamilyTypeEditInput {
                family: input.family,
                type_name: input.type_name,
                parameter: input.parameter,
                value: input.value,
            },
        ))),
        Err(error) => Err(format!("familytypeedit.argument: {error}")),
    }
}

impl super::super::CadSession {
    /// Apply one typed `OPENINGPROFILE` line.
    pub(crate) fn opening_profile_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_opening_profile_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("OPENINGPROFILE", CommandId::OpeningProfile, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `OPENINGFREE` line.
    pub(crate) fn opening_free_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_opening_free_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("OPENINGFREE", CommandId::OpeningFree, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `FAMILYTYPEEDIT` line.
    pub(crate) fn family_type_edit_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_family_type_edit_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("FAMILYTYPEEDIT", CommandId::FamilyTypeEdit, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
