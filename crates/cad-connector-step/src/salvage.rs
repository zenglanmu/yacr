//! Bounded salvage for STEP topology whose only decode failure is `EDGE_LOOP`
//! continuity.
//!
//! Some AP214 producers write an `EDGE_LOOP` record whose `ORIENTED_EDGE`
//! members are listed out of sequence, sometimes with a reversed `.T.`/`.F.`
//! flag, even though the loop's *undirected* edge set is a single closed cycle.
//! `cadmpeg-codec-step` 0.6.12 requires consecutive oriented edges to meet
//! head-to-tail, so it rejects every topology root that owns such a loop with
//! `topology.root-rejected: ... edge loop continuity #NNN missing or
//! unresolved` and transfers no face at all.
//!
//! This module is a deliberately narrow, line-oriented pre-pass over the
//! original Part 21 text. It runs only when the first decode produced no face
//! *and* the report carries an `edge loop continuity` root rejection. For every
//! syntactically complete, single-line `EDGE_LOOP` whose oriented edges all
//! resolve to `ORIENTED_EDGE` → `EDGE_CURVE` records, it finds a closed
//! traversal that uses each edge exactly once, then rewrites only that loop's
//! id list and the orientation flags that must flip. Every other byte and every
//! line ending is preserved; a loop that is not a single closed traversal is
//! left untouched.
//!
//! Establishing continuity is not enough: `cadmpeg-tessellate` only treats a
//! loop as an outer boundary when its signed area is positive in the face's
//! surface frame (a clockwise loop becomes a hole, and a face with only holes
//! is refused). The same pass therefore resolves `ADVANCED_FACE` /
//! `FACE_OUTER_BOUND` / `FACE_BOUND` / `PLANE` / `AXIS2_PLACEMENT_3D` /
//! `DIRECTION` / `VERTEX_POINT` / `CARTESIAN_POINT` references, computes the
//! traversal's Newell normal from the `EDGE_CURVE` endpoint vertices, and
//! reverses the traversal when its sign disagrees with the plane normal and the
//! bound's outer/hole role. Loop behaviour is `sign(N · effective_normal) ==
//! (outer_bound == bound_orientation)` where `effective_normal = face_sense *
//! plane_axis` (this is exactly `cadmpeg-tessellate`'s `orientation = face_sense
//! * carrier.normal_sign` with `normal_sign == 1` for a `PLANE`; `EDGE_CURVE`
//! `same_sense` cancels out of the mapping).
//!
//! The rewritten bytes are decoded again; if that still yields no face (or
//! fails), the original decode result is returned so the ordinary
//! [`crate::NO_BREP_FACES`] refusal remains honest.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Cursor;

use cadmpeg_codec_step::StepCodec;
use cadmpeg_ir::report::decode::DecodeReport;
use cadmpeg_ir::{Codec, DecodeOptions, DecodeResult};

/// How many loops the salvage pass rewrote, how many flags it flipped, and how
/// many loop traversals it reversed to satisfy the face orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LoopRepair {
    pub loops: usize,
    pub flips: usize,
    pub oriented: usize,
}

/// Decode `bytes`, attempting the bounded loop-order salvage only when the
/// first decode fails in the one way this pass can honestly address.
pub(crate) fn decode(bytes: &[u8]) -> Result<(DecodeResult, Option<LoopRepair>), String> {
    let original = decode_once(bytes)?;
    if !original.ir().model.faces.is_empty() {
        return Ok((original, None));
    }
    if !has_loop_continuity_loss(original.report()) {
        return Ok((original, None));
    }
    let Some((normalized, repair)) = normalize(bytes) else {
        return Ok((original, None));
    };
    match decode_once(&normalized) {
        Ok(repaired) if !repaired.ir().model.faces.is_empty() => Ok((repaired, Some(repair))),
        _ => Ok((original, None)),
    }
}

