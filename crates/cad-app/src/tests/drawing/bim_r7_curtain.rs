//! Round-7 BIM `CURTAINBYFACE` contracts.
//!
//! Fixtures build a box `Body3d` and select one face through
//! `brep:face:<shell>/<face>`; the shared fake extrude modeler pins the grid
//! lines, outward-normal direction, footprints, one transaction/revision/undo
//! step and BIM identity independently of the kernel. Every refusal checks
//! zero revision, zero entity/BIM change and zero undo step. Grid lines are
//! `0, spacing, ...` plus the exact face extent, each the centerline of its mullion.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::with_modeler;
use super::*;
use crate::command_payload::{CurtainByFaceInput, WallByFaceInput};
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimEvidence, BimValue, DbEntity, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, Completeness, DocumentId, EntityId, InstancePath,
    LayerId, Mesh, Point3, Precision, Revision, SemanticGeometry, SubElementId,
};

const BOX_ID: u128 = 7101;

fn edge(a: Point3, b: Point3) -> BrepCurve {
    BrepCurve::Line { start: a, end: b }
}

fn ring_loop(points: &[Point3]) -> BrepLoop {
    BrepLoop {
        edges: (0..points.len())
            .map(|index| edge(points[index], points[(index + 1) % points.len()]))
            .collect(),
    }
}

fn plane_face_from_cycle(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let delta = |a: Point3, b: Point3| Point3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    let cross = |a: Point3, b: Point3| Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    };
    let unit = |v: Point3| {
        let length = v.x.hypot(v.y).hypot(v.z);
        Point3 {
            x: v.x / length,
            y: v.y / length,
            z: v.z / length,
        }
    };
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal: unit(cross(delta(origin, cycle[1]), delta(origin, cycle[2]))),
            u_dir: unit(delta(origin, cycle[1])),
        },
        reversed: false,
        loops: vec![ring_loop(cycle)],
        domain: None,
        tolerance: None,
    }
}

fn plane_face_from_loops(id: u32, normal: Point3, loops: Vec<BrepLoop>) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: p3(0.0, 0.0, 0.0),
            normal,
            u_dir: p3(1.0, 0.0, 0.0),
        },
        reversed: false,
        loops,
        domain: None,
        tolerance: None,
    }
}

fn body_entity(id: u128, body: Body3d) -> DbEntity {
    ent(id, SemanticGeometry::Body3d(Box::new(body)), id as i64)
}

fn empty_display() -> BodyDisplay {
    BodyDisplay {
        mesh: Mesh::default(),
        edges: Vec::new(),
        tolerance: None,
        precision: Precision::Analytic,
        completeness: Completeness::Complete,
    }
}

fn body_from_faces(faces: Vec<BrepFace>, placement: Option<BrepPlacement>) -> Body3d {
    Body3d {
        kind: BodyKind::Solid,
        exact: BodyExact::Exact(Box::new(BrepData {
            shells: vec![BrepShell { id: 0, faces }],
            placement,
            tolerance: None,
            kernel_record: None,
        })),
        display: empty_display(),
    }
}

fn cycle_body(id: u128, cycle: &[Point3]) -> DbEntity {
    body_entity(
        id,
        body_from_faces(vec![plane_face_from_cycle(0, cycle)], None),
    )
}

fn loop_body(id: u128, normal: Point3, loops: Vec<BrepLoop>) -> DbEntity {
    body_entity(
        id,
        body_from_faces(vec![plane_face_from_loops(0, normal, loops)], None),
    )
}

fn ring_body(id: u128, normal: Point3, points: &[Point3]) -> DbEntity {
    loop_body(id, normal, vec![ring_loop(points)])
}

fn edge_body(id: u128, normal: Point3, edges: Vec<BrepCurve>) -> DbEntity {
    loop_body(id, normal, vec![BrepLoop { edges }])
}

fn up() -> Point3 {
    p3(0.0, 0.0, 1.0)
}

