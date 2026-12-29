//! The round-1 BIM element command lines: `RAILING`, `TRUSS`,
//! `WALLFOUNDATION`, `PILEFOUNDATION`, `REBAR`, `REBARSET`, the four
//! `*EQUIPMENT`/`*FIXTURE` boxes, `DUCTFITTING`, `PIPEFITTING`, `TAG` and
//! `SYMBOL`.
//!
//! Every numeric token is a finite signed decimal (the host owns the semantic
//! range checks); `TRUSS`'s panel count is a positive `u32`; an optional name or
//! label is the whole remainder (spaces preserved). `TAG` alone (or `TAG` with
//! two coordinates) is the only zero-or-two form.

use cad_app::{
    ArchCommand, CommandId, CommandPayload, DuctFittingInput, EquipmentInput, PileFoundationInput,
    PipeFittingInput, RailingInput, RebarInput, RebarSetInput, SymbolInput, TagInput, TrussInput,
    WallFoundationInput,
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

/// Parse one `RAILING` line, refusing a malformed value with `railing.payload`.
pub(crate) fn parse_railing_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "railing.payload: RAILING takes <x1> <y1> <x2> <y2> <height> <spacing> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<6>(&parts, "railing")?;
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Railing(
        RailingInput {
            start: point(v[0], v[1], 0.0),
            end: point(v[2], v[3], 0.0),
            height: v[4],
            spacing: v[5],
            name,
        },
    )))
}

/// Parse one `TRUSS` line, refusing a malformed value with `truss.payload`.
pub(crate) fn parse_truss_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "truss.payload: TRUSS takes <x1> <y1> <x2> <y2> <height> <panels> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<5>(&parts, "truss")?;
    let token = parts[5];
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "truss.payload: the panel count is not a positive integer: {token}"
        ));
    }
    let panels: u32 = token
        .parse()
        .map_err(|_| format!("truss.payload: the panel count is out of range: {token}"))?;
    if panels == 0 {
        return Err(format!(
            "truss.payload: the panel count must be positive: {token}"
        ));
    }
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Truss(
        TrussInput {
            start: point(v[0], v[1], 0.0),
            end: point(v[2], v[3], 0.0),
            height: v[4],
            panels,
            name,
        },
    )))
}

/// Parse one `WALLFOUNDATION` line, refusing a malformed value with
/// `wallfoundation.payload`.
pub(crate) fn parse_wall_foundation_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "wallfoundation.payload: WALLFOUNDATION takes <x1> <y1> <x2> <y2> <width> <height> \
             [name]; got {text}"
        ));
    }
    let v = parse_numbers::<6>(&parts, "wallfoundation")?;
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::WallFoundation(WallFoundationInput {
            start: point(v[0], v[1], 0.0),
            end: point(v[2], v[3], 0.0),
            width: v[4],
            height: v[5],
            name,
        }),
    ))
}

/// Parse one `PILEFOUNDATION` line, refusing a malformed value with
/// `pilefoundation.payload`.
pub(crate) fn parse_pile_foundation_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 4 {
        return Err(format!(
            "pilefoundation.payload: PILEFOUNDATION takes <x> <y> <diameter> <depth> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<4>(&parts, "pilefoundation")?;
    let name = (parts.len() > 4).then(|| parts[4..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::PileFoundation(PileFoundationInput {
            center: point(v[0], v[1], 0.0),
            diameter: v[2],
            depth: v[3],
            name,
        }),
    ))
}

/// Parse one `REBAR` line, refusing a malformed value with `rebar.payload`.
pub(crate) fn parse_rebar_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "rebar.payload: REBAR takes <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<7>(&parts, "rebar")?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Rebar(
        RebarInput {
            start: point(v[0], v[1], v[2]),
            end: point(v[3], v[4], v[5]),
            diameter: v[6],
            name,
        },
    )))
}

/// Parse one `REBARSET` line, refusing a malformed value with
/// `rebarset.payload`.
pub(crate) fn parse_rebar_set_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "rebarset.payload: REBARSET takes <x1> <y1> <x2> <y2> <bar_length> <diameter> \
             <spacing> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<7>(&parts, "rebarset")?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::RebarSet(
        RebarSetInput {
            start: point(v[0], v[1], 0.0),
            end: point(v[2], v[3], 0.0),
            bar_length: v[4],
            diameter: v[5],
            spacing: v[6],
            name,
        },
    )))
}

