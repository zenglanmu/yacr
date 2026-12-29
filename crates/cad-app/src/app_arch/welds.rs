//! `WELDS`: one straight fillet-weld bead.
//!
//! The bead is a prism whose cross-section is a right isosceles triangle with
//! both legs `leg` long: the root sits on the baseline start, one leg runs
//! along the section's first axis and the other along its second axis. The
//! profile is perpendicular to the baseline and extrudes along it by the
//! baseline length through the exact solid kernel.
//!
//! # Honest limits
//!
//! * The bead is a **straight** triangular prism. Curved weld paths, convex
//!   fillets, multi-pass welds, weld symbols and the connected parts are not
//!   modelled.
//! * The section axes follow the member section convention: the first axis is
//!   `perpendicular(direction)` and the second is `cross(first, direction)`.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` from the native connector.

use super::framing::{perpendicular, unit};
use super::*;

use cad_domain::{BrepCurve, Point3};

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

impl Application {
    /// `WELDS <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]`.
    pub(crate) fn build_welds(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Welds(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "welds.payload",
                    "WELDS takes <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]",
                ))
            }
        };
        require_point(input.start, "welds.point", "start")?;
        require_point(input.end, "welds.point", "end")?;
        let leg = validate_length("welds.leg", "the weld leg", input.leg)?;
        let delta = Point3 {
            x: input.end.x - input.start.x,
            y: input.end.y - input.start.y,
            z: input.end.z - input.start.z,
        };
        let direction = unit(delta, "welds.direction", "weld direction")?;
        let length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
        validate_length("welds.length", "the weld length", length)?;
        let side = perpendicular(direction);
        let vertical = cross(side, direction);
        let root = input.start;
        let a = Point3 {
            x: root.x + side.x * leg,
            y: root.y + side.y * leg,
            z: root.z + side.z * leg,
        };
        let b = Point3 {
            x: root.x + vertical.x * leg,
            y: root.y + vertical.y * leg,
            z: root.z + vertical.z * leg,
        };
        let profile = vec![
            BrepCurve::Line {
                start: root,
                end: a,
            },
            BrepCurve::Line { start: a, end: b },
            BrepCurve::Line {
                start: b,
                end: root,
            },
        ];
        let body = self.exact_solid(session, command, &profile, direction, length, "welds")?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("welds.name", name)?,
            None => auto_name(drawing, "steel_weld", "Weld"),
        };
        let area = 0.5 * leg * leg;
        let volume = area * length;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Leg", leg),
                    real_property("Area", area),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "steel_weld"),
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
        let element = native_element("steel_weld", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "welds",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "welds.created".into(),
            message: format!("WELDS: created `{name}` ({length} long, leg {leg})"),
        }];
        Ok(outcome)
    }
}