/// The six planar faces of the box `[0, 4] x [0, 6] x [0, 2]`:
/// 0 bottom (-Z), 1 top (+Z), 2 +X, 3 -X, 4 +Y, 5 -Y.
fn box_faces() -> Vec<BrepFace> {
    let quads: [[Point3; 4]; 6] = [
        [
            p3(0.0, 0.0, 0.0),
            p3(0.0, 6.0, 0.0),
            p3(4.0, 6.0, 0.0),
            p3(4.0, 0.0, 0.0),
        ],
        [
            p3(0.0, 0.0, 2.0),
            p3(4.0, 0.0, 2.0),
            p3(4.0, 6.0, 2.0),
            p3(0.0, 6.0, 2.0),
        ],
        [
            p3(4.0, 0.0, 0.0),
            p3(4.0, 6.0, 0.0),
            p3(4.0, 6.0, 2.0),
            p3(4.0, 0.0, 2.0),
        ],
        [
            p3(0.0, 0.0, 0.0),
            p3(0.0, 0.0, 2.0),
            p3(0.0, 6.0, 2.0),
            p3(0.0, 6.0, 0.0),
        ],
        [
            p3(0.0, 6.0, 0.0),
            p3(0.0, 6.0, 2.0),
            p3(4.0, 6.0, 2.0),
            p3(4.0, 6.0, 0.0),
        ],
        [
            p3(0.0, 0.0, 0.0),
            p3(4.0, 0.0, 0.0),
            p3(4.0, 0.0, 2.0),
            p3(0.0, 0.0, 2.0),
        ],
    ];
    quads
        .iter()
        .enumerate()
        .map(|(index, quad)| plane_face_from_cycle(index as u32, quad))
        .collect()
}

fn box_entity(id: u128) -> DbEntity {
    body_entity(id, body_from_faces(box_faces(), None))
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn face_ref(entity: u128, key: &str) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key.to_string(),
            topology_revision: Revision(0),
        }),
    }
}

fn select(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection = SelectionSet::from_refs(refs);
}

fn curtain_payload(spacing: f64, mullion: f64, depth: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::CurtainByFace(CurtainByFaceInput {
        spacing,
        mullion,
        depth,
        name: name.map(str::to_string),
    }))
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    &element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)
        .unwrap_or_else(|| panic!("missing pset `{set}`"))
        .properties
        .iter()
        .find(|property| property.name == name)
        .unwrap_or_else(|| panic!("missing property `{set}.{name}`"))
        .value
}

fn assert_real(element: &BimElement, set: &str, name: &str, expected: f64) {
    let actual = match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    };
    assert!(
        (actual - expected).abs() < 1e-9,
        "{set}.{name}: expected {expected}, got {actual}"
    );
}

fn assert_integer(element: &BimElement, set: &str, name: &str, expected: i64) {
    match value_in(element, set, name) {
        BimValue::Integer(value) => assert_eq!(*value, expected, "{set}.{name}"),
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn assert_text(element: &BimElement, set: &str, name: &str, expected: &str) {
    match value_in(element, set, name) {
        BimValue::Text(value) => assert_eq!(value.as_str(), expected),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let (revision, entities, undo) = (drawing(app).revision(), entity_count(app), undo_depth(app));
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), revision, "refusal writes nothing");
    assert_eq!(entity_count(app), entities, "refusal writes no entity");
    assert_eq!(undo_depth(app), undo, "refusal adds no undo step");
}

fn assert_selection_refusal(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
    marker: &str,
) {
    select(session, refs);
    assert_refusal(
        app,
        session,
        CommandId::CurtainByFace,
        curtain_payload(1.0, 0.1, 0.2, Some("C")),
        marker,
    );
}

fn profile_starts(profile: &[BrepCurve]) -> Vec<Point3> {
    profile
        .iter()
        .map(|curve| match curve {
            BrepCurve::Line { start, .. } => *start,
            other => panic!("the mullion footprint must be straight lines, got {other:?}"),
        })
        .collect()
}

fn assert_points_close(actual: &[Point3], expected: &[Point3]) {
    assert_eq!(actual.len(), expected.len(), "profile point count");
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        let delta = (a.x - e.x)
            .abs()
            .max((a.y - e.y).abs())
            .max((a.z - e.z).abs());
        assert!(
            delta <= 1e-9,
            "point {index}: expected ({}, {}, {}), got ({}, {}, {})",
            e.x,
            e.y,
            e.z,
            a.x,
            a.y,
            a.z
        );
    }
}

fn assert_profile_closed(profile: &[BrepCurve], starts: &[Point3]) {
    assert_eq!(profile.len(), starts.len());
    for (index, curve) in profile.iter().enumerate() {
        let BrepCurve::Line { start, end } = curve else {
            panic!("the mullion footprint must be straight lines");
        };
        assert_points_close(
            &[*start, *end],
            &[starts[index], starts[(index + 1) % starts.len()]],
        );
    }
}

