//! Round-6 BIM `WALLBYFACE` / `ROOFBYFACE` contracts.
//!
//! The main fixtures build a box `Body3d` (six exact planar faces) and select
//! one face through its persisted sub-element key (`brep:face:<shell>/<face>`)
//! with the entity's topology revision. The exact-solid kernel is replaced by
//! the shared fake extrude modeler, so these contracts pin the extracted
//! profile, the outward-normal direction, the requested thickness, one
//! revision / one undo step and the declared BIM identity independently of the
//! kernel. Every refusal is checked for zero revision, zero entity/BIM change
//! and zero undo step.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::with_modeler;
use super::*;
use crate::command_payload::{RoofByFaceInput, WallByFaceInput};
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimElement, BimEvidence, BimValue, DbEntity, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, Completeness, DocumentId, EntityId, InstancePath,
    LayerId, Mesh, Point3, Precision, Revision, SemanticGeometry, SubElementId,
};

const BOX_ID: u128 = 3101;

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

/// A planar face with an explicit normal and boundary loops (for refusal
/// fixtures that are not a well-formed polygon).
fn plane_face_from_loops(
    id: u32,
    normal: Point3,
    loops: Vec<BrepLoop>,
    reversed: bool,
) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin: p3(0.0, 0.0, 0.0),
            normal,
            u_dir: p3(1.0, 0.0, 0.0),
        },
        reversed,
        loops,
        domain: None,
        tolerance: None,
    }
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