/// Parse one equipment/fixture line, refusing a malformed value with
/// `<marker>.payload`. The selector chooses the `ArchCommand` variant.
pub(crate) fn parse_equipment_argument(
    argument: &str,
    text: &str,
    selector: &str,
    marker: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(format!(
            "{marker}.payload: {selector} takes <x> <y> <width> <depth> <height> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<5>(&parts, marker)?;
    let name = (parts.len() > 5).then(|| parts[5..].join(" "));
    let input = EquipmentInput {
        center: point(v[0], v[1], 0.0),
        width: v[2],
        depth: v[3],
        height: v[4],
        name,
    };
    let command = match selector {
        "PLUMBINGFIXTURE" => ArchCommand::PlumbingFixture(input),
        "ELECTRICALEQUIPMENT" => ArchCommand::ElectricalEquipment(input),
        "LIGHTINGFIXTURE" => ArchCommand::LightingFixture(input),
        _ => ArchCommand::MechanicalEquipment(input),
    };
    Ok(CommandPayload::Architecture(command))
}

/// Parse one `DUCTFITTING` line, refusing a malformed value with
/// `ductfitting.payload`.
pub(crate) fn parse_duct_fitting_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "ductfitting.payload: DUCTFITTING takes <x> <y> <z> <width> <arm> <height> [name]; \
             got {text}"
        ));
    }
    let v = parse_numbers::<6>(&parts, "ductfitting")?;
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::DuctFitting(DuctFittingInput {
            corner: point(v[0], v[1], v[2]),
            width: v[3],
            arm: v[4],
            height: v[5],
            name,
        }),
    ))
}

/// Parse one `PIPEFITTING` line, refusing a malformed value with
/// `pipefitting.payload`.
pub(crate) fn parse_pipe_fitting_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(format!(
            "pipefitting.payload: PIPEFITTING takes <x> <y> <z> <diameter> <arm> [name]; got {text}"
        ));
    }
    let v = parse_numbers::<5>(&parts, "pipefitting")?;
    let name = (parts.len() > 5).then(|| parts[5..].join(" "));
    Ok(CommandPayload::Architecture(
        ArchCommand::PipeFitting(PipeFittingInput {
            corner: point(v[0], v[1], v[2]),
            diameter: v[3],
            arm: v[4],
            name,
        }),
    ))
}

/// Parse one `TAG` line: bare (no position) or exactly two coordinates.
pub(crate) fn parse_tag_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    let position = match parts.len() {
        0 => None,
        2 => Some([number(parts[0], 0, "tag")?, number(parts[1], 1, "tag")?]),
        _ => {
            return Err(format!(
                "tag.payload: TAG takes no argument or <x> <y>; got {text}"
            ))
        }
    };
    Ok(CommandPayload::Architecture(ArchCommand::Tag(
        TagInput { position },
    )))
}

/// Parse one `SYMBOL` line, refusing a malformed value with `symbol.payload`.
pub(crate) fn parse_symbol_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 2 {
        return Err(format!(
            "symbol.payload: SYMBOL takes <x> <y> [label]; got {text}"
        ));
    }
    let x = number(parts[0], 0, "symbol")?;
    let y = number(parts[1], 1, "symbol")?;
    let label = (parts.len() > 2).then(|| parts[2..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Symbol(
        SymbolInput {
            origin: point(x, y, 0.0),
            label,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn railing_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_railing_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("RAILING", CommandId::Railing, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn truss_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_truss_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("TRUSS", CommandId::Truss, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn wall_foundation_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_wall_foundation_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "WALLFOUNDATION",
                CommandId::WallFoundation,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn pile_foundation_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_pile_foundation_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "PILEFOUNDATION",
                CommandId::PileFoundation,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn rebar_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_rebar_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("REBAR", CommandId::Rebar, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn rebar_set_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_rebar_set_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("REBARSET", CommandId::RebarSet, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn mechanical_equipment_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_equipment_argument(
            argument,
            text,
            "MECHANICALEQUIPMENT",
            "mechanicalequipment",
        ) {
            Ok(payload) => self.dispatch_typed_argument(
                "MECHANICALEQUIPMENT",
                CommandId::MechanicalEquipment,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn plumbing_fixture_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_equipment_argument(argument, text, "PLUMBINGFIXTURE", "plumbingfixture") {
            Ok(payload) => self.dispatch_typed_argument(
                "PLUMBINGFIXTURE",
                CommandId::PlumbingFixture,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn electrical_equipment_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_equipment_argument(argument, text, "ELECTRICALEQUIPMENT", "electricalequipment")
        {
            Ok(payload) => self.dispatch_typed_argument(
                "ELECTRICALEQUIPMENT",
                CommandId::ElectricalEquipment,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn lighting_fixture_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match parse_equipment_argument(argument, text, "LIGHTINGFIXTURE", "lightingfixture") {
            Ok(payload) => self.dispatch_typed_argument(
                "LIGHTINGFIXTURE",
                CommandId::LightingFixture,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn duct_fitting_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_duct_fitting_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "DUCTFITTING",
                CommandId::DuctFitting,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn pipe_fitting_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_pipe_fitting_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument(
                "PIPEFITTING",
                CommandId::PipeFitting,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn tag_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_tag_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("TAG", CommandId::Tag, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn symbol_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_symbol_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SYMBOL", CommandId::Symbol, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