#[test]
fn curtain_by_face_builds_a_mullion_grid_in_one_transaction() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 2.0,
            name: Some("Roof Level".into()),
        })),
    )
    .expect("LEVEL");
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let before_revision = drawing(&app).revision();
    let before_entities = entity_count(&app);
    let before_bims = drawing(&app).bim_elements().len();
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(1.0, 0.1, 0.2, Some("Curtain A")),
    )
    .expect("CURTAINBYFACE");
    assert_eq!(outcome.objects.len(), 12);
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 12);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims + 1);
    assert_eq!(undo_depth(&app), before_undo + 1);
    for object in &outcome.objects {
        let entity = drawing(&app)
            .entity(EntityId(object.0))
            .expect("created solid row");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("the created row is not a body");
        };
        assert_eq!(body.kind, BodyKind::Solid);
    }
    let created = EntityId(outcome.objects[0].0);
    for object in &outcome.objects[1..] {
        assert!(drawing(&app).bim_element(EntityId(object.0)).is_none());
    }
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 12, "5 vertical + 7 horizontal frames");
        for call in calls.iter() {
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.2);
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0));
        }
        let half = 0.05;
        for (index, x) in [0.0, 1.0, 2.0, 3.0, 4.0].iter().enumerate() {
            let starts = profile_starts(&calls[index].profile);
            let expected = [
                p3(x - half, 0.0, 2.0),
                p3(x + half, 0.0, 2.0),
                p3(x + half, 6.0, 2.0),
                p3(x - half, 6.0, 2.0),
            ];
            assert_points_close(&starts, &expected);
            assert_profile_closed(&calls[index].profile, &starts);
        }
        for (index, y) in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            let starts = profile_starts(&calls[5 + index].profile);
            let expected = [
                p3(0.0, y - half, 2.0),
                p3(4.0, y - half, 2.0),
                p3(4.0, y + half, 2.0),
                p3(0.0, y + half, 2.0),
            ];
            assert_points_close(&starts, &expected);
            assert_profile_closed(&calls[5 + index].profile, &starts);
        }
    }
    let element = drawing(&app).bim_element(created).expect("BIM identity");
    assert_native_element(element, "curtain_system", "Curtain A");
    let expected_volume = 5.0 * 0.1 * 6.0 * 0.2 + 7.0 * 4.0 * 0.1 * 0.2;
    for (name, expected) in [
        ("Spacing", 1.0),
        ("Mullion", 0.1),
        ("Depth", 0.2),
        ("Width", 4.0),
        ("Height", 6.0),
        ("Volume", expected_volume),
    ] {
        assert_real(element, "Dimensions", name, expected);
    }
    assert_integer(element, "Dimensions", "VerticalMullions", 5);
    assert_integer(element, "Dimensions", "HorizontalMullions", 7);
    assert_integer(element, "Dimensions", "Count", 12);
    assert_text(element, "Identity Data", "Category", "curtain_system");
    assert_text(element, "Identity Data", "Name", "Curtain A");
    assert_text(element, "Identity Data", "FaceKey", "brep:face:0/1");
    for (name, expected) in [
        ("OriginX", 0.0),
        ("OriginY", 0.0),
        ("OriginZ", 2.0),
        ("Ux", 1.0),
        ("Uy", 0.0),
        ("Uz", 0.0),
        ("Vx", 0.0),
        ("Vy", 1.0),
        ("Vz", 0.0),
    ] {
        assert_real(element, "Identity Data", name, expected);
    }
    assert_text(element, "Level", "Name", "Roof Level");
    assert_real(element, "Level", "BaseOffset", 0.0);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "curtainbyface.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    for needle in [
        "Curtain A",
        "spacing 1",
        "mullion 0.1",
        "depth 0.2",
        "5 vertical",
        "7 horizontal",
        "12 frames",
    ] {
        assert!(message.contains(needle), "missing `{needle}` in {message}");
    }
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    for object in &outcome.objects {
        assert!(
            drawing(&app).entity(EntityId(object.0)).is_none(),
            "undo removes the solid"
        );
        assert!(
            drawing(&app).bim_element(EntityId(object.0)).is_none(),
            "undo removes BIM"
        );
    }
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(drawing(&app).bim_elements().len(), before_bims);
    assert_eq!(undo_depth(&app), before_undo);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    for object in &outcome.objects {
        assert!(
            drawing(&app).entity(EntityId(object.0)).is_some(),
            "redo restores the solid"
        );
    }
    assert_eq!(entity_count(&app), before_entities + 12);
    assert_eq!(undo_depth(&app), before_undo + 1);
    let restored = drawing(&app)
        .bim_element(created)
        .expect("BIM restored by redo");
    assert_native_element(restored, "curtain_system", "Curtain A");
    assert_integer(restored, "Dimensions", "Count", 12);
}

