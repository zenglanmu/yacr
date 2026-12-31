//! `CURTAINBYFACE`: build a curtain-wall grid of exact mullion solids on one
//! selected planar parallelogram face, optionally with one exact panel solid in
//! every clear bay.
//!
//! The current selection must be exactly one **face sub-element** reference
//! (`brep:face:<shell>/<face>`) of one top-level `Body3d` of this document that
//! carries an exact B-Rep. The selected face must be a `BrepSurface::Plane`
//! with exactly one boundary loop of **four straight edges** that form a
//! non-degenerate parallelogram (rectangle included). Curved faces, holes,
//! curved edges, other edge counts, non-parallelogram quads and degenerate
//! quads are refused by name and never approximated.
//!
//! # Local frame and grid
//!
//! The face vertices are taken in boundary order as `p0, p1, p2, p3` (after the
//! body placement is applied). The local frame is:
//!
//! * `origin = p0`
//! * `u = normalize(p1 - p0)`, `width = |p1 - p0|`
//! * `v = normalize(p3 - p0)`, `height = |p3 - p0|`
//! * `w = normalize(u x v)` negated when needed so it agrees with the face's
//!   outward normal (placement-mapped plane normal, negated for a `reversed`
//!   face). `u` and `v` may be oblique; `w` is always perpendicular to the
//!   face plane.
//!
//! Mullion grid lines are laid out along `u` at `x = 0, spacing, 2*spacing, ...`
//! plus the exact end `x = width`, and along `v` at
//! `y = 0, spacing, 2*spacing, ...` plus the exact end `y = height`. Both ends
//! are always included; the last bay may be shorter than `spacing`. A grid line
//! is the **centerline** of its mullion: a vertical mullion at `x` spans
//! `x - mullion/2 .. x + mullion/2` along `u`, and a horizontal mullion at `y`
//! spans `y - mullion/2 .. y + mullion/2` along `v`. `mullion` is not required
//! to be smaller than `spacing/2`; frames may overlap at bays or corners, and
//! the command never performs a Boolean union.
//!
//! Every frame is one exact `AcDb3dSolid`: its footprint lies on the face plane
//! (a `mullion x height` parallelogram for a vertical frame, `width x mullion`
//! for a horizontal frame) and is extruded along the outward face normal `w`
//! by `depth`. All frames are inserted in **one** `insert_with_bim` transaction
//! (one revision, one undo step); only the first frame (the vertical mullion at
//! `x = 0`) carries the BIM identity (`curtain_system`).
//!
//! # Optional panels
//!
//! `PANEL <thickness>` (right after `depth`, before the optional `name`) adds
//! one exact `curtain_panel` solid per clear bay after all frames in the same
//! transaction. Bays run `i` along `u` outer, `j` along `v` inner; the clear
//! extent of a bay is the gap between the adjacent mullion centerlines minus
//! `mullion` (the adjacent mullions' inner faces). A bay whose clear width or
//! height is not finite or is at most `1e-9` is refused as
//! `curtainbyface.panel` without writing. Each panel footprint is the clear-bay
//! parallelogram extruded along `w` by `thickness`; its volume is
//! `clear_x * clear_y * sine * thickness`. Every panel carries its own
//! `curtain_panel` BIM identity named `Panel <n>` from the shared auto-name
//! counter; frames keep the old identity behavior (only the first frame carries
//! `curtain_system`).
//!
//! # Limits
//!
//! The combined number of vertical plus horizontal frames must be at most
//! `256`; when `PANEL` is given the combined frames plus panels count must also
//! be at most `256`. A denser grid is refused as `curtainbyface.count` without
//! truncation.
//! A carrier without a solid modeler refuses through `exact_solid` with the
//! stable `unsupported-runtime: solid-modeler` marker. Every refusal happens
//! before staging, so the drawing, revision and undo history stay untouched.
//! Lengths, areas and volumes are drawing units.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{BimProperty, BimPropertySet, BimValue};
use cad_domain::{
    Body3d, BodyKind, BrepCurve, BrepPlacement, BrepSurface, Point3, SemanticGeometry,
};

