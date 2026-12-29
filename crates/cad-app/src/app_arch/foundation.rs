//! `WALLFOUNDATION` and `PILEFOUNDATION`: strip and pile foundations.
//!
//! `WALLFOUNDATION` extrudes a rectangular strip centred on a horizontal
//! baseline upward along world `+Z`; `PILEFOUNDATION` extrudes a circular
//! section centred on a point downward along world `-Z`. Both are one exact
//! `AcDb3dSolid` body with its declared BIM identity committed in one revision
//! and one undo step.
//!
//! # Honest limits
//!
//! * A strip foundation is a straight rectangle centred on its baseline:
//!   curved strips, steps, joins and reinforcement are not modelled.
//! * A pile is one straight cylinder: batter, pile caps, rebar cages and soil
//!   interaction are not modelled.
//! * Both commands build on the plane `z = 0`; a payload whose points lie off
//!   that plane is refused rather than silently shifted.
//! * A carrier without a solid modeler refuses each command with
//!   `unsupported-runtime: solid-modeler` and writes nothing.
//! * The BIM identity is `evidence: declared`, source connector `native`.

use super::framing::{perpendicular, unit};
use super::*;

use cad_domain::{BrepCurve, Point3};

impl Application {
    /// `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]`.
    pub(crate) fn build_wall_foundation(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "wallfoundation";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::WallFoundation(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "wallfoundation.payload",
                    "WALLFOUNDATION takes <x1> <y1> <x2> <y2> <width> <height> [name]",
                ))
            }
        };
        require_point(input.start, "wallfoundation.point", "start")?;
        require_point(input.end, "wallfoundation.point", "end")?;
        if input.start.z != 0.0 || input.end.z != 0.0 {
            return Err(invalid(
                "wallfoundation.point",
                "the foundation baseline must lie on z = 0",
            ));
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length("wallfoundation.length", "the foundation length", length)?;
        let width = validate_length("wallfoundation.width", "the foundation width", input.width)?;
        let height = validate_length(
            "wallfoundation.height",
            "the foundation height",
            input.height,
        )?;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: 0.0,
            },
            "wallfoundation.direction",
            "baseline direction",
        )?;
        // The horizontal normal of the baseline; the strip is centred on it.
        let normal = Point3 {
            x: -direction.y,
            y: direction.x,
            z: 0.0,
        };
        let half = width * 0.5;
        let corner = |base: Point3, side: f64| Point3 {
            x: base.x + normal.x * side,
            y: base.y + normal.y * side,
            z: 0.0,
        };
        let a = corner(input.start, half);
        let b = corner(input.end, half);
        let c = corner(input.end, -half);
        let d = corner(input.start, -half);
        let curves = vec![
            BrepCurve::Line { start: a, end: b },
            BrepCurve::Line { start: b, end: c },
            BrepCurve::Line { start: c, end: d },
            BrepCurve::Line { start: d, end: a },
        ];
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("wallfoundation.name", name)?,
            None => auto_name(drawing, "wall_foundation", "WallFoundation"),
        };
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let body = self.exact_solid(session, command, &curves, up, height, marker)?;
        let area = length * width;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "wall_foundation"),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, 0.0) {
            psets.push(level);
        }
        let element = native_element("wall_foundation", &name, psets);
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
            code: "wallfoundation.created".into(),
            message: format!(
                "WALLFOUNDATION: created `{name}` ({length} long, {width} wide, {height} high)"
            ),
        }];
        Ok(outcome)
    }

    /// `PILEFOUNDATION <x> <y> <diameter> <depth> [name]`.
    pub(crate) fn build_pile_foundation(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "pilefoundation";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PileFoundation(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "pilefoundation.payload",
                    "PILEFOUNDATION takes <x> <y> <diameter> <depth> [name]",
                ))
            }
        };
        require_point(input.center, "pilefoundation.point", "center")?;
        if input.center.z != 0.0 {
            return Err(invalid(
                "pilefoundation.point",
                "the pile top must lie on z = 0",
            ));
        }
        let diameter = validate_length(
            "pilefoundation.diameter",
            "the pile diameter",
            input.diameter,
        )?;
        let depth = validate_length("pilefoundation.depth", "the pile depth", input.depth)?;
        let radius = diameter * 0.5;
        let down = Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        };
        let center = Point3 {
            x: input.center.x,
            y: input.center.y,
            z: 0.0,
        };
        let profile = [BrepCurve::Circle {
            center,
            normal: down,
            u_dir: perpendicular(down),
            radius,
        }];
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("pilefoundation.name", name)?,
            None => auto_name(drawing, "pile_foundation", "PileFoundation"),
        };
        let body = self.exact_solid(session, command, &profile, down, depth, marker)?;
        let volume = std::f64::consts::PI * radius * radius * depth;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Diameter", diameter),
                    real_property("Radius", radius),
                    real_property("Depth", depth),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "pile_foundation"),
                    text_property("Name", &name),
                    real_property("CenterX", input.center.x),
                    real_property("CenterY", input.center.y),
                    real_property("BaseZ", 0.0),
                    real_property("TipZ", -depth),
                    real_property("TopX", input.center.x),
                    real_property("TopY", input.center.y),
                    real_property("TopZ", 0.0),
                    real_property("BottomX", input.center.x),
                    real_property("BottomY", input.center.y),
                    real_property("BottomZ", -depth),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, 0.0) {
            psets.push(level);
        }
        let element = native_element("pile_foundation", &name, psets);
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
            code: "pilefoundation.created".into(),
            message: format!(
                "PILEFOUNDATION: created `{name}` (diameter {diameter}, depth {depth}) at ({}, {})",
                input.center.x, input.center.y
            ),
        }];
        Ok(outcome)
    }
}