fn decode_once(bytes: &[u8]) -> Result<DecodeResult, String> {
    StepCodec::default()
        .decode(&mut Cursor::new(bytes), &DecodeOptions::default())
        .map_err(|error| error.to_string())
}

/// The first decode only failed because a topology root's loop continuity was
/// unresolved; nothing else in the report can be blamed for the empty face set.
fn has_loop_continuity_loss(report: &DecodeReport) -> bool {
    report.losses.iter().any(|loss| {
        loss.code.local_code() == "topology.root-rejected"
            && loss.message.contains("edge loop continuity")
    })
}

/// One byte range inside the original text.
#[derive(Debug, Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

/// The single-line records the pass understands, with spans into the source.
enum Parsed {
    EdgeCurve {
        start: u64,
        end: u64,
    },
    OrientedEdge {
        edge: u64,
        forward: bool,
        flag: Span,
    },
    EdgeLoop {
        refs: Vec<u64>,
        list: Span,
    },
    VertexPoint {
        point: u64,
    },
    CartesianPoint {
        coords: [f64; 3],
    },
    Direction {
        vector: [f64; 3],
    },
    AxisPlacement {
        axis: u64,
    },
    Plane {
        placement: u64,
    },
    FaceBound {
        loop_id: u64,
        orientation: bool,
        outer: bool,
    },
    AdvancedFace {
        bounds: Vec<u64>,
        surface: u64,
        sense: bool,
    },
}

struct OrientedEdge {
    edge: u64,
    forward: bool,
    flag: Span,
}

struct EdgeLoop {
    id: u64,
    refs: Vec<u64>,
    list: Span,
}

struct BoundRef {
    loop_id: u64,
    orientation: bool,
    outer: bool,
}

struct FaceRef {
    bounds: Vec<u64>,
    surface: u64,
    sense: bool,
}