/// Vertex-coincidence tolerance for the face boundary loop.
const FACE_LOOP_TOLERANCE: f64 = 1e-9;
/// Smallest accepted planar polygon area (drawing units squared).
const FACE_AREA_TOLERANCE: f64 = 1e-12;
/// Smallest accepted sine of the angle between adjacent face edges.
const FACE_SINE_TOLERANCE: f64 = 1e-9;
/// Largest accepted deviation from `|u x v . outward| = 1` (face plane check).
const FACE_NORMAL_ALIGNMENT: f64 = 1e-6;
/// Largest accepted number of vertical plus horizontal mullion frames.
///
/// Shared with `CURTAINGRID` ([`super::curtaingrid`]) so both curtain-grid
/// commands enforce the same 256-frame limit.
pub(crate) const MAX_CURTAIN_FRAMES: usize = 256;

const MARKER: &str = "curtainbyface";
const COMMAND: &str = "CURTAINBYFACE";
const CATEGORY: &str = "curtain_system";
const NAME_PREFIX: &str = "Curtain";
const PANEL_CATEGORY: &str = "curtain_panel";
const PANEL_PREFIX: &str = "Panel";
/// Smallest accepted clear panel bay extent (drawing units).
const PANEL_BAY_TOLERANCE: f64 = 1e-9;

