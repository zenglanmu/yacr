//! `RAILING` and `TRUSS`: straight-plan BIM elements built from real geometry.
//!
//! `RAILING` builds one closed comb-shaped side profile in the vertical plane
//! that contains its XY baseline: posts from the base plane up to the declared
//! height, joined at the top by a continuous top rail. The profile's lateral
//! coordinate runs `0..length` along the baseline and its vertical coordinate
//! runs `0..height` against world `+Z`; the exact-solid kernel extrudes it along
//! the horizontal unit normal `(-along.y, along.x, 0)` by the declared railing
//! thickness (the profile stays on the baseline plane). The created body and
//! its declared BIM identity commit in one revision and one undo step.
//!
//! `TRUSS` builds one planar truss in the same vertical baseline plane from
//! rectangular exact-solid members: two chords, `panels + 1` verticals and one
//! diagonal per panel. The diagonals form a continuous zig-zag: an even panel
//! rises from the bottom chord to the top chord, the next odd panel falls from
//! the top chord back to the bottom chord, and so on. Every member is one
//! `AcDb3dSolid`; the bottom chord (the first row) carries the BIM identity and
//! the remaining members are plain bodies in the same transaction.
//!
//! # Declared values
//!
//! * Railing thickness `0.05`, top-rail depth `0.05`, post width
//!   `min(0.05, spacing * 0.25)`. The end posts sit flush inside `0..length`
//!   and the intermediate posts are centred on their baseline positions. A
//!   post is at most a quarter of the spacing wide, and a remaining gap between
//!   the last intermediate post and the end post that would make them overlap
//!   is refused by `railing.spacing`; the comb profile is then simple (no
//!   repeated or crossing edge).
//! * Truss chord section `0.12 x 0.12`, web section `0.08 x 0.08`. The
//!   rectangular section is centred on each member's axis (as with `BEAM`), so
//!   the chord and web sections straddle their axis lines by half the size.
//!   `Volume` is the sum of the member volumes (cross-section area
//!   times member length), so material overlapping at a joint is counted once
//!   per member, not as a Boolean union.
//!
//! # Honest limits
//!
//! * Only a straight baseline in the XY plane at `z = 0` is accepted; the
//!   elements are single planar runs with uniform post spacing / panel count.
//!   Curved or sloped railings and curved, twisted or three-dimensional trusses
//!   are not modelled.
//! * Railing balusters, handrail profiles and end returns are not modelled.
//!   Truss connections (gusset plates, bolts, welds) are not modelled.
//! * A carrier without a solid modeler refuses either command with
//!   `unsupported-runtime: solid-modeler` and writes nothing.
//! * The BIM identity is `evidence: declared`, source connector `native`;
//!   lengths, areas and volumes are drawing units, never relabelled as metres.

use super::framing::{member_section, unit};
use super::*;

use cad_db::{BimProperty, BimValue};
use cad_domain::{BrepCurve, Point3};

/// Declared railing thickness across the baseline (drawing units).
const RAILING_THICKNESS: f64 = 0.05;
/// Declared top-rail depth below the railing height (drawing units).
const RAILING_TOP_RAIL: f64 = 0.05;
/// Declared largest post width (drawing units).
const RAILING_MAX_POST_WIDTH: f64 = 0.05;
/// Largest accepted post count for one railing.
const MAX_RAILING_POSTS: usize = 10_000;
/// Declared square chord section size for a truss member.
const TRUSS_CHORD_SIZE: f64 = 0.12;
/// Declared square web section size for a truss member.
const TRUSS_WEB_SIZE: f64 = 0.08;
/// Largest accepted panel count for one truss.
const MAX_TRUSS_PANELS: u32 = 4096;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

/// The horizontal baseline length and unit direction along the XY baseline.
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

/// The horizontal unit normal of the baseline plane: `(-along.y, along.x, 0)`.
fn horizontal_normal(along: Point3) -> Point3 {
    Point3 {
        x: -along.y,
        y: along.x,
        z: 0.0,
    }
}

/// The (unsigned) area of a closed planar loop given in `(along, z)` coordinates.
fn profile_area(points: &[(f64, f64)]) -> f64 {
    let mut twice = 0.0;
    for index in 0..points.len() {
        let (s0, z0) = points[index];
        let (s1, z1) = points[(index + 1) % points.len()];
        twice += s0 * z1 - s1 * z0;
    }
    (twice * 0.5).abs()
}

