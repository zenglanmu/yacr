//! `ROOM` / `BIMAREA` / `BIMSPACE` / `BIMZONE` / `HVACZONE`: bind a selected
//! closed straight boundary.
//!
//! One shared region-kind path owns boundary validation, area/perimeter, the
//! boundary polyline, the centroid area label, the level association and the
//! one-revision/one-undo commit. The only per-kind differences are the BIM
//! category, pset name, auto-name prefix, marker and diagnostic code.

use super::*;

use cad_domain::{BrepCurve, Point3};

/// Which region element a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegionKind {
    Room,
    BimArea,
    BimSpace,
    Zone,
    HvacZone,
}

impl RegionKind {
    fn category(self) -> &'static str {
        match self {
            RegionKind::Room => "room",
            RegionKind::BimArea => "area",
            RegionKind::BimSpace => "space",
            RegionKind::Zone => "zone",
            RegionKind::HvacZone => "hvac_zone",
        }
    }

    fn pset_name(self) -> &'static str {
        match self {
            RegionKind::Room => "Room Data",
            RegionKind::BimArea => "Area Data",
            RegionKind::BimSpace => "Space Data",
            RegionKind::Zone => "Zone Data",
            RegionKind::HvacZone => "HVAC Zone Data",
        }
    }

    fn name_prefix(self) -> &'static str {
        match self {
            RegionKind::Room => "Room",
            RegionKind::BimArea => "Area",
            RegionKind::BimSpace => "Space",
            RegionKind::Zone => "Zone",
            RegionKind::HvacZone => "HvacZone",
        }
    }

    fn marker(self) -> &'static str {
        match self {
            RegionKind::Room => "room",
            RegionKind::BimArea => "bimarea",
            RegionKind::BimSpace => "bimspace",
            RegionKind::Zone => "bimzone",
            RegionKind::HvacZone => "hvaczone",
        }
    }

    fn command(self) -> &'static str {
        match self {
            RegionKind::Room => "ROOM",
            RegionKind::BimArea => "BIMAREA",
            RegionKind::BimSpace => "BIMSPACE",
            RegionKind::Zone => "BIMZONE",
            RegionKind::HvacZone => "HVACZONE",
        }
    }
}

impl Application {
    /// `ROOM` / `BIMAREA` / `BIMSPACE` / `BIMZONE` / `HVACZONE`: bind the
    /// selected closed boundary.
    pub(crate) fn build_region(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: RegionKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.marker();
        let name = match (&command.payload, kind) {
            (CommandPayload::Architecture(ArchCommand::Room(input)), RegionKind::Room)
            | (CommandPayload::Architecture(ArchCommand::BimArea(input)), RegionKind::BimArea)
            | (CommandPayload::Architecture(ArchCommand::BimSpace(input)), RegionKind::BimSpace)
            | (CommandPayload::Architecture(ArchCommand::BimZone(input)), RegionKind::Zone)
            | (
                CommandPayload::Architecture(ArchCommand::HvacZone(input)),
                RegionKind::HvacZone,
            ) => {
                validate_name(&format!("{marker}.name"), &input.name)?
            }
            (CommandPayload::None, _) => auto_name(
                self.drawing(command.document)?,
                kind.category(),
                kind.name_prefix(),
            ),
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!("{} takes <name> or no payload", kind.command()),
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                &format!("{marker}.selection_empty"),
                format!(
                    "select the closed boundary rows of one {} first",
                    kind.category()
                ),
            ));
        }
        let profile = self.profile_from_refs(command.document, &refs)?;
        let mut points: Vec<Point3> = Vec::with_capacity(profile.curves.len());
        for curve in &profile.curves {
            match curve {
                BrepCurve::Line { start, .. } => points.push(*start),
                other => {
                    return Err(invalid(
                        &format!("{marker}.unsupported_boundary"),
                        format!(
                            "a {} boundary must be straight; found {}",
                            kind.category(),
                            curve_name(other)
                        ),
                    ))
                }
            }
        }
        let area = cad_geometry::measure_polygon_area(&points, 1e-6).map_err(|error| {
            invalid(&format!("{marker}.boundary_invalid"), format!("{error:?}"))
        })?;
        let perimeter: f64 = (0..points.len())
            .map(|index| {
                let a = points[index];
                let b = points[(index + 1) % points.len()];
                ((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt()
            })
            .sum();
        let centroid = Point3 {
            x: points.iter().map(|p| p.x).sum::<f64>() / points.len() as f64,
            y: points.iter().map(|p| p.y).sum::<f64>() / points.len() as f64,
            z: points.iter().map(|p| p.z).sum::<f64>() / points.len() as f64,
        };
        let mut psets = vec![pset(
            kind.pset_name(),
            vec![
                text_property("Name", &name),
                text_property("Category", kind.category()),
                real_property("Area", area),
                real_property("Perimeter", perimeter),
            ],
        )];
        if let Some(level) = level_pset_for_z(
            self.drawing(command.document)?,
            points.first().map_or(0.0, |point| point.z),
        ) {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let boundary = SemanticGeometry::Polyline {
            points: points.clone(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        };
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(boundary).with_element(element),
                text_entry(
                    Point3 {
                        x: centroid.x,
                        y: centroid.y,
                        z: centroid.z,
                    },
                    format!("{name}\nArea: {area}"),
                    2.5,
                ),
            ],
            marker,
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{marker}.created"),
            message: format!(
                "{}: bound `{name}` with area {area} and perimeter {perimeter}",
                kind.command()
            ),
        }];
        Ok(outcome)
    }
}
