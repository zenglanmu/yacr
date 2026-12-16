//! `STAIR` / `RAMP`: straight circulation elements built as exact solids.
//!
//! Both commands take a horizontal baseline at the active work plane, build one
//! closed side profile in the vertical plane that contains the baseline and world
//! `+Z`, centre the profile's width across the baseline and extrude it through
//! the exact-solid kernel along the horizontal normal. The resulting body is one
//! `AcDb3dSolid` tagged with its BIM identity in the same revision and undo step.
//!
//! # Honest limits
//!
//! * The run is a single straight flight with a uniform riser height; landings,
//!   winders, curved runs and handrails are not modelled.
//! * The psets record the values the command actually used (drawing units), not
//!   an imported IFC/Revit claim (`evidence: declared`, source connector `native`).
//! * A carrier without a solid modeler refuses both commands with
//!   `unsupported-runtime: solid-modeler` and writes nothing.

use super::*;

use cad_db::{BimProperty, BimValue};
use cad_domain::{BrepCurve, Point3};

/// Largest accepted riser count for one stair flight.
const MAX_STAIR_RISERS: u32 = 1000;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

/// The horizontal baseline length and unit direction along it.
fn horizontal_baseline(start: Point3, end: Point3, marker: &str) -> CadResult<(f64, Point3)> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = (dx * dx + dy * dy).sqrt();
    validate_length(&format!("{marker}.length"), "the baseline length", length)?;
    Ok((
        length,
        Point3 {
            x: dx / length,
            y: dy / length,
            z: 0.0,
        },
    ))
}

/// The horizontal unit normal `cross(along, +Z)` = `(along.y, -along.x, 0)`.
fn horizontal_side(along: Point3) -> Point3 {
    Point3 {
        x: along.y,
        y: -along.x,
        z: 0.0,
    }
}

/// The signed polygon area of a planar `(along, z)` loop.
fn polygon_area(points: &[(f64, f64)]) -> f64 {
    let mut twice = 0.0;
    for index in 0..points.len() {
        let (x0, y0) = points[index];
        let (x1, y1) = points[(index + 1) % points.len()];
        twice += x0 * y1 - x1 * y0;
    }
    (twice * 0.5).abs()
}

/// Close a planar `(along, z)` polygon with straight loop-oriented lines.
fn vertical_profile_curves(origin: Point3, along: Point3, points: &[(f64, f64)]) -> Vec<BrepCurve> {
    let map = |s: f64, z: f64| Point3 {
        x: origin.x + along.x * s,
        y: origin.y + along.y * s,
        z: origin.z + z,
    };
    let mut curves = Vec::with_capacity(points.len());
    for index in 0..points.len() {
        let (s0, z0) = points[index];
        let (s1, z1) = points[(index + 1) % points.len()];
        curves.push(BrepCurve::Line {
            start: map(s0, z0),
            end: map(s1, z1),
        });
    }
    curves
}