/// Rewrite the loops that are a single closed traversal and/or need the face's
/// outer/hole orientation. Returns `None` when nothing changed (or the input is
/// not parseable text), so the caller keeps the original decode result.
pub(crate) fn normalize(bytes: &[u8]) -> Option<(Vec<u8>, LoopRepair)> {
    let text = std::str::from_utf8(bytes).ok()?;
    // Part 21 is ASCII. Refuse anything else rather than risk slicing a
    // multibyte character at a byte offset found while scanning.
    if !text.is_ascii() {
        return None;
    }

    let mut edge_curves = HashMap::<u64, (u64, u64)>::new();
    let mut oriented = HashMap::<u64, OrientedEdge>::new();
    let mut loops = Vec::<EdgeLoop>::new();
    let mut vertex_points = HashMap::<u64, u64>::new();
    let mut points = HashMap::<u64, [f64; 3]>::new();
    let mut directions = HashMap::<u64, [f64; 3]>::new();
    let mut placements = HashMap::<u64, u64>::new();
    let mut planes = HashMap::<u64, u64>::new();
    let mut bounds = HashMap::<u64, BoundRef>::new();
    let mut faces = Vec::<FaceRef>::new();

    let mut cursor = 0usize;
    while cursor < text.len() {
        let bytes_slice = text.as_bytes();
        let newline = bytes_slice[cursor..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map(|offset| cursor + offset);
        let raw_end = newline.unwrap_or(text.len());
        let mut content_end = raw_end;
        if content_end > cursor && bytes_slice[content_end - 1] == b'\r' {
            content_end -= 1;
        }
        if let Some((id, parsed)) = parse_line(&text[cursor..content_end], cursor) {
            match parsed {
                Parsed::EdgeCurve { start, end } => {
                    edge_curves.insert(id, (start, end));
                }
                Parsed::OrientedEdge {
                    edge,
                    forward,
                    flag,
                } => {
                    oriented.insert(
                        id,
                        OrientedEdge {
                            edge,
                            forward,
                            flag,
                        },
                    );
                }
                Parsed::EdgeLoop { refs, list } => loops.push(EdgeLoop { id, refs, list }),
                Parsed::VertexPoint { point } => {
                    vertex_points.insert(id, point);
                }
                Parsed::CartesianPoint { coords } => {
                    points.insert(id, coords);
                }
                Parsed::Direction { vector } => {
                    directions.insert(id, vector);
                }
                Parsed::AxisPlacement { axis } => {
                    placements.insert(id, axis);
                }
                Parsed::Plane { placement } => {
                    planes.insert(id, placement);
                }
                Parsed::FaceBound {
                    loop_id,
                    orientation,
                    outer,
                } => {
                    bounds.insert(
                        id,
                        BoundRef {
                            loop_id,
                            orientation,
                            outer,
                        },
                    );
                }
                Parsed::AdvancedFace {
                    bounds: face_bounds,
                    surface,
                    sense,
                } => faces.push(FaceRef {
                    bounds: face_bounds,
                    surface,
                    sense,
                }),
            }
        }
        cursor = match newline {
            Some(offset) => offset + 1,
            None => text.len(),
        };
    }

    // Map every loop to the orientation its faces expect. A loop may belong to
    // more than one bound; all constraints must agree on a single direction.
    let mut loop_constraints = HashMap::<u64, Vec<([f64; 3], bool)>>::new();
    for face in &faces {
        let Some(axis) = resolve_plane_axis(face.surface, &planes, &placements, &directions) else {
            // Non-plane surface or unresolved carrier: leave those loops alone.
            continue;
        };
        // `orientation = face_sense * carrier.normal_sign`, and a PLANE has
        // `normal_sign == 1`.
        let normal = if face.sense { axis } else { negate(axis) };
        for bound_id in &face.bounds {
            let Some(bound) = bounds.get(bound_id) else {
                continue;
            };
            // `bound.orientation` reverses the coedge sequence, so a `.F.`
            // bound flips which signed area is outer: the required sign is
            // `is_outer == bound_orientation`.
            let target_positive = bound.outer == bound.orientation;
            loop_constraints
                .entry(bound.loop_id)
                .or_default()
                .push((normal, target_positive));
        }
    }

    let mut expectations = HashMap::<u64, bool>::new();
    let mut list_edits = Vec::<(Span, Vec<u64>)>::new();
    let mut flag_targets = BTreeMap::<u64, bool>::new();
    let mut repaired_loops = 0usize;
    let mut flips = 0usize;
    let mut oriented_count = 0usize;

    for loop_record in &loops {
        let refs = &loop_record.refs;
        if refs.len() < 3 {
            continue;
        }
        let mut seen = HashSet::with_capacity(refs.len());
        if !refs.iter().all(|id| seen.insert(*id)) {
            continue;
        }

        let mut segments = Vec::with_capacity(refs.len());
        let mut authored = Vec::with_capacity(refs.len());
        let mut segment_coords = Vec::with_capacity(refs.len());
        let mut resolved = true;
        for id in refs {
            let Some(oriented_edge) = oriented.get(id) else {
                resolved = false;
                break;
            };
            let Some(&(start, end)) = edge_curves.get(&oriented_edge.edge) else {
                resolved = false;
                break;
            };
            segments.push((start, end));
            authored.push(oriented_edge.forward);
            segment_coords.push(vertex_pair(start, end, &vertex_points, &points));
        }
        if !resolved {
            continue;
        }

        let mut budget = (refs.len() as u64)
            .saturating_mul(64)
            .saturating_add(4096)
            .min(2_000_000);
        let Some(mut order) = find_cycle(&segments, 0, authored[0], &mut budget) else {
            continue;
        };

        // Continuity only fixes the sequence; the face may still run clockwise.
        // Apply this to every repaired loop, not only ones whose order changed.
        let mut reversed = false;
        if let Some(constraints) = loop_constraints.get(&loop_record.id) {
            if orientation_decision(&order, &segment_coords, constraints) == Some(true) {
                order.reverse();
                for (_, direction) in &mut order {
                    *direction = !*direction;
                }
                reversed = true;
            }
        }

        let mut conflict = false;
        for &(index, direction) in &order {
            let id = refs[index];
            match expectations.entry(id) {
                std::collections::hash_map::Entry::Occupied(entry) => {
                    if *entry.get() != direction {
                        conflict = true;
                        break;
                    }
                }
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(direction);
                }
            }
        }
        if conflict {
            return None;
        }

        let ordered: Vec<u64> = order.iter().map(|&(index, _)| refs[index]).collect();
        let reorder = ordered != *refs;
        let mut loop_flips = Vec::<(u64, bool)>::new();
        for (index, direction) in order.iter().copied() {
            if direction != authored[index] {
                loop_flips.push((refs[index], direction));
            }
        }
        if !reorder && loop_flips.is_empty() {
            continue;
        }

        for (id, flag) in loop_flips {
            if let Some(previous) = flag_targets.insert(id, flag) {
                if previous != flag {
                    return None;
                }
            }
            flips += 1;
        }
        if reorder {
            list_edits.push((loop_record.list, ordered));
        }
        if reversed {
            oriented_count += 1;
        }
        repaired_loops += 1;
    }

    if repaired_loops == 0 || (list_edits.is_empty() && flag_targets.is_empty()) {
        return None;
    }

    let mut edits = Vec::<(usize, usize, String)>::new();
    for (span, ordered) in &list_edits {
        let mut list = String::with_capacity(ordered.len() * 8 + 2);
        list.push('(');
        for (index, id) in ordered.iter().enumerate() {
            if index > 0 {
                list.push(',');
            }
            list.push('#');
            list.push_str(&id.to_string());
        }
        list.push(')');
        edits.push((span.start, span.end, list));
    }
    for (id, flag) in &flag_targets {
        let oriented_edge = oriented.get(id)?;
        let flag = if *flag { ".T." } else { ".F." };
        edits.push((
            oriented_edge.flag.start,
            oriented_edge.flag.end,
            flag.to_string(),
        ));
    }
    edits.sort_by_key(|(start, _, _)| *start);

    let mut output = Vec::with_capacity(bytes.len() + 1024);
    let mut last_end = 0usize;
    for (start, end, replacement) in &edits {
        if *start < last_end || *end > text.len() || *start > *end {
            return None;
        }
        output.extend_from_slice(&bytes[last_end..*start]);
        output.extend_from_slice(replacement.as_bytes());
        last_end = *end;
    }
    output.extend_from_slice(&bytes[last_end..]);
    if output.len() > bytes.len().saturating_mul(2).saturating_add(4096) {
        return None;
    }

    Some((
        output,
        LoopRepair {
            loops: repaired_loops,
            flips,
            oriented: oriented_count,
        },
    ))
}