#[test]
fn curtain_by_face_auto_names_a_second_system() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let before_undo = undo_depth(&app);
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(2.0, 0.1, 0.2, None),
    )
    .expect("auto-named CURTAINBYFACE");
    // width 4: 0, 2, 4 (3); height 6: 0, 2, 4, 6 (4) -> 7 frames.
    assert_eq!(first.objects.len(), 7);
    let first_id = EntityId(first.objects[0].0);
    let element = drawing(&app).bim_element(first_id).expect("BIM identity");
    assert_native_element(element, "curtain_system", "Curtain 1");
    assert_integer(element, "Dimensions", "VerticalMullions", 3);
    assert_integer(element, "Dimensions", "HorizontalMullions", 4);
    assert_integer(element, "Dimensions", "Count", 7);
    assert!(
        element.psets.iter().all(|pset| pset.name != "Level"),
        "no level exists at the face origin's z"
    );
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(3.0, 0.1, 0.1, None),
    )
    .expect("second auto-named CURTAINBYFACE");
    // width 4: 0, 3, 4 (3); height 6: 0, 3, 6 (3) -> 6 frames.
    assert_eq!(second.objects.len(), 6);
    let second_element = drawing(&app)
        .bim_element(EntityId(second.objects[0].0))
        .expect("second BIM");
    assert_native_element(second_element, "curtain_system", "Curtain 2");
    assert_eq!(undo_depth(&app), before_undo + 2);
    assert_eq!(calls.lock().unwrap().len(), 7 + 6);
}

#[test]
fn curtain_by_face_honours_a_reversed_face() {
    let cycle = [
        p3(0.0, 0.0, 1.0),
        p3(4.0, 0.0, 1.0),
        p3(4.0, 6.0, 1.0),
        p3(0.0, 6.0, 1.0),
    ];
    let mut face = plane_face_from_cycle(0, &cycle);
    face.reversed = true;
    let (mut app, mut session) =
        app_with(vec![body_entity(BOX_ID, body_from_faces(vec![face], None))]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/0")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(3.0, 0.1, 0.5, None),
    )
    .expect("reversed CURTAINBYFACE");
    // width 4: 0, 3, 4 (3); height 6: 0, 3, 6 (3) -> 6 frames.
    assert_eq!(outcome.objects.len(), 6);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 6);
        for call in calls.iter() {
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.5);
            assert_eq!(
                call.direction,
                p3(0.0, 0.0, -1.0),
                "a reversed face's outward normal is negated"
            );
        }
        // The footprint is wound counter-clockwise about the outward (-Z)
        // normal, so its corner order is reversed relative to a +Z face.
        let half = 0.05;
        let starts = profile_starts(&calls[0].profile);
        let expected = [
            p3(-half, 6.0, 1.0),
            p3(half, 6.0, 1.0),
            p3(half, 0.0, 1.0),
            p3(-half, 0.0, 1.0),
        ];
        assert_points_close(&starts, &expected);
        assert_profile_closed(&calls[0].profile, &starts);
    }
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("BIM identity");
    assert_native_element(element, "curtain_system", "Curtain 1");
    assert_integer(element, "Dimensions", "VerticalMullions", 3);
    assert_integer(element, "Dimensions", "HorizontalMullions", 3);
    assert_integer(element, "Dimensions", "Count", 6);
    assert_real(element, "Dimensions", "Width", 4.0);
    assert_real(element, "Dimensions", "Height", 6.0);
    assert_real(element, "Dimensions", "Volume", 0.9 + 0.6);
    assert_real(element, "Identity Data", "OriginZ", 1.0);
    assert_real(element, "Identity Data", "Uz", 0.0);
    assert_real(element, "Identity Data", "Vz", 0.0);
    assert!(
        element.psets.iter().all(|pset| pset.name != "Level"),
        "no level exists at the reversed face's z"
    );
}

