//! `LOFT CLOSED`: three or more sections joined by side bands and a final band
//! back to the first, with no end caps.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn polyline(id: u128, points: Vec<Point3>) -> DbEntity {
    let n = points.len();
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; n],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

fn square(id: u128, half: f64, z: f64) -> DbEntity {
    polyline(
        id,
        vec![
            p3(-half, -half, z),
            p3(half, -half, z),
            p3(half, half, z),
            p3(-half, half, z),
        ],
    )
}

fn diamond(id: u128, z: f64, half: f64) -> DbEntity {
    polyline(
        id,
        vec![
            p3(-half, 0.0, z),
            p3(0.0, -half, z),
            p3(half, 0.0, z),
            p3(0.0, half, z),
        ],
    )
}

fn circle(id: u128, z: f64, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(0.0, 0.0, z),
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        id as i64,
    )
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

fn select(session: &mut SessionState, ids: &[u128]) {
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|id| SelectionRef {
            document: DocumentId(1),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session.selection.replace(refs);
}

fn refs(session: &SessionState) -> CommandPayload {
    CommandPayload::ProfileRefs(session.selection.refs().to_vec())
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::Loft),
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn solid_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.object.type_key == "AcDb3dSolid")
        .count()
}

fn solid_face_count(app: &Application) -> usize {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    body.exact_brep().expect("exact").shells[0].faces.len()
}

fn solid_shell_count(app: &Application) -> usize {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    body.exact_brep().expect("exact").shells.len()
}

fn solid_mesh_counts(app: &Application) -> (usize, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    (
        body.display.mesh.vertices.len(),
        body.display.mesh.triangles.len(),
    )
}

#[test]
fn loft_closed_joins_three_squares_without_end_caps_and_undoes() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        square(20, 4.0, 5.0),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let before = revision(&app);
    let outcome =
        run(&mut app, &mut session, CommandPayload::Loft(true)).expect("LOFT CLOSED");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "one transaction / one revision"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(10)).is_some(), "profiles stay");
    assert!(drawing.entity(EntityId(20)).is_some(), "profiles stay");
    assert!(drawing.entity(EntityId(30)).is_some(), "profiles stay");
    assert_eq!(solid_count(&app), 1);
    assert_eq!(solid_shell_count(&app), 1, "one closed shell");
    assert_eq!(
        solid_face_count(&app),
        12,
        "three 4-quad side bands, no end caps"
    );
    assert_eq!(
        solid_mesh_counts(&app),
        (12, 24),
        "3 rings x 4 vertices; two triangles per side quad"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.applied"));
    undo(&mut app, &mut session);
    assert_eq!(solid_count(&app), 0, "one undo removes the closed loft");
}

#[test]
fn closed_loft_drops_the_two_end_caps_the_open_loft_has() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        square(20, 4.0, 5.0),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let open_payload = refs(&session);
    let open = run(&mut app, &mut session, open_payload).expect("open LOFT");
    assert_eq!(open.objects.len(), 1);
    assert_eq!(solid_face_count(&app), 10, "two caps + two 4-quad bands");
    undo(&mut app, &mut session);
    let closed =
        run(&mut app, &mut session, CommandPayload::Loft(true)).expect("LOFT CLOSED");
    assert_eq!(closed.objects.len(), 1);
    assert_eq!(
        solid_face_count(&app),
        12,
        "three 4-quad bands and no caps"
    );
}

#[test]
fn loft_closed_samples_circles_and_labels_the_sections() {
    let (mut app, mut session) = app_with(vec![
        circle(10, 0.0, 5.0),
        circle(20, 5.0, 4.0),
        circle(30, 10.0, 3.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let outcome =
        run(&mut app, &mut session, CommandPayload::Loft(true)).expect("LOFT CLOSED circles");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_section"));
    assert_eq!(
        solid_face_count(&app),
        144,
        "three 48-quad side bands, no caps"
    );
    assert_eq!(
        solid_mesh_counts(&app),
        (144, 288),
        "3 x 48 ring vertices; two triangles per side quad"
    );
}

#[test]
fn loft_closed_splits_twisted_side_bands_and_labels_them() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        diamond(20, 5.0, 5.0),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let outcome = run(&mut app, &mut session, CommandPayload::Loft(true)).expect("LOFT CLOSED");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_side"));
    assert_eq!(
        solid_face_count(&app),
        20,
        "two twisted 4-quad bands split into 8 triangles each + 4 planar closing quads"
    );
}

#[test]
fn loft_closed_needs_three_sections_and_bare_loft_keeps_the_open_behavior() {
    let (mut app, mut session) = app_with(vec![square(10, 5.0, 0.0), square(20, 3.0, 5.0)]);
    select(&mut session, &[10, 20]);
    let before = revision(&app);
    let error = run(&mut app, &mut session, CommandPayload::Loft(true))
        .expect_err("two sections cannot close");
    assert!(
        format!("{error}").contains(
            "loft.closed_sections: a closed loft needs at least three sections, got 2"
        ),
        "{error}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert_eq!(solid_count(&app), 0);
    // Bare LOFT through the zero-point tool payload still builds the open solid.
    let open_payload = refs(&session);
    let open = run(&mut app, &mut session, open_payload).expect("open LOFT");
    assert_eq!(open.objects.len(), 1);
    assert_eq!(solid_face_count(&app), 6, "two caps + four side quads");
    assert!(open
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.applied"));
    undo(&mut app, &mut session);
    // A typed `Loft(false)` payload is the same open loft; the grammar never
    // produces it, so the bare tool remains the only open entry point.
    let typed_open =
        run(&mut app, &mut session, CommandPayload::Loft(false)).expect("open Loft(false)");
    assert_eq!(typed_open.objects.len(), 1);
    assert_eq!(solid_face_count(&app), 6);
}

#[test]
fn loft_closed_keeps_the_vertex_count_and_station_refusals() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        polyline(
            20,
            vec![p3(0.0, 0.0, 5.0), p3(3.0, 0.0, 5.0), p3(0.0, 3.0, 5.0)],
        ),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let error =
        run(&mut app, &mut session, CommandPayload::Loft(true)).expect_err("3 vs 4 vertices");
    assert!(format!("{error}").contains("loft.vertex_count"), "{error}");
    assert_eq!(solid_count(&app), 0);

    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        square(20, 4.0, 0.0),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let error =
        run(&mut app, &mut session, CommandPayload::Loft(true)).expect_err("same station");
    assert!(format!("{error}").contains("loft.section_order"), "{error}");
    assert_eq!(solid_count(&app), 0);
}