/// Find one closed traversal that uses every segment exactly once.
///
/// `segments[i]` is the undirected `(start, end)` of oriented edge `i`; the
/// returned pairs are `(index, forward)` where `forward` means traversing
/// `start → end`. The traversal begins at segment `start_edge` in direction
/// `start_dir`, which keeps already-valid authored loops untouched. Backtracking
/// is required when a vertex has more than two incident segments; `budget` caps
/// the total work so a pathological graph returns `None` instead of hanging.
fn find_cycle(
    segments: &[(u64, u64)],
    start_edge: usize,
    start_dir: bool,
    budget: &mut u64,
) -> Option<Vec<(usize, bool)>> {
    let count = segments.len();
    if count == 0 || start_edge >= count {
        return None;
    }
    let mut used = vec![false; count];
    let mut order = Vec::<(usize, bool)>::with_capacity(count);
    let mut cursors = Vec::<usize>::with_capacity(count);

    let (first_start, first_end) = segments[start_edge];
    let (start_vertex, first_to) = if start_dir {
        (first_start, first_end)
    } else {
        (first_end, first_start)
    };
    used[start_edge] = true;
    order.push((start_edge, start_dir));
    let mut current = first_to;
    cursors.push(0);

    loop {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;

        if order.len() == count {
            if current == start_vertex {
                return Some(order);
            }
        } else {
            let depth_cursor = cursors.last_mut()?;
            let mut extended = false;
            while *depth_cursor < count {
                let index = *depth_cursor;
                *depth_cursor += 1;
                if *budget == 0 {
                    return None;
                }
                *budget -= 1;
                if used[index] {
                    continue;
                }
                let (edge_start, edge_end) = segments[index];
                let direction = if edge_start == current {
                    true
                } else if edge_end == current {
                    false
                } else {
                    continue;
                };
                used[index] = true;
                order.push((index, direction));
                current = if direction { edge_end } else { edge_start };
                cursors.push(0);
                extended = true;
                break;
            }
            if extended {
                continue;
            }
        }

        // No way forward at this depth: undo the last choice.
        let (index, _) = order.pop()?;
        used[index] = false;
        cursors.pop();
        let &(last_index, last_direction) = order.last()?;
        let (last_start, last_end) = segments[last_index];
        current = if last_direction { last_end } else { last_start };
    }
}