fn invalid_curtain(suffix: &str, detail: impl std::fmt::Display) -> CadError {
    invalid(&format!("{MARKER}.{suffix}"), detail)
}

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn finite(v: Point3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn normalized(v: Point3) -> Option<Point3> {
    let len = length(v);
    (len.is_finite() && len > 1e-12).then(|| scale(v, 1.0 / len))
}

fn midpoint(a: Point3, b: Point3) -> Point3 {
    scale(add(a, b), 0.5)
}

/// The closed loop of straight edges through `points`.
fn face_curves(points: &[Point3]) -> Vec<BrepCurve> {
    (0..points.len())
        .map(|index| BrepCurve::Line {
            start: points[index],
            end: points[(index + 1) % points.len()],
        })
        .collect()
}

/// Parse `brep:face:<shell>/<face>` into the two numeric ids.
fn parse_face_key(key: &str) -> Option<(u32, u32)> {
    let rest = key.strip_prefix("brep:face:")?;
    let (shell, face) = rest.split_once('/')?;
    Some((shell.parse::<u32>().ok()?, face.parse::<u32>().ok()?))
}

/// The local frame and nominal dimensions of one selected parallelogram face.
struct CurtainFace {
    /// World position of boundary vertex `p0`.
    origin: Point3,
    /// Unit direction `p1 - p0`.
    u: Point3,
    /// Unit direction `p3 - p0`.
    v: Point3,
    /// Unit outward normal, perpendicular to both `u` and `v`.
    w: Point3,
    /// `|p1 - p0|`.
    width: f64,
    /// `|p3 - p0|`.
    height: f64,
    /// `|u x v|` (1 for a rectangle, `sin(angle)` for an oblique parallelogram).
    sine: f64,
}

/// Read the single planar parallelogram boundary loop of one B-Rep face.
fn curtain_face(body: &Body3d, face_key: &str) -> CadResult<CurtainFace> {
    let brep = body.exact_brep().ok_or_else(|| {
        invalid_curtain(
            "no_exact",
            format!("{COMMAND} needs a body with an exact B-Rep; this body has none"),
        )
    })?;
    let Some((shell_id, face_id)) = parse_face_key(face_key) else {
        return Err(invalid_curtain(
            "not_face",
            format!(
                "the selected sub-element key must spell brep:face:<shell>/<face>, got {face_key:?}"
            ),
        ));
    };
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(|| {
            invalid_curtain(
                "not_face",
                format!("the selected shell {shell_id} does not exist in the B-Rep"),
            )
        })?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(|| {
            invalid_curtain(
                "not_face",
                format!("the selected face {face_id} does not exist in shell {shell_id}"),
            )
        })?;
    let BrepSurface::Plane { normal, .. } = &face.surface else {
        return Err(invalid_curtain(
            "not_planar",
            format!("{COMMAND} needs a planar face"),
        ));
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let outward_local = if face.reversed {
        Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        }
    } else {
        *normal
    };
    let outward = normalized(placement.apply_direction(outward_local)).ok_or_else(|| {
        invalid_curtain(
            "unsupported_face",
            "the selected face normal is not a usable direction",
        )
    })?;
    if face.loops.len() != 1 {
        return Err(invalid_curtain(
            "unsupported_face",
            format!(
                "the selected face has {} boundary loops; {COMMAND} supports one outer loop (no holes)",
                face.loops.len()
            ),
        ));
    }
    let mut points: Vec<Point3> = Vec::with_capacity(face.loops[0].edges.len());
    let mut previous_end: Option<Point3> = None;
    for (index, edge) in face.loops[0].edges.iter().enumerate() {
        let BrepCurve::Line { start, end } = edge else {
            return Err(invalid_curtain(
                "unsupported_face",
                format!("boundary edge {index} is not a straight line"),
            ));
        };
        let start = placement.apply(*start);
        let end = placement.apply(*end);
        if let Some(previous) = previous_end {
            let gap = sub(previous, start);
            if !finite(gap) || length(gap) > FACE_LOOP_TOLERANCE {
                return Err(invalid_curtain(
                    "unsupported_face",
                    format!("boundary edge {index} is not connected to the previous edge"),
                ));
            }
        }
        let span = sub(end, start);
        let squared = dot(span, span);
        if squared.is_nan() || squared <= 1e-18 || !finite(span) {
            return Err(invalid_curtain(
                "unsupported_face",
                format!("boundary edge {index} has zero length"),
            ));
        }
        points.push(start);
        previous_end = Some(end);
    }
    if points.len() != 4 {
        return Err(invalid_curtain(
            "unsupported_face",
            format!(
                "the selected face boundary has {} edges; {COMMAND} needs exactly four straight edges forming a parallelogram",
                points.len()
            ),
        ));
    }
    let first = points[0];
    let last = previous_end.expect("four boundary edges were collected");
    let gap = sub(last, first);
    if !finite(gap) || length(gap) > FACE_LOOP_TOLERANCE {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face boundary is not closed",
        ));
    }
    for (index, point) in points.iter().enumerate() {
        if !finite(*point) {
            return Err(invalid_curtain(
                "unsupported_face",
                format!("boundary vertex {index} is not finite"),
            ));
        }
    }
    let p0 = points[0];
    let p1 = points[1];
    let p2 = points[2];
    let p3 = points[3];
    let ab = sub(p1, p0);
    let bc = sub(p2, p1);
    let dc = sub(p2, p3);
    let ad = sub(p3, p0);
    let width = length(ab);
    let height = length(ad);
    if !(width.is_finite() && height.is_finite())
        || width <= FACE_LOOP_TOLERANCE
        || height <= FACE_LOOP_TOLERANCE
    {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face polygon is degenerate",
        ));
    }
    let tolerance = 1e-9 * width.max(height).max(1.0);
    // A parallelogram in boundary order has equal opposite vectors and
    // coinciding diagonal midpoints.
    if length(sub(ab, dc)) > tolerance || length(sub(bc, ad)) > tolerance {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face boundary is not a parallelogram: opposite sides are not equal and parallel",
        ));
    }
    if length(sub(midpoint(p0, p2), midpoint(p1, p3))) > tolerance {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face boundary is not a parallelogram: diagonal midpoints do not coincide",
        ));
    }
    let cross_raw = cross(ab, ad);
    let cross_len = length(cross_raw);
    let area = cross_len * 0.5;
    if !cross_len.is_finite() || area <= FACE_AREA_TOLERANCE {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face polygon is degenerate",
        ));
    }
    let sine = cross_len / (width * height);
    if !sine.is_finite() || sine <= FACE_SINE_TOLERANCE {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face polygon is degenerate",
        ));
    }
    let u = normalized(ab).expect("the first face edge has a positive length");
    let v = normalized(ad).expect("the last face edge has a positive length");
    let cross_unit = normalized(cross_raw).expect("the face polygon has a positive area");
    let alignment = dot(cross_unit, outward);
    if !alignment.is_finite() || alignment.abs() < 1.0 - FACE_NORMAL_ALIGNMENT {
        return Err(invalid_curtain(
            "unsupported_face",
            "the selected face boundary is not parallel to its planar face normal",
        ));
    }
    let w = if alignment > 0.0 {
        cross_unit
    } else {
        scale(cross_unit, -1.0)
    };
    Ok(CurtainFace {
        origin: p0,
        u,
        v,
        w,
        width,
        height,
        sine,
    })
}