fn body_entity(id: u128, body: Body3d) -> DbEntity {
    ent(id, SemanticGeometry::Body3d(Box::new(body)), id as i64)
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

/// The six planar faces of the box `[0, 4] x [0, 3] x [0, 2]`:
/// 0 bottom (-Z), 1 top (+Z), 2 +X, 3 -X, 4 +Y, 5 -Y.
fn box_faces() -> Vec<BrepFace> {
    vec![
        plane_face_from_cycle(
            0,
            &[
                p3(0.0, 0.0, 0.0),
                p3(0.0, 3.0, 0.0),
                p3(4.0, 3.0, 0.0),
                p3(4.0, 0.0, 0.0),
            ],
        ),
        plane_face_from_cycle(
            1,
            &[
                p3(0.0, 0.0, 2.0),
                p3(4.0, 0.0, 2.0),
                p3(4.0, 3.0, 2.0),
                p3(0.0, 3.0, 2.0),
            ],
        ),
        plane_face_from_cycle(
            2,
            &[
                p3(4.0, 0.0, 0.0),
                p3(4.0, 3.0, 0.0),
                p3(4.0, 3.0, 2.0),
                p3(4.0, 0.0, 2.0),
            ],
        ),
        plane_face_from_cycle(
            3,
            &[
                p3(0.0, 0.0, 0.0),
                p3(0.0, 0.0, 2.0),
                p3(0.0, 3.0, 2.0),
                p3(0.0, 3.0, 0.0),
            ],
        ),
        plane_face_from_cycle(
            4,
            &[
                p3(0.0, 3.0, 0.0),
                p3(0.0, 3.0, 2.0),
                p3(4.0, 3.0, 2.0),
                p3(4.0, 3.0, 0.0),
            ],
        ),
        plane_face_from_cycle(
            5,
            &[
                p3(0.0, 0.0, 0.0),
                p3(4.0, 0.0, 0.0),
                p3(4.0, 0.0, 2.0),
                p3(0.0, 0.0, 2.0),
            ],
        ),
    ]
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

fn wall_payload(thickness: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::WallByFace(WallByFaceInput {
        thickness,
        name: name.map(str::to_string),
    }))
}

fn roof_payload(thickness: f64, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::RoofByFace(RoofByFaceInput {
        thickness,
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

fn profile_starts(profile: &[BrepCurve]) -> Vec<Point3> {
    profile
        .iter()
        .map(|curve| match curve {
            BrepCurve::Line { start, .. } => *start,
            other => panic!("the face profile must be straight lines, got {other:?}"),
        })
        .collect()
}

#[test]
fn wall_by_face_extrudes_the_top_face_along_its_outward_normal() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    // A level at the top face's elevation is carried as the Level pset.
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
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("Wall A")),
    )
    .expect("WALLBYFACE");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 1);
    assert_eq!(undo_depth(&app), before_undo + 1);
    let created = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(created).expect("created solid row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("the created row is not a body");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].curves, 4);
        assert_eq!(calls[0].distance, 0.2);
        assert_eq!(calls[0].direction, p3(0.0, 0.0, 1.0));
        assert_eq!(
            profile_starts(&calls[0].profile),
            vec![
                p3(0.0, 0.0, 2.0),
                p3(4.0, 0.0, 2.0),
                p3(4.0, 3.0, 2.0),
                p3(0.0, 3.0, 2.0),
            ]
        );
        let BrepCurve::Line { end, .. } = &calls[0].profile[3] else {
            panic!("the last profile edge must be a line");
        };
        assert_eq!(*end, p3(0.0, 0.0, 2.0), "the profile loop closes");
    }
    let element = drawing(&app).bim_element(created).expect("BIM identity");
    assert_native_element(element, "wall", "Wall A");
    assert_real(element, "Dimensions", "Thickness", 0.2);
    assert_real(element, "Dimensions", "Area", 12.0);
    assert_real(element, "Dimensions", "Volume", 2.4);
    assert_text(element, "Identity Data", "Category", "wall");
    assert_text(element, "Identity Data", "Name", "Wall A");
    assert_text(element, "Identity Data", "FaceKey", "brep:face:0/1");
    assert_text(element, "Level", "Name", "Roof Level");
    assert_real(element, "Level", "BaseOffset", 0.0);
    assert_eq!(outcome.diagnostics[0].code, "wallbyface.created");
    assert_eq!(outcome.diagnostics[0].object, Some(outcome.objects[0]));
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("Wall A"), "{message}");
    assert!(message.contains("0.2"), "{message}");
    assert!(message.contains("12"), "{message}");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        drawing(&app).entity(created).is_none(),
        "undo removes the inserted solid"
    );
    assert!(
        drawing(&app).bim_element(created).is_none(),
        "undo removes its BIM identity"
    );
    assert_eq!(entity_count(&app), before_entities);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn roof_by_face_extrudes_a_side_face_and_auto_names_the_roof() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/2")]);
    let before_revision = drawing(&app).revision();
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.15, None),
    )
    .expect("ROOFBYFACE");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(drawing(&app).revision(), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    let created = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(created).expect("created solid row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].curves, 4);
        assert_eq!(calls[0].distance, 0.15);
        assert_eq!(calls[0].direction, p3(1.0, 0.0, 0.0));
        assert_eq!(
            profile_starts(&calls[0].profile),
            vec![
                p3(4.0, 0.0, 0.0),
                p3(4.0, 3.0, 0.0),
                p3(4.0, 3.0, 2.0),
                p3(4.0, 0.0, 2.0),
            ]
        );
    }
    let element = drawing(&app).bim_element(created).expect("BIM identity");
    assert_native_element(element, "roof", "Roof 1");
    assert_real(element, "Dimensions", "Thickness", 0.15);
    assert_real(element, "Dimensions", "Area", 6.0);
    assert_real(element, "Dimensions", "Volume", 0.9);
    assert_text(element, "Identity Data", "Category", "roof");
    assert_text(element, "Identity Data", "Name", "Roof 1");
    assert_text(element, "Identity Data", "FaceKey", "brep:face:0/2");
    assert!(
        element.psets.iter().all(|pset| pset.name != "Level"),
        "no level exists at the side face's z"
    );
    assert_eq!(outcome.diagnostics[0].code, "roofbyface.created");
    let message = &outcome.diagnostics[0].message;
    assert!(message.contains("Roof 1"), "{message}");
    assert!(message.contains("0.15"), "{message}");
    assert!(message.contains("6"), "{message}");
    // A second auto-named roof counts the stored roof element.
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/2")]);
    let second = execute(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.1, None),
    )
    .expect("second ROOFBYFACE");
    let second_id = EntityId(second.objects[0].0);
    let second_element = drawing(&app).bim_element(second_id).expect("second BIM");
    assert_native_element(second_element, "roof", "Roof 2");
    assert_eq!(undo_depth(&app), before_undo + 2);
    assert_eq!(calls.lock().unwrap().len(), 2);
}

#[test]
fn wall_by_face_honours_a_reversed_face_and_auto_names_the_wall() {
    let cycle = [
        p3(0.0, 0.0, 1.0),
        p3(4.0, 0.0, 1.0),
        p3(4.0, 3.0, 1.0),
        p3(0.0, 3.0, 1.0),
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
        CommandId::WallByFace,
        wall_payload(0.5, None),
    )
    .expect("reversed WALLBYFACE");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].direction,
            p3(0.0, 0.0, -1.0),
            "a reversed face's outward normal is negated"
        );
        assert_eq!(calls[0].distance, 0.5);
    }
    let created = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(created).expect("BIM identity");
    assert_native_element(element, "wall", "Wall 1");
    assert_real(element, "Dimensions", "Area", 12.0);
    assert_real(element, "Dimensions", "Volume", 6.0);
    assert!(
        element.psets.iter().all(|pset| pset.name != "Level"),
        "no level exists at the face origin's z"
    );
}

