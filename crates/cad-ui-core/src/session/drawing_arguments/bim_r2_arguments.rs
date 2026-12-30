//! The round-2 BIM element command lines: `CALLOUT`, `DUPLICATEVIEW`,
//! `TOPOSURFACE`, `BUILDINGPAD`, `BIMZONE`, `HVACZONE`, `MASSINSITU`,
//! `MATERIALTAG` and `COLORFILLLEGEND`.
//!
//! Every numeric token is a finite signed decimal (the host owns the semantic
//! range checks); optional names/titles are the whole remainder (spaces
//! preserved). `TOPOSURFACE` and `MATERIALTAG` also have an empty-argument
//! form, so a bare selector still carries its typed payload.

use cad_app::{
    ArchCommand, BuildingPadInput, CalloutInput, ColorFillLegendInput, CommandId, CommandPayload,
    DuplicateViewInput, MassInput, RoomInput, TagInput, ToposurfaceInput,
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

/// Parse one `CALLOUT` line, refusing a malformed value with `callout.payload`.
pub(crate) fn parse_callout_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "callout.payload: CALLOUT takes <x1> <y1> <x2> <y2> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<4>(&parts, "callout")?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Callout(
        CalloutInput {
            first: point(v[0], v[1], 0.0),
            second: point(v[2], v[3], 0.0),
            name,
        },
    )))
}

/// Parse one `DUPLICATEVIEW` line, refusing a malformed value with
/// `duplicateview.payload`. `source` and `new` are each one non-empty token.
pub(crate) fn parse_duplicate_view_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "duplicateview.payload: DUPLICATEVIEW takes <source> <new>; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::DuplicateView(
        DuplicateViewInput {
            source: parts[0].to_string(),
            name: parts[1].to_string(),
        },
    )))
}

/// Parse one `TOPOSURFACE` line; an empty argument leaves `name: None`.
pub(crate) fn parse_toposurface_argument(
    argument: &str,
    _text: &str,
) -> Result<CommandPayload, String> {
    let name = argument.trim();
    Ok(CommandPayload::Architecture(ArchCommand::Toposurface(
        ToposurfaceInput {
            name: (!name.is_empty()).then(|| name.to_string()),
        },
    )))
}

/// Parse one `BUILDINGPAD` line, refusing a malformed value with
/// `buildingpad.payload`.
pub(crate) fn parse_building_pad_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(format!(
            "buildingpad.payload: BUILDINGPAD takes <x1> <y1> <x2> <y2> <thickness> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<5>(&parts, "buildingpad")?;
    let name = (parts.len() > 5).then(|| parts[5..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::BuildingPad(
        BuildingPadInput {
            first: point(v[0], v[1], 0.0),
            second: point(v[2], v[3], 0.0),
            thickness: v[4],
            name,
        },
    )))
}

fn parse_zone_argument(
    argument: &str,
    text: &str,
    selector: &str,
    marker: &str,
    hvac: bool,
) -> Result<CommandPayload, String> {
    let name = argument.trim();
    if name.is_empty() {
        return Err(format!(
            "{marker}.payload: {selector} takes <name>; got {text}"
        ));
    }
    let input = RoomInput {
        name: name.to_string(),
    };
    let command = if hvac {
        ArchCommand::HvacZone(input)
    } else {
        ArchCommand::BimZone(input)
    };
    Ok(CommandPayload::Architecture(command))
}

/// Parse one `BIMZONE <name>` line, refusing a blank name with `bimzone.payload`.
pub(crate) fn parse_bim_zone_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    parse_zone_argument(argument, text, "BIMZONE", "bimzone", false)
}

/// Parse one `HVACZONE <name>` line, refusing a blank name with
/// `hvaczone.payload`.
pub(crate) fn parse_hvac_zone_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    parse_zone_argument(argument, text, "HVACZONE", "hvaczone", true)
}