#[test]
fn curtain_by_face_applies_the_body_placement_and_reads_the_face_origin_level() {
    let cycle = [
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(4.0, 3.0, 0.0),
        p3(0.0, 3.0, 0.0),
    ];
    let face = plane_face_from_cycle(0, &cycle);
    let placement = BrepPlacement {
        matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: p3(10.0, 20.0, 5.0),
        scale: 1.0,
    };
    let (mut app, mut session) = app_with(vec![body_entity(
        BOX_ID,
        body_from_faces(vec![face], Some(placement)),
    )]);
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 5.0,
            name: Some("Fifth".into()),
        })),
    )
    .expect("LEVEL");
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/0")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(2.0, 0.1, 0.2, Some("Placed")),
    )
    .expect("placed CURTAINBYFACE");
    // width 4: 0, 2, 4 (3); height 3: 0, 2, 3 (3) -> 6 frames.
    assert_eq!(outcome.objects.len(), 6);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 6);
        let half = 0.05;
        let starts = profile_starts(&calls[0].profile);
        let first = [
            p3(10.0 - half, 20.0, 5.0),
            p3(10.0 + half, 20.0, 5.0),
            p3(10.0 + half, 23.0, 5.0),
            p3(10.0 - half, 23.0, 5.0),
        ];
        assert_points_close(&starts, &first);
        assert_profile_closed(&calls[0].profile, &starts);
        let last_starts = profile_starts(&calls[5].profile);
        let last = [
            p3(10.0, 23.0 - half, 5.0),
            p3(14.0, 23.0 - half, 5.0),
            p3(14.0, 23.0 + half, 5.0),
            p3(10.0, 23.0 + half, 5.0),
        ];
        assert_points_close(&last_starts, &last);
    }
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("BIM identity");
    assert_native_element(element, "curtain_system", "Placed");
    let expected_volume = 3.0 * 0.1 * 3.0 * 0.2 + 3.0 * 4.0 * 0.1 * 0.2;
    assert_real(element, "Dimensions", "Volume", expected_volume);
    assert_real(element, "Identity Data", "OriginX", 10.0);
    assert_real(element, "Identity Data", "OriginY", 20.0);
    assert_real(element, "Identity Data", "OriginZ", 5.0);
    assert_text(element, "Level", "Name", "Fifth");
    assert_real(element, "Level", "BaseOffset", 0.0);
}

#[test]
fn curtain_by_face_builds_an_oblique_parallelogram_grid() {
    let cycle = [
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(5.0, 3.0, 0.0),
        p3(1.0, 3.0, 0.0),
    ];
    let face = plane_face_from_cycle(0, &cycle);
    let (mut app, mut session) =
        app_with(vec![body_entity(BOX_ID, body_from_faces(vec![face], None))]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/0")]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CurtainByFace,
        curtain_payload(2.0, 0.1, 0.2, Some("Slanted")),
    )
    .expect("oblique CURTAINBYFACE");
    let height = 10.0_f64.sqrt();
    // width 4: 0, 2, 4 (3); height sqrt(10): 0, 2, sqrt(10) (3) -> 6 frames.
    assert_eq!(outcome.objects.len(), 6);
    let u = p3(1.0, 0.0, 0.0);
    let v = p3(1.0 / height, 3.0 / height, 0.0);
    let map = |a: f64, b: f64| p3(u.x * a + v.x * b, u.y * a + v.y * b, u.z * a + v.z * b);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 6);
        for call in calls.iter() {
            assert_eq!(call.curves, 4);
            assert_eq!(call.distance, 0.2);
            assert_eq!(call.direction, p3(0.0, 0.0, 1.0));
        }
        let half = 0.05;
        for (index, x) in [0.0, 2.0, 4.0].iter().enumerate() {
            let starts = profile_starts(&calls[index].profile);
            let expected = [
                map(x - half, 0.0),
                map(x + half, 0.0),
                map(x + half, height),
                map(x - half, height),
            ];
            assert_points_close(&starts, &expected);
            assert_profile_closed(&calls[index].profile, &starts);
        }
        for (index, y) in [0.0, 2.0, height].iter().enumerate() {
            let call = &calls[3 + index];
            let starts = profile_starts(&call.profile);
            let expected = [
                map(0.0, y - half),
                map(4.0, y - half),
                map(4.0, y + half),
                map(0.0, y + half),
            ];
            assert_points_close(&starts, &expected);
            assert_profile_closed(&call.profile, &starts);
        }
    }
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("BIM identity");
    assert_native_element(element, "curtain_system", "Slanted");
    assert_real(element, "Dimensions", "Width", 4.0);
    assert_real(element, "Dimensions", "Height", height);
    assert_real(element, "Identity Data", "Vx", 1.0 / height);
    assert_real(element, "Identity Data", "Vy", 3.0 / height);
    assert_real(element, "Identity Data", "Vz", 0.0);
    let sine = 3.0 / height;
    let expected_volume = 3.0 * 0.1 * height * sine * 0.2 + 3.0 * 4.0 * 0.1 * sine * 0.2;
    assert_real(element, "Dimensions", "Volume", expected_volume);
}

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
