//! `SLICE` `Object` / `Surface` cutting planes (Round 61).
//!
//! The plane resolver reads a picked planar 2D object / planar B-rep face from
//! the live document, the canonicaliser turns `(origin, normal)` into the same
//! three plane points the Round 58 command consumes, and the command path is
//! the existing half-space split. These contracts run over the fake modeler, so
//! the command/undo/refusal behaviour is pinned independently of a kernel; the
//! real `solidcore` face-plane split is exercised elsewhere.

#![allow(unused_imports, unused_macros)]
use super::interfere_slice::{slice, solid_count, stored_entity, with_slice_modeler, SliceAnswer};
use super::interference::{app_with, exact_body, select};
use super::*;
use cad_domain::{
    BodyExact, BodyKind, BrepPlacement, BrepSurface, DocumentId, EntityId, InstancePath, LayerId,
    ObjectId, Point3, Revision, SelectionRef, SemanticGeometry, SubElementId,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

/// A whole-entity ref in the fixture document.
fn whole(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

/// A face sub-element ref in the fixture document.
fn face(id: u128, key: &str) -> SelectionRef {
    let mut reference = whole(id);
    reference.sub_element = Some(SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    });
    reference
}

fn circle_geometry(center: Point3, normal: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal,
        radius,
    }
}

fn polyline_geometry(points: Vec<Point3>, closed: bool) -> SemanticGeometry {
    let bulges = vec![0.0; points.len()];
    SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width: 0.0,
    }
}

fn drawing_of(app: &Application) -> std::sync::Arc<cad_db::DrawingDatabase> {
    app.workspace.documents[&DocumentId(1)].drawing.clone()
}

// ---- Surface ---------------------------------------------------------------

#[test]
fn slice_surface_top_face_splits_the_box_with_attributes_and_undo_redo() {
    let (mut app, mut session) =
        app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10]);
    let drawing = drawing_of(&app);
    // The exact unit box's face 0/1 is its +Z top face: origin (0, 0, 1), +Z.
    let (origin, normal) = crate::slice_plane_pick_frame(
        &drawing,
        DocumentId(1),
        crate::SlicePlane::Surface,
        &face(10, "brep:face:0/1"),
    )
    .expect("the box top face resolves");
    assert!(close(origin, p(0.0, 0.0, 1.0)), "{origin:?}");
    assert!(close(normal, p(0.0, 0.0, 1.0)), "{normal:?}");
    let points = crate::slice_plane_pick_points(crate::SlicePlane::Surface, origin, normal)
        .expect("the resolved plane canonicalises");
    let xy = crate::slice_plane_points(crate::SlicePlane::Xy, &[origin], None).expect("xy");
    assert_eq!(
        points, xy,
        "the +Z face canonical plane equals the XY option"
    );

    let outcome = slice(&mut app, &mut session, points.to_vec()).expect("SLICE surface");
    assert_eq!(outcome.objects.len(), 2, "two halves");
    assert!(outcome.changes.is_some());
    assert_eq!(
        solid_count(&app),
        2,
        "the source is replaced by both halves"
    );
    assert!(
        stored_entity(&app, ObjectId(10)).is_none(),
        "source removed"
    );
    for id in &outcome.objects {
        let row = stored_entity(&app, *id).expect("half exists");
        assert_eq!(row.object.type_key, "AcDb3dSolid");
        assert_eq!(row.layer, LayerId(0), "the source layer is preserved");
        assert!(matches!(
            row.geometry,
            SemanticGeometry::Body3d(ref body) if body.kind == BodyKind::Solid
        ));
    }
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "slice.applied")
            .count(),
        2
    );
    assert!(app.can_undo(&DocumentId(1)));

    super::execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(solid_count(&app), 1, "one undo restores the source only");
    assert!(stored_entity(&app, ObjectId(10)).is_some());
    for id in &outcome.objects {
        assert!(stored_entity(&app, *id).is_none());
    }
    super::execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(solid_count(&app), 2, "redo re-splits");
    assert!(stored_entity(&app, ObjectId(10)).is_none());
}

