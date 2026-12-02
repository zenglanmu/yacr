#![allow(unused_imports, unused_macros)]
use super::*;

/// Lift a parsed SAT/SAB document into the neutral exchange type.
///
/// Faces are grouped by their owning shell pointer so a shell that produced no
/// facets can be reported as dropped. Surfaces and curves outside the
/// documented subset are marked unsupported rather than approximated.
///
/// # Tolerances
///
/// The SAT **record set** this reader walks (`body`/`lump`/`shell`/`face`/`loop`/
/// `coedge`/`edge`/`vertex`/`curve`) carries no per-body, per-face, per-edge or
/// per-vertex geometry tolerance, so every one of them stays `None` —
/// "unspecified", never a fabricated number. The three numbers in the SAT header
/// are document-level modeler settings, not this body's tolerance (acadrust's own
/// writer emits a spatial resolution of `10`, which as a 10 mm intersection
/// tolerance would loosen every later kernel call), so they are not used either.
pub fn sat_to_brep(document: &SatDocument) -> BrepData {
    let mut shells: Vec<BrepShell> = Vec::new();
    let mut order: Vec<i32> = Vec::new();
    for record in &document.records {
        if record.entity_type != "face" {
            continue;
        }
        let Some(face) = SatFace::from_record(record) else {
            continue;
        };
        let shell_ptr = face.shell().0;
        let surface = face_surface(document, &face);
        let reversed = face.sense() == Sense::Reversed;
        let loops = face_loops(document, &face);
        let brep_face = BrepFace {
            id: record.index as u32,
            surface,
            reversed,
            loops,
            // No per-face tolerance in the SAT record set: unspecified.
            tolerance: None,
            domain: None,
        };
        if let Some(pos) = order.iter().position(|&p| p == shell_ptr) {
            shells[pos].faces.push(brep_face);
        } else {
            order.push(shell_ptr);
            let id = if shell_ptr >= 0 {
                shell_ptr as u32
            } else {
                shells.len() as u32
            };
            shells.push(BrepShell {
                id,
                faces: vec![brep_face],
            });
        }
    }

    let placement = if document
        .records
        .iter()
        .any(|r| r.entity_type == "transform")
    {
        let (matrix, translation, scale) = document.placement();
        Some(BrepPlacement {
            matrix,
            translation: Point3 {
                x: translation[0],
                y: translation[1],
                z: translation[2],
            },
            scale,
        })
    } else {
        None
    };

    BrepData {
        shells,
        placement,
        // See the function docs: the record set states no body tolerance.
        tolerance: None,
        kernel_record: None,
    }
}
/// Build the kernel-facing exchange for a solid/surface entity.
///
/// Returns `None` for entity types that carry no ACIS body. A parsed payload
/// becomes [`SolidExchange::Brep`]; a payload acadrust cannot parse stays the
/// raw `Sat`/`Sab` bytes so the kernel refuses it honestly.
pub fn solid_exchange_from_entity(entity: &EntityType) -> Option<SolidExchange> {
    let acis = match entity {
        EntityType::Solid3D(s) => &s.acis_data,
        EntityType::Region(r) => &r.acis_data,
        EntityType::Body(b) => &b.acis_data,
        EntityType::Surface(s) => &s.acis_data,
        _ => return None,
    };
    Some(acis_exchange(acis))
}
/// Convert one entity's ACIS data without needing the entity wrapper.
pub fn acis_exchange(acis: &AcisData) -> SolidExchange {
    match acis.parse() {
        Some(document) => SolidExchange::Brep(sat_to_brep(&document)),
        None if acis.is_binary => SolidExchange::Sab(acis.sab_data.clone()),
        None => SolidExchange::Sat(acis.sat_data.as_bytes().to_vec()),
    }
}
/// The raw SAT/SAB bytes and a format tag (`1` = SAT text, `2` = SAB binary),
/// for retaining provenance in an opaque payload.
pub fn acis_raw_payload(acis: &AcisData) -> (u32, Vec<u8>) {
    if acis.is_binary {
        (2, acis.sab_data.clone())
    } else {
        (1, acis.sat_data.as_bytes().to_vec())
    }
}
/// Decode binary SAB bytes directly, for callers that hold raw bytes.
pub fn sab_to_brep(bytes: &[u8]) -> Option<BrepData> {
    SabReader::read(bytes)
        .ok()
        .map(|document| sat_to_brep(&document))
}

