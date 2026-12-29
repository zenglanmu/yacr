//! Reinforcing bars: `REBAR` and `REBARSET`.
//!
//! `REBAR` creates one straight round bar: a full circular section at `start`,
//! perpendicular to the baseline, extruded along the baseline by its length.
//! `REBARSET` creates one horizontal distribution line in the XY plane and
//! places a round bar at every spacing step from the start, each extruded along
//! the horizontal left normal of the distribution line by `bar_length`. The
//! bars and the set's BIM identity commit in one revision and one undo step.
//!
//! # Honest limits
//!
//! * Bars are **straight** prismatic cylinders. Hooks, bends, anchors, lap
//!   splices, cover offsets and stirrups are not modelled.
//! * A set's distribution line lies in the `z = 0` plane and its bars run along
//!   the horizontal left normal `(-dy, dx, 0)`; tilted distribution lines are
//!   refused with `rebarset.plane`.
//! * The bar count is `floor(D / spacing + 1e-9) + 1` (start inclusive, the
//!   epsilon absorbs floating-point ratio noise). A set that would exceed
//!   [`MAX_REBAR_SET_BARS`] bars is refused with `rebarset.count` rather than
//!   silently truncated.
//! * Only the first bar carries the set's BIM element and psets; the remaining
//!   bar bodies are plain exact solids.
//! * A carrier without a solid modeler refuses each command with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` from the native connector; these
//!   are natively authored values, not imported claims.

use super::framing::{perpendicular, unit};
use super::*;

use cad_domain::{BrepCurve, Point3};

/// Most bars one `REBARSET` command creates. The synchronous exact-solid loop
/// is bounded by this cap; a larger set is refused with `rebarset.count`.
pub(crate) const MAX_REBAR_SET_BARS: usize = 512;

/// Added to `D / spacing` before flooring so a mathematically integral ratio
/// that lands just below the integer (for example `0.3 / 0.1`) still counts the
/// full number of whole spacing steps.
const COUNT_EPSILON: f64 = 1e-9;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

impl Application {
    /// `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
    pub(crate) fn build_rebar(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Rebar(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "rebar.payload",
                    "REBAR takes <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]",
                ))
            }
        };
        require_point(input.start, "rebar.point", "start")?;
        require_point(input.end, "rebar.point", "end")?;
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let dz = input.end.z - input.start.z;
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        validate_length("rebar.length", "the bar length", length)?;
        let diameter = validate_length("rebar.diameter", "the bar diameter", input.diameter)?;
        let radius = diameter * 0.5;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: dz,
            },
            "rebar.direction",
            "bar direction",
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("rebar.name", name)?,
            None => auto_name(drawing, "rebar", "Rebar"),
        };
        let volume = std::f64::consts::PI * radius * radius * length;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Diameter", diameter),
                    real_property("Radius", radius),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "rebar"),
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
        let profile = [BrepCurve::Circle {
            center: input.start,
            normal: direction,
            u_dir: perpendicular(direction),
            radius,
        }];
        let body = self.exact_solid(session, command, &profile, direction, length, "rebar")?;
        let element = native_element("rebar", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "rebar",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "rebar.created".into(),
            message: format!("REBAR: created `{name}` ({length} long, diameter {diameter})"),
        }];
        Ok(outcome)
    }

    /// `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`.
    pub(crate) fn build_rebar_set(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::RebarSet(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "rebarset.payload",
                    "REBARSET takes <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> \
                     [name]",
                ))
            }
        };
        require_point(input.start, "rebarset.point", "start")?;
        require_point(input.end, "rebarset.point", "end")?;
        if input.start.z != 0.0 || input.end.z != 0.0 {
            return Err(invalid(
                "rebarset.plane",
                "the distribution line must lie in the z = 0 plane",
            ));
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length("rebarset.length", "the distribution length", length)?;
        let bar_length =
            validate_length("rebarset.bar_length", "the bar length", input.bar_length)?;
        let diameter = validate_length("rebarset.diameter", "the bar diameter", input.diameter)?;
        let spacing = validate_length("rebarset.spacing", "the bar spacing", input.spacing)?;
        let radius = diameter * 0.5;
        // `floor(D / spacing + epsilon) + 1` bars, starting at the line start.
        let ratio = length / spacing + COUNT_EPSILON;
        let floored = ratio.floor();
        if !floored.is_finite() || floored + 1.0 > MAX_REBAR_SET_BARS as f64 {
            let needed = if floored.is_finite() {
                format!("{}", floored + 1.0)
            } else {
                "more".to_string()
            };
            return Err(invalid(
                "rebarset.count",
                format!(
                    "the set needs {needed} bars; at most {MAX_REBAR_SET_BARS} are supported"
                ),
            ));
        }
        let count = floored as usize + 1;
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: 0.0,
            },
            "rebarset.direction",
            "distribution direction",
        )?;
        // Horizontal left normal of the distribution direction: the bar axis.
        let normal = Point3 {
            x: -direction.y,
            y: direction.x,
            z: 0.0,
        };
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("rebarset.name", name)?,
            None => auto_name(drawing, "rebar_set", "RebarSet"),
        };
        let volume = count as f64 * std::f64::consts::PI * radius * radius * bar_length;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    integer_property("Count", count as i64),
                    real_property("BarLength", bar_length),
                    real_property("Diameter", diameter),
                    real_property("Radius", radius),
                    real_property("Spacing", spacing),
                    real_property("DistributionLength", length),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "rebar_set"),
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
        let element = native_element("rebar_set", &name, psets);
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(count);
        for index in 0..count {
            let offset = index as f64 * spacing;
            let center = Point3 {
                x: input.start.x + direction.x * offset,
                y: input.start.y + direction.y * offset,
                z: 0.0,
            };
            let profile = [BrepCurve::Circle {
                center,
                normal,
                u_dir: perpendicular(normal),
                radius,
            }];
            let body =
                self.exact_solid(session, command, &profile, normal, bar_length, "rebarset")?;
            let entry = ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            );
            entries.push(if index == 0 {
                entry.with_element(element.clone())
            } else {
                entry
            });
        }
        let mut outcome = self.insert_with_bim(session, command, entries, "rebarset")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "rebarset.created".into(),
            message: format!(
                "REBARSET: created `{name}` ({count} bars, spacing {spacing}, diameter \
                 {diameter})"
            ),
        }];
        Ok(outcome)
    }
}
