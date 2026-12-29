//! `CALLOUT` and `DUPLICATEVIEW`: round-2 BIM view commands.
//!
//! `CALLOUT` writes four annotation entities (closed boundary polyline, bubble
//! circle, label text, leader line; no BIM element) and the named plan view
//! that frames the rectangle — **two** document writes, two revisions, two undo
//! steps. Undo #1 removes the view, undo #2 the markers; redo restores them in
//! the reverse order. `DUPLICATEVIEW` copies a stored view row through one
//! named-view table patch (one revision, one undo step, no entities), asserted
//! field-by-field against the source. Refusals leave revision, entities, named
//! views and undo depth unchanged.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::{app_from_builder, command as inquiry_command};

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// A drawing with layer 0, plus one model LINE when `with_line` is set.
fn fixture(with_line: bool) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if with_line {
        builder
            .insert_entity(ent(
                1,
                SemanticGeometry::Line {
                    start: p(0.0, 0.0),
                    end: Point3 {
                        x: 10.0,
                        y: 4.0,
                        z: 3.0,
                    },
                },
                0,
            ))
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, inquiry_command(id, payload))
}

/// (revision, entity count, named-view count, undo depth).
fn state(app: &Application) -> (Revision, usize, usize, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    (
        drawing.revision(),
        drawing.entities().count(),
        drawing.named_views().len(),
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
    )
}

fn callout_payload(first: Point3, second: Point3, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Callout(CalloutInput {
        first,
        second,
        name: name.map(str::to_string),
    }))
}

fn duplicate_payload(source: &str, name: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::DuplicateView(DuplicateViewInput {
        source: source.to_string(),
        name: name.to_string(),
    }))
}

fn elevation_payload(name: &str, direction: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ElevationView(ElevationInput {
        name: name.to_string(),
        direction: direction.to_string(),
    }))
}

fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before = state(app);
    let error = run(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(state(app), before, "a refusal writes nothing");
}

#[test]
fn callout_creates_named_view_and_markers_in_two_undo_steps() {
    let (mut app, mut session) = fixture(false);
    let before = state(&app);
    assert_eq!((before.1, before.2, before.3), (0, 0, 0));
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(10.0, 6.0), Some("Detail A")),
    )
    .expect("CALLOUT");
    assert_eq!(outcome.objects.len(), 4, "boundary, bubble, label, leader");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|line| line.code == "callout.created" && line.message.contains("Detail A")));

    // The named view: stored, 2D orthographic, framed on the rectangle centre.
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let view = drawing
        .named_views()
        .resolve("Detail A")
        .expect("saved callout view");
    assert!(!view.is_3d, "a callout view is a 2D plan view");
    assert_eq!(view.saved_2d_camera, view.camera);
    assert_eq!(view.space, SpaceId::Model);
    let scale = match view.camera.projection {
        cad_domain::ViewProjection::Orthographic { scale } => scale,
        other => panic!("expected an orthographic camera, got {other:?}"),
    };
    // 10/800 and 6/600 fit with margin 1.0: the 800x600 viewport is limited by
    // the horizontal extent and the target is the rectangle's centre.
    assert!((scale - 0.0125).abs() < 1e-12, "fitted scale {scale}");
    assert!((view.camera.target.x - 5.0).abs() < 1e-9);
    assert!((view.camera.target.y - 3.0).abs() < 1e-9);

    // The markers: four model-space annotation entities with no BIM element.
    let entities: Vec<&DbEntity> = drawing.entities().collect();
    assert_eq!(entities.len(), 4);
    for entity in &entities {
        assert!(
            drawing.bim_element(entity.id).is_none(),
            "no marker BIM identity"
        );
        assert_eq!(entity.space, SpaceId::Model);
    }
    let (points, closed) = entities
        .iter()
        .find_map(|e| match &e.geometry {
            SemanticGeometry::Polyline { points, closed, .. } => Some((points.clone(), *closed)),
            _ => None,
        })
        .expect("boundary polyline");
    assert!(closed, "the callout boundary is a closed polyline");
    assert_eq!(
        points,
        [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 6.0), p(0.0, 6.0)]
    );
    let (center, normal, radius) = entities
        .iter()
        .find_map(|e| match &e.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => Some((*center, *normal, *radius)),
            _ => None,
        })
        .expect("bubble circle");
    assert_eq!(
        center,
        Point3 {
            x: -1.5,
            y: 7.5,
            z: 0.0
        }
    );
    assert_eq!(
        normal,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        }
    );
    assert_eq!(radius, 1.0);
    let (text, position, height) = entities
        .iter()
        .find_map(|e| match &e.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => Some((text.clone(), *position, *height)),
            _ => None,
        })
        .expect("label text");
    assert_eq!(text, "Detail A");
    assert_eq!(
        position,
        Point3 {
            x: -1.85,
            y: 7.1,
            z: 0.0
        }
    );
    assert_eq!(height, 1.0);
    let (start, end) = entities
        .iter()
        .find_map(|e| match &e.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .expect("leader line");
    assert_eq!(
        start,
        Point3 {
            x: -1.5,
            y: 7.5,
            z: 0.0
        }
    );
    assert_eq!(end, p(0.0, 6.0));

    // Two writes: two revisions and two undo steps.
    let after = state(&app);
    assert_eq!(after.0, Revision(before.0 .0 + 2), "marker + view writes");
    assert_eq!((after.1, after.2, after.3), (4, 1, 2));

    // History replay is one revision per step and never rolls the revision
    // back: the view step re-applies the reversed ViewPatch through
    // `apply_named_view_patches` (+1) and the marker step replays its entity
    // rows through the combined write path (+1).
    // Undo #1 removes the named view, undo #2 the marker entities.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo view");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.named_views().len(), 0);
    assert_eq!(drawing.entities().count(), 4, "markers are a second step");
    assert_eq!(drawing.revision(), Revision(after.0 .0 + 1));
    assert_eq!(state(&app).3, 1);
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo markers");
    assert_eq!(state(&app), (Revision(after.0 .0 + 2), 0, 0, 0));

    // Redo restores the marker step first, then the named view.
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo markers");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        (drawing.entities().count(), drawing.named_views().len()),
        (4, 0)
    );
    assert_eq!(drawing.revision(), Revision(after.0 .0 + 3));
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo view");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        (drawing.entities().count(), drawing.named_views().len()),
        (4, 1)
    );
    assert!(drawing.named_views().resolve("Detail A").is_some());
    // Same content as `after`; the revision is four replay steps higher.
    assert_eq!(
        state(&app),
        (Revision(after.0 .0 + 4), after.1, after.2, after.3)
    );
}

