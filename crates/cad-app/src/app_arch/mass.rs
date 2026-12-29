//! `MASSINSITU <height> [name]`: one in-place mass from a selected closed
//! planar straight profile extruded up the world Z axis.
//!
//! The profile is resolved by the shared `profile_from_refs` rules (a closed
//! LINE chain, a closed straight LWPOLYLINE, or one CIRCLE) and must be
//! straight: a circle profile is refused by name because the mass area and
//! perimeter assumptions here are polygon-based. Every profile refusal is
//! remapped to `mass.profile`, so the command has one stable refusal marker
//! per stage: `mass.payload`, `mass.height`, `mass.name`, `mass.selection` and
//! `mass.profile`. The body and its declared BIM identity commit in one
//! revision and one undo step; without a solid modeler the command refuses
//! with `unsupported-runtime: solid-modeler` and writes nothing.

use super::*;

use cad_domain::{BrepCurve, Point3};

impl Application {
    /// `MASSINSITU <height> [name]`.
    pub(crate) fn build_mass(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Mass(input)) => input.clone(),
            _ => {
                return Err(invalid("mass.payload", "MASSINSITU takes <height> [name]"))
            }
        };
        let height = validate_length("mass.height", "the mass height", input.height)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("mass.name", name)?,
            None => auto_name(drawing, "mass", "Mass"),
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid("mass.selection", "select one closed planar profile first"));
        }
        let profile = self
            .profile_from_refs(command.document, &refs)
            .map_err(|error| invalid("mass.profile", format!("{error:?}")))?;
        let mut points: Vec<Point3> = Vec::with_capacity(profile.curves.len());
        for curve in &profile.curves {
            match curve {
                BrepCurve::Line { start, .. } => points.push(*start),
                other => {
                    return Err(invalid(
                        "mass.profile",
                        format!(
                            "the mass profile must be straight; found {}",
                            super::curve_name(other)
                        ),
                    ))
                }
            }
        }
        let area = cad_geometry::measure_polygon_area(&points, 1e-6)
            .map_err(|error| invalid("mass.profile", format!("{error:?}")))?;
        let body = self.exact_solid(
            session,
            command,
            &profile.curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            height,
            "mass",
        )?;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "mass"),
                    text_property("Name", &name),
                ],
            ),
        ];
        // The mass base is the profile plane's elevation, not an assumed z = 0.
        if let Some(level) = level_pset_for_z(
            drawing,
            points.first().map_or(0.0, |point| point.z),
        ) {
            psets.push(level);
        }
        let element = native_element("mass", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "mass",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "mass.created".into(),
            message: format!(
                "MASSINSITU: created `{name}` ({height} high, area {area}, volume {})",
                area * height
            ),
        }];
        Ok(outcome)
    }
}