#[test]
fn slice_surface_maps_the_face_plane_through_the_body_placement() {
    let mut placed = exact_body(42, p(5.0, 0.0, 0.0), p(6.0, 1.0, 1.0));
    if let SemanticGeometry::Body3d(body) = &mut placed.geometry {
        if let BodyExact::Exact(brep) = &mut body.exact {
            brep.placement = Some(BrepPlacement {
                matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                translation: p(5.0, 0.0, 0.0),
                scale: 1.0,
            });
        }
    }
    let (app, _session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        placed,
    ]);
    let drawing = drawing_of(&app);
    let (origin, normal) = crate::slice_plane_pick_frame(
        &drawing,
        DocumentId(1),
        crate::SlicePlane::Surface,
        &face(42, "brep:face:0/1"),
    )
    .expect("the placed top face resolves");
    assert!(
        close(origin, p(5.0, 0.0, 1.0)),
        "the placement moves the origin"
    );
    assert!(
        close(normal, p(0.0, 0.0, 1.0)),
        "the placement maps the normal"
    );
}

#[test]
fn slice_surface_rejects_non_planar_missing_and_non_face_picks_without_writing() {
    // Body 40: a valid box whose top face is replaced by a cylindrical surface.
    let mut curved = exact_body(40, p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0));
    if let SemanticGeometry::Body3d(body) = &mut curved.geometry {
        if let BodyExact::Exact(brep) = &mut body.exact {
            brep.shells[0].faces[1].surface = BrepSurface::Cylinder {
                origin: p(0.0, 0.0, 1.0),
                axis: p(0.0, 0.0, 1.0),
                ref_dir: p(1.0, 0.0, 0.0),
                radius: 0.5,
            };
        }
    }
    // Body 41: no exact B-Rep at all.
    let mut unavailable = exact_body(41, p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0));
    if let SemanticGeometry::Body3d(body) = &mut unavailable.geometry {
        body.exact = BodyExact::Unavailable {
            reason: "test body without exact geometry".into(),
        };
    }
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        curved,
        unavailable,
    ]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10]);
    let before = revision(&app);
    let drawing = drawing_of(&app);
    let cases: [(SelectionRef, &str); 8] = [
        (face(40, "brep:face:0/1"), "slice.surface_not_planar"),
        (face(41, "brep:face:0/1"), "slice.surface_no_exact"),
        (whole(10), "slice.surface_no_face"),
        (face(10, "mesh:face:0/0"), "slice.surface_not_face"),
        (face(10, "brep:face:bad"), "slice.surface_invalid_key"),
        (face(10, "brep:face:0/99"), "slice.surface_not_face"),
        (face(10, "brep:face:9/1"), "slice.surface_not_face"),
        (whole(999), "slice.pick_missing"),
    ];
    for (reference, code) in cases {
        let error = crate::slice_plane_pick_frame(
            &drawing,
            DocumentId(1),
            crate::SlicePlane::Surface,
            &reference,
        )
        .expect_err(code);
        assert!(error.to_string().contains(code), "{code}: {error}");
    }
    assert_eq!(revision(&app), before, "a refusal bumps no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(
        solid_count(&app),
        3,
        "no solid is created (the fixture has three solid bodies)"
    );
    assert!(stored_entity(&app, ObjectId(10)).is_some());
}

// ---- Object ----------------------------------------------------------------