#[test]
fn callout_auto_names_from_the_first_free_callout_number() {
    let (mut app, mut session) = fixture(false);
    for _ in 0..2 {
        run(
            &mut app,
            &mut session,
            CommandId::Callout,
            callout_payload(p(0.0, 0.0), p(4.0, 3.0), None),
        )
        .expect("auto-named CALLOUT");
    }
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let names: Vec<String> = drawing
        .named_views()
        .views()
        .map(|view| view.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Callout 1".to_string(), "Callout 2".to_string()]
    );
    let labels: Vec<String> = drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        labels,
        vec!["Callout 1".to_string(), "Callout 2".to_string()],
        "each label text carries its own auto name"
    );

    // The auto name starts at stored-row count + 1 and increments past an
    // occupied slot: with only `Callout 2` stored, the next auto name is
    // `Callout 3` and the explicit row is left untouched.
    let (mut app, mut session) = fixture(false);
    run(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(4.0, 3.0), Some("Callout 2")),
    )
    .expect("explicit Callout 2");
    run(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(4.0, 3.0), None),
    )
    .expect("auto name skips the occupied slot");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let names: Vec<String> = drawing
        .named_views()
        .views()
        .map(|view| view.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Callout 2".to_string(), "Callout 3".to_string()]
    );
}

#[test]
fn callout_refuses_without_writing() {
    let (mut app, mut session) = fixture(false);
    let long_name = "x".repeat(256);
    for (first, second, name, marker) in [
        (p(1.0, 1.0), p(1.0, 5.0), Some("Bad X"), "callout.rect"),
        (p(1.0, 1.0), p(5.0, 1.0), Some("Bad Y"), "callout.rect"),
        (p(f64::NAN, 0.0), p(5.0, 4.0), Some("NaN"), "callout.point"),
        (
            p(0.0, 0.0),
            p(f64::INFINITY, 4.0),
            Some("Inf"),
            "callout.point",
        ),
        (p(0.0, 0.0), p(4.0, 3.0), Some("   "), "callout.name"),
        (
            p(0.0, 0.0),
            p(4.0, 3.0),
            Some(long_name.as_str()),
            "callout.name",
        ),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            CommandId::Callout,
            callout_payload(first, second, name),
            marker,
        );
    }
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Callout,
        CommandPayload::None,
        "callout.payload",
    );
    run(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(10.0, 6.0), Some("Detail A")),
    )
    .expect("first CALLOUT");
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(10.0, 6.0), Some("Detail A")),
        "callout.exists",
    );
    {
        let viewport = app.workspace.viewports.get_mut(&ViewportId(1)).unwrap();
        let saved_2d = viewport.camera;
        viewport.view_mode = crate::ViewMode2d3d::ThreeD { saved_2d };
    }
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Callout,
        callout_payload(p(0.0, 0.0), p(4.0, 3.0), Some("Plan B")),
        "callout.requires_2d",
    );
}