/// Grid line positions along one local axis: `0, spacing, ...` plus `length`.
///
/// The end `length` is always present (within tolerance an exact multiple is
/// not duplicated). The list is capped at `MAX_CURTAIN_FRAMES` so a tiny
/// spacing can never loop unbounded; the combined vertical + horizontal count
/// is checked by the caller.
fn axis_grid_positions(length: f64, spacing: f64) -> CadResult<Vec<f64>> {
    let tolerance = 1e-9 * length.max(1.0);
    let mut positions = vec![0.0];
    let mut index = 1u64;
    loop {
        if positions.len() >= MAX_CURTAIN_FRAMES {
            return Err(invalid_curtain(
                "count",
                format!(
                    "the curtain grid exceeds the {MAX_CURTAIN_FRAMES}-frame limit along one axis"
                ),
            ));
        }
        let position = index as f64 * spacing;
        if !(position.is_finite() && position < length - tolerance) {
            break;
        }
        positions.push(position);
        index += 1;
    }
    positions.push(length);
    if positions.len() > MAX_CURTAIN_FRAMES {
        return Err(invalid_curtain(
            "count",
            format!("the curtain grid exceeds the {MAX_CURTAIN_FRAMES}-frame limit along one axis"),
        ));
    }
    Ok(positions)
}

/// The footprint rectangle of one mullion on the face plane, as LINEs wound
/// counter-clockwise about the outward normal `face.w`.
fn footprint_curves(face: &CurtainFace, a0: f64, a1: f64, b0: f64, b1: f64) -> Vec<BrepCurve> {
    let corner = |a: f64, b: f64| Point3 {
        x: face.origin.x + face.u.x * a + face.v.x * b,
        y: face.origin.y + face.u.y * a + face.v.y * b,
        z: face.origin.z + face.u.z * a + face.v.z * b,
    };
    let mut points = vec![
        corner(a0, b0),
        corner(a1, b0),
        corner(a1, b1),
        corner(a0, b1),
    ];
    if dot(cross(face.u, face.v), face.w) < 0.0 {
        points.reverse();
    }
    face_curves(&points)
}

/// One clear bay between adjacent mullion inner faces, in face-local coordinates.
struct PanelBay {
    x_low: f64,
    x_high: f64,
    y_low: f64,
    y_high: f64,
    width: f64,
    height: f64,
    /// World center of the panel (`origin + u * a + v * b`).
    center: Point3,
}

/// Confirm the modeler answered one exact solid shell with faces.
fn single_closed_solid(body: &Body3d, marker: &str, noun: &str) -> CadResult<()> {
    let Some(brep) = body.exact_brep() else {
        return Err(invalid(
            &format!("{marker}.solid"),
            format!("the solid modeler returned no exact B-Rep for {noun}"),
        ));
    };
    let shells = brep.shells.len();
    let faces = brep.face_count();
    if body.kind == BodyKind::Solid && shells == 1 && faces > 0 {
        return Ok(());
    }
    Err(invalid(
        &format!("{marker}.solid"),
        format!(
            "the solid modeler must return exactly one closed solid body; got {shells} shell(s) with {faces} face(s)"
        ),
    ))
}