impl Application {
    /// `STAIR <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]`.
    pub(crate) fn build_stair(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let work_plane_z = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map_or(0.0, |viewport| viewport.work_plane.origin.z);
        let mut input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Stair(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "stair.payload",
                    "STAIR takes <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]",
                ))
            }
        };
        if input.start.z == 0.0 && input.end.z == 0.0 {
            input.start.z = work_plane_z;
            input.end.z = work_plane_z;
        }
        require_point(input.start, "stair.point", "start")?;
        require_point(input.end, "stair.point", "end")?;
        if input.risers == 0 || input.risers > MAX_STAIR_RISERS {
            return Err(invalid(
                "stair.risers",
                format!(
                    "the riser count must be in 1..={MAX_STAIR_RISERS}, got {}",
                    input.risers
                ),
            ));
        }
        let riser_height =
            validate_length("stair.riser_height", "the riser height", input.riser_height)?;
        let width = validate_length("stair.width", "the stair width", input.width)?;
        let (length, along) = horizontal_baseline(input.start, input.end, "stair")?;
        let tread = length / input.risers as f64;
        let total_rise = input.risers as f64 * riser_height;
        let side = horizontal_side(along);
        let origin = Point3 {
            x: input.start.x - side.x * width * 0.5,
            y: input.start.y - side.y * width * 0.5,
            z: input.start.z,
        };
        let mut polygon: Vec<(f64, f64)> = Vec::with_capacity(2 * input.risers as usize + 2);
        polygon.push((0.0, 0.0));
        polygon.push((length, 0.0));
        polygon.push((length, total_rise));
        for index in (0..input.risers).rev() {
            let step = index as f64;
            polygon.push((step * tread, (step + 1.0) * riser_height));
            polygon.push((step * tread, step * riser_height));
        }
        // The loop's final point is the starting (0, 0); drop it so the closing
        // edge is a real segment rather than a zero-length line.
        if polygon
            .last()
            .is_some_and(|&(s, z)| s.abs() <= 1e-12 && z.abs() <= 1e-12)
        {
            polygon.pop();
        }
        let area = polygon_area(&polygon);
        let curves = vertical_profile_curves(origin, along, &polygon);
        let body = self.exact_solid(session, command, &curves, side, width, "stair")?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("stair.name", name)?,
            None => auto_name(drawing, "stair", "Stair"),
        };
        let z = input.start.z;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Width", width),
                    real_property("Height", total_rise),
                    real_property("Volume", area * width),
                ],
            ),
            pset(
                "Stair Data",
                vec![
                    integer_property("Risers", i64::from(input.risers)),
                    real_property("RiserHeight", riser_height),
                    real_property("TreadDepth", tread),
                    real_property("TotalRise", total_rise),
                    real_property("Run", length),
                    real_property("Width", width),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "stair"),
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
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("stair", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "stair",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "stair.created".into(),
            message: format!(
                "STAIR: created `{name}` ({length} run, {width} wide, {} risers)",
                input.risers
            ),
        }];
        Ok(outcome)
    }

    /// `RAMP <x1> <y1> <x2> <y2> <width> <rise> [name]`.
    pub(crate) fn build_ramp(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let work_plane_z = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map_or(0.0, |viewport| viewport.work_plane.origin.z);
        let mut input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Ramp(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "ramp.payload",
                    "RAMP takes <x1> <y1> <x2> <y2> <width> <rise> [name]",
                ))
            }
        };
        if input.start.z == 0.0 && input.end.z == 0.0 {
            input.start.z = work_plane_z;
            input.end.z = work_plane_z;
        }
        require_point(input.start, "ramp.point", "start")?;
        require_point(input.end, "ramp.point", "end")?;
        let rise = validate_length("ramp.rise", "the ramp rise", input.rise)?;
        let width = validate_length("ramp.width", "the ramp width", input.width)?;
        let (length, along) = horizontal_baseline(input.start, input.end, "ramp")?;
        let side = horizontal_side(along);
        let origin = Point3 {
            x: input.start.x - side.x * width * 0.5,
            y: input.start.y - side.y * width * 0.5,
            z: input.start.z,
        };
        let polygon = [(0.0, 0.0), (length, 0.0), (length, rise)];
        let curves = vertical_profile_curves(origin, along, &polygon);
        let body = self.exact_solid(session, command, &curves, side, width, "ramp")?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("ramp.name", name)?,
            None => auto_name(drawing, "ramp", "Ramp"),
        };
        let z = input.start.z;
        let slope = rise / length;
        let volume = 0.5 * length * width * rise;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Width", width),
                    real_property("Height", rise),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Ramp Data",
                vec![
                    real_property("Rise", rise),
                    real_property("Slope", slope),
                    real_property("Length", length),
                    real_property("Width", width),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "ramp"),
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
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("ramp", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "ramp",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "ramp.created".into(),
            message: format!("RAMP: created `{name}` ({length} run, {rise} rise, {width} wide)"),
        }];
        Ok(outcome)
    }
}
