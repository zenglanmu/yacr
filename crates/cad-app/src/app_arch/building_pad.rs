//! `BUILDINGPAD`: one axis-aligned rectangular pad extruded below the base plane.
//!
//! The two corners define an axis-aligned rectangle at `z = 0` (the corners are
//! normalised to min/max, so either order works). The counter-clockwise
//! four-line profile is extruded along world `-Z` by the requested thickness
//! through the exact-solid kernel: a building pad sits below its base plane.
//! The body and its declared BIM identity commit in one revision and one undo
//! step.
//!
//! # Honest limits
//!
//! * The pad is one straight rectangular extrusion; sloped, curved or
//!   multi-segment pads are not modelled and the psets record the values the
//!   command actually used.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * Areas and volumes are drawing units, never silently relabelled as metres.

use super::*;

use cad_domain::BrepCurve;

impl Application {
    /// `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]`.
    pub(crate) fn build_building_pad(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::BuildingPad(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "buildingpad.payload",
                    "BUILDINGPAD takes <x1> <y1> <x2> <y2> <thickness> [name]",
                ))
            }
        };
        require_point(input.first, "buildingpad.point", "first corner")?;
        require_point(input.second, "buildingpad.point", "second corner")?;
        let width = (input.second.x - input.first.x).abs();
        let depth = (input.second.y - input.first.y).abs();
        if !(width.is_finite() && depth.is_finite() && width > 0.0 && depth > 0.0) {
            return Err(invalid(
                "buildingpad.rect",
                format!(
                    "the two corners must span a rectangle with positive width and depth; \
                     got {width} x {depth}"
                ),
            ));
        }
        let thickness = validate_length(
            "buildingpad.thickness",
            "the building pad thickness",
            input.thickness,
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("buildingpad.name", name)?,
            None => auto_name(drawing, "building_pad", "BuildingPad"),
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
        let down = Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        };
        let body = self.exact_solid(session, command, &curves, down, thickness, "buildingpad")?;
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
                    text_property("Category", "building_pad"),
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
        let element = native_element("building_pad", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "buildingpad",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "buildingpad.created".into(),
            message: format!(
                "BUILDINGPAD: created `{name}` ({width} x {depth} x {thickness}) below z = 0"
            ),
        }];
        Ok(outcome)
    }
}