#[test]
fn wall_by_face_applies_the_body_placement_and_reads_the_face_origin_level() {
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
        CommandId::WallByFace,
        wall_payload(0.25, Some("Placed")),
    )
    .expect("placed WALLBYFACE");
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].direction, p3(0.0, 0.0, 1.0));
        assert_eq!(
            profile_starts(&calls[0].profile),
            vec![
                p3(10.0, 20.0, 5.0),
                p3(14.0, 20.0, 5.0),
                p3(14.0, 23.0, 5.0),
                p3(10.0, 23.0, 5.0),
            ]
        );
    }
    let created = EntityId(outcome.objects[0].0);
    let element = drawing(&app).bim_element(created).expect("BIM identity");
    assert_native_element(element, "wall", "Placed");
    assert_text(element, "Level", "Name", "Fifth");
    assert_real(element, "Level", "BaseOffset", 0.0);
}

#[test]
fn by_face_refuses_non_face_selections_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    // No selection.
    session.selection.clear();
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.selection",
    );
    // Two faces.
    select(
        &mut session,
        vec![
            face_ref(BOX_ID, "brep:face:0/1"),
            face_ref(BOX_ID, "brep:face:0/2"),
        ],
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.selection",
    );
    // A whole entity without a sub-element.
    select(&mut session, vec![ref_of(BOX_ID)]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.not_face",
    );
    // A sub-element key that is not a face.
    select(
        &mut session,
        vec![face_ref(BOX_ID, "mesh:edge-vertices:0:1")],
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.not_face",
    );
    // Malformed face keys.
    for key in [
        "brep:face:",
        "brep:face:0",
        "brep:face:x/1",
        "brep:face:0/y",
        "brep:face:0/1/2",
    ] {
        select(&mut session, vec![face_ref(BOX_ID, key)]);
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallByFace,
            wall_payload(0.2, Some("W")),
            "wallbyface.not_face",
        );
    }
    // Missing shell / face ids.
    for key in ["brep:face:9/0", "brep:face:0/99"] {
        select(&mut session, vec![face_ref(BOX_ID, key)]);
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallByFace,
            wall_payload(0.2, Some("W")),
            "wallbyface.not_face",
        );
    }
    // A block-instance member is not a top-level face.
    let mut instance_ref = face_ref(BOX_ID, "brep:face:0/1");
    instance_ref.instance = InstancePath(vec![EntityId(77)]);
    select(&mut session, vec![instance_ref]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.not_face",
    );
    // Another document's face.
    let mut foreign = face_ref(BOX_ID, "brep:face:0/1");
    foreign.document = DocumentId(2);
    select(&mut session, vec![foreign]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "wallbyface.foreign",
    );
    // ROOFBYFACE names the same selection faults under its own marker.
    select(&mut session, vec![ref_of(BOX_ID)]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.2, None),
        "roofbyface.not_face",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no selection refusal reaches the modeler"
    );
}

