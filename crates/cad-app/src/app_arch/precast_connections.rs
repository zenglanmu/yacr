//! `PRECASTCONNECTION` and `PRECASTSEGMENT`: precast concrete connection and
//! segmented panel primitives.
//!
//! `PRECASTCONNECTION` extrudes one axis-aligned cube centered on a point: the
//! footprint lies on `z = center.z - size / 2` and the exact-solid kernel
//! extrudes it along world `+Z` by `size`. `PRECASTSEGMENT` splits a horizontal
//! XY baseline into `count` equal rectangular prisms; every prism is centered
//! on the baseline (`thickness / 2` to either side of the horizontal left
//! normal), lies on `z = 0` and is extruded along world `+Z` by `height`.
//!
//! Every body and its declared BIM identity commit in one revision and one
//! undo step. Only the first segment carries the group's BIM element; every
//! other segment body is a plain exact solid in the same transaction.
//!
//! # Honest limits
//!
//! * The connection is a plain cube: couplers, sleeves, rebars, grouting and
//!   the connected members are not modelled.
//! * Segments are independent rectangular prisms on the `z = 0` plane: joints,
//!   chamfers, a continuous wall body and level offsets are not modelled.
//! * The count is capped at [`MAX_PRECAST_SEGMENT_COUNT`]; a larger count is
//!   refused with `precastsegment.count` instead of being silently truncated.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * Lengths, areas and volumes are drawing units, never silently relabelled as
//!   metres; the BIM identity is `evidence: declared` from the native
//!   connector, not an imported IFC/Revit claim.

use super::*;

use cad_domain::{BrepCurve, Point3};

/// Most segments one `PRECASTSEGMENT` command creates. The synchronous
/// extrusion loop is bounded by this cap; a larger count is refused with
/// `precastsegment.count` instead of being silently truncated.
pub(crate) const MAX_PRECAST_SEGMENT_COUNT: usize = 64;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

impl Application {
    /// `PRECASTCONNECTION <x> <y> <z> <size> [name]`.
    ///
    /// One axis-aligned cube centered at `(x, y, z)`: the bottom footprint is
    /// the `size x size` square on `z = center.z - size / 2`, extruded along
    /// `+Z` by exactly `size`.
    pub(crate) fn build_precast_connection(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PrecastConnection(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "precastconnection.payload",
                    "PRECASTCONNECTION takes <x> <y> <z> <size> [name]",
                ))
            }
        };
        require_point(input.center, "precastconnection.point", "center")?;
        let size = validate_length(
            "precastconnection.size",
            "the precast connection size",
            input.size,
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("precastconnection.name", name)?,
            None => auto_name(drawing, "precast_connection", "PrecastConnection"),
        };
        let level = level_pset_for_z(drawing, input.center.z);
        let half = size * 0.5;
        let z = input.center.z - half;
        let corner = |sx: f64, sy: f64| Point3 {
            x: input.center.x + sx,
            y: input.center.y + sy,
            z,
        };
        let a = corner(-half, -half);
        let b = corner(half, -half);
        let c = corner(half, half);
        let d = corner(-half, half);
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
        let body = self.exact_solid(session, command, &curves, up, size, "precastconnection")?;
        let volume = size * size * size;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![real_property("Size", size), real_property("Volume", volume)],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "precast_connection"),
                    text_property("Name", &name),
                    real_property("CenterX", input.center.x),
                    real_property("CenterY", input.center.y),
                    real_property("CenterZ", input.center.z),
                ],
            ),
        ];
        if let Some(level) = level {
            psets.push(level);
        }
        let element = native_element("precast_connection", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "precastconnection",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "precastconnection.created".into(),
            message: format!(
                "PRECASTCONNECTION: created `{name}` (size {size}) at ({}, {}, {})",
                input.center.x, input.center.y, input.center.z
            ),
        }];
        Ok(outcome)
    }

    /// `PRECASTSEGMENT <x1> <y1> <x2> <y2> <count> <thickness> <height> [name]`.
    ///
    /// The horizontal XY baseline `start -> end` on `z = 0` is split into
    /// `count` equal segments. Each segment is an independent rectangular
    /// prism spanning its sub-baseline, `thickness` wide symmetrically about
    /// the baseline (the horizontal left normal either side) and `height`
    /// tall, extruded along `+Z` from `z = 0`.
    pub(crate) fn build_precast_segment(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::PrecastSegment(input)) => input.clone(),
                _ => return Err(invalid(
                    "precastsegment.payload",
                    "PRECASTSEGMENT takes <x1> <y1> <x2> <y2> <count> <thickness> <height> [name]",
                )),
            };
        require_point(input.start, "precastsegment.point", "start")?;
        require_point(input.end, "precastsegment.point", "end")?;
        if input.start.z != 0.0 || input.end.z != 0.0 || input.start.z != input.end.z {
            return Err(invalid(
                "precastsegment.plane",
                "the precast segment baseline lies on the z = 0 plane; both endpoints must have z = 0",
            ));
        }
        if input.count == 0 || input.count > MAX_PRECAST_SEGMENT_COUNT {
            return Err(invalid(
                "precastsegment.count",
                format!(
                    "the segment count must be between 1 and {MAX_PRECAST_SEGMENT_COUNT}; got {}",
                    input.count
                ),
            ));
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length(
            "precastsegment.length",
            "the precast segment baseline length",
            length,
        )?;
        let thickness = validate_length(
            "precastsegment.thickness",
            "the precast segment thickness",
            input.thickness,
        )?;
        let height = validate_length(
            "precastsegment.height",
            "the precast segment height",
            input.height,
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("precastsegment.name", name)?,
            None => auto_name(drawing, "precast_segment", "PrecastSegment"),
        };
        let level = level_pset_for_z(drawing, 0.0);
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        // Build every segment before the transaction so a refusal at any
        // segment leaves the document untouched.
        let mut bodies = Vec::with_capacity(input.count);
        for index in 0..input.count {
            let t0 = index as f64 / input.count as f64;
            let t1 = (index + 1) as f64 / input.count as f64;
            let segment_start = Point3 {
                x: input.start.x + dx * t0,
                y: input.start.y + dy * t0,
                z: 0.0,
            };
            let segment_end = Point3 {
                x: input.start.x + dx * t1,
                y: input.start.y + dy * t1,
                z: 0.0,
            };
            let curves = wall_footprint(segment_start, segment_end, thickness);
            let body = self.exact_solid(session, command, &curves, up, height, "precastsegment")?;
            bodies.push(body);
        }
        let count = input.count;
        let segment_length = length / count as f64;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    integer_property("Count", count as i64),
                    real_property("Length", length),
                    real_property("SegmentLength", segment_length),
                    real_property("Thickness", thickness),
                    real_property("Height", height),
                    real_property("Volume", length * thickness * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "precast_segment"),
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
        if let Some(level) = level {
            psets.push(level);
        }
        let element = native_element("precast_segment", &name, psets);
        let mut entries: Vec<ArchitectureEntry> = bodies
            .into_iter()
            .map(|body| {
                ArchitectureEntry::typed(
                    SemanticGeometry::Body3d(Box::new(body)),
                    crate::app_drawing::solids::SOLID_TYPE_KEY,
                )
            })
            .collect();
        // Only the first segment carries the group's BIM identity; every
        // other body is a plain exact solid in the same transaction.
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "precastsegment")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "precastsegment.created".into(),
            message: format!(
                "PRECASTSEGMENT: created `{name}` ({count} segment(s), length {length}, \
                 thickness {thickness}, height {height})"
            ),
        }];
        Ok(outcome)
    }
}
