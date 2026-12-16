//! MEP straight runs: `DUCT`, `CABLETRAY`, `PIPE` and `CONDUIT`.
//!
//! A duct or cable tray is the same straight rectangular member construction as
//! `BEAM` (a rectangular section perpendicular to the baseline extruded along
//! it); a pipe or conduit is the circular sibling: a single full circle profile
//! perpendicular to the baseline extruded along it. Every command creates one
//! exact `AcDb3dSolid` and its declared BIM identity in one revision / one undo
//! step, and refuses invalid or non-finite runs before calling the modeler.

use super::framing::{member_section, perpendicular, unit};
use super::*;

use cad_domain::{BrepCurve, Point3};

/// Which straight MEP run a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MepKind {
    Duct,
    CableTray,
    Pipe,
    Conduit,
}

impl MepKind {
    fn category(self) -> &'static str {
        match self {
            MepKind::Duct => "duct",
            MepKind::CableTray => "cable_tray",
            MepKind::Pipe => "pipe",
            MepKind::Conduit => "conduit",
        }
    }

    fn label(self) -> &'static str {
        match self {
            MepKind::Duct => "duct",
            MepKind::CableTray => "cable_tray",
            MepKind::Pipe => "pipe",
            MepKind::Conduit => "conduit",
        }
    }

    fn command(self) -> &'static str {
        match self {
            MepKind::Duct => "DUCT",
            MepKind::CableTray => "CABLETRAY",
            MepKind::Pipe => "PIPE",
            MepKind::Conduit => "CONDUIT",
        }
    }

    fn name_prefix(self) -> &'static str {
        match self {
            MepKind::Duct => "Duct",
            MepKind::CableTray => "CableTray",
            MepKind::Pipe => "Pipe",
            MepKind::Conduit => "Conduit",
        }
    }

    fn is_round(self) -> bool {
        matches!(self, MepKind::Pipe | MepKind::Conduit)
    }
}

impl Application {
    /// `DUCT`/`CABLETRAY`/`PIPE`/`CONDUIT`: one straight run between two points.
    pub(crate) fn build_mep_run(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: MepKind,
    ) -> CadResult<CommandOutcome> {
        if kind.is_round() {
            return self.build_round_run(session, command, kind);
        }
        self.build_rect_run(session, command, kind)
    }

    fn build_rect_run(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: MepKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.label();
        let input = match (&command.payload, kind) {
            (CommandPayload::Architecture(ArchCommand::Duct(input)), MepKind::Duct)
            | (CommandPayload::Architecture(ArchCommand::CableTray(input)), MepKind::CableTray) => {
                input.clone()
            }
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]",
                        kind.command()
                    ),
                ))
            }
        };
        require_point(input.start, &format!("{marker}.point"), "start")?;
        require_point(input.end, &format!("{marker}.point"), "end")?;
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let dz = input.end.z - input.start.z;
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        validate_length(&format!("{marker}.length"), "the run length", length)?;
        let width = validate_length(&format!("{marker}.width"), "the run width", input.width)?;
        let height = validate_length(&format!("{marker}.height"), "the run height", input.height)?;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: dz,
            },
            &format!("{marker}.direction"),
            "baseline direction",
        )?;
        let curves = member_section(input.start, direction, width, height);
        let body = self.exact_solid(session, command, &curves, direction, length, marker)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name(&format!("{marker}.name"), name)?,
            None => auto_name(drawing, kind.category(), kind.name_prefix()),
        };
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Volume", length * width * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("StartZ", input.start.z),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                    real_property("EndZ", input.end.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, input.start.z) {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            marker,
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{marker}.created"),
            message: format!(
                "{}: created `{name}` ({length} long, {width} wide, {height} high)",
                kind.command()
            ),
        }];
        Ok(outcome)
    }

    fn build_round_run(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: MepKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.label();
        let input = match (&command.payload, kind) {
            (CommandPayload::Architecture(ArchCommand::Pipe(input)), MepKind::Pipe)
            | (CommandPayload::Architecture(ArchCommand::Conduit(input)), MepKind::Conduit) => {
                input.clone()
            }
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]",
                        kind.command()
                    ),
                ))
            }
        };
        require_point(input.start, &format!("{marker}.point"), "start")?;
        require_point(input.end, &format!("{marker}.point"), "end")?;
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let dz = input.end.z - input.start.z;
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        validate_length(&format!("{marker}.length"), "the run length", length)?;
        let diameter = validate_length(
            &format!("{marker}.diameter"),
            "the run diameter",
            input.diameter,
        )?;
        let radius = diameter * 0.5;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: dz,
            },
            &format!("{marker}.direction"),
            "baseline direction",
        )?;
        let profile = [BrepCurve::Circle {
            center: input.start,
            normal: direction,
            u_dir: perpendicular(direction),
            radius,
        }];
        let body = self.exact_solid(session, command, &profile, direction, length, marker)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name(&format!("{marker}.name"), name)?,
            None => auto_name(drawing, kind.category(), kind.name_prefix()),
        };
        let volume = std::f64::consts::PI * radius * radius * length;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Diameter", diameter),
                    real_property("Radius", radius),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("StartZ", input.start.z),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                    real_property("EndZ", input.end.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, input.start.z) {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            marker,
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{marker}.created"),
            message: format!(
                "{}: created `{name}` ({length} long, diameter {diameter})",
                kind.command()
            ),
        }];
        Ok(outcome)
    }
}