#[test]
fn slice_object_circle_ellipse_and_polylines_split_like_xy_and_zaxis() {
    let geometries: [(&str, SemanticGeometry); 5] = [
        (
            "circle",
            circle_geometry(p(0.0, 0.0, 1.0), p(0.0, 0.0, 1.0), 2.0),
        ),
        (
            "ellipse",
            SemanticGeometry::Ellipse {
                center: p(0.0, 0.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                major_axis: p(1.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: std::f64::consts::TAU,
            },
        ),
        (
            "arc",
            SemanticGeometry::Arc {
                center: p(0.0, 0.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                radius: 2.0,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
        ),
        (
            "closed polyline",
            polyline_geometry(
                vec![
                    p(0.0, 0.0, 1.0),
                    p(2.0, 0.0, 1.0),
                    p(2.0, 2.0, 1.0),
                    p(0.0, 2.0, 1.0),
                ],
                true,
            ),
        ),
        (
            "open polyline",
            polyline_geometry(
                vec![p(0.0, 0.0, 1.0), p(2.0, 0.0, 1.0), p(2.0, 2.0, 1.0)],
                false,
            ),
        ),
    ];
    for (name, geometry) in geometries {
        let (mut app, mut session) = app_with(vec![
            exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
            ent(30, geometry, 30),
        ]);
        with_slice_modeler(&mut app, SliceAnswer::Split);
        select(&mut session, &[10]);
        let drawing = drawing_of(&app);
        let (origin, normal) = crate::slice_plane_pick_frame(
            &drawing,
            DocumentId(1),
            crate::SlicePlane::Object,
            &whole(30),
        )
        .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(close(origin, p(0.0, 0.0, 1.0)), "{name}: {origin:?}");
        assert!(close(normal, p(0.0, 0.0, 1.0)), "{name}: {normal:?}");
        let points = crate::slice_plane_pick_points(crate::SlicePlane::Object, origin, normal)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(
            points,
            crate::slice_plane_points(crate::SlicePlane::Xy, &[origin], None).unwrap(),
            "{name}: canonical plane equals XY"
        );
        assert_eq!(
            points,
            crate::slice_plane_points(crate::SlicePlane::ZAxis, &[origin, p(0.0, 0.0, 5.0)], None)
                .unwrap(),
            "{name}: canonical plane equals Zaxis"
        );

        let outcome = slice(&mut app, &mut session, points.to_vec())
            .unwrap_or_else(|error| panic!("{name}: SLICE: {error}"));
        assert_eq!(outcome.objects.len(), 2, "{name}: two halves");
        assert_eq!(solid_count(&app), 2, "{name}");
        assert!(stored_entity(&app, ObjectId(10)).is_none(), "{name}");
        for id in &outcome.objects {
            let row = stored_entity(&app, *id).expect("half exists");
            assert_eq!(row.object.type_key, "AcDb3dSolid", "{name}");
            assert_eq!(row.layer, LayerId(0), "{name}: layer preserved");
        }
        assert_eq!(
            outcome
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.code == "slice.applied")
                .count(),
            2,
            "{name}"
        );
        super::execute(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(solid_count(&app), 1, "{name}: one undo restores the source");
        assert!(stored_entity(&app, ObjectId(10)).is_some(), "{name}");
        for id in &outcome.objects {
            assert!(stored_entity(&app, *id).is_none(), "{name}");
        }
        super::execute(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo");
        assert_eq!(solid_count(&app), 2, "{name}: redo re-splits");
        assert!(stored_entity(&app, ObjectId(10)).is_none(), "{name}");
    }
}

#[test]
fn slice_object_rejects_line_collinear_non_coplanar_and_unsupported_picks_without_writing() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0)),
        ent(
            30,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(2.0, 0.0, 1.0),
            },
            30,
        ),
        ent(
            31,
            // Three collinear vertices: no plane.
            polyline_geometry(
                vec![p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(2.0, 0.0, 1.0)],
                false,
            ),
            31,
        ),
        ent(
            32,
            // A vertex leaves the plane through the first non-collinear triple.
            polyline_geometry(
                vec![
                    p(0.0, 0.0, 1.0),
                    p(1.0, 0.0, 1.0),
                    p(1.0, 1.0, 1.0),
                    p(0.0, 0.0, 2.0),
                ],
                true,
            ),
            32,
        ),
        ent(
            33,
            // Two vertices: less than three, so no plane.
            polyline_geometry(vec![p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0)], false),
            33,
        ),
        ent(34, SemanticGeometry::Point(p(0.0, 0.0, 1.0)), 34),
        ent(
            35,
            circle_geometry(p(0.0, 0.0, 1.0), p(0.0, 0.0, 0.0), 1.0),
            35,
        ),
        ent(
            36,
            circle_geometry(p(0.0, 0.0, 1.0), p(0.0, 0.0, 1.0), 0.0),
            36,
        ),
    ]);
    with_slice_modeler(&mut app, SliceAnswer::Split);
    select(&mut session, &[10]);
    let before = revision(&app);
    let drawing = drawing_of(&app);
    let block = SelectionRef {
        instance: InstancePath(vec![EntityId(1)]),
        ..whole(30)
    };
    let foreign = SelectionRef {
        document: DocumentId(2),
        ..whole(30)
    };
    let cases: [(SelectionRef, &str); 11] = [
        (whole(30), "slice.object_no_plane"),
        (whole(31), "slice.object_no_plane"),
        (whole(32), "slice.object_not_coplanar"),
        (whole(33), "slice.object_no_plane"),
        (whole(34), "slice.object_unsupported"),
        (whole(35), "slice.object_degenerate"),
        (whole(36), "slice.object_degenerate"),
        (face(30, "brep:face:0/1"), "slice.object_selection"),
        (whole(999), "slice.pick_missing"),
        (foreign, "slice.pick_foreign_document"),
        (block, "slice.pick_not_addressable"),
    ];
    for (reference, code) in cases {
        let error = crate::slice_plane_pick_frame(
            &drawing,
            DocumentId(1),
            crate::SlicePlane::Object,
            &reference,
        )
        .expect_err(code);
        assert!(error.to_string().contains(code), "{code}: {error}");
    }
    assert_eq!(revision(&app), before, "a refusal bumps no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(solid_count(&app), 1, "no solid is created");
    assert!(stored_entity(&app, ObjectId(10)).is_some());
}

