#![allow(unused_imports, unused_macros)]
use super::*;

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
pub(crate) fn decode_once(bytes: &[u8]) -> Result<DecodeResult, String> {
    StepCodec::default()
        .decode(&mut Cursor::new(bytes), &DecodeOptions::default())
        .map_err(|error| error.to_string())
}
/// The first decode only failed because a topology root's loop continuity was
/// unresolved; nothing else in the report can be blamed for the empty face set.
pub(crate) fn has_loop_continuity_loss(report: &DecodeReport) -> bool {
    report.losses.iter().any(|loss| {
        loss.code.local_code() == "topology.root-rejected"
            && loss.message.contains("edge loop continuity")
    })
}
/// One byte range inside the original text.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Span {
    pub(crate) start: usize,
    pub(crate) end: usize,
}
/// The single-line records the pass understands, with spans into the source.
pub(crate) enum Parsed {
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
pub(crate) struct OrientedEdge {
    edge: u64,
    forward: bool,
    flag: Span,
}
pub(crate) struct EdgeLoop {
    id: u64,
    refs: Vec<u64>,
    list: Span,
}
pub(crate) struct BoundRef {
    loop_id: u64,
    orientation: bool,
    outer: bool,
}
pub(crate) struct FaceRef {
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
