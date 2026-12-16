//! `FOOTING`: one isolated rectangular footing centered on a point.
//!
//! The footprint is an axis-aligned `width` (X) × `depth` (Y) rectangle centred
//! at `(center.x, center.y)` on the base plane `z = center.z`; the exact-solid
//! kernel extrudes it along world `+Z` by `height`. The body and its declared
//! BIM identity commit in one revision and one undo step.

use super::*;

use cad_domain::{BrepCurve, Point3};

impl Application {
    /// `FOOTING <x> <y> <width> <depth> <height> [name]`.
    pub(crate) fn build_footing(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Footing(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "footing.payload",
                    "FOOTING takes <x> <y> <width> <depth> <height> [name]",
                ))
            }
        };
        require_point(input.center, "footing.point", "center")?;
        let width = validate_length("footing.width", "the footing width", input.width)?;
        let depth = validate_length("footing.depth", "the footing depth", input.depth)?;
        let height = validate_length("footing.height", "the footing height", input.height)?;
        let z = input.center.z;
        let hw = width * 0.5;
        let hd = depth * 0.5;
        let corner = |sx: f64, sy: f64| Point3 {
            x: input.center.x + sx,
            y: input.center.y + sy,
            z,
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
        let body = self.exact_solid(session, command, &curves, up, height, "footing")?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("footing.name", name)?,
            None => auto_name(drawing, "footing", "Footing"),
        };
        let area = width * depth;
        let mut psets = vec![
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
                    text_property("Category", "footing"),
                    text_property("Name", &name),
                    real_property("CenterX", input.center.x),
                    real_property("CenterY", input.center.y),
                    real_property("CenterZ", input.center.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("footing", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "footing",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "footing.created".into(),
            message: format!(
                "FOOTING: created `{name}` ({width} x {depth} x {height}) at ({}, {})",
                input.center.x, input.center.y
            ),
        }];
        Ok(outcome)
    }
}
