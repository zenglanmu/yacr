#![allow(unused_imports, unused_macros)]
use super::*;

/// Build a SAT/SAB document for a single-shell, planar, line-bounded solid.
///
/// `version` selects the payload version only: the topology built below is
/// identical for ACIS 7.0 (700) and ACIS 21.0 (21800/ASM), because both use
/// explicit record indices and `@`-counted strings. The subset gate and every
/// [`AcisWriteRefusal`] are version-independent.
pub(crate) fn brep_to_sat(
    brep: &BrepData,
    version: AcisVersion,
) -> Result<SatDocument, AcisWriteRefusal> {
    let shell = match brep.shells.len() {
        0 => return Err(AcisWriteRefusal::NoShell),
        1 => &brep.shells[0],
        n => return Err(AcisWriteRefusal::MultipleShells { n }),
    };
    if shell.faces.is_empty() {
        return Err(AcisWriteRefusal::NoShell);
    }

    let placement = brep.placement.filter(|value| !value.is_identity());
    if let Some(placement) = placement {
        check_placement(&placement)?;
    }
    let bake_point = |p: Point3| match placement {
        Some(placement) => placement.apply(p),
        None => p,
    };
    let bake_direction = |d: Point3| match placement {
        Some(placement) => placement.apply_direction(d),
        None => d,
    };

    // Pass 1: validate the subset and measure the baked geometry (the welding
    // tolerance is relative to the body, not to the drawing).
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    for face in &shell.faces {
        match &face.surface {
            BrepSurface::Plane {
                origin,
                normal,
                u_dir,
            } => {
                if !finite(*origin) || !finite(*normal) || !finite(*u_dir) {
                    return Err(invalid(format!(
                        "face {} has a non-finite plane frame",
                        face.id
                    )));
                }
                let normal_length = length(*normal);
                let u_length = length(*u_dir);
                if normal_length <= 1e-12 || u_length <= 1e-12 {
                    return Err(invalid(format!(
                        "face {} has a degenerate plane normal or u direction",
                        face.id
                    )));
                }
                // A planar face frame is an orthonormal (normal, u_dir) pair. A
                // skew frame would write a plane whose SAT parameterization does
                // not match the boundary, so it is refused, not silently
                // orthogonalised into a different plane.
                let cosine = dot(*normal, *u_dir) / (normal_length * u_length);
                if cosine.abs() > 1e-9 {
                    return Err(invalid(format!(
                        "face {} has a plane frame whose u direction is not perpendicular to its \
                         normal (cosine {cosine:.3e}); a skewed plane frame cannot be written",
                        face.id
                    )));
                }
            }
            _ => return Err(AcisWriteRefusal::CurvedFace { face_id: face.id }),
        }
        if face.loops.is_empty() {
            return Err(invalid(format!(
                "face {} has no boundary loop; an unbounded planar face is not a solid boundary",
                face.id
            )));
        }
        for loop_ in &face.loops {
            if loop_.edges.is_empty() {
                return Err(invalid(format!(
                    "face {} has an empty boundary loop",
                    face.id
                )));
            }
            for curve in &loop_.edges {
                let BrepCurve::Line { start, end } = curve else {
                    return Err(AcisWriteRefusal::NonLineCurve { face_id: face.id });
                };
                let (start, end) = (bake_point(*start), bake_point(*end));
                if !finite(start) || !finite(end) {
                    return Err(invalid(format!(
                        "face {} has a boundary point that is not finite",
                        face.id
                    )));
                }
                for point in [start, end] {
                    min.x = min.x.min(point.x);
                    min.y = min.y.min(point.y);
                    min.z = min.z.min(point.z);
                    max.x = max.x.max(point.x);
                    max.y = max.y.max(point.y);
                    max.z = max.z.max(point.z);
                }
            }
        }
    }
    let diagonal = length(Point3 {
        x: max.x - min.x,
        y: max.y - min.y,
        z: max.z - min.z,
    });
    if !diagonal.is_finite() || diagonal <= 0.0 {
        return Err(invalid(
            "the body's boundary points span no distance; nothing can be written".to_string(),
        ));
    }
    let tolerance = 1e-9 * diagonal;

    // Pass 2: weld points and geometric edges, and record each coedge use.
    let mut welder = PointWelder::new(tolerance);
    let mut edges: Vec<EdgeRecord> = Vec::new();
    let mut edge_index: HashMap<(usize, usize), usize> = HashMap::new();
    // Per geometric edge, the global coedge ordinals that use it.
    let mut edge_uses: Vec<Vec<usize>> = Vec::new();
    // Per coedge ordinal, its geometric edge and whether it runs along the
    // canonical edge direction.
    let mut coedge_edge: Vec<usize> = Vec::new();
    let mut coedge_forward: Vec<bool> = Vec::new();
    let mut faces: Vec<BuiltFace> = Vec::new();

    for face in &shell.faces {
        let BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        } = &face.surface
        else {
            unreachable!("pass 1 refused every non-planar face");
        };
        let surface = SurfaceRecord {
            origin: bake_point(*origin),
            // Baked and re-normalised: the printed frame is an orthonormal pair
            // even when the source vectors were only approximately unit length.
            normal: unit(bake_direction(*normal)),
            u_dir: unit(bake_direction(*u_dir)),
        };
        let mut loops = Vec::with_capacity(face.loops.len());
        let mut signed_areas: Vec<f64> = Vec::with_capacity(face.loops.len());
        for loop_ in &face.loops {
            let first_use = coedge_edge.len();
            let mut edges_of_loop: Vec<(usize, bool)> = Vec::with_capacity(loop_.edges.len());
            let mut ring: Vec<Point3> = Vec::with_capacity(loop_.edges.len());
            for curve in &loop_.edges {
                let BrepCurve::Line { start, end } = curve else {
                    unreachable!("pass 1 refused every non-line curve");
                };
                let start = bake_point(*start);
                let end = bake_point(*end);
                let Some(start_id) = welder.weld(start) else {
                    return Err(invalid(
                        "a boundary point is outside the representable range".to_string(),
                    ));
                };
                let Some(end_id) = welder.weld(end) else {
                    return Err(invalid(
                        "a boundary point is outside the representable range".to_string(),
                    ));
                };
                if start_id == end_id {
                    return Err(invalid(format!(
                        "face {} has a boundary segment shorter than the welding tolerance \
                         ({tolerance:.3e}); it cannot become an edge",
                        face.id
                    )));
                }
                // Canonical direction: the first face that uses the edge decides
                // it, and the other face traverses it backwards (Reversed).
                let key = if start_id < end_id {
                    (start_id, end_id)
                } else {
                    (end_id, start_id)
                };
                let edge_id = *edge_index.entry(key).or_insert_with(|| {
                    let id = edges.len();
                    edges.push(EdgeRecord {
                        start: key.0,
                        end: key.1,
                    });
                    edge_uses.push(Vec::new());
                    id
                });
                let forward = start_id == key.0 && end_id == key.1;
                let ordinal = coedge_edge.len();
                if edges_of_loop
                    .iter()
                    .any(|(other, _)| coedge_edge.get(*other).copied() == Some(edge_id))
                {
                    return Err(invalid(format!(
                        "face {} traverses one geometric edge twice in the same loop; a \
                         zero-width spike is not a writable boundary",
                        face.id
                    )));
                }
                coedge_edge.push(edge_id);
                coedge_forward.push(forward);
                edge_uses[edge_id].push(ordinal);
                edges_of_loop.push((ordinal, forward));
                ring.push(start);
            }
            signed_areas.push(loop_signed_area(face, &ring, surface.normal)?);
            loops.push(BuiltLoop {
                record: SatPointer::NULL,
                next: SatPointer::NULL,
                first_use,
                coedges: edges_of_loop,
            });
        }
        check_face_orientation(face, &signed_areas)?;
        faces.push(BuiltFace {
            surface,
            reversed: face.reversed,
            first_loop: SatPointer::NULL,
            loops,
        });
    }

    for (edge_id, uses) in edge_uses.iter().enumerate() {
        if uses.len() != 2 {
            return Err(invalid(format!(
                "the edge between welded points ({}, {}, {}) and ({}, {}, {}) is used by {} \
                 coedge(s); only a closed two-manifold shell (exactly two uses per edge) can be \
                 written",
                welder.points[edges[edge_id].start].x,
                welder.points[edges[edge_id].start].y,
                welder.points[edges[edge_id].start].z,
                welder.points[edges[edge_id].end].x,
                welder.points[edges[edge_id].end].y,
                welder.points[edges[edge_id].end].z,
                uses.len()
            )));
        }
        if coedge_forward[uses[0]] == coedge_forward[uses[1]] {
            return Err(invalid(format!(
                "the two faces sharing the edge between welded points ({}, {}, {}) and \
                 ({}, {}, {}) traverse it in the same direction; the shell is not consistently \
                 oriented",
                welder.points[edges[edge_id].start].x,
                welder.points[edges[edge_id].start].y,
                welder.points[edges[edge_id].start].z,
                welder.points[edges[edge_id].end].x,
                welder.points[edges[edge_id].end].y,
                welder.points[edges[edge_id].end].z
            )));
        }
    }

    // Record indices are position-indexed: create the records group by group so
    // every forward pointer (coedge → loop, loop → face, face → shell) is known.
    //
    // The document starts from the requested SAT version instead of
    // `SatDocument::new_body()`'s fixed 7.0 header; the body record layout is the
    // same one (body at index 0, lump pointing back at it), which is why the
    // index arithmetic below is unchanged. The ACIS version never changes the
    // record set, only the header and the SAB/ASM encoding derived from it.
    let mut doc = SatDocument::with_header(SatHeader::with_version(version.sat_version()));
    doc.header.num_bodies = 1;
    let mut body = SatRecord::new(0, "body");
    body.attribute = SatPointer::NULL;
    body.tokens.push(SatToken::Pointer(SatPointer::NULL)); // next_body
    body.tokens.push(SatToken::Pointer(SatPointer::NULL)); // lump
    body.tokens.push(SatToken::Pointer(SatPointer::NULL)); // wire
    body.tokens.push(SatToken::Pointer(SatPointer::NULL)); // transform
    doc.records.push(body);
    doc.header.num_records = doc.records.len();
    let points_start = doc.records.len() as i32;
    let vertices_start = points_start + welder.points.len() as i32;
    let curves_start = vertices_start + welder.points.len() as i32;
    let edges_start = curves_start + edges.len() as i32;
    let surfaces_start = edges_start + edges.len() as i32;
    let coedges_start = surfaces_start + faces.len() as i32;
    let loops_start = coedges_start + coedge_edge.len() as i32;
    let loops_total: usize = faces.iter().map(|face| face.loops.len()).sum();
    let faces_start = loops_start + loops_total as i32;
    let shell_index = faces_start + faces.len() as i32;
    let lump_index = shell_index + 1;

    for point in &welder.points {
        doc.add_point(point.x, point.y, point.z);
    }
    for index in 0..welder.points.len() {
        doc.add_vertex(
            SatPointer::NULL,
            SatPointer::new(points_start + index as i32),
        );
    }
    for edge in &edges {
        let start = welder.points[edge.start];
        let end = welder.points[edge.end];
        let direction = normalized(sub(end, start));
        doc.add_straight_curve(
            [start.x, start.y, start.z],
            [direction.x, direction.y, direction.z],
        );
    }
    for (index, edge) in edges.iter().enumerate() {
        let start = welder.points[edge.start];
        let end = welder.points[edge.end];
        doc.add_edge(
            SatPointer::new(vertices_start + edge.start as i32),
            0.0,
            SatPointer::new(vertices_start + edge.end as i32),
            length(sub(end, start)),
            SatPointer::NULL,
            SatPointer::new(curves_start + index as i32),
            Sense::Forward,
        );
    }
    for face in &faces {
        doc.add_plane_surface(
            [
                face.surface.origin.x,
                face.surface.origin.y,
                face.surface.origin.z,
            ],
            [
                face.surface.normal.x,
                face.surface.normal.y,
                face.surface.normal.z,
            ],
            [
                face.surface.u_dir.x,
                face.surface.u_dir.y,
                face.surface.u_dir.z,
            ],
        );
    }

    // Loop layout: assign every loop its record index and its next-loop pointer
    // from the known position, so no later lookup can silently fall back to a
    // wrong record. The loops of one face form their own chain, ending at NULL.
    let mut cursor = loops_start;
    for face in &mut faces {
        let count = face.loops.len();
        face.first_loop = SatPointer::new(cursor);
        for (position, loop_) in face.loops.iter_mut().enumerate() {
            loop_.record = SatPointer::new(cursor);
            loop_.next = if position + 1 < count {
                SatPointer::new(cursor + 1)
            } else {
                SatPointer::NULL
            };
            cursor += 1;
        }
    }

    // Coedges: the ring is the loop's own coedge run, and the partner is the
    // other (and only other) use of the same geometric edge — both validated
    // above, so this is a direct lookup with no fallback.
    for face in &faces {
        for loop_ in &face.loops {
            let count = loop_.coedges.len();
            for (position, (ordinal, forward)) in loop_.coedges.iter().enumerate() {
                let next = if position + 1 < count {
                    *ordinal + 1
                } else {
                    loop_.first_use
                };
                let prev = if position == 0 {
                    loop_.first_use + count - 1
                } else {
                    *ordinal - 1
                };
                let uses = &edge_uses[coedge_edge[*ordinal]];
                let partner = if uses[0] == *ordinal {
                    uses[1]
                } else {
                    uses[0]
                };
                doc.add_coedge(
                    SatPointer::new(coedges_start + next as i32),
                    SatPointer::new(coedges_start + prev as i32),
                    SatPointer::new(coedges_start + partner as i32),
                    SatPointer::new(edges_start + coedge_edge[*ordinal] as i32),
                    if *forward {
                        Sense::Forward
                    } else {
                        Sense::Reversed
                    },
                    loop_.record,
                );
            }
        }
    }
    for (face_index, face) in faces.iter().enumerate() {
        let owner = SatPointer::new(faces_start + face_index as i32);
        for loop_ in &face.loops {
            doc.add_loop(
                loop_.next,
                SatPointer::new(coedges_start + loop_.first_use as i32),
                owner,
            );
        }
    }
    for (face_index, face) in faces.iter().enumerate() {
        let next_face = if face_index + 1 < faces.len() {
            SatPointer::new(faces_start + face_index as i32 + 1)
        } else {
            SatPointer::NULL
        };
        doc.add_face(
            next_face,
            face.first_loop,
            SatPointer::new(shell_index),
            SatPointer::new(surfaces_start + face_index as i32),
            if face.reversed {
                Sense::Reversed
            } else {
                Sense::Forward
            },
            Sidedness::Single,
        );
    }
    doc.add_shell(SatPointer::new(faces_start), SatPointer::new(lump_index));
    doc.add_lump(SatPointer::new(shell_index), SatPointer::new(0));
    if let Some(body) = doc.record_mut(0) {
        body.tokens[1] = acadrust::entities::acis::SatToken::Pointer(SatPointer::new(lump_index));
    }
    doc.complete_brep_links();

    let errors = doc.validate();
    if !errors.is_empty() {
        return Err(invalid(format!(
            "the built SAT document failed its own pointer validation ({} error(s))",
            errors.len()
        )));
    }
    Ok(doc)
}