#[test]
fn by_face_refuses_non_bodies_missing_exact_and_unsupported_faces() {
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
    let outer = ring_loop(&[
        p3(0.0, 0.0, 0.0),
        p3(4.0, 0.0, 0.0),
        p3(4.0, 3.0, 0.0),
        p3(0.0, 3.0, 0.0),
    ]);
    let inner = ring_loop(&[
        p3(1.0, 1.0, 0.0),
        p3(2.0, 1.0, 0.0),
        p3(2.0, 2.0, 0.0),
        p3(1.0, 2.0, 0.0),
    ]);
    let holed = body_entity(
        14,
        body_from_faces(
            vec![plane_face_from_loops(
                0,
                p3(0.0, 0.0, 1.0),
                vec![outer, inner],
                false,
            )],
            None,
        ),
    );
    let curved = body_entity(
        15,
        body_from_faces(
            vec![plane_face_from_loops(
                0,
                p3(0.0, 0.0, 1.0),
                vec![BrepLoop {
                    edges: vec![
                        edge(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
                        BrepCurve::Circle {
                            center: p3(2.0, 0.0, 0.0),
                            normal: p3(0.0, 0.0, 1.0),
                            u_dir: p3(1.0, 0.0, 0.0),
                            radius: 2.0,
                        },
                    ],
                }],
                false,
            )],
            None,
        ),
    );
    let open = body_entity(
        16,
        body_from_faces(
            vec![plane_face_from_loops(
                0,
                p3(0.0, 0.0, 1.0),
                vec![BrepLoop {
                    edges: vec![
                        edge(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
                        edge(p3(4.0, 0.0, 0.0), p3(4.0, 3.0, 0.0)),
                        edge(p3(4.0, 3.0, 0.0), p3(0.0, 3.0, 0.0)),
                    ],
                }],
                false,
            )],
            None,
        ),
    );
    let degenerate = body_entity(
        17,
        body_from_faces(
            vec![plane_face_from_loops(
                0,
                p3(0.0, 0.0, 1.0),
                vec![ring_loop(&[
                    p3(0.0, 0.0, 0.0),
                    p3(1.0, 0.0, 0.0),
                    p3(2.0, 0.0, 0.0),
                ])],
                false,
            )],
            None,
        ),
    );
    let two_edges = body_entity(
        18,
        body_from_faces(
            vec![plane_face_from_loops(
                0,
                p3(0.0, 0.0, 1.0),
                vec![BrepLoop {
                    edges: vec![
                        edge(p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
                        edge(p3(4.0, 0.0, 0.0), p3(0.0, 0.0, 0.0)),
                    ],
                }],
                false,
            )],
            None,
        ),
    );
    let (mut app, mut session) = app_with(vec![
        non_body,
        unavailable,
        cylinder,
        holed,
        curved,
        open,
        degenerate,
        two_edges,
    ]);
    let calls = with_modeler(&mut app);
    let cases = [
        (11, "brep:face:0/0", "wallbyface.not_body"),
        (999, "brep:face:0/0", "wallbyface.not_body"),
        (12, "brep:face:0/0", "wallbyface.no_exact"),
        (13, "brep:face:0/0", "wallbyface.not_planar"),
        (14, "brep:face:0/0", "wallbyface.unsupported_face"),
        (15, "brep:face:0/0", "wallbyface.unsupported_face"),
        (16, "brep:face:0/0", "wallbyface.unsupported_face"),
        (17, "brep:face:0/0", "wallbyface.unsupported_face"),
        (18, "brep:face:0/0", "wallbyface.unsupported_face"),
    ];
    for (entity, key, marker) in cases {
        select(&mut session, vec![face_ref(entity, key)]);
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallByFace,
            wall_payload(0.2, Some("W")),
            marker,
        );
    }
    // ROOFBYFACE refuses the same geometry under its own marker.
    select(&mut session, vec![face_ref(12, "brep:face:0/0")]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.2, Some("R")),
        "roofbyface.no_exact",
    );
    select(&mut session, vec![face_ref(13, "brep:face:0/0")]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.2, Some("R")),
        "roofbyface.not_planar",
    );
    select(&mut session, vec![face_ref(14, "brep:face:0/0")]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.2, Some("R")),
        "roofbyface.unsupported_face",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no geometry refusal reaches the modeler"
    );
}

#[test]
fn by_face_refuses_bad_thickness_names_and_payloads_without_writing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    let calls = with_modeler(&mut app);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY, 2_000_000.0] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallByFace,
            wall_payload(value, Some("W")),
            "wallbyface.thickness",
        );
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::RoofByFace,
            roof_payload(value, Some("R")),
            "roofbyface.thickness",
        );
    }
    for name in ["", "   ", "bad\nname"] {
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::WallByFace,
            wall_payload(0.2, Some(name)),
            "wallbyface.name",
        );
        assert_refusal(
            &mut app,
            &mut session,
            CommandId::RoofByFace,
            roof_payload(0.2, Some(name)),
            "roofbyface.name",
        );
    }
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        CommandPayload::None,
        "wallbyface.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        CommandPayload::None,
        "roofbyface.payload",
    );
    // The other command's typed payload is not accepted either.
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        roof_payload(0.2, Some("W")),
        "wallbyface.payload",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        wall_payload(0.2, Some("R")),
        "roofbyface.payload",
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "no input refusal reaches the modeler"
    );
}

#[test]
fn by_face_without_a_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app_with(vec![box_entity(BOX_ID)]);
    select(&mut session, vec![face_ref(BOX_ID, "brep:face:0/1")]);
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::WallByFace,
        wall_payload(0.2, Some("W")),
        "unsupported-runtime: solid-modeler",
    );
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::RoofByFace,
        roof_payload(0.2, Some("R")),
        "unsupported-runtime: solid-modeler",
    );
}