/// Map a closed `(along, z)` loop into the vertical baseline plane as LINEs.
fn profile_curves(origin: Point3, along: Point3, points: &[(f64, f64)]) -> Vec<BrepCurve> {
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

/// The post intervals `[left, right]` of one railing comb along `0..length`.
///
/// Nodes are `0, spacing, 2 * spacing, ...` below the end point plus the end
/// point itself; the end posts sit flush inside the baseline and intermediate
/// posts are centred on their nodes. Adjacent intervals that touch or overlap
/// are refused by `marker.spacing` so the comb profile cannot self-intersect.
fn post_intervals(
    nodes: &[f64],
    length: f64,
    post_width: f64,
    marker: &str,
) -> CadResult<Vec<(f64, f64)>> {
    let mut intervals: Vec<(f64, f64)> = Vec::with_capacity(nodes.len());
    let last_index = nodes.len() - 1;
    for (index, &position) in nodes.iter().enumerate() {
        let (left, right) = if index == 0 {
            (0.0, post_width)
        } else if index == last_index {
            (length - post_width, length)
        } else {
            (position - post_width * 0.5, position + post_width * 0.5)
        };
        if let Some(&(_, previous_right)) = intervals.last() {
            if left <= previous_right + 1e-12 {
                return Err(invalid(
                    &format!("{marker}.spacing"),
                    "the post spacing is too small: adjacent posts overlap",
                ));
            }
        }
        intervals.push((left, right));
    }
    Ok(intervals)
}

impl Application {
    /// `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]`.
    pub(crate) fn build_railing(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Railing(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "railing.payload",
                    "RAILING takes <x1> <y1> <x2> <y2> <height> <spacing> [name]",
                ))
            }
        };
        require_point(input.start, "railing.point", "start")?;
        require_point(input.end, "railing.point", "end")?;
        if input.start.z != 0.0 || input.end.z != 0.0 {
            return Err(invalid(
                "railing.point",
                "the RAILING baseline must lie in the XY plane (z = 0)",
            ));
        }
        let height = validate_length("railing.height", "the railing height", input.height)?;
        let spacing = validate_length("railing.spacing", "the post spacing", input.spacing)?;
        let (length, along) = horizontal_baseline(input.start, input.end, "railing")?;
        let post_width = RAILING_MAX_POST_WIDTH.min(spacing * 0.25);
        // Round-off at an exact end multiple is not a real extra post: a node
        // within this tolerance of the end point is the end post itself.
        let tolerance = 1e-9 * length.max(1.0);
        let mut nodes = vec![0.0];
        let mut index = 1u64;
        loop {
            let position = index as f64 * spacing;
            if position >= length - tolerance {
                break;
            }
            if nodes.len() + 2 > MAX_RAILING_POSTS {
                return Err(invalid(
                    "railing.spacing",
                    format!("the post spacing yields more than {MAX_RAILING_POSTS} posts"),
                ));
            }
            nodes.push(position);
            index += 1;
        }
        nodes.push(length);
        let intervals = post_intervals(&nodes, length, post_width, "railing")?;
        let post_count = nodes.len();
        let top_rail = RAILING_TOP_RAIL.min(height);
        let mut profile: Vec<(f64, f64)> = Vec::new();
        if height <= top_rail {
            // The top rail covers the whole height, so the union is one rectangle.
            profile.extend([(0.0, 0.0), (length, 0.0), (length, height), (0.0, height)]);
        } else {
            let underside = height - top_rail;
            let (_, first_right) = intervals[0];
            profile.push((0.0, 0.0));
            profile.push((first_right, 0.0));
            profile.push((first_right, underside));
            for &(left, right) in &intervals[1..post_count - 1] {
                profile.push((left, underside));
                profile.push((left, 0.0));
                profile.push((right, 0.0));
                profile.push((right, underside));
            }
            let (last_left, last_right) = intervals[post_count - 1];
            profile.push((last_left, underside));
            profile.push((last_left, 0.0));
            profile.push((last_right, 0.0));
            profile.push((last_right, height));
            profile.push((0.0, height));
        }
        let area = profile_area(&profile);
        if !(area.is_finite() && area > 0.0) {
            return Err(invalid(
                "railing.spacing",
                "the railing comb profile is degenerate",
            ));
        }
        let curves = profile_curves(input.start, along, &profile);
        let normal = horizontal_normal(along);
        let body = self.exact_solid(
            session,
            command,
            &curves,
            normal,
            RAILING_THICKNESS,
            "railing",
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("railing.name", name)?,
            None => auto_name(drawing, "railing", "Railing"),
        };
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Height", height),
                    real_property("Spacing", spacing),
                    real_property("Thickness", RAILING_THICKNESS),
                    integer_property("PostCount", post_count as i64),
                    real_property("Volume", area * RAILING_THICKNESS),
                    real_property("Area", area),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "railing"),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                    real_property("BaseZ", 0.0),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, 0.0) {
            psets.push(level);
        }
        let element = native_element("railing", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "railing",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "railing.created".into(),
            message: format!(
                "RAILING: created `{name}` ({length} long, {height} high, {post_count} posts at \
                 {spacing} spacing)"
            ),
        }];
        Ok(outcome)
    }

    /// `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]`.
    pub(crate) fn build_truss(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Truss(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "truss.payload",
                    "TRUSS takes <x1> <y1> <x2> <y2> <height> <panels> [name]",
                ))
            }
        };
        require_point(input.start, "truss.point", "start")?;
        require_point(input.end, "truss.point", "end")?;
        if input.start.z != 0.0 || input.end.z != 0.0 {
            return Err(invalid(
                "truss.point",
                "the TRUSS baseline must lie in the XY plane (z = 0)",
            ));
        }
        let height = validate_length("truss.height", "the truss height", input.height)?;
        if input.panels == 0 || input.panels > MAX_TRUSS_PANELS {
            return Err(invalid(
                "truss.panels",
                format!(
                    "the panel count must be in 1..={MAX_TRUSS_PANELS}, got {}",
                    input.panels
                ),
            ));
        }
        let (length, along) = horizontal_baseline(input.start, input.end, "truss")?;
        let panels = input.panels as usize;
        let panel_width = length / input.panels as f64;
        let node = |index: usize, z: f64| {
            // The last node is the exact baseline end, not a rounded multiple.
            let s = if index == panels {
                length
            } else {
                panel_width * index as f64
            };
            Point3 {
                x: input.start.x + along.x * s,
                y: input.start.y + along.y * s,
                z,
            }
        };
        let bottom_start = Point3 {
            x: input.start.x,
            y: input.start.y,
            z: 0.0,
        };
        let bottom_end = Point3 {
            x: input.end.x,
            y: input.end.y,
            z: 0.0,
        };
        let top_start = Point3 {
            x: input.start.x,
            y: input.start.y,
            z: height,
        };
        let top_end = Point3 {
            x: input.end.x,
            y: input.end.y,
            z: height,
        };
        // (start, end, square section size) in deterministic member order:
        // bottom chord, top chord, verticals at every node, one diagonal per panel.
        let mut members: Vec<(Point3, Point3, f64)> = Vec::with_capacity(2 * panels + 3);
        members.push((bottom_start, bottom_end, TRUSS_CHORD_SIZE));
        members.push((top_start, top_end, TRUSS_CHORD_SIZE));
        for index in 0..=panels {
            members.push((node(index, 0.0), node(index, height), TRUSS_WEB_SIZE));
        }
        for panel in 0..panels {
            let start = node(panel, 0.0);
            let end = node(panel + 1, 0.0);
            if panel % 2 == 0 {
                members.push((
                    Point3 { z: 0.0, ..start },
                    Point3 { z: height, ..end },
                    TRUSS_WEB_SIZE,
                ));
            } else {
                members.push((
                    Point3 {
                        z: height,
                        ..start
                    },
                    Point3 { z: 0.0, ..end },
                    TRUSS_WEB_SIZE,
                ));
            }
        }
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(members.len());
        let mut volume = 0.0;
        for (start, end, size) in &members {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let dz = end.z - start.z;
            let member_length = (dx * dx + dy * dy + dz * dz).sqrt();
            validate_length("truss.member", "a truss member length", member_length)?;
            let direction = unit(
                Point3 {
                    x: dx,
                    y: dy,
                    z: dz,
                },
                "truss.direction",
                "member direction",
            )?;
            let curves = member_section(*start, direction, *size, *size);
            let body =
                self.exact_solid(session, command, &curves, direction, member_length, "truss")?;
            volume += (*size) * (*size) * member_length;
            entries.push(ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            ));
        }
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("truss.name", name)?,
            None => auto_name(drawing, "truss", "Truss"),
        };
        let member_count = members.len();
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Height", height),
                    integer_property("Panels", i64::from(input.panels)),
                    integer_property("MemberCount", member_count as i64),
                    real_property("ChordSize", TRUSS_CHORD_SIZE),
                    real_property("WebSize", TRUSS_WEB_SIZE),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "truss"),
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
        let element = native_element("truss", &name, psets);
        // The bottom chord (the first row) carries the BIM identity; the other
        // members are plain bodies in the same transaction.
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "truss")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "truss.created".into(),
            message: format!(
                "TRUSS: created `{name}` ({length} long, {height} high, {} panels, \
                 {member_count} members)",
                input.panels
            ),
        }];
        Ok(outcome)
    }
}