/// Decide whether the loop traversal must be reversed to satisfy every bound
/// constraint its face(s) impose.
///
/// Returns `Some(true)` to reverse, `Some(false)` to keep, and `None` when the
/// sign cannot be trusted (near-zero area, a normal perpendicular to the plane,
/// unresolved coordinates) or the constraints disagree.
fn orientation_decision(
    order: &[(usize, bool)],
    segment_coords: &[Option<([f64; 3], [f64; 3])>],
    constraints: &[([f64; 3], bool)],
) -> Option<bool> {
    if constraints.is_empty() {
        return None;
    }
    let mut newell = [0.0f64; 3];
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for &(index, direction) in order {
        let (a, b) = segment_coords.get(index).copied().flatten()?;
        let (from, to) = if direction { (a, b) } else { (b, a) };
        if !finite3(from) || !finite3(to) {
            return None;
        }
        newell = add(newell, cross(from, to));
        for point in [from, to] {
            for (axis, value) in point.iter().enumerate() {
                low[axis] = low[axis].min(*value);
                high[axis] = high[axis].max(*value);
            }
        }
    }
    if !finite3(newell) {
        return None;
    }
    let extent2: f64 = (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum();
    let extent = extent2.sqrt().max(1.0);
    let length = dot(newell, newell).sqrt();
    if !length.is_finite() || length <= 1e-12 * extent * extent {
        return None;
    }

    let mut current_ok = true;
    let mut reversed_ok = true;
    for &(normal, target_positive) in constraints {
        let axis_length = dot(normal, normal).sqrt();
        if !axis_length.is_finite() || axis_length <= 0.0 {
            return None;
        }
        let projection = dot(newell, normal);
        if !projection.is_finite() || projection.abs() <= 1e-12 * length * axis_length {
            return None;
        }
        let ok = (projection > 0.0) == target_positive;
        current_ok &= ok;
        reversed_ok &= !ok;
    }
    match (current_ok, reversed_ok) {
        (true, false) => Some(false),
        (false, true) => Some(true),
        // Either all constraints already agree (ambiguous) or they disagree.
        _ => None,
    }
}

fn resolve_plane_axis(
    surface: u64,
    planes: &HashMap<u64, u64>,
    placements: &HashMap<u64, u64>,
    directions: &HashMap<u64, [f64; 3]>,
) -> Option<[f64; 3]> {
    let placement = planes.get(&surface)?;
    let axis = placements.get(placement)?;
    let vector = directions.get(axis)?;
    let length = dot(*vector, *vector);
    (length.is_finite() && length > 0.0).then_some(*vector)
}

fn vertex_pair(
    start: u64,
    end: u64,
    vertex_points: &HashMap<u64, u64>,
    points: &HashMap<u64, [f64; 3]>,
) -> Option<([f64; 3], [f64; 3])> {
    let start = points.get(vertex_points.get(&start)?)?;
    let end = points.get(vertex_points.get(&end)?)?;
    Some((*start, *end))
}

fn finite3(value: [f64; 3]) -> bool {
    value.iter().all(|component| component.is_finite())
}

fn add(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

fn negate(value: [f64; 3]) -> [f64; 3] {
    [-value[0], -value[1], -value[2]]
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}

/// Parse one Part 21 record line. `base` is the line's byte offset in the file,
/// so every stored span is absolute. Lines that are not a complete,
/// single-line record of a type this pass understands return `None`.
fn parse_line(line: &str, base: usize) -> Option<(u64, Parsed)> {
    let bytes = line.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if index >= bytes.len() || bytes[index] != b'#' {
        return None;
    }
    index += 1;
    let id_start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    if index == id_start || index >= bytes.len() || bytes[index] != b'=' {
        return None;
    }
    let id = line[id_start..index].parse::<u64>().ok()?;
    index += 1;

    let name_start = index;
    while index < bytes.len() && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_') {
        index += 1;
    }
    if index == name_start || index >= bytes.len() || bytes[index] != b'(' {
        return None;
    }
    let name = &line[name_start..index];
    let open = index;
    let close = matching_paren(line, open)?;
    if line[close + 1..].trim() != ";" {
        return None;
    }

    match name {
        "EDGE_CURVE" => {
            let args = split_args(line, open, close)?;
            if args.len() < 5 {
                return None;
            }
            Some((
                id,
                Parsed::EdgeCurve {
                    start: parse_ref(line, args[1])?,
                    end: parse_ref(line, args[2])?,
                },
            ))
        }
        "ORIENTED_EDGE" => {
            let args = split_args(line, open, close)?;
            if args.len() < 5 {
                return None;
            }
            Some((
                id,
                Parsed::OrientedEdge {
                    edge: parse_ref(line, args[3])?,
                    forward: parse_bool(line, args[4])?,
                    flag: Span {
                        start: base + args[4].0,
                        end: base + args[4].1,
                    },
                },
            ))
        }
        "EDGE_LOOP" => {
            let args = split_args(line, open, close)?;
            if args.len() < 2 {
                return None;
            }
            Some((
                id,
                Parsed::EdgeLoop {
                    refs: parse_ref_list(line, args[1])?,
                    list: Span {
                        start: base + args[1].0,
                        end: base + args[1].1,
                    },
                },
            ))
        }
        "VERTEX_POINT" => {
            let args = split_args(line, open, close)?;
            if args.len() < 2 {
                return None;
            }
            Some((
                id,
                Parsed::VertexPoint {
                    point: parse_ref(line, args[1])?,
                },
            ))
        }
        "CARTESIAN_POINT" => {
            let args = split_args(line, open, close)?;
            if args.len() < 2 {
                return None;
            }
            Some((
                id,
                Parsed::CartesianPoint {
                    coords: parse_vec3(line, args[1])?,
                },
            ))
        }
        "DIRECTION" => {
            let args = split_args(line, open, close)?;
            if args.len() < 2 {
                return None;
            }
            Some((
                id,
                Parsed::Direction {
                    vector: parse_vec3(line, args[1])?,
                },
            ))
        }
        "AXIS2_PLACEMENT_3D" => {
            let args = split_args(line, open, close)?;
            if args.len() < 4 {
                return None;
            }
            Some((
                id,
                Parsed::AxisPlacement {
                    axis: parse_ref(line, args[2])?,
                },
            ))
        }
        "PLANE" => {
            let args = split_args(line, open, close)?;
            if args.len() < 2 {
                return None;
            }
            Some((
                id,
                Parsed::Plane {
                    placement: parse_ref(line, args[1])?,
                },
            ))
        }
        "FACE_OUTER_BOUND" | "FACE_BOUND" => {
            let args = split_args(line, open, close)?;
            if args.len() < 3 {
                return None;
            }
            Some((
                id,
                Parsed::FaceBound {
                    loop_id: parse_ref(line, args[1])?,
                    orientation: parse_bool(line, args[2])?,
                    outer: name == "FACE_OUTER_BOUND",
                },
            ))
        }
        "ADVANCED_FACE" => {
            let args = split_args(line, open, close)?;
            if args.len() < 4 {
                return None;
            }
            Some((
                id,
                Parsed::AdvancedFace {
                    bounds: parse_ref_list(line, args[1])?,
                    surface: parse_ref(line, args[2])?,
                    sense: parse_bool(line, args[3])?,
                },
            ))
        }
        _ => None,
    }
}

/// Index of the `)` that closes the `(` at `open`, honouring Part 21 strings.
fn matching_paren(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.get(open) != Some(&b'(') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_string = false;
    let mut index = open;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if byte == b'\'' {
                if bytes.get(index + 1) == Some(&b'\'') {
                    index += 2;
                    continue;
                }
                in_string = false;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' => in_string = true,
            b'(' => depth += 1,
            b')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

/// Split the top-level comma-separated argument list strictly between `open` and
/// `close`, returning trimmed spans. Nested parentheses and single-quoted
/// strings (with `''` escapes) are respected.
fn split_args(text: &str, open: usize, close: usize) -> Option<Vec<(usize, usize)>> {
    if close <= open + 1 {
        return None;
    }
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut start = open + 1;
    let mut index = open + 1;
    while index < close {
        let byte = bytes[index];
        if in_string {
            if byte == b'\'' {
                if index + 1 < close && bytes[index + 1] == b'\'' {
                    index += 2;
                    continue;
                }
                in_string = false;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' => in_string = true,
            b'(' => depth += 1,
            b')' => {
                depth = depth.checked_sub(1)?;
            }
            b',' if depth == 0 => {
                push_trimmed(text, start, index, &mut spans)?;
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    push_trimmed(text, start, close, &mut spans)?;
    Some(spans)
}

fn push_trimmed(
    text: &str,
    start: usize,
    end: usize,
    spans: &mut Vec<(usize, usize)>,
) -> Option<()> {
    let slice = &text[start..end];
    let trimmed = slice.trim_start();
    let trimmed_start = start + (slice.len() - trimmed.len());
    let trimmed = trimmed.trim_end();
    let trimmed_end = trimmed_start + trimmed.len();
    if trimmed_start >= trimmed_end {
        return None;
    }
    spans.push((trimmed_start, trimmed_end));
    Some(())
}

fn parse_ref(text: &str, span: (usize, usize)) -> Option<u64> {
    let value = &text[span.0..span.1];
    let digits = value.strip_prefix('#')?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()
}

fn parse_bool(text: &str, span: (usize, usize)) -> Option<bool> {
    match &text[span.0..span.1] {
        ".T." => Some(true),
        ".F." => Some(false),
        _ => None,
    }
}

fn parse_ref_list(text: &str, span: (usize, usize)) -> Option<Vec<u64>> {
    let value = &text[span.0..span.1];
    if !value.starts_with('(') || !value.ends_with(')') {
        return None;
    }
    let args = split_args(text, span.0, span.1 - 1)?;
    let mut refs = Vec::with_capacity(args.len());
    for arg in args {
        refs.push(parse_ref(text, arg)?);
    }
    Some(refs)
}

/// Parse a three-component real tuple such as `(0.,0.,1.)`.
fn parse_vec3(text: &str, span: (usize, usize)) -> Option<[f64; 3]> {
    let value = &text[span.0..span.1];
    if !value.starts_with('(') || !value.ends_with(')') {
        return None;
    }
    let args = split_args(text, span.0, span.1 - 1)?;
    if args.len() != 3 {
        return None;
    }
    let mut coords = [0.0f64; 3];
    for (axis, arg) in args.into_iter().enumerate() {
        let component = text[arg.0..arg.1].parse::<f64>().ok()?;
        if !component.is_finite() {
            return None;
        }
        coords[axis] = component;
    }
    Some(coords)
}
