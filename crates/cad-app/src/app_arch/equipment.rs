//! `MECHANICALEQUIPMENT`, `PLUMBINGFIXTURE`, `ELECTRICALEQUIPMENT` and
//! `LIGHTINGFIXTURE`: one rectangular placeholder box per equipment element.
//!
//! Each command builds a `width` (X) × `depth` (Y) rectangle centred on
//! `(center.x, center.y)` on the base plane `z = 0`, extrudes it along `+Z` by
//! `height` through the injected exact-solid modeler, and commits the body and
//! its declared BIM identity in one revision and one undo step. Names are
//! explicit (validated) or category-counted `<Prefix> <n>`.
//!
//! # Honest limits
//!
//! * This is a **box placeholder** for an equipment family, not a real family
//!   geometry: no grilles/air outlets/duct connections, no plumbing fixture
//!   inlets or drains, no pipe or conduit ports, no electrical circuit or
//!   panel connection, and no lighting photometry/distribution model. Real
//!   equipment shapes are not supported.
//! * The base plane is fixed at `z = 0` (the payload carries no elevation and
//!   the parser fixes `center.z`); `center.z` is finite-checked but does not
//!   move the body and no `Level` pset is inferred.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * Areas, lengths and volumes are drawing units, never relabelled as metres.

use super::*;

use cad_domain::{BrepCurve, Point3};

/// The four equipment kinds sharing one box-shaped command family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EquipmentKind {
    Mechanical,
    Plumbing,
    Electrical,
    Lighting,
}

impl EquipmentKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Mechanical => "mechanicalequipment",
            Self::Plumbing => "plumbingfixture",
            Self::Electrical => "electricalequipment",
            Self::Lighting => "lightingfixture",
        }
    }

    fn category(self) -> &'static str {
        match self {
            Self::Mechanical => "mechanical_equipment",
            Self::Plumbing => "plumbing_fixture",
            Self::Electrical => "electrical_equipment",
            Self::Lighting => "lighting_fixture",
        }
    }

    fn command(self) -> &'static str {
        match self {
            Self::Mechanical => "MECHANICALEQUIPMENT",
            Self::Plumbing => "PLUMBINGFIXTURE",
            Self::Electrical => "ELECTRICALEQUIPMENT",
            Self::Lighting => "LIGHTINGFIXTURE",
        }
    }

    fn name_prefix(self) -> &'static str {
        match self {
            Self::Mechanical => "MechanicalEquipment",
            Self::Plumbing => "PlumbingFixture",
            Self::Electrical => "ElectricalEquipment",
            Self::Lighting => "LightingFixture",
        }
    }
}

impl Application {
    /// `MECHANICALEQUIPMENT|PLUMBINGFIXTURE|ELECTRICALEQUIPMENT|LIGHTINGFIXTURE
    /// <x> <y> <width> <depth> <height> [name]`.
    pub(crate) fn build_equipment(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: EquipmentKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.label();
        let input = match (&command.payload, kind) {
            (
                CommandPayload::Architecture(ArchCommand::MechanicalEquipment(input)),
                EquipmentKind::Mechanical,
            )
            | (
                CommandPayload::Architecture(ArchCommand::PlumbingFixture(input)),
                EquipmentKind::Plumbing,
            )
            | (
                CommandPayload::Architecture(ArchCommand::ElectricalEquipment(input)),
                EquipmentKind::Electrical,
            )
            | (
                CommandPayload::Architecture(ArchCommand::LightingFixture(input)),
                EquipmentKind::Lighting,
            ) => input.clone(),
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes <x> <y> <width> <depth> <height> [name]",
                        kind.command()
                    ),
                ))
            }
        };
        require_point(input.center, &format!("{marker}.point"), "center")?;
        let width = validate_length(
            &format!("{marker}.width"),
            "the equipment width",
            input.width,
        )?;
        let depth = validate_length(
            &format!("{marker}.depth"),
            "the equipment depth",
            input.depth,
        )?;
        let height = validate_length(
            &format!("{marker}.height"),
            "the equipment height",
            input.height,
        )?;
        let cx = input.center.x;
        let cy = input.center.y;
        let hw = width * 0.5;
        let hd = depth * 0.5;
        let corner = |sx: f64, sy: f64| Point3 {
            x: cx + sx,
            y: cy + sy,
            z: 0.0,
        };
        let a = corner(-hw, -hd);
        let b = corner(hw, -hd);
        let c = corner(hw, hd);
        let d = corner(-hw, hd);
        let curves = vec![
            BrepCurve::Line { start: a, end: b },
            BrepCurve::Line { start: b, end: c },
            BrepCurve::Line { start: c, end: d },
            BrepCurve::Line { start: d, end: a },
        ];
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let body = self.exact_solid(session, command, &curves, up, height, marker)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name(&format!("{marker}.name"), name)?,
            None => auto_name(drawing, kind.category(), kind.name_prefix()),
        };
        let area = width * depth;
        let psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    real_property("CenterX", cx),
                    real_property("CenterY", cy),
                    real_property("CenterZ", 0.0),
                ],
            ),
        ];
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
                "{}: created `{name}` ({width} x {depth} x {height})",
                kind.command()
            ),
        }];
        Ok(outcome)
    }
}