// The shape-relative tessellation policy lives in `cad-kernel-adapter` (shared
// with command-time body creation); this path stays the importer's entry point.
/// The import-time tessellation tolerance (the shared shape-relative rule).
pub fn acis_tolerance(brep: &BrepData) -> (TessellationTolerance, f64) {
    cad_kernel_adapter::shape_relative_tolerance(brep)
}
pub(crate) fn face_surface(document: &SatDocument, face: &SatFace<'_>) -> BrepSurface {
    let Some(record) = document.resolve(face.surface()) else {
        return BrepSurface::Unsupported {
            type_key: "missing-surface".into(),
        };
    };
    match record.entity_type.as_str() {
        "plane-surface" => match SatPlaneSurface::from_record(record) {
            Some(plane) => BrepSurface::Plane {
                origin: tuple(plane.root_point()),
                normal: tuple(plane.normal()),
                u_dir: tuple(plane.u_direction()),
            },
            None => unsupported(record),
        },
        "cone-surface" => match SatConeSurface::from_record(record) {
            // A cone with sin(half-angle) == 0 is a cylinder; its side face is
            // bounded by two full circles, which this build can tessellate.
            Some(cone) if cone.sin_half_angle().abs() < 1e-9 => BrepSurface::Cylinder {
                origin: tuple(cone.center()),
                axis: tuple(cone.axis()),
                ref_dir: tuple(cone.major_axis()),
                radius: cone.radius(),
            },
            // A genuine cone (or truncated cone): the lateral face is carried by
            // the half-angle and the reference cross-section radius.
            Some(cone) => BrepSurface::Cone {
                origin: tuple(cone.center()),
                axis: tuple(cone.axis()),
                ref_dir: tuple(cone.major_axis()),
                radius: cone.radius(),
                sin_half_angle: cone.sin_half_angle(),
                cos_half_angle: cone.cos_half_angle(),
            },
            None => unsupported(record),
        },
        "sphere-surface" => match SatSphereSurface::from_record(record) {
            Some(sphere) => BrepSurface::Sphere {
                center: tuple(sphere.center()),
                radius: sphere.radius(),
                u_dir: tuple(sphere.u_direction()),
                pole: tuple(sphere.pole()),
            },
            None => unsupported(record),
        },
        "torus-surface" => match SatTorusSurface::from_record(record) {
            Some(torus) => BrepSurface::Torus {
                center: tuple(torus.center()),
                normal: tuple(torus.normal()),
                major_radius: torus.major_radius(),
                minor_radius: torus.minor_radius(),
                u_dir: tuple(torus.u_direction()),
            },
            None => unsupported(record),
        },
        other => BrepSurface::Unsupported {
            type_key: other.to_string(),
        },
    }
}
pub(crate) fn unsupported(record: &acadrust::entities::acis::SatRecord) -> BrepSurface {
    BrepSurface::Unsupported {
        type_key: record.entity_type.clone(),
    }
}
pub(crate) fn face_loops(document: &SatDocument, face: &SatFace<'_>) -> Vec<BrepLoop> {
    let mut out = Vec::new();
    let max = document.records.len() + 1;
    let mut ptr = face.first_loop();
    let mut guard = 0;
    while let Some(record) = document.resolve(ptr) {
        guard += 1;
        if guard > max {
            break;
        }
        let Some(loop_) = SatLoop::from_record(record) else {
            break;
        };
        if let Some(brep_loop) = build_loop(document, &loop_) {
            out.push(brep_loop);
        }
        let next = loop_.next_loop();
        if next.is_null() || next.0 == ptr.0 {
            break;
        }
        ptr = next;
    }
    out
}
pub(crate) fn build_loop(document: &SatDocument, loop_: &SatLoop<'_>) -> Option<BrepLoop> {
    let first = loop_.first_coedge();
    if first.is_null() {
        return None;
    }
    let max = document.records.len() + 1;
    let mut edges = Vec::new();
    let mut ptr = first;
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > max {
            break;
        }
        let record = document.resolve(ptr)?;
        let coedge = SatCoedge::from_record(record)?;
        edges.push(coedge_curve(document, &coedge));
        let next = coedge.next();
        if next.is_null() || next.0 == first.0 {
            break;
        }
        ptr = next;
    }
    if edges.is_empty() {
        None
    } else {
        Some(BrepLoop { edges })
    }
}
pub(crate) fn coedge_curve(document: &SatDocument, coedge: &SatCoedge<'_>) -> BrepCurve {
    let Some(edge_record) = document.resolve(coedge.edge()) else {
        return BrepCurve::Unsupported {
            type_key: "missing-edge".into(),
        };
    };
    let Some(edge) = SatEdge::from_record(edge_record) else {
        return BrepCurve::Unsupported {
            type_key: edge_record.entity_type.clone(),
        };
    };
    let forward = coedge.sense() == Sense::Forward;
    let (start_ptr, end_ptr) = if forward {
        (edge.start_vertex(), edge.end_vertex())
    } else {
        (edge.end_vertex(), edge.start_vertex())
    };
    let start = vertex_point(document, start_ptr);
    let end = vertex_point(document, end_ptr);

    let Some(curve_record) = document.resolve(edge.curve()) else {
        // No underlying curve: a degenerate/singular edge (for example a cone
        // apex). It cannot be evaluated as part of a closed subset.
        return BrepCurve::Unsupported {
            type_key: "edge-without-curve".into(),
        };
    };
    match curve_record.entity_type.as_str() {
        "straight-curve" => match (start, end) {
            (Some(start), Some(end)) => BrepCurve::Line { start, end },
            _ => BrepCurve::Unsupported {
                type_key: "missing-vertex".into(),
            },
        },
        "ellipse-curve" => {
            let Some(ellipse) = SatEllipseCurve::from_record(curve_record) else {
                return BrepCurve::Unsupported {
                    type_key: "ellipse-curve".into(),
                };
            };
            // Only a circle is mapped: a non-unit ratio is a genuine ellipse, a
            // curve this build cannot evaluate.
            if (ellipse.ratio() - 1.0).abs() > 1e-9 {
                return BrepCurve::Unsupported {
                    type_key: "ellipse-arc".into(),
                };
            }
            let major = tuple(ellipse.major_axis());
            let radius = (major.x * major.x + major.y * major.y + major.z * major.z).sqrt();
            if !radius.is_finite() || radius <= 0.0 {
                return BrepCurve::Unsupported {
                    type_key: "zero-radius-circle".into(),
                };
            }
            let center = tuple(ellipse.center());
            let normal = tuple(ellipse.normal());
            let u_dir = normalize(major);
            // A full circle is an edge whose start and end vertex coincide.
            let closed = !edge.start_vertex().is_null() && edge.start_vertex() == edge.end_vertex();
            if closed {
                return BrepCurve::Circle {
                    center,
                    normal,
                    u_dir,
                    radius,
                };
            }
            arc_curve(&edge, center, normal, u_dir, radius, start, end)
        }
        other => BrepCurve::Unsupported {
            type_key: other.to_string(),
        },
    }
}
