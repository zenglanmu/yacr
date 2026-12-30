//! Round-20 BIM view-template detail level: `VIEWTEMPLATE SAVE` captures the
//! session `DETAIL` level (`session.view_extras.detail_level().as_token()`) in
//! the optional `detail_level` row field (`tables/view-templates.json`,
//! `.ymodel` minor 112), and `VIEWTEMPLATE APPLY` restores it without writing
//! the document. Old template rows without the field stay readable and leave
//! the current detail level untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    DrawingDatabase, DrawingDatabaseBuilder, Layer, Scale, TableKind, ViewTemplate, ViewTemplates,
};
use cad_domain::display::{DisplaySettings, ShadowSettings};
use cad_domain::{DatabaseId, LayerId, ScaleId, ViewCrop, ViewRange};
use std::sync::Arc;

fn payload(action: &str, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ViewTemplate(ViewTemplateInput {
        action: action.to_string(),
        name: name.map(str::to_string),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::ViewTemplate,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: payload(action, name),
        },
    )
}

fn base_builder() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
}

fn seeded_builder() -> DrawingDatabaseBuilder {
    let mut builder = base_builder();
    builder
        .insert_scale(Scale {
            id: ScaleId(1),
            name: "1:100".into(),
            paper_units: 1.0,
            drawing_units: 100.0,
        })
        .unwrap();
    builder
        .insert_scale(Scale {
            id: ScaleId(2),
            name: "1:50".into(),
            paper_units: 1.0,
            drawing_units: 50.0,
        })
        .unwrap();
    builder.set_active_annotation_scale("1:100", 0.01).unwrap();
    let mut settings = DisplaySettings::default();
    settings.shadows = ShadowSettings {
        enabled: true,
        cast: false,
        azimuth: 100.0,
        elevation: 45.0,
    };
    builder.set_display_settings(settings).unwrap();
    builder
}

fn fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(seeded_builder());
    (app, session)
}

/// A default-like drawing whose header names the `1:1` active annotation
/// scale while its `ACAD_SCALELIST` has no `1:1` row.
fn unlisted_active_scale_builder() -> DrawingDatabaseBuilder {
    let mut builder = base_builder();
    builder.set_active_annotation_scale("1:1", 1.0).unwrap();
    builder
}

fn stored(app: &Application) -> Option<ViewTemplates> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .view_templates()
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn snapshot(app: &Application) -> cad_db::DocumentSnapshot {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .snapshot(
            cad_domain::UnitContext::drawing_units(),
            cad_domain::DocumentIdentity::Temporary(1),
            Vec::new(),
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
        )
        .expect("snapshot")
}

fn diagnostic_message(outcome: &CommandOutcome, code: &str) -> String {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}"))
        .message
        .clone()
}

fn range(top: f64, crop: bool) -> ViewRange {
    ViewRange {
        top,
        cut: top / 2.0,
        bottom: 0.0,
        depth: -top / 2.0,
        crop: crop.then(|| ViewCrop {
            min_x: -100.0,
            min_y: -100.0,
            max_x: 100.0,
            max_y: 100.0,
        }),
    }
}

fn set_detail(app: &mut Application, session: &mut SessionState, level: DetailLevel) {
    execute(
        app,
        session,
        CommandId::DetailLevel,
        CommandPayload::DetailLevel(level),
    )
    .expect("DETAIL");
}

fn detail(app: &Application, _session: &SessionState, name: &str) -> Option<String> {
    stored(app)
        .and_then(|table| table.get(name).cloned())
        .and_then(|template| template.detail_level)
}

#[test]
fn save_captures_the_default_medium_detail_and_apply_restores_it() {
    let (mut app, mut session) = fixture();
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Medium);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE");
    assert!(diagnostic_message(&outcome, "viewtemplate.saved").contains("detail level medium"));
    assert_eq!(detail(&app, &session, "Plan").as_deref(), Some("medium"));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_view_template_detail_level());
    let rows = snapshot.tables.get(TableKind::ViewTemplates).unwrap();
    assert_eq!(rows[0]["detail_level"], serde_json::json!("medium"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));

    set_detail(&mut app, &mut session, DetailLevel::Fine);
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Fine);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("detail level changed"), "{message}");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Medium);
    assert_eq!(
        revision(&app),
        before,
        "applying a session detail level writes no document"
    );

    // Applying the same template again reports the detail level unchanged.
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY again");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("detail level unchanged"), "{message}");
    assert_eq!(revision(&app), before);
}

