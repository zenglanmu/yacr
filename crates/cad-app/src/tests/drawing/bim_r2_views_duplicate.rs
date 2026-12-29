//! `DUPLICATEVIEW`: copied named-view rows (round-2 BIM view commands).
//!
//! Split from `bim_r2_views.rs` for the file-size limit; the shared
//! callout fixture/run/state helpers live there and are imported here.

#![allow(unused_imports, unused_macros)]
use super::bim_r2_views::{assert_refused, fixture, run, state};
use super::*;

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
