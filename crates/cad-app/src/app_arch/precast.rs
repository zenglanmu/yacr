//! Precast concrete elements: `PRECASTELEMENT` and `PRECASTREBAR`.
//!
//! `PRECASTELEMENT` extrudes a rectangular strip centred on a horizontal
//! baseline upward along world `+Z`; `PRECASTREBAR` creates one straight round
//! bar identical in geometry to `REBAR` but under the precast-rebar category.
//! Both are one exact `AcDb3dSolid` body with its declared BIM identity
//! committed in one revision and one undo step.
//!
//! # Honest limits
//!
//! * A precast element is one straight rectangular prism centred on its
//!   baseline: openings, corbels, chamfers, joints and reinforcement are not
//!   modelled.
//! * A precast rebar is one straight prismatic cylinder: hooks, bends,
//!   anchors, lap splices, cover offsets and stirrups are not modelled.
//! * The precast element baseline lies in the `z = 0` plane; a payload whose
//!   points lie off that plane is refused rather than silently shifted.
//! * A carrier without a solid modeler refuses each command with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` from the native connector; these
//!   are natively authored values, not imported claims.
//! * Areas and volumes are drawing units, never silently relabelled as metres.

use super::framing::{perpendicular, unit};
use super::*;

use cad_domain::{BrepCurve, Point3};

impl Application {
    /// `PRECASTELEMENT <x1> <y1> <x2> <y2> <thickness> <height> [name]`.
    pub(crate) fn build_precast_element(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "precastelement";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PrecastElement(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "precastelement.payload",
                    "PRECASTELEMENT takes <x1> <y1> <x2> <y2> <thickness> <height> [name]",
                ))
            }
        };
        require_point(
            input.first,
            "precastelement.point",
            "first baseline endpoint",
        )?;
        require_point(
            input.second,
            "precastelement.point",
            "second baseline endpoint",
        )?;
        if input.first.z != 0.0 || input.second.z != 0.0 {
            return Err(invalid(
                "precastelement.point",
                "the precast element baseline must lie on z = 0",
            ));
        }
        let dx = input.second.x - input.first.x;
        let dy = input.second.y - input.first.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length(
            "precastelement.length",
            "the precast element length",
            length,
        )?;
        let thickness = validate_length(
            "precastelement.thickness",
            "the precast element thickness",
            input.thickness,
        )?;
        let height = validate_length(
            "precastelement.height",
            "the precast element height",
            input.height,
        )?;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: 0.0,
            },
            "precastelement.length",
            "baseline direction",
        )?;
        // The horizontal left normal of the baseline; the strip is centred on it.
        let normal = Point3 {
            x: -direction.y,
            y: direction.x,
            z: 0.0,
        };
        let half = thickness * 0.5;
        let corner = |base: Point3, side: f64| Point3 {
            x: base.x + normal.x * side,
            y: base.y + normal.y * side,
            z: 0.0,
        };
        let a = corner(input.first, half);
        let b = corner(input.second, half);
        let c = corner(input.second, -half);
        let d = corner(input.first, -half);
        let curves = vec![
            BrepCurve::Line { start: a, end: b },
            BrepCurve::Line { start: b, end: c },
            BrepCurve::Line { start: c, end: d },
            BrepCurve::Line { start: d, end: a },
        ];
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("precastelement.name", name)?,
            None => auto_name(drawing, "precast_element", "Precast"),
        };
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let body = self.exact_solid(session, command, &curves, up, height, marker)?;
        let area = length * thickness;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Thickness", thickness),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "precast_element"),
                    text_property("Name", &name),
                    real_property("StartX", input.first.x),
                    real_property("StartY", input.first.y),
                    real_property("StartZ", input.first.z),
                    real_property("EndX", input.second.x),
                    real_property("EndY", input.second.y),
                    real_property("EndZ", input.second.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, 0.0) {
            psets.push(level);
        }
        let element = native_element("precast_element", &name, psets);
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
            code: "precastelement.created".into(),
            message: format!(
                "PRECASTELEMENT: created `{name}` ({length} long, thickness {thickness}, height \
                 {height})"
            ),
        }];
        Ok(outcome)
    }

    /// `PRECASTREBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
    pub(crate) fn build_precast_rebar(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "precastrebar";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PrecastRebar(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "precastrebar.payload",
                    "PRECASTREBAR takes <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]",
                ))
            }
        };
        require_point(input.start, "precastrebar.point", "start")?;
        require_point(input.end, "precastrebar.point", "end")?;
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let dz = input.end.z - input.start.z;
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        validate_length("precastrebar.length", "the bar length", length)?;
        let diameter =
            validate_length("precastrebar.diameter", "the bar diameter", input.diameter)?;
        let radius = diameter * 0.5;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: dz,
            },
            "precastrebar.direction",
            "bar direction",
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("precastrebar.name", name)?,
            None => auto_name(drawing, "precast_rebar", "PrecastRebar"),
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
                    text_property("Category", "precast_rebar"),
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
        let profile = [BrepCurve::Circle {
            center: input.start,
            normal: direction,
            u_dir: perpendicular(direction),
            radius,
        }];
        let body = self.exact_solid(session, command, &profile, direction, length, marker)?;
        let element = native_element("precast_rebar", &name, psets);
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
            code: "precastrebar.created".into(),
            message: format!("PRECASTREBAR: created `{name}` ({length} long, diameter {diameter})"),
        }];
        Ok(outcome)
    }
}