/// Parse one `MASSINSITU` line, refusing a malformed value with `mass.payload`.
pub(crate) fn parse_mass_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.is_empty() {
        return Err(format!(
            "mass.payload: MASSINSITU takes <height> [name]; got {text}"
        ));
    }
    let height = number(parts[0], 0, "mass")?;
    let name = (parts.len() > 1).then(|| parts[1..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Mass(MassInput {
        height,
        name,
    })))
}

/// Parse one `MATERIALTAG` line, refusing a malformed value with
/// `materialtag.payload`. No argument and exactly two coordinates are legal.
pub(crate) fn parse_material_tag_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    let position = match parts.len() {
        0 => None,
        2 => Some([
            number(parts[0], 0, "materialtag")?,
            number(parts[1], 1, "materialtag")?,
        ]),
        _ => {
            return Err(format!(
                "materialtag.payload: MATERIALTAG takes no argument or <x> <y>; got {text}"
            ))
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::MaterialTag(
        TagInput { position },
    )))
}

/// Parse one `COLORFILLLEGEND` line, refusing a malformed value with
/// `colorfilllegend.payload`. The first two tokens are the origin; the rest is
/// the optional title (spaces preserved).
pub(crate) fn parse_color_fill_legend_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(format!(
            "colorfilllegend.payload: COLORFILLLEGEND takes <x> <y> [title]; got {text}"
        ));
    }
    let x = number(parts[0], 0, "colorfilllegend")?;
    let y = number(parts[1], 1, "colorfilllegend")?;
    let title = (parts.len() > 2).then(|| parts[2..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::ColorFillLegend(
        ColorFillLegendInput {
            origin: point(x, y, 0.0),
            title,
        },
    )))
}

impl super::super::CadSession {
    /// Route a bare selector whose typed payload has an empty-argument form
    /// (`TAG`, `TOPOSURFACE`, `MATERIALTAG`, `WORKPLANESHOW`,
    /// `COORDINATIONREVIEW`, `ASSEMBLYLIST`); `None` for every other selector.
    pub(crate) fn bare_typed_argument(&self, name: &str, text: &str) -> Option<Result<(), String>> {
        match name {
            "TAG" => Some(self.tag_argument("", text)),
            "TOPOSURFACE" => Some(self.toposurface_argument("", text)),
            "MATERIALTAG" => Some(self.material_tag_argument("", text)),
            "WORKPLANESHOW" => Some(self.work_plane_show_argument("", text)),
            "COORDINATIONREVIEW" => Some(self.coordination_review_argument("", text)),
            "SYNC" => Some(self.sync_argument("", text)),
            "RELOADLATEST" => Some(self.reload_latest_argument("", text)),
            "VIEWTEMPLATE" => Some(self.view_template_argument("", text)),
            "VIEWFILTER" => Some(self.view_filter_argument("", text)),
            "GLOBALPARAM" => Some(self.global_param_argument("", text)),
            "KEYNOTEKEY" => Some(self.keynote_key_argument("", text)),
            "ASSEMBLYLIST" => Some(self.assembly_list_argument("", text)),
            _ => None,
        }
    }

    pub(crate) fn callout_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_callout_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("CALLOUT", CommandId::Callout, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn duplicate_view_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_duplicate_view_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("DUPLICATEVIEW", CommandId::DuplicateView, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn toposurface_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_toposurface_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("TOPOSURFACE", CommandId::Toposurface, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn building_pad_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_building_pad_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("BUILDINGPAD", CommandId::BuildingPad, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn bim_zone_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_bim_zone_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("BIMZONE", CommandId::BimZone, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn hvac_zone_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_hvac_zone_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("HVACZONE", CommandId::HvacZone, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn mass_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_mass_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("MASSINSITU", CommandId::Mass, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn material_tag_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_material_tag_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("MATERIALTAG", CommandId::MaterialTag, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn color_fill_legend_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_color_fill_legend_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("COLORFILLLEGEND", CommandId::ColorFillLegend, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
