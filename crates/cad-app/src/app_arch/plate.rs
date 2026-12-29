//! `PLATE`: one axis-aligned rectangular steel plate extruded up from `z = 0`.
//!
//! The two corners define an axis-aligned rectangle at `z = 0` (either corner
//! order is accepted and normalised). The counter-clockwise four-line profile
//! is extruded along world `+Z` by the requested thickness through the exact
//! solid kernel. The body and its declared BIM identity commit in one revision
//! and one undo step.
//!
//! # Honest limits
//!
//! * The plate is one straight rectangular extrusion on the `z = 0` work plane;
//!   sloped, bent, perforated or profiled plates and bolt holes are not modelled.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` from the native connector.
//! * Areas and volumes are drawing units, never silently relabelled as metres.

use super::*;

use cad_domain::BrepCurve;

impl Application {
    /// `PLATE <x1> <y1> <x2> <y2> <thickness> [name]`.
    pub(crate) fn build_plate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Plate(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "plate.payload",
                    "PLATE takes <x1> <y1> <x2> <y2> <thickness> [name]",
                ))
            }
        };
        require_point(input.first, "plate.point", "first corner")?;
        require_point(input.second, "plate.point", "second corner")?;
        let width = (input.second.x - input.first.x).abs();
        let depth = (input.second.y - input.first.y).abs();
        if !(width.is_finite() && depth.is_finite() && width > 0.0 && depth > 0.0) {
            return Err(invalid(
                "plate.rect",
                format!(
                    "the two corners must span a rectangle with positive width and depth; \
                     got {width} x {depth}"
                ),
            ));
        }
        let thickness = validate_length("plate.thickness", "the plate thickness", input.thickness)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("plate.name", name)?,
            None => auto_name(drawing, "steel_plate", "Plate"),
        };
        let min_x = input.first.x.min(input.second.x);
        let max_x = input.first.x.max(input.second.x);
        let min_y = input.first.y.min(input.second.y);
        let max_y = input.first.y.max(input.second.y);
        let corner = |x: f64, y: f64| Point3 { x, y, z: 0.0 };
        let a = corner(min_x, min_y);
        let b = corner(max_x, min_y);
        let c = corner(max_x, max_y);
        let d = corner(min_x, max_y);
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
        let body = self.exact_solid(session, command, &curves, up, thickness, "plate")?;
        let area = width * depth;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("Thickness", thickness),
                    real_property("Area", area),
                    real_property("Volume", area * thickness),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "steel_plate"),
                    text_property("Name", &name),
                    real_property("MinX", min_x),
                    real_property("MinY", min_y),
                    real_property("MaxX", max_x),
                    real_property("MaxY", max_y),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, 0.0) {
            psets.push(level);
        }
        let element = native_element("steel_plate", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "plate",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "plate.created".into(),
            message: format!("PLATE: created `{name}` ({width} x {depth}, thickness {thickness})"),
        }];
        Ok(outcome)
    }
}