#[test]
fn detail_fine_is_saved_and_later_restored_by_apply() {
    let (mut app, mut session) = fixture();
    set_detail(&mut app, &mut session, DetailLevel::Fine);
    run(&mut app, &mut session, "SAVE", Some("Fine")).expect("SAVE Fine");
    assert_eq!(detail(&app, &session, "Fine").as_deref(), Some("fine"));
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .unwrap()
        .to_vec();
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));

    set_detail(&mut app, &mut session, DetailLevel::Coarse);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Fine")).expect("APPLY Fine");
    assert!(diagnostic_message(&outcome, "viewtemplate.applied").contains("detail level changed"));
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Fine);
    assert_eq!(session.view_extras.detail_level().as_token(), "fine");
}

#[test]
fn an_old_template_without_detail_level_leaves_the_current_level_unchanged() {
    let mut builder = seeded_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new(
                "Legacy",
                "SHADED",
                true,
                false,
                Some("1:100".into()),
                None,
            )
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let (mut app, mut session) = {
        let (a, s, _) = crate::tests::inquiry::app_from_builder(builder);
        (a, s)
    };
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .unwrap()
        .to_vec();
    assert!(rows[0].get("detail_level").is_none(), "{:?}", rows[0]);
    assert!(rows[0].get("filters").is_none(), "{:?}", rows[0]);
    assert!(!snapshot(&app).has_view_template_detail_level());

    set_detail(&mut app, &mut session, DetailLevel::Fine);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Legacy")).expect("APPLY Legacy");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(
        message.contains("detail level skipped (not recorded)"),
        "{message}"
    );
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(
        session.view_extras.detail_level(),
        DetailLevel::Fine,
        "an old template without detail_level must not change the session level"
    );
}

#[test]
fn saving_over_an_old_template_records_detail_level_with_the_other_fields() {
    let mut builder = seeded_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new(
                "Plan",
                "WIREFRAME",
                true,
                false,
                Some("1:100".into()),
                Some(range(2400.0, true)),
            )
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let (mut app, mut session) = {
        let (a, s, _) = crate::tests::inquiry::app_from_builder(builder);
        (a, s)
    };
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    set_detail(&mut app, &mut session, DetailLevel::Fine);
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .view_range = Some(range(2400.0, true));
    let before = revision(&app);
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE over old row");
    assert_eq!(revision(&app), Revision(before.0 + 1));

    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .unwrap()
        .to_vec();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::json!("Plan"));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("WIREFRAME"));
    assert_eq!(rows[0]["shadows_enabled"], serde_json::json!(true));
    assert_eq!(rows[0]["shadows_cast"], serde_json::json!(false));
    assert_eq!(rows[0]["scale"], serde_json::json!("1:100"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));
    assert_eq!(rows[0]["view_range"]["top"], serde_json::json!(2400.0));
    assert!(stored(&app)
        .unwrap()
        .get("Plan")
        .unwrap()
        .detail_level
        .is_some());

    // Move every field away, then APPLY restores all of them, including detail.
    session.view_extras.set_visual_style("SHADED").unwrap();
    set_detail(&mut app, &mut session, DetailLevel::Coarse);
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .view_range = Some(range(100.0, false));
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY migrated row");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("detail level changed"), "{message}");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Fine);
    assert_eq!(session.view_extras.visual_style.name(), "WIREFRAME");
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(2400.0, true))
    );
}

#[test]
fn identical_save_is_a_noop_and_a_detail_change_alone_writes() {
    let (mut app, mut session) = fixture();
    set_detail(&mut app, &mut session, DetailLevel::Coarse);
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("first");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Plan")).expect("same");
    assert!(diagnostic_message(&outcome, "viewtemplate.saved").contains("nothing was written"));
    assert_eq!(revision(&app), before);
    assert_eq!(detail(&app, &session, "Plan").as_deref(), Some("coarse"));

    set_detail(&mut app, &mut session, DetailLevel::Fine);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Plan")).expect("changed detail");
    assert!(!diagnostic_message(&outcome, "viewtemplate.saved").contains("nothing was written"));
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(detail(&app, &session, "Plan").as_deref(), Some("fine"));
}

#[test]
fn old_and_new_rows_round_trip_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = seeded_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new(
                "Legacy",
                "SHADED",
                true,
                false,
                Some("1:100".into()),
                None,
            )
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    set_detail(&mut host.application, &mut host.session, DetailLevel::Fine);
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document,
                viewport: host.viewport_id,
                payload: payload("SAVE", Some("Fine")),
            },
        )
        .expect("VIEWTEMPLATE SAVE");

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_view_template_detail_level());
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], serde_json::json!("Fine"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));
    assert_eq!(rows[1]["name"], serde_json::json!("Legacy"));
    assert!(rows[1].get("detail_level").is_none(), "{:?}", rows[1]);
    assert!(rows[1].get("filters").is_none(), "{:?}", rows[1]);

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewtemplates-detail.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .view_templates()
        .expect("reloaded table");
    assert_eq!(
        loaded.get("Fine").unwrap().detail_level.as_deref(),
        Some("fine")
    );
    assert_eq!(loaded.get("Legacy").unwrap().detail_level, None);
    assert!(loaded.has_detail_level());
}

