//! `FLOOR` / `ROOF`: extrude the selected closed profile into a slab body.
//!
//! The profile is the current selection (the same closed straight LINE ring /
//! closed straight LWPOLYLINE `EXTRUDE` accepts). `FLOOR` extrudes **down** from
//! the profile plane, `ROOF` **up**; the body is one exact `AcDb3dSolid` tagged
//! with BIM category `floor`/`roof`, and the area/volume psets are the analytic
//! values of the profile and the requested thickness.

use super::*;

use cad_domain::{BrepCurve, ObjectId, Point3, SemanticGeometry};

/// Which slab a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlabKind {
    Floor,
    Roof,
    Ceiling,
}

impl SlabKind {
    fn category(self) -> &'static str {
        match self {
            SlabKind::Floor => "floor",
            SlabKind::Roof => "roof",
            SlabKind::Ceiling => "ceiling",
        }
    }

    fn label(self) -> &'static str {
        match self {
            SlabKind::Floor => "floor",
            SlabKind::Roof => "roof",
            SlabKind::Ceiling => "ceiling",
        }
    }

    fn direction(self) -> Point3 {
        match self {
            SlabKind::Floor | SlabKind::Ceiling => Point3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            SlabKind::Roof => Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        }
    }

    fn default_thickness(self) -> f64 {
        match self {
            SlabKind::Floor => 0.2,
            SlabKind::Roof => 0.3,
            SlabKind::Ceiling => 0.1,
        }
    }

    fn name_prefix(self) -> &'static str {
        match self {
            SlabKind::Floor => "Floor",
            SlabKind::Roof => "Roof",
            SlabKind::Ceiling => "Ceiling",
        }
    }
}

impl Application {
    /// `FLOOR <thickness>` / `ROOF <thickness>` on the selected closed profile.
    pub(crate) fn build_slab(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SlabKind,
    ) -> CadResult<CommandOutcome> {
        let thickness = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Floor(input))
            | CommandPayload::Architecture(ArchCommand::Roof(input))
            | CommandPayload::Architecture(ArchCommand::Ceiling(input)) => input.thickness,
            CommandPayload::None => kind.default_thickness(),
            _ => {
                return Err(invalid(
                    &format!("{}.payload", kind.label()),
                    format!(
                        "{} takes <thickness> or no payload",
                        kind.label().to_ascii_uppercase()
                    ),
                ))
            }
        };
        let thickness = validate_length(
            &format!("{}.thickness", kind.label()),
            "the slab thickness",
            thickness,
        )?;
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                &format!("{}.selection", kind.label()),
                "select one closed planar profile first",
            ));
        }
        let profile = self.profile_from_refs(command.document, &refs)?;
        let mut points: Vec<Point3> = Vec::with_capacity(profile.curves.len());
        for curve in &profile.curves {
            match curve {
                BrepCurve::Line { start, .. } => points.push(*start),
                other => {
                    return Err(invalid(
                        &format!("{}.profile", kind.label()),
                        format!(
                            "the slab profile must be straight; found {}",
                            super::curve_name(other)
                        ),
                    ))
                }
            }
        }
        let area = cad_geometry::measure_polygon_area(&points, 1e-6)
            .map_err(|error| invalid(&format!("{}.profile", kind.label()), format!("{error:?}")))?;
        let body = self.exact_solid(
            session,
            command,
            &profile.curves,
            kind.direction(),
            thickness,
            kind.label(),
        )?;
        let drawing = self.drawing(command.document)?;
        let name = auto_name(drawing, kind.category(), kind.name_prefix());
        let mut psets = vec![
            super::pset(
                "Dimensions",
                vec![
                    real_property("Thickness", thickness),
                    real_property("Area", area),
                    real_property("Volume", area * thickness),
                ],
            ),
            super::pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                ],
            ),
        ];
        if let Some(level) =
            super::level_pset_for_z(drawing, points.first().map_or(0.0, |point| point.z))
        {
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
            kind.label(),
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{}.created", kind.label()),
            message: format!(
                "{}: created `{name}` ({area} area, {thickness} thick)",
                kind.label().to_ascii_uppercase()
            ),
        }];
        Ok(outcome)
    }
}
