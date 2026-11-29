#![allow(unused_imports, unused_macros)]
use super::*;

/// Find one closed traversal that uses every segment exactly once.
///
/// `segments[i]` is the undirected `(start, end)` of oriented edge `i`; the
/// returned pairs are `(index, forward)` where `forward` means traversing
/// `start → end`. The traversal begins at segment `start_edge` in direction
/// `start_dir`, which keeps already-valid authored loops untouched. Backtracking
/// is required when a vertex has more than two incident segments; `budget` caps
/// the total work so a pathological graph returns `None` instead of hanging.
pub(crate) fn find_cycle(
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
pub(crate) fn orientation_decision(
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
pub(crate) fn resolve_plane_axis(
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
pub(crate) fn vertex_pair(
    start: u64,
    end: u64,
    vertex_points: &HashMap<u64, u64>,
    points: &HashMap<u64, [f64; 3]>,
) -> Option<([f64; 3], [f64; 3])> {
    let start = points.get(vertex_points.get(&start)?)?;
    let end = points.get(vertex_points.get(&end)?)?;
    Some((*start, *end))
}
pub(crate) fn finite3(value: [f64; 3]) -> bool {
    value.iter().all(|component| component.is_finite())
}
pub(crate) fn add(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}
pub(crate) fn negate(value: [f64; 3]) -> [f64; 3] {
    [-value[0], -value[1], -value[2]]
}
pub(crate) fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}
pub(crate) fn cross(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ]
}
/// Parse one Part 21 record line. `base` is the line's byte offset in the file,
/// so every stored span is absolute. Lines that are not a complete,
/// single-line record of a type this pass understands return `None`.
pub(crate) fn parse_line(line: &str, base: usize) -> Option<(u64, Parsed)> {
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
pub(crate) fn matching_paren(text: &str, open: usize) -> Option<usize> {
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
