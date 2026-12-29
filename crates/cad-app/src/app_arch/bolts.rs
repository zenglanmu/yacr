//! `BOLTS`: a row of vertical steel bolts along a horizontal segment.
//!
//! Each bolt is two round prisms on the world `+Z` axis: a shank of the
//! requested diameter and length starting at the bolt point, and a head of
//! `1.6 * diameter` and `0.6 * diameter` high sitting on the shank's top. The
//! requested count is distributed evenly from the segment start to its end
//! (both ends included, `start + i * (end - start) / (count - 1)`).
//!
//! # Honest limits
//!
//! * Bolts are **round** prisms; hex heads, threads, washers, nuts, holes and
//!   the connected parts are not modelled.
//! * All bolts stand upright on the horizontal segment; inclined bolt axes are
//!   refused with `bolts.plane`.
//! * The count is capped at [`MAX_BOLT_GROUP`]; a larger group is refused with
//!   `bolts.count` instead of being silently truncated.
//! * Only the first shank carries the group's BIM element and psets; every
//!   other body is a plain exact solid in the same transaction.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.

use super::framing::perpendicular;
use super::*;

use cad_domain::{BrepCurve, Point3};

/// Most bolts one `BOLTS` command creates. The synchronous extrusion loop is
/// bounded by this cap; a larger group is refused with `bolts.count`.
pub(crate) const MAX_BOLT_GROUP: usize = 64;

/// Head diameter divided by shank diameter (a round head slightly wider than
/// the shank, not a hexagonal head).
const HEAD_DIAMETER_FACTOR: f64 = 1.6;
/// Head height divided by shank diameter.
const HEAD_HEIGHT_FACTOR: f64 = 0.6;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

impl Application {
    /// `BOLTS <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]`.
    pub(crate) fn build_bolts(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Bolts(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "bolts.payload",
                    "BOLTS takes <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]",
                ))
            }
        };
        require_point(input.start, "bolts.point", "start")?;
        require_point(input.end, "bolts.point", "end")?;
        if input.start.z != input.end.z {
            return Err(invalid(
                "bolts.plane",
                "all bolts stand on one horizontal segment; the start and end must share one z",
            ));
        }
        if input.count == 0 || input.count > MAX_BOLT_GROUP {
            return Err(invalid(
                "bolts.count",
                format!(
                    "the bolt count must be between 1 and {MAX_BOLT_GROUP}; got {}",
                    input.count
                ),
            ));
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let segment = (dx * dx + dy * dy).sqrt();
        if input.count > 1 {
            validate_length("bolts.segment", "the bolt row length", segment)?;
        }
        let diameter = validate_length("bolts.diameter", "the bolt diameter", input.diameter)?;
        let length = validate_length("bolts.length", "the bolt length", input.length)?;
        let shank_radius = diameter * 0.5;
        let head_diameter = diameter * HEAD_DIAMETER_FACTOR;
        let head_height = diameter * HEAD_HEIGHT_FACTOR;
        let head_radius = head_diameter * 0.5;
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let u_dir = perpendicular(up);
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("bolts.name", name)?,
            None => auto_name(drawing, "steel_bolt", "Bolts"),
        };
        // Build every bolt before the transaction so a refusal at any bolt
        // leaves the document untouched.
        let mut bodies = Vec::with_capacity(input.count * 2);
        for index in 0..input.count {
            let t = if input.count == 1 {
                0.0
            } else {
                index as f64 / (input.count - 1) as f64
            };
            let x = input.start.x + dx * t;
            let y = input.start.y + dy * t;
            let base = Point3 {
                x,
                y,
                z: input.start.z,
            };
            let shank_profile = [BrepCurve::Circle {
                center: base,
                normal: up,
                u_dir,
                radius: shank_radius,
            }];
            let shank = self.exact_solid(session, command, &shank_profile, up, length, "bolts")?;
            let head_base = Point3 {
                x,
                y,
                z: input.start.z + length,
            };
            let head_profile = [BrepCurve::Circle {
                center: head_base,
                normal: up,
                u_dir,
                radius: head_radius,
            }];
            let head =
                self.exact_solid(session, command, &head_profile, up, head_height, "bolts")?;
            bodies.push(shank);
            bodies.push(head);
        }
        let shank_volume = std::f64::consts::PI * shank_radius * shank_radius * length;
        let head_volume = std::f64::consts::PI * head_radius * head_radius * head_height;
        let volume = input.count as f64 * (shank_volume + head_volume);
        let spacing = if input.count > 1 {
            segment / (input.count - 1) as f64
        } else {
            0.0
        };
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    integer_property("Count", input.count as i64),
                    real_property("Diameter", diameter),
                    real_property("Radius", shank_radius),
                    real_property("ShankLength", length),
                    real_property("HeadDiameter", head_diameter),
                    real_property("HeadHeight", head_height),
                    real_property("SegmentLength", segment),
                    real_property("Spacing", spacing),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "steel_bolt"),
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
        let element = native_element("steel_bolt", &name, psets);
        let mut entries: Vec<ArchitectureEntry> = bodies
            .into_iter()
            .map(|body| {
                ArchitectureEntry::typed(
                    SemanticGeometry::Body3d(Box::new(body)),
                    crate::app_drawing::solids::SOLID_TYPE_KEY,
                )
            })
            .collect();
        // The first shank carries the group's BIM identity; every other body
        // is a plain body in the same transaction.
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "bolts")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "bolts.created".into(),
            message: format!(
                "BOLTS: created `{name}` ({} bolt(s), diameter {diameter}, shank {length})",
                input.count
            ),
        }];
        Ok(outcome)
    }
}
