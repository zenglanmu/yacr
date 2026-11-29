#![allow(unused_imports, unused_macros)]
use super::*;

/// Settle every full circle's traversal from the **planar** face that shares it.
///
/// A closed circle edge has one vertex, so the loop direction cannot be read off
/// its ends the way a line's or an arc's is. It can be read off the face on the
/// other side: a plane's loop runs counter-clockwise about the plane's own
/// normal, which fixes the circle's direction there in terms of the circle's
/// label; the other use of an edge in a consistently oriented shell necessarily
/// runs the other way. A circle shared by two non-planar faces (no plane to read
/// it from) is refused by name rather than guessed.
///
/// It runs on the pending loops because a pcurve's placement may depend on the
/// loop's winding, and the pcurves are computed after it.
pub(crate) fn resolve_closed_circles(
    record: &Record,
    pending: &mut [Pending],
) -> Result<(), LiftRefusal> {
    let closed: Vec<usize> = record
        .edges
        .iter()
        .enumerate()
        .filter(|(_, edge)| {
            edge.vertices[0] == edge.vertices[1] && matches!(edge.curve, Curve::Circle { .. })
        })
        .map(|(index, _)| index)
        .collect();
    for index in closed {
        let circle_normal = match &record.edges[index].curve {
            Curve::Circle { frame, .. } => {
                normalize(cross(point(frame.x_axis), point(frame.y_axis)))
            }
            _ => unreachable!("filtered to circles"),
        };
        // Every use of this edge, by (face, loop, position).
        let mut uses: Vec<(usize, usize, usize)> = Vec::new();
        for (face_index, face) in pending.iter().enumerate() {
            for (loop_index, loop_) in face.raw.iter().enumerate() {
                for (position, use_) in loop_.iter().enumerate() {
                    if use_.edge as usize == index {
                        uses.push((face_index, loop_index, position));
                    }
                }
            }
        }
        if uses.len() != 2 {
            return Err(LiftRefusal::unsupported(format!(
                "the closed circular edge {index} is used {} time(s); a closed solid's edge is \
                 used exactly twice",
                uses.len()
            )));
        }
        let mut resolved: Option<((usize, usize, usize), bool)> = None;
        for &use_ in &uses {
            let Surface::Plane { u_axis, v_axis, .. } = &pending[use_.0].surface else {
                continue;
            };
            let plane_normal = normalize(cross(point(*u_axis), point(*v_axis)));
            if !is_axis(plane_normal) {
                return Err(LiftRefusal::unsupported(
                    "a planar face sharing a circular edge has a degenerate frame",
                ));
            }
            // A closed circle shared with a plane must **lie in** that plane, so
            // the two normals are parallel. A perpendicular (or otherwise skew)
            // pair means the record is inconsistent, and `> 0.0` would silently
            // read "perpendicular" as "traversed the other way" — a winding the
            // body never had.
            let alignment = dot(circle_normal, plane_normal);
            if alignment.abs() < 1.0 - 1e-9 {
                return Err(LiftRefusal::unsupported(format!(
                    "a closed circular edge sharing a face with a plane does not lie in that \
                     plane (normals {alignment} apart); its traversal cannot be resolved"
                )));
            }
            let stored = alignment > 0.0;
            if resolved.is_some() {
                return Err(LiftRefusal::unsupported(
                    "a closed circular edge is shared by two planar faces; its traversal is \
                     ambiguous",
                ));
            }
            resolved = Some((use_, stored));
        }
        let Some((plane_use, plane_stored)) = resolved else {
            // No planar face to read the circle from (a sphere's or torus's own
            // seam loop): the two uses are the face's own two sides and were
            // written in opposite directions, which is the invariant.
            let a = pending[uses[0].0].raw[uses[0].1][uses[0].2].forward;
            let b = pending[uses[1].0].raw[uses[1].1][uses[1].2].forward;
            if a == b {
                return Err(LiftRefusal::unsupported(
                    "a closed circular edge is shared by two non-planar faces with the same \
                     traversal; this build resolves a circle's direction from the planar face on \
                     the other side",
                ));
            }
            continue;
        };
        for &use_ in &uses {
            let forward = if use_ == plane_use {
                plane_stored
            } else {
                !plane_stored
            };
            pending[use_.0].raw[use_.1][use_.2].forward = forward;
        }
    }
    Ok(())
}