#[test]
fn duplicate_view_copies_every_field_in_one_undo_step() {
    let (mut app, mut session) = fixture(true);
    run(
        &mut app,
        &mut session,
        CommandId::Elevation,
        elevation_payload("Front", "FRONT"),
    )
    .expect("ELEVATION");
    let before = state(&app);
    assert_eq!(before.2, 1);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", "Front Copy"),
    )
    .expect("DUPLICATEVIEW");
    let created: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|line| line.code == "duplicateview.created")
        .collect();
    assert_eq!(created.len(), 1);
    assert!(created[0].message.contains("Front Copy"));
    assert!(created[0].message.contains("Front"));
    assert!(
        outcome.objects.is_empty(),
        "a named-view table write stores no entity"
    );

    let after = state(&app);
    assert_eq!(after.0, Revision(before.0 .0 + 1), "one table write");
    assert_eq!(after.1, before.1, "no entity is written");
    assert_eq!(after.2, before.2 + 1);
    assert_eq!(after.3, before.3 + 1, "one undo step");

    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let source = drawing
        .named_views()
        .resolve("Front")
        .expect("source row")
        .clone();
    let copy = drawing
        .named_views()
        .resolve("Front Copy")
        .expect("copied row")
        .clone();
    assert_eq!(copy.name, "Front Copy");
    assert_eq!(copy.camera, source.camera);
    assert_eq!(copy.is_3d, source.is_3d);
    assert_eq!(copy.saved_2d_camera, source.saved_2d_camera);
    assert_eq!(copy.work_plane, source.work_plane);
    assert_eq!(copy.space, source.space);
    assert_eq!(copy.view_range, source.view_range);
    assert_eq!(copy.hidden, source.hidden);
    let mut expected = source.clone();
    expected.name = "Front Copy".into();
    assert_eq!(copy, expected, "only the stored name differs");

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.named_views().resolve("Front Copy").is_none());
    assert_eq!(
        drawing.named_views().resolve("Front").cloned(),
        Some(source)
    );
    // The view step replays the reversed ViewPatch as one new revision; the
    // revision is monotonic and is not restored to the pre-step value.
    assert_eq!(drawing.revision(), Revision(after.0 .0 + 1));
    assert_eq!(drawing.entities().count(), before.1);
    assert_eq!(drawing.named_views().len(), before.2);
    assert_eq!(state(&app).3, before.3);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.named_views().resolve("Front Copy").cloned(),
        Some(expected)
    );
    // Redo applies the forward patch: same content as `after`, one revision on.
    assert_eq!(drawing.revision(), Revision(after.0 .0 + 2));
    assert_eq!(
        state(&app),
        (Revision(after.0 .0 + 2), after.1, after.2, after.3)
    );
}

#[test]
fn duplicate_view_refuses_without_writing() {
    let (mut app, mut session) = fixture(true);
    run(
        &mut app,
        &mut session,
        CommandId::Elevation,
        elevation_payload("Front", "FRONT"),
    )
    .expect("ELEVATION");
    run(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", "Front Copy"),
    )
    .expect("first copy");
    // The source name is matched after trimming.
    run(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload(" Front ", "Trimmed Copy"),
    )
    .expect("trimmed source matches");
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Ghost", "Ghost Copy"),
        "duplicateview.source",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", "Front"),
        "duplicateview.exists",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", "Front Copy"),
        "duplicateview.exists",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", "   "),
        "duplicateview.name",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        duplicate_payload("Front", &"x".repeat(256)),
        "duplicateview.name",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DuplicateView,
        CommandPayload::None,
        "duplicateview.payload",
    );
}
