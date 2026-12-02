#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn stamp() -> TaskStamp {
    TaskStamp::new(DocumentId(1), 1)
}
pub(crate) fn request(exchange: SolidExchange) -> TessellationRequest {
    TessellationRequest {
        geometry: GeometryHandle::Resolved(ObjectId(7)),
        exchange,
        tolerance: TessellationTolerance::default(),
        budget: TessellationBudget::default(),
        stamp: stamp(),
    }
}
pub(crate) fn no_cancel() -> bool {
    false
}
#[test]
pub(crate) fn non_empty_sat_is_unsupported_not_empty_success() {
    // A non-empty ACIS payload must report `Unsupported`, never `Ok(empty)`.
    let req = request(SolidExchange::Sat(b"ACIS ...".to_vec()));
    let result = NoKernelTessellator.tessellate(&req, &no_cancel).unwrap();
    match &result.outcome {
        TessellationOutcome::Unsupported { reason } => {
            assert_eq!(reason.code, codes::KERNEL_NO_ACIS_KERNEL);
            assert_eq!(reason.exchange, ExchangeKind::Sat);
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
    assert!(result.outcome.mesh().is_none());
    assert!(!result.is_usable());
}
#[test]
pub(crate) fn empty_payload_is_failed_not_success() {
    let req = request(SolidExchange::Sab(Vec::new()));
    let result = NoKernelTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Failed { diagnostics } = result.outcome else {
        panic!("expected Failed for an empty payload");
    };
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, codes::KERNEL_EMPTY_GEOMETRY);
}
#[test]
pub(crate) fn missing_handle_is_reported() {
    let mut req = request(SolidExchange::Sat(b"data".to_vec()));
    req.geometry = GeometryHandle::Missing {
        key: "acis:42".into(),
    };
    let result = NoKernelTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Failed { diagnostics } = result.outcome else {
        panic!("expected Failed for an unresolved handle");
    };
    assert_eq!(diagnostics[0].code, codes::KERNEL_MISSING_HANDLE);
}
#[test]
pub(crate) fn unknown_exchange_is_unsupported_exchange() {
    let req = request(SolidExchange::Unsupported {
        type_key: "vendor.cfd".into(),
        data: vec![1, 2, 3],
    });
    let result = NoKernelTessellator.tessellate(&req, &no_cancel).unwrap();
    let TessellationOutcome::Unsupported { reason } = result.outcome else {
        panic!("expected Unsupported");
    };
    assert_eq!(reason.code, codes::KERNEL_UNSUPPORTED_EXCHANGE);
}
#[test]
pub(crate) fn bad_tolerance_is_rejected() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut req = request(SolidExchange::Sat(b"data".to_vec()));
        req.tolerance.linear_deflection = bad;
        let err = NoKernelTessellator
            .tessellate(&req, &no_cancel)
            .expect_err("bad tolerance must be rejected");
        match err {
            CadError::InvalidInput(message) => {
                assert!(message.contains(codes::KERNEL_INVALID_TOLERANCE));
            }
            other => panic!("expected InvalidInput, got {other:?}"),
        }
    }
}
#[test]
pub(crate) fn zero_budget_is_rejected() {
    let mut req = request(SolidExchange::Sat(b"data".to_vec()));
    req.budget.max_faces = 0;
    let err = NoKernelTessellator
        .tessellate(&req, &no_cancel)
        .expect_err("zero budget must be rejected");
    match err {
        CadError::InvalidInput(message) => {
            assert!(message.contains(codes::KERNEL_INVALID_BUDGET));
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}
#[test]
pub(crate) fn cancellation_wins_before_validation() {
    let mut req = request(SolidExchange::Sat(b"data".to_vec()));
    req.tolerance.linear_deflection = f64::NAN;
    let err = NoKernelTessellator
        .tessellate(&req, &|| true)
        .expect_err("cancelled request must error");
    assert_eq!(err, CadError::Cancelled);
}
#[test]
pub(crate) fn budget_exceeded_is_reported_with_stable_code() {
    let mesh = TessellationMesh {
        mesh: Mesh {
            vertices: vec![
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
            ],
            triangles: vec![[0, 1, 2]],
            normals: vec![],
            face_sources: vec![None],
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        },
        edges: vec![vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        ]],
        precision: Precision::Approximate {
            error_bound: Some(0.01),
        },
    };
    // `validate()` rejects zero, but `check` is the post-hoc enforcement a
    // real kernel uses; exercise it directly with a tiny non-zero cap.
    let budget = TessellationBudget {
        max_faces: 1,
        max_vertices: 1,
        max_edges: 1,
    };
    let diagnostic = budget
        .check(&mesh)
        .expect_err("1 face / 3 vertices must exceed a 1/1/1 budget");
    assert_eq!(diagnostic.code, codes::KERNEL_BUDGET_EXCEEDED);

    let generous = TessellationBudget::default();
    assert!(generous.check(&mesh).is_ok());
}
#[test]
pub(crate) fn degradation_reports_stable_codes() {
    let degradation = TessellationDegradation {
        missing_faces: vec![FaceRef {
            id: 3,
            reason: "self-intersecting loop".into(),
        }],
        open_edges: vec![EdgeRef {
            id: 9,
            reason: "vertices not shared".into(),
        }],
        dropped_shells: vec![ShellRef {
            id: 1,
            reason: "contained a missing face".into(),
        }],
    };
    assert!(!degradation.is_empty());
    let codes: Vec<String> = degradation
        .diagnostics()
        .into_iter()
        .map(|d| d.code)
        .collect();
    assert!(codes.contains(&codes::KERNEL_MISSING_FACE.to_string()));
    assert!(codes.contains(&codes::KERNEL_OPEN_EDGE.to_string()));
    assert!(codes.contains(&codes::KERNEL_DROPPED_SHELL.to_string()));
    assert_eq!(codes.len(), 3);
}
#[test]
pub(crate) fn partial_outcome_exposes_mesh_and_degradation() {
    let outcome = TessellationOutcome::Partial {
        geometry: TessellationMesh {
            mesh: Mesh::default(),
            edges: vec![],
            precision: Precision::Approximate { error_bound: None },
        },
        degradation: TessellationDegradation {
            missing_faces: vec![FaceRef {
                id: 0,
                reason: "unsupported surface".into(),
            }],
            ..TessellationDegradation::default()
        },
        diagnostics: vec![],
    };
    assert!(outcome.mesh().is_some());
    assert!(outcome.degradation().unwrap().missing_faces.len() == 1);
    assert!(!outcome.is_success());
}
#[test]
pub(crate) fn entry_point_routes_through_the_seam() {
    let req = request(SolidExchange::Sat(b"ACIS".to_vec()));
    let result = tessellate_solid(&NoKernelTessellator, &req, &no_cancel).unwrap();
    assert_eq!(result.stamp, req.stamp);
    assert!(matches!(
        result.outcome,
        TessellationOutcome::Unsupported { .. }
    ));
}
#[test]
pub(crate) fn default_registration_claims_no_capability() {
    let registration = NoKernelTessellator.registration();
    assert_eq!(registration.type_key, "yacr.kernel.unsupported");
    assert!(registration.capabilities.is_empty());
}

// ---- Neutral B-rep tessellation (real mesh subset) ----
pub(crate) fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn line_loop(pts: &[[f64; 3]]) -> BrepLoop {
    BrepLoop {
        edges: (0..pts.len())
            .map(|i| {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                BrepCurve::Line {
                    start: pt(a[0], a[1], a[2]),
                    end: pt(b[0], b[1], b[2]),
                }
            })
            .collect(),
    }
}
pub(crate) fn plane_face(
    id: u32,
    origin: [f64; 3],
    normal: [f64; 3],
    loop_pts: &[[f64; 3]],
) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: pt(origin[0], origin[1], origin[2]),
            normal: pt(normal[0], normal[1], normal[2]),
            u_dir: pt(1.0, 0.0, 0.0),
        },
        reversed: false,
        loops: vec![line_loop(loop_pts)],
        tolerance: None,
        domain: None,
    }
}
pub(crate) fn cube_brep(size: f64) -> BrepData {
    let s = size;
    let faces = vec![
        plane_face(
            0,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, -1.0],
            &[[0.0, 0.0, 0.0], [0.0, s, 0.0], [s, s, 0.0], [s, 0.0, 0.0]],
        ),
        plane_face(
            1,
            [0.0, 0.0, s],
            [0.0, 0.0, 1.0],
            &[[0.0, 0.0, s], [s, 0.0, s], [s, s, s], [0.0, s, s]],
        ),
        plane_face(
            2,
            [0.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            &[[0.0, 0.0, 0.0], [0.0, 0.0, s], [0.0, s, s], [0.0, s, 0.0]],
        ),
        plane_face(
            3,
            [s, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            &[[s, 0.0, 0.0], [s, s, 0.0], [s, s, s], [s, 0.0, s]],
        ),
        plane_face(
            4,
            [0.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            &[[0.0, 0.0, 0.0], [s, 0.0, 0.0], [s, 0.0, s], [0.0, 0.0, s]],
        ),
        plane_face(
            5,
            [0.0, s, 0.0],
            [0.0, 1.0, 0.0],
            &[[0.0, s, 0.0], [0.0, s, s], [s, s, s], [s, s, 0.0]],
        ),
    ];
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}
pub(crate) fn brep_request(brep: BrepData) -> TessellationRequest {
    request(SolidExchange::Brep(brep))
}
#[test]
pub(crate) fn brep_cube_is_a_closed_success() {
    let req = brep_request(cube_brep(1.0));
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let mesh = result.outcome.mesh().expect("cube must produce a mesh");
    assert_eq!(mesh.triangle_count(), 12, "cube face count / triangles");
    assert_eq!(mesh.precision, Precision::Analytic);
    let area = brep::mesh_area(&mesh.mesh);
    assert!((area - 6.0).abs() < 1e-9, "cube area {area}");
    assert!(matches!(
        result.outcome,
        TessellationOutcome::Success { .. }
    ));
}
/// Every facet must be wound **outward**, under the renderer's convention that a
/// world-CCW triangle is front-facing (`cad-render-wgpu`: `front_face = Ccw`,
/// back faces culled).
///
/// This is the pin the "solid renders as a wireframe" regression was missing: a
/// closed solid's `+Z` face is the one a top-down orthographic view sees, so its
/// geometric normal (the facet winding, `(b - a) × (c - a)`) must be `+Z` and
/// agree with the per-vertex normal the mesh carries.
#[test]
pub(crate) fn brep_cube_facets_wind_outward_with_matching_normals() {
    let req = brep_request(cube_brep(1.0));
    let result = BrepTessellator.tessellate(&req, &no_cancel).unwrap();
    let mesh = result.outcome.mesh().expect("cube must produce a mesh");

    let top: Vec<&[u32; 3]> = mesh
        .mesh
        .triangles
        .iter()
        .filter(|tri| {
            tri.iter()
                .all(|i| (mesh.mesh.vertices[*i as usize].z - 1.0).abs() < 1e-12)
        })
        .collect();
    assert_eq!(top.len(), 2, "the +Z face is two triangles");

    for tri in &top {
        let a = mesh.mesh.vertices[tri[0] as usize];
        let b = mesh.mesh.vertices[tri[1] as usize];
        let c = mesh.mesh.vertices[tri[2] as usize];
        let geometric = brep::cross(brep::sub(b, a), brep::sub(c, a));
        assert!(
            geometric.z > 0.0,
            "the +Z face must wind CCW seen from +Z, got {geometric:?}"
        );
        for index in tri.iter() {
            let normal = mesh.mesh.normals[*index as usize];
            assert!(
                (normal.z - 1.0).abs() < 1e-12,
                "the +Z face's vertex normal must be outward (+Z), got {normal:?}"
            );
            assert!(
                brep::dot(geometric, normal) > 0.0,
                "the facet winding must agree with its vertex normal"
            );
        }
    }

    // Every facet of the closed solid agrees with its own normal, and the whole
    // mesh has a positive signed volume: consistent outward orientation.
    for tri in &mesh.mesh.triangles {
        let a = mesh.mesh.vertices[tri[0] as usize];
        let b = mesh.mesh.vertices[tri[1] as usize];
        let c = mesh.mesh.vertices[tri[2] as usize];
        let geometric = brep::cross(brep::sub(b, a), brep::sub(c, a));
        let normal = mesh.mesh.normals[tri[0] as usize];
        assert!(
            brep::dot(geometric, normal) > 0.0,
            "facet {tri:?} is wound against its own normal"
        );
    }
    let volume: f64 = mesh
        .mesh
        .triangles
        .iter()
        .map(|tri| {
            let a = mesh.mesh.vertices[tri[0] as usize];
            let b = mesh.mesh.vertices[tri[1] as usize];
            let c = mesh.mesh.vertices[tri[2] as usize];
            brep::dot(a, brep::cross(b, c))
        })
        .sum::<f64>()
        / 6.0;
    assert!(
        (volume - 1.0).abs() < 1e-9,
        "an outward-wound closed cube has signed volume +1, got {volume}"
    );
}
