//! `CANNOSCALE`: the real header write and the model-space scene wiring.
//!
//! The command accepts only a name already stored in the drawing's
//! `ACAD_SCALELIST` (empty/unknown refused before any revision), writes one
//! header-only `ChangeSet`, is not undoable, and is Viewer-refused. The scene
//! build applies the active scale to model space only — paper space keeps no
//! annotation scale because per-layout paper scales are not modelled.

use super::*;
use cad_representation::SpaceSelection;

fn app_with_scales(mode: AppMode) -> (Application, SessionState) {
    let mut app = Application::new();
    let document_id = DocumentId(1);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, name, drawing_units) in [(0, "1:1", 1.0), (1, "1:100", 100.0)] {
        builder
            .insert_scale(cad_db::Scale {
                id: cad_domain::ScaleId(id),
                name: name.into(),
                paper_units: 1.0,
                drawing_units,
            })
            .unwrap();
    }
    let drawing = builder.finish().unwrap();
    app.workspace.documents.insert(
        document_id,
        document_with(drawing, DocumentIdentity::Sha256([0u8; 32])),
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), document_id, [800.0, 600.0]),
    );
    let session = SessionState::new(document_id, mode);
    (app, session)
}

fn annotation_scale_command(payload: CommandPayload) -> Command {
    command(CommandId::SetAnnotationScale, payload)
}

#[test]
fn cannoscale_write_accepts_a_stored_scale_and_updates_the_header() {
    let (mut app, mut session) = app_with_scales(AppMode::Work);
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .revision();

    // Bare report before any write: the drawing stores no CANNOSCALE.
    let report = app
        .execute(&mut session, annotation_scale_command(CommandPayload::None))
        .expect("bare CANNOSCALE reports");
    assert!(report.changes.is_none());
    assert!(report
        .diagnostics
        .iter()
        .any(|row| row.code == "cannoscale.unset"));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .revision(),
        before
    );

    let outcome = app
        .execute(
            &mut session,
            annotation_scale_command(CommandPayload::AnnotationScale("1:100".into())),
        )
        .expect("a stored scale name is written");
    let changes = outcome.changes.expect("one ChangeSet published");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1);
    assert!(changes.changes.is_empty());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "cannoscale.set" && row.message.contains("1:100")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "cannoscale.no_history"));
    let active = app.workspace.documents[&DocumentId(1)]
        .drawing
        .active_annotation_scale()
        .cloned()
        .expect("active scale stored");
    assert_eq!(active.name, "1:100");
    assert!((active.value - 0.01).abs() < 1e-12);
    assert!(active.named);
    assert!(!app.can_undo(&DocumentId(1)), "header writes are not undoable");

    // Reporting after the write sees the stored value.
    let report = app
        .execute(&mut session, annotation_scale_command(CommandPayload::None))
        .expect("bare CANNOSCALE reports the new value");
    assert!(report
        .diagnostics
        .iter()
        .any(|row| row.code == "cannoscale.value" && row.message.contains("1:100")));
}

#[test]
fn cannoscale_refuses_empty_and_unknown_names_without_a_write() {
    let (mut app, mut session) = app_with_scales(AppMode::Work);
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .revision();

    let error = app
        .execute(
            &mut session,
            annotation_scale_command(CommandPayload::AnnotationScale("1:50".into())),
        )
        .expect_err("an unknown scale name is refused");
    assert!(format!("{error}").contains("cannoscale.unknown_scale"), "{error}");
    let error = app
        .execute(
            &mut session,
            annotation_scale_command(CommandPayload::AnnotationScale("  ".into())),
        )
        .expect_err("an empty scale name is refused");
    assert!(format!("{error}").contains("cannoscale.name_empty"), "{error}");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), before, "a refusal changes nothing");
    assert!(drawing.active_annotation_scale().is_none());
    assert_eq!(drawing.scales().count(), 2, "the scale table is untouched");
}

#[test]
fn cannoscale_is_still_a_readable_report_in_viewer_but_refuses_writes() {
    let (mut app, mut session) = app_with_scales(AppMode::Viewer);
    let report = app
        .execute(&mut session, annotation_scale_command(CommandPayload::None))
        .expect("Viewer may read CANNOSCALE");
    assert!(report
        .diagnostics
        .iter()
        .any(|row| row.code == "cannoscale.unset"));
    let error = app
        .execute(
            &mut session,
            annotation_scale_command(CommandPayload::AnnotationScale("1:100".into())),
        )
        .expect_err("Viewer may not write CANNOSCALE");
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .active_annotation_scale()
        .is_none());
}

#[test]
fn scene_annotation_scale_is_applied_to_model_space_only() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_scale(cad_db::Scale {
            id: cad_domain::ScaleId(0),
            name: "1:100".into(),
            paper_units: 1.0,
            drawing_units: 100.0,
        })
        .unwrap();
    builder.set_active_annotation_scale("1:100", 0.01).unwrap();
    let db = builder.finish().unwrap();

    let model =
        crate::render_scene::scene_annotation_scale_for_space(&db, &SpaceSelection::Model)
            .expect("model space receives the active annotation scale");
    assert_eq!(model.name, "1:100");
    assert!((model.factor - 0.01).abs() < 1e-12);
    assert!(
        crate::render_scene::scene_annotation_scale_for_space(
            &db,
            &SpaceSelection::Paper(LayoutId(0))
        )
        .is_none(),
        "paper space is never scaled by the model annotation scale"
    );
}