impl Application {
    /// `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name]`:
    /// build a curtain-wall grid of exact mullion solids on one selected planar
    /// parallelogram face, optionally with one exact panel in every clear bay.
    pub(crate) fn build_curtain_by_face(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (spacing, mullion, depth, panel, requested_name) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::CurtainByFace(input)) => (
                input.spacing,
                input.mullion,
                input.depth,
                input.panel,
                input.name.clone(),
            ),
            _ => {
                return Err(invalid_curtain(
                    "payload",
                    format!("{COMMAND} takes <spacing> <mullion> <depth> [name]"),
                ))
            }
        };
        let spacing = validate_length(
            &format!("{MARKER}.spacing"),
            "the curtain mullion spacing",
            spacing,
        )?;
        let mullion = validate_length(
            &format!("{MARKER}.mullion"),
            "the curtain mullion width",
            mullion,
        )?;
        let depth = validate_length(
            &format!("{MARKER}.depth"),
            "the curtain mullion depth",
            depth,
        )?;
        let panel = match panel {
            Some(thickness) => Some(validate_length(
                &format!("{MARKER}.panel"),
                "the curtain panel thickness",
                thickness,
            )?),
            None => None,
        };
        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(invalid_curtain(
                "selection",
                format!(
                    "{COMMAND} needs exactly one selected face sub-element, got {} reference(s)",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid_curtain(
                "foreign",
                "the selected face belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() {
            return Err(invalid_curtain(
                "not_face",
                format!(
                    "{COMMAND} reads a top-level face of a body, never a block-instance member"
                ),
            ));
        }
        let Some(sub_element) = &reference.sub_element else {
            return Err(invalid_curtain(
                "not_face",
                format!(
                    "{COMMAND} needs one face sub-element (brep:face:<shell>/<face>); a whole entity is not a face"
                ),
            ));
        };
        let face_key = sub_element.source_key.clone();
        if !face_key.starts_with("brep:face:") {
            return Err(invalid_curtain(
                "not_face",
                format!(
                    "the selected sub-element is not a B-rep face (brep:face:<shell>/<face>), got {face_key:?}"
                ),
            ));
        }
        let (source, name) = {
            let drawing = self.drawing(command.document)?;
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                invalid_curtain(
                    "not_body",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let name = match requested_name.as_deref() {
                Some(name) => validate_name(&format!("{MARKER}.name"), name)?,
                None => auto_name(drawing, CATEGORY, NAME_PREFIX),
            };
            (source, name)
        };
        let SemanticGeometry::Body3d(body) = &source.geometry else {
            return Err(invalid_curtain(
                "not_body",
                format!("entity {} is not a 3D body", source.id.0),
            ));
        };
        let face = curtain_face(body, &face_key)?;
        let x_positions = axis_grid_positions(face.width, spacing)?;
        let y_positions = axis_grid_positions(face.height, spacing)?;
        let vertical_count = x_positions.len();
        let horizontal_count = y_positions.len();
        let count = vertical_count + horizontal_count;
        if panel.is_none() && count > MAX_CURTAIN_FRAMES {
            return Err(invalid_curtain(
                "count",
                format!(
                    "the curtain grid would create {vertical_count} vertical + {horizontal_count} horizontal = {count} frames; the limit is {MAX_CURTAIN_FRAMES}"
                ),
            ));
        }
        let half = mullion * 0.5;
        // Panels are only planned when requested, so the frame-only path keeps
        // its exact legacy count check, message and geometry. Bays run i (X)
        // outer, j (Y) inner; the clear extent is the gap between the adjacent
        // mullion centerlines minus the mullion width.
        let mut bays: Vec<PanelBay> = Vec::new();
        if panel.is_some() {
            bays.reserve((x_positions.len() - 1) * (y_positions.len() - 1));
            for i in 0..x_positions.len() - 1 {
                for j in 0..y_positions.len() - 1 {
                    let x_low = x_positions[i] + half;
                    let x_high = x_positions[i + 1] - half;
                    let y_low = y_positions[j] + half;
                    let y_high = y_positions[j + 1] - half;
                    let width = x_positions[i + 1] - x_positions[i] - mullion;
                    let height = y_positions[j + 1] - y_positions[j] - mullion;
                    if !(width.is_finite() && height.is_finite())
                        || width <= PANEL_BAY_TOLERANCE
                        || height <= PANEL_BAY_TOLERANCE
                    {
                        return Err(invalid_curtain(
                            "panel",
                            format!(
                                "curtain panel bay ({i}, {j}) has clear width {width} and height {height}; panels require a positive clear bay above {PANEL_BAY_TOLERANCE} between the mullion inner faces"
                            ),
                        ));
                    }
                    let a = (x_low + x_high) * 0.5;
                    let b = (y_low + y_high) * 0.5;
                    let center = Point3 {
                        x: face.origin.x + face.u.x * a + face.v.x * b,
                        y: face.origin.y + face.u.y * a + face.v.y * b,
                        z: face.origin.z + face.u.z * a + face.v.z * b,
                    };
                    bays.push(PanelBay {
                        x_low,
                        x_high,
                        y_low,
                        y_high,
                        width,
                        height,
                        center,
                    });
                }
            }
            let total = count + bays.len();
            if total > MAX_CURTAIN_FRAMES {
                return Err(invalid_curtain(
                    "count",
                    format!(
                        "the curtain grid would create {vertical_count} vertical + {horizontal_count} horizontal = {count} frames + {} panels = {total} elements; the limit is {MAX_CURTAIN_FRAMES}",
                        bays.len()
                    ),
                ));
            }
        }
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(count + bays.len());
        let mut volume = 0.0;
        for &x in &x_positions {
            let curves = footprint_curves(&face, x - half, x + half, 0.0, face.height);
            let solid = self.exact_solid(session, command, &curves, face.w, depth, MARKER)?;
            volume += mullion * face.height * face.sine * depth;
            entries.push(ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(solid)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            ));
        }
        for &y in &y_positions {
            let curves = footprint_curves(&face, 0.0, face.width, y - half, y + half);
            let solid = self.exact_solid(session, command, &curves, face.w, depth, MARKER)?;
            volume += face.width * mullion * face.sine * depth;
            entries.push(ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(solid)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            ));
        }
        // Panels come after every frame in bay order; names start once from the
        // shared `curtain_panel` auto-name counter and continue in creation
        // order; levels are read once from the pre-insert drawing.
        let (panel_first_number, panel_levels) = if panel.is_some() {
            let drawing = self.drawing(command.document)?;
            let first_name = auto_name(drawing, PANEL_CATEGORY, PANEL_PREFIX);
            let first_number = first_name
                .rsplit_once(' ')
                .and_then(|(_, number)| number.parse::<usize>().ok())
                .unwrap_or(1);
            let levels: Vec<Option<BimPropertySet>> = bays
                .iter()
                .map(|bay| level_pset_for_z(drawing, bay.center.z))
                .collect();
            (first_number, levels)
        } else {
            (1usize, Vec::<Option<BimPropertySet>>::new())
        };
        let mut panel_volume = 0.0;
        if let Some(thickness) = panel {
            for (index, bay) in bays.iter().enumerate() {
                let curves = footprint_curves(&face, bay.x_low, bay.x_high, bay.y_low, bay.y_high);
                let solid =
                    self.exact_solid(session, command, &curves, face.w, thickness, MARKER)?;
                single_closed_solid(&solid, MARKER, "the curtain panel")?;
                let panel_volume_one = bay.width * bay.height * face.sine * thickness;
                panel_volume += panel_volume_one;
                let panel_name = format!("{PANEL_PREFIX} {}", panel_first_number + index);
                let mut psets = vec![
                    pset(
                        "Dimensions",
                        vec![
                            real_property("X", bay.center.x),
                            real_property("Y", bay.center.y),
                            real_property("Z", bay.center.z),
                            real_property("Width", bay.width),
                            real_property("Height", bay.height),
                            real_property("Thickness", thickness),
                            real_property("Volume", panel_volume_one),
                        ],
                    ),
                    pset(
                        "Identity Data",
                        vec![
                            text_property("Category", PANEL_CATEGORY),
                            text_property("Name", &panel_name),
                            text_property("Title", &panel_name),
                            text_property("FaceKey", &face_key),
                        ],
                    ),
                ];
                if let Some(level) = panel_levels[index].clone() {
                    psets.push(level);
                }
                let element = native_element(PANEL_CATEGORY, &panel_name, psets);
                entries.push(
                    ArchitectureEntry::typed(
                        SemanticGeometry::Body3d(Box::new(solid)),
                        crate::app_drawing::solids::SOLID_TYPE_KEY,
                    )
                    .with_element(element),
                );
            }
        }
        let drawing = self.drawing(command.document)?;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Spacing", spacing),
                    real_property("Mullion", mullion),
                    real_property("Depth", depth),
                    real_property("Width", face.width),
                    real_property("Height", face.height),
                    integer_property("VerticalMullions", vertical_count as i64),
                    integer_property("HorizontalMullions", horizontal_count as i64),
                    integer_property("Count", count as i64),
                    real_property("Volume", volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", CATEGORY),
                    text_property("Name", &name),
                    text_property("FaceKey", &face_key),
                    real_property("OriginX", face.origin.x),
                    real_property("OriginY", face.origin.y),
                    real_property("OriginZ", face.origin.z),
                    real_property("Ux", face.u.x),
                    real_property("Uy", face.u.y),
                    real_property("Uz", face.u.z),
                    real_property("Vx", face.v.x),
                    real_property("Vy", face.v.y),
                    real_property("Vz", face.v.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, face.origin.z) {
            psets.push(level);
        }
        let element = native_element(CATEGORY, &name, psets);
        // The first frame (the vertical mullion at x = 0) carries the BIM
        // identity; the remaining frames are plain bodies in the same
        // transaction.
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, MARKER)?;
        let mut message = format!(
            "{COMMAND}: created `{name}` from face {face_key} (spacing {spacing}, mullion {mullion}, depth {depth}, {vertical_count} vertical + {horizontal_count} horizontal = {count} frames)"
        );
        if let Some(thickness) = panel {
            let panel_count = bays.len();
            let first_panel = outcome.objects.get(count).map_or(0, |object| object.0);
            let last_panel = outcome
                .objects
                .get(count + panel_count.saturating_sub(1))
                .map_or(0, |object| object.0);
            message.push_str(&format!(
                "; panels {panel_count} with thickness {thickness}, volume {panel_volume}; panel entities [{first_panel}..{last_panel}]"
            ));
        }
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{MARKER}.created"),
            message,
        }];
        Ok(outcome)
    }
}
