//! Refusal contracts for `CURTAINBYFACE`: parameters, names, payloads,
//! selection, non-parallelogram/invalid faces, the frame cap and the missing
//! modeler.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
fn curtain_by_face_refuses_bad_parameters_names_and_payloads_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    for value in [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        2_000_000.0,
    ] {
        for (payload, marker) in [
            (
                curtain_payload(value, 0.1, 0.2, Some("C")),
                "curtainbyface.spacing",
            ),
            (
                curtain_payload(1.0, value, 0.2, Some("C")),
                "curtainbyface.mullion",
            ),
            (
                curtain_payload(1.0, 0.1, value, Some("C")),
                "curtainbyface.depth",
            ),
        ] {
            assert_refusal(
                &mut app,
                &mut session,
                CommandId::CurtainByFace,
                payload,
                marker,
            );
        }
    }
    let long_name = "x".repeat(65);
    for name in ["", "   ", "bad\nname", "\t", long_name.as_str()] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::CurtainByFace,
            curtain_payload(1.0, 0.1, 0.2, Some(name)),
            "curtainbyface.name",
        );
    }
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        CommandPayload::None,
        "curtainbyface.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        CommandPayload::Architecture(ArchCommand::WallByFace(WallByFaceInput {
            thickness: 0.2,
            name: None,
        })),
        "curtainbyface.payload",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no parameter or payload refusal reaches the modeler"
    );
}

#[test]
fn curtain_by_face_refuses_non_face_selections_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    assert_selection_refusal(
        &mut app,
        &mut session,
        Vec::new(),
        "curtainbyface.selection",
    );
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![
            face_ref(BOX_ID, "brep:face:0/1"),
            face_ref(BOX_ID, "brep:face:0/2"),
        ],
        "curtainbyface.selection",
    );
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![ref_of(BOX_ID)],
        "curtainbyface.not_face",
    );
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![face_ref(BOX_ID, "mesh:edge-vertices:0:1")],
        "curtainbyface.not_face",
    );
    for key in [
        "brep:face:",
        "brep:face:0",
        "brep:face:x/1",
        "brep:face:0/y",
        "brep:face:0/1/2",
        "brep:face:9/0",
        "brep:face:0/99",
    ] {
        assert_selection_refusal(
            &mut app,
            &mut session,
            vec![face_ref(BOX_ID, key)],
            "curtainbyface.not_face",
        );
    }
    let mut instance_ref = face_ref(BOX_ID, "brep:face:0/1");
    instance_ref.instance = InstancePath(vec![EntityId(77)]);
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![instance_ref],
        "curtainbyface.not_face",
    );
    let mut foreign = face_ref(BOX_ID, "brep:face:0/1");
    foreign.document = DocumentId(2);
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![foreign],
        "curtainbyface.foreign",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no selection refusal reaches the modeler"
    );
}

#[test]
fn curtain_by_face_refuses_non_parallelogram_and_invalid_faces_without_writing() {
    let non_body = ent(
        11,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(1.0, 0.0, 0.0),
        },
        11,
    );
    let unavailable = body_entity(
        12,
        Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "test fixture".into(),
            },
            display: empty_display(),
        },
    );
    let cylinder = body_entity(
        13,
        body_from_faces(
            vec![BrepFace {
                id: 0,
                surface: BrepSurface::Cylinder {
                    origin: p3(0.0, 0.0, 0.0),
                    axis: p3(0.0, 0.0, 1.0),
                    ref_dir: p3(1.0, 0.0, 0.0),
                    radius: 2.0,
                },
                reversed: false,
                loops: vec![ring_loop(&[
                    p3(0.0, 0.0, 0.0),
                    p3(2.0, 0.0, 1.0),
                    p3(0.0, 3.0, 1.0),
                ])],
                domain: None,
                tolerance: None,
            }],
            None,
        ),
    );
    let outer = [
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(4.0, 6.0, 0.0),
        p3(0.0, 6.0, 0.0),
    ];
    let inner = [
        p3(1.0, 1.0, 0.0),
        p3(2.0, 1.0, 0.0),
        p3(2.0, 2.0, 0.0),
        p3(1.0, 2.0, 0.0),
    ];
    let holed = loop_body(14, up(), vec![ring_loop(&outer), ring_loop(&inner)]);
    let curved = edge_body(
        15,
        up(),
        vec![
            edge(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            BrepCurve::Circle {
                center: p3(2.0, 0.0, 0.0),
                normal: up(),
                u_dir: p3(1.0, 0.0, 0.0),
                radius: 2.0,
            },
        ],
    );
    let triangle = ring_body(
        16,
        up(),
        &[p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0), p3(0.0, 3.0, 0.0)],
    );
    // A flat "parallelogram": opposite sides match but the area is zero.
    let degenerate = ring_body(
        18,
        up(),
        &[
            p3(0.0, 0.0, 0.0),
            p3(1.0, 0.0, 0.0),
            p3(2.0, 0.0, 0.0),
            p3(1.0, 0.0, 0.0),
        ],
    );
    let trapezoid = cycle_body(
        19,
        &[
            p3(0.0, 0.0, 0.0),
            p3(4.0, 0.0, 0.0),
            p3(3.0, 3.0, 0.0),
            p3(0.0, 3.0, 0.0),
        ],
    );
    let unclosed_quad = edge_body(
        22,
        up(),
        vec![
            edge(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            edge(p3(4.0, 0.0, 0.0), p3(4.0, 3.0, 0.0)),
            edge(p3(4.0, 3.0, 0.0), p3(0.0, 3.0, 0.0)),
            edge(p3(0.0, 3.0, 0.0), p3(1.0, 0.0, 0.0)),
        ],
    );
    let (mut app, mut session) = app_with(vec![
        non_body,
        unavailable,
        cylinder,
        holed,
        curved,
        triangle,
        degenerate,
        trapezoid,
        unclosed_quad,
    ]);
    let calls = with_modeler(&mut app);
    let cases = [
        (11, "curtainbyface.not_body"),
        (999, "curtainbyface.not_body"),
        (12, "curtainbyface.no_exact"),
        (13, "curtainbyface.not_planar"),
        (14, "curtainbyface.unsupported_face"),
        (15, "curtainbyface.unsupported_face"),
        (16, "curtainbyface.unsupported_face"),
        (18, "curtainbyface.unsupported_face"),
        (19, "curtainbyface.unsupported_face"),
        (22, "curtainbyface.unsupported_face"),
    ];
    for (entity, marker) in cases {
        assert_selection_refusal(
            &mut app,
            &mut session,
            vec![face_ref(entity, "brep:face:0/0")],
            marker,
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "no geometry refusal reaches the modeler"
    );
}

#[test]
fn curtain_by_face_refuses_grids_over_the_frame_cap_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    // 0.001 makes one axis alone exceed 256; 0.03 keeps each axis under the cap
    // (135 vertical, 201 horizontal) but their combined 336 frames exceed it.
    for spacing in [0.001, 0.03] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::CurtainByFace,
            curtain_payload(spacing, 0.1, 0.2, Some("Dense")),
            "curtainbyface.count",
        );
    }
    assert!(
        calls.lock().unwrap().is_empty(),
        "a count refusal must not call the modeler"
    );
}

#[test]
fn curtain_by_face_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    assert_selection_refusal(
        &mut app,
        &mut session,
        vec![face_ref(BOX_ID, "brep:face:0/1")],
        "unsupported-runtime: solid-modeler",
    );
}