#[test]
fn an_unlisted_active_scale_template_round_trips_and_applies_after_reopen() {
    let mut builder = unlisted_active_scale_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new_with_detail_level(
                "Legacy",
                "XRAY",
                false,
                false,
                Some("1:1".into()),
                Some(range(900.0, false)),
                Some("coarse".into()),
            )
            .unwrap()
            .with_filters(Some(Vec::new()))
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.session
        .view_extras
        .set_visual_style("WIREFRAME")
        .unwrap();
    set_detail(&mut host.application, &mut host.session, DetailLevel::Fine);
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document,
                viewport: host.viewport_id,
                payload: payload("SAVE", Some("Saved")),
            },
        )
        .expect("VIEWTEMPLATE SAVE");
    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], serde_json::json!("Legacy"));
    assert_eq!(rows[0]["scale"], serde_json::json!("1:1"));
    assert_eq!(rows[1]["name"], serde_json::json!("Saved"));
    assert_eq!(rows[1]["scale"], serde_json::json!(null));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewtemplates-unlisted.ymodel".into()),
        )
        .expect("install");
    reopened
        .session
        .view_extras
        .set_visual_style("SHADED")
        .unwrap();
    let outcome = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document: reopened.document_id,
                viewport: reopened.viewport_id,
                payload: payload("APPLY", Some("Saved")),
            },
        )
        .expect("APPLY Saved after reopen");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale not recorded"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("detail level changed"), "{message}");
    assert_eq!(
        reopened.session.view_extras.visual_style.name(),
        "WIREFRAME"
    );
    assert_eq!(
        reopened.session.view_extras.detail_level(),
        DetailLevel::Fine
    );

    let outcome = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document: reopened.document_id,
                viewport: reopened.viewport_id,
                payload: payload("APPLY", Some("Legacy")),
            },
        )
        .expect("APPLY Legacy after reopen");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale unchanged"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("detail level changed"), "{message}");
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(reopened.session.view_extras.visual_style.name(), "XRAY");
    assert_eq!(
        reopened.session.view_extras.detail_level(),
        DetailLevel::Coarse
    );
    let active = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .active_annotation_scale()
        .expect("active scale");
    assert_eq!(active.name, "1:1");
    assert!(!active.named);
}

#[test]
fn invalid_detail_tokens_are_refused_and_old_rows_stay_valid() {
    let error = ViewTemplate::new_with_detail_level(
        "Plan",
        "SHADED",
        true,
        false,
        None,
        None,
        Some("FINE".into()),
    )
    .expect_err("the codec stores lower-case tokens only");
    let text = format!("{error:?}");
    assert!(text.contains("viewtemplates.invalid"), "{text}");
    assert!(text.contains("detail_level"), "{text}");

    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("seed");
    let db_snapshot = snapshot(&app);
    let good_row = db_snapshot.tables.get(TableKind::ViewTemplates).unwrap()[0].clone();
    for bad in [
        serde_json::json!("FINE"),
        serde_json::json!("high"),
        serde_json::Value::Null,
        serde_json::json!(1),
    ] {
        let mut bad_snapshot = snapshot(&app);
        let mut row = good_row.clone();
        row.as_object_mut()
            .unwrap()
            .insert("detail_level".into(), bad);
        bad_snapshot.tables.set(TableKind::ViewTemplates, vec![row]);
        let error = DrawingDatabase::from_snapshot(&bad_snapshot)
            .expect_err("an invalid detail_level is refused");
        assert!(
            format!("{error:?}").contains("tables/view-templates.json"),
            "{error:?}"
        );
    }

    // An old row with no detail_level key still loads.
    let mut old_snapshot = snapshot(&app);
    let mut old_row = good_row.clone();
    old_row.as_object_mut().unwrap().remove("detail_level");
    old_snapshot
        .tables
        .set(TableKind::ViewTemplates, vec![old_row]);
    let loaded = DrawingDatabase::from_snapshot(&old_snapshot).expect("old rows stay valid");
    assert_eq!(
        loaded
            .view_templates()
            .unwrap()
            .get("Plan")
            .unwrap()
            .detail_level,
        None
    );
}