// ---- equivalence -----------------------------------------------------------

#[test]
fn slice_object_and_surface_canonical_planes_match_three_points_and_zaxis() {
    let run = |points: Vec<Point3>| -> (Vec<ObjectId>, Vec<(String, String)>, usize) {
        let (mut app, mut session) =
            app_with(vec![exact_body(10, p(0.0, 0.0, 0.0), p(10.0, 10.0, 10.0))]);
        with_slice_modeler(&mut app, SliceAnswer::Split);
        select(&mut session, &[10]);
        let outcome = slice(&mut app, &mut session, points).expect("SLICE");
        let diagnostics = outcome
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.code.clone(), diagnostic.message.clone()))
            .collect();
        (outcome.objects, diagnostics, solid_count(&app))
    };
    let legacy = run(vec![p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(0.0, 1.0, 1.0)]);
    let xy = run(
        crate::slice_plane_points(crate::SlicePlane::Xy, &[p(0.0, 0.0, 1.0)], None)
            .expect("xy")
            .to_vec(),
    );
    let zaxis = run(crate::slice_plane_points(
        crate::SlicePlane::ZAxis,
        &[p(0.0, 0.0, 1.0), p(0.0, 0.0, 5.0)],
        None,
    )
    .expect("zaxis")
    .to_vec());
    let surface = run(crate::slice_plane_pick_points(
        crate::SlicePlane::Surface,
        p(0.0, 0.0, 1.0),
        p(0.0, 0.0, 1.0),
    )
    .expect("surface plane")
    .to_vec());
    let object = run(crate::slice_plane_pick_points(
        crate::SlicePlane::Object,
        p(0.0, 0.0, 1.0),
        p(0.0, 0.0, 1.0),
    )
    .expect("object plane")
    .to_vec());
    assert_eq!(xy, legacy, "the XY option matches the legacy three points");
    assert_eq!(zaxis, legacy, "Zaxis matches the legacy three points");
    assert_eq!(surface, legacy, "Surface matches the legacy three points");
    assert_eq!(object, legacy, "Object matches the legacy three points");
}
