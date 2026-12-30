//! Round-13 BIM view templates: `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` and
//! `VIEWTEMPLATE [LIST]`.
//!
//! The command persists named view states in `tables/view-templates.json`
//! (`.ymodel` minor 106; saved rows carry `detail_level` and require minor
//! 112): visual style, document shadow switches, active plan view range and
//! active annotation scale. The contracts cover the absent
//! initial state, capture/write, same-name replacement and name sorting, the
//! identical-save no-op, APPLY (session state + display record + header scale),
//! DELETE (including dropping the empty table), LIST, the strict refusals that
//! leave document/revision/undo untouched, and the save/reopen round trip. The
//! lower-minor archive gate lives at the store layer
//! (`crates/cad-store-zip/tests/view_templates_minor.rs`).

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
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
/// scale while its `ACAD_SCALELIST` has no `1:1` row: the unlisted active
/// scale a source drawing can carry.
fn unlisted_active_scale_builder() -> DrawingDatabaseBuilder {
    let mut builder = base_builder();
    builder.set_active_annotation_scale("1:1", 1.0).unwrap();
    builder
}

fn unlisted_fixture_with(builder: DrawingDatabaseBuilder) -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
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

fn set_view_range(app: &mut Application, value: Option<ViewRange>) {
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .expect("viewport")
        .view_range = value;
}

fn shadows(app: &Application) -> ShadowSettings {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .display_settings()
        .shadows
}

fn active_scale(app: &Application) -> Option<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .active_annotation_scale()
        .map(|active| active.name.clone())
}

fn set_shadow_switches(
    app: &mut Application,
    session: &mut SessionState,
    enabled: bool,
    cast: bool,
) {
    let enabled_option = if enabled {
        DisplayCommand::Shadows(true)
    } else {
        DisplayCommand::Shadows(false)
    };
    let cast_option = if cast {
        DisplayCommand::Cast(true)
    } else {
        DisplayCommand::Cast(false)
    };
    for option in [enabled_option, cast_option] {
        app.execute(
            session,
            Command {
                schema_version: 1,
                id: CommandId::Shadows,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::Display(option),
            },
        )
        .expect("SHADOWS");
    }
}

fn set_scale(app: &mut Application, session: &mut SessionState, name: &str) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SetAnnotationScale,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::AnnotationScale(name.to_string()),
        },
    )
    .expect("CANNOSCALE");
}

#[test]
fn a_fresh_document_has_no_view_template_table() {
    let (app, _session) = fixture();
    assert_eq!(stored(&app), None);
    let snapshot = snapshot(&app);
    assert!(!snapshot.has_view_templates());
    assert!(snapshot.tables.get(TableKind::ViewTemplates).is_none());
}

#[test]
fn list_without_templates_is_empty_and_read_only() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "LIST", None).expect("LIST");
    let message = diagnostic_message(&outcome, "viewtemplate.listed");
    assert!(message.contains("no view templates"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), None);
}

#[test]
fn save_captures_the_current_view_state() {
    let (mut app, mut session) = fixture();
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    set_view_range(&mut app, Some(range(2400.0, true)));
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Plan 1:100")).expect("SAVE");
    let message = diagnostic_message(&outcome, "viewtemplate.saved");
    assert!(message.contains("Plan 1:100"), "{message}");
    assert!(message.contains("WIREFRAME"), "{message}");
    assert!(message.contains("shadows on"), "{message}");
    assert!(message.contains("cast off"), "{message}");
    assert!(message.contains("1:100"), "{message}");
    assert!(message.contains("top 2400"), "{message}");
    assert!(message.contains("crop"), "{message}");
    assert!(message.contains("detail level medium"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0, "the table write records no undo step");
    let expected = ViewTemplates::new(vec![ViewTemplate::new_with_detail_level(
        "Plan 1:100",
        "WIREFRAME",
        true,
        false,
        Some("1:100".into()),
        Some(range(2400.0, true)),
        Some("medium".into()),
    )
    .unwrap()
    .with_filters(Some(Vec::new()))
    .unwrap()])
    .unwrap();
    assert_eq!(stored(&app), Some(expected));
    let snapshot = snapshot(&app);
    assert!(snapshot.has_view_templates());
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("table rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::json!("Plan 1:100"));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("WIREFRAME"));
    assert_eq!(rows[0]["shadows_enabled"], serde_json::json!(true));
    assert_eq!(rows[0]["shadows_cast"], serde_json::json!(false));
    assert_eq!(rows[0]["scale"], serde_json::json!("1:100"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("medium"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));
}

#[test]
fn save_without_range_or_scale_stores_nulls() {
    // A fresh fixture whose drawing has no scale and no display record keeps
    // both optional fields null.
    let builder = base_builder();
    let (mut app, mut session) = {
        let (a, s, _) = crate::tests::inquiry::app_from_builder(builder);
        (a, s)
    };
    let outcome = run(&mut app, &mut session, "SAVE", Some("Bare")).expect("SAVE");
    assert!(diagnostic_message(&outcome, "viewtemplate.saved").contains("unset"));
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .unwrap()
        .to_vec();
    assert_eq!(rows[0]["scale"], serde_json::json!(null));
    assert_eq!(rows[0]["view_range"], serde_json::json!(null));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("medium"));
    assert_eq!(rows[0]["filters"], serde_json::json!([]));
}

#[test]
fn saving_the_same_name_replaces_it_and_names_stay_sorted() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Zeta")).expect("Zeta");
    run(&mut app, &mut session, "SAVE", Some("Alpha")).expect("Alpha");
    session.view_extras.set_visual_style("XRAY").unwrap();
    let before = revision(&app);
    run(&mut app, &mut session, "SAVE", Some("Zeta")).expect("replace Zeta");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let table = stored(&app).expect("table");
    let names: Vec<&str> = table.templates.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zeta"]);
    assert_eq!(table.get("Zeta").unwrap().visual_style, "XRAY");
}

#[test]
fn saving_identical_content_is_a_noop() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Alpha")).expect("first");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Alpha")).expect("same");
    let message = diagnostic_message(&outcome, "viewtemplate.saved");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
}

#[test]
fn apply_restores_visual_style_view_range_shadows_and_scale() {
    let (mut app, mut session) = fixture();
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    set_view_range(&mut app, Some(range(2400.0, true)));
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE");
    // Move away from every captured value.
    session.view_extras.set_visual_style("SHADED").unwrap();
    set_view_range(&mut app, None);
    set_shadow_switches(&mut app, &mut session, false, true);
    set_scale(&mut app, &mut session, "1:50");
    assert!(!shadows(&app).enabled && shadows(&app).cast);
    assert_eq!(active_scale(&app).as_deref(), Some("1:50"));
    // APPLY restores everything.
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("Plan"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("shadows changed"), "{message}");
    assert!(message.contains("scale changed"), "{message}");
    assert!(message.contains("view range changed"), "{message}");
    assert_eq!(session.view_extras.visual_style.name(), "WIREFRAME");
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(2400.0, true))
    );
    assert!(shadows(&app).enabled);
    assert!(!shadows(&app).cast);
    assert_eq!(active_scale(&app).as_deref(), Some("1:100"));
}

#[test]
fn apply_with_no_document_change_writes_nothing() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert!(message.contains("shadows unchanged"), "{message}");
    assert!(message.contains("scale unchanged"), "{message}");
    assert_eq!(revision(&app), before);
    // A session-only change (visual style) is still not a document write.
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    let outcome = run(&mut app, &mut session, "APPLY", Some("Plan")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(revision(&app), before);
}

#[test]
fn apply_skips_the_view_range_when_the_active_viewport_is_missing() {
    let (mut app, mut session) = fixture();
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    set_view_range(&mut app, Some(range(2400.0, true)));
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE");
    let missing = ViewportId(99);
    let outcome = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document: DocumentId(1),
                viewport: missing,
                payload: payload("APPLY", Some("Plan")),
            },
        )
        .expect("APPLY with unknown viewport");
    assert_eq!(session.view_extras.visual_style.name(), "WIREFRAME");
    let applied = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(applied.contains("view range skipped"), "{applied}");
    let skipped = diagnostic_message(&outcome, "viewtemplate.view_range_skipped");
    assert!(skipped.contains("skipped"), "{skipped}");
}

#[test]
fn apply_refuses_an_unknown_scale_with_zero_changes() {
    let (mut app, mut session) = fixture();
    let mut database = seeded_builder();
    database
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new(
                "Bad",
                "WIREFRAME",
                false,
                true,
                Some("1:999".into()),
                Some(range(2400.0, true)),
            )
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(database.finish().unwrap());
    session.view_extras.set_visual_style("SHADED").unwrap();
    set_view_range(&mut app, Some(range(100.0, false)));
    let before = revision(&app);
    let shadow_before = shadows(&app);
    let error = run(&mut app, &mut session, "APPLY", Some("Bad")).expect_err("bad scale");
    assert!(
        format!("{error:?}").contains("viewtemplate.scale"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(session.view_extras.visual_style.name(), "SHADED");
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(100.0, false))
    );
    assert_eq!(shadows(&app), shadow_before);
    assert_eq!(active_scale(&app).as_deref(), Some("1:100"));
}

#[test]
fn save_with_an_unlisted_active_scale_stores_null_and_diagnoses() {
    let (mut app, mut session) = unlisted_fixture_with(unlisted_active_scale_builder());
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "SAVE", Some("Default")).expect("SAVE");
    let message = diagnostic_message(&outcome, "viewtemplate.saved");
    assert!(message.contains("scale unset"), "{message}");
    let unlisted = diagnostic_message(&outcome, "viewtemplate.scale_unlisted");
    assert!(unlisted.contains("1:1"), "{unlisted}");
    assert!(unlisted.contains("ACAD_SCALELIST"), "{unlisted}");
    assert!(unlisted.contains("Default"), "{unlisted}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("rows")
        .to_vec();
    assert_eq!(rows[0]["scale"], serde_json::json!(null));
    assert_eq!(active_scale(&app).as_deref(), Some("1:1"));
}

#[test]
fn save_and_apply_on_a_drawing_with_an_unlisted_active_scale_succeeds() {
    let (mut app, mut session) = unlisted_fixture_with(unlisted_active_scale_builder());
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    session.view_extras.set_detail_level("fine").unwrap();
    set_view_range(&mut app, Some(range(2400.0, true)));
    let saved = run(&mut app, &mut session, "SAVE", Some("Default")).expect("SAVE");
    assert!(saved
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "viewtemplate.scale_unlisted"));
    assert_eq!(
        stored(&app).unwrap().get("Default").unwrap().scale,
        None,
        "an unlisted active scale is not captured"
    );
    // Move away from every captured value.
    session.view_extras.set_visual_style("SHADED").unwrap();
    session.view_extras.set_detail_level("medium").unwrap();
    set_view_range(&mut app, None);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Default")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale not recorded"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("detail level changed"), "{message}");
    assert!(message.contains("view range changed"), "{message}");
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(active_scale(&app).as_deref(), Some("1:1"));
    assert_eq!(session.view_extras.visual_style.name(), "WIREFRAME");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Fine);
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(2400.0, true))
    );
}

#[test]
fn apply_old_template_with_unlisted_active_scale_equal_to_active_succeeds() {
    let mut builder = unlisted_active_scale_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new_with_detail_level(
                "Legacy",
                "WIREFRAME",
                false,
                false,
                Some("1:1".into()),
                Some(range(2400.0, true)),
                Some("fine".into()),
            )
            .unwrap()
            .with_filters(Some(Vec::new()))
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let (mut app, mut session) = unlisted_fixture_with(builder);
    session.view_extras.set_visual_style("SHADED").unwrap();
    session.view_extras.set_detail_level("coarse").unwrap();
    set_view_range(&mut app, None);
    let before = revision(&app);
    let undo = undo_depth(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Legacy")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale unchanged"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("detail level changed"), "{message}");
    assert!(message.contains("view range changed"), "{message}");
    assert!(message.contains("filters applied 0 filter(s)"), "{message}");
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(
        revision(&app),
        before,
        "the equal-active scale writes nothing"
    );
    assert_eq!(undo_depth(&app), undo);
    let active = app.workspace.documents[&DocumentId(1)]
        .drawing
        .active_annotation_scale()
        .expect("active scale");
    assert_eq!(active.name, "1:1");
    assert_eq!(active.value, 1.0);
    assert!(!active.named, "the header scale is still unlisted");
    assert_eq!(session.view_extras.visual_style.name(), "WIREFRAME");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Fine);
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(2400.0, true))
    );
}

#[test]
fn apply_refuses_an_unlisted_scale_that_is_not_the_active_scale_with_zero_changes() {
    let mut builder = unlisted_active_scale_builder();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new_with_detail_level(
                "Stale",
                "WIREFRAME",
                false,
                false,
                Some("1:999".into()),
                Some(range(2400.0, true)),
                Some("fine".into()),
            )
            .unwrap()
            .with_filters(Some(Vec::new()))
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let (mut app, mut session) = unlisted_fixture_with(builder);
    session.view_extras.set_visual_style("SHADED").unwrap();
    session.view_extras.set_detail_level("coarse").unwrap();
    set_view_range(&mut app, Some(range(100.0, false)));
    let before = revision(&app);
    let undo = undo_depth(&app);
    let shadow_before = shadows(&app);
    let error = run(&mut app, &mut session, "APPLY", Some("Stale"))
        .expect_err("an unlisted scale unequal to the active scale refuses");
    assert!(
        format!("{error:?}").contains("viewtemplate.scale"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), undo);
    assert_eq!(shadows(&app), shadow_before);
    assert_eq!(active_scale(&app).as_deref(), Some("1:1"));
    assert_eq!(session.view_extras.visual_style.name(), "SHADED");
    assert_eq!(session.view_extras.detail_level(), DetailLevel::Coarse);
    assert_eq!(
        app.workspace.viewports[&ViewportId(1)].view_range,
        Some(range(100.0, false))
    );
}

#[test]
fn apply_resolves_a_listed_scale_on_a_drawing_with_an_unlisted_active_scale() {
    let mut builder = base_builder();
    builder
        .insert_scale(Scale {
            id: ScaleId(1),
            name: "1:100".into(),
            paper_units: 1.0,
            drawing_units: 100.0,
        })
        .unwrap();
    builder.set_active_annotation_scale("1:1", 1.0).unwrap();
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new(
                "Listed",
                "SHADED",
                false,
                false,
                Some("1:100".into()),
                None,
            )
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    let (mut app, mut session) = unlisted_fixture_with(builder);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Listed")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale changed"), "{message}");
    assert!(message.contains("shadows unchanged"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let active = app.workspace.documents[&DocumentId(1)]
        .drawing
        .active_annotation_scale()
        .expect("active scale");
    assert_eq!(active.name, "1:100");
    assert_eq!(active.value, 0.01);
    assert!(active.named, "the listed scale resolves in the table");
}

#[test]
fn delete_removes_rows_and_drops_an_empty_table() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Alpha")).expect("Alpha");
    run(&mut app, &mut session, "SAVE", Some("Beta")).expect("Beta");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "DELETE", Some("Alpha")).expect("DELETE Alpha");
    let message = diagnostic_message(&outcome, "viewtemplate.deleted");
    assert!(message.contains("Alpha"), "{message}");
    assert!(message.contains("1 template"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let table = stored(&app).expect("one row remains");
    assert_eq!(table.names(), vec!["Beta".to_string()]);
    let before = revision(&app);
    run(&mut app, &mut session, "DELETE", Some("Beta")).expect("DELETE Beta");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored(&app), None);
    assert!(snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .is_none());
    let error = run(&mut app, &mut session, "DELETE", Some("Beta")).expect_err("missing");
    assert!(
        format!("{error:?}").contains("viewtemplate.not_found"),
        "{error:?}"
    );
}

#[test]
fn list_reports_the_stored_names_in_order() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Zeta")).expect("Zeta");
    run(&mut app, &mut session, "SAVE", Some("Alpha")).expect("Alpha");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "LIST", None).expect("LIST");
    let message = diagnostic_message(&outcome, "viewtemplate.listed");
    assert!(message.contains("2 template"), "{message}");
    assert!(message.contains("Alpha, Zeta"), "{message}");
    assert_eq!(revision(&app), before, "LIST is read-only");
    // The lowercase action word is accepted.
    let outcome = run(&mut app, &mut session, "list", None).expect("lowercase list");
    assert!(diagnostic_message(&outcome, "viewtemplate.listed").contains("Alpha, Zeta"));
}

#[test]
fn invalid_names_actions_and_payloads_are_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Seed")).expect("seed");
    let before = revision(&app);
    let entities = super::bim_r1_foundation::entity_count(&app);
    let undo = undo_depth(&app);
    let before_table = stored(&app);

    let too_long = "a".repeat(65);
    for name in ["", "   ", "bad\nname", too_long.as_str()] {
        let error = run(&mut app, &mut session, "SAVE", Some(name)).expect_err("bad name");
        assert!(
            format!("{error:?}").contains("viewtemplate.name"),
            "{name:?}: {error:?}"
        );
    }
    for action in ["RENAME", "SAVEX", ""] {
        let error = run(&mut app, &mut session, action, Some("Seed")).expect_err("bad action");
        assert!(
            format!("{error:?}").contains("viewtemplate.action"),
            "{action:?}: {error:?}"
        );
    }
    let error = run(&mut app, &mut session, "SAVE", None).expect_err("missing name");
    assert!(
        format!("{error:?}").contains("viewtemplate.payload"),
        "{error:?}"
    );
    let error = run(&mut app, &mut session, "LIST", Some("Seed")).expect_err("LIST name");
    assert!(
        format!("{error:?}").contains("viewtemplate.payload"),
        "{error:?}"
    );
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(
        format!("{error:?}").contains("viewtemplate.payload"),
        "{error:?}"
    );
    let error = run(&mut app, &mut session, "APPLY", Some("Missing")).expect_err("missing");
    assert!(
        format!("{error:?}").contains("viewtemplate.not_found"),
        "{error:?}"
    );

    assert_eq!(revision(&app), before);
    assert_eq!(super::bim_r1_foundation::entity_count(&app), entities);
    assert_eq!(undo_depth(&app), undo);
    assert_eq!(stored(&app), before_table);
}

#[test]
fn a_refusal_on_a_fresh_document_writes_no_table() {
    let (mut app, mut session) = fixture();
    let error = run(&mut app, &mut session, "SAVE", Some("  ")).expect_err("blank name");
    assert!(
        format!("{error:?}").contains("viewtemplate.name"),
        "{error:?}"
    );
    assert_eq!(stored(&app), None);
    assert_eq!(revision(&app), Revision(0));
}

#[test]
fn the_view_template_table_round_trips_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(seeded_builder().finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document,
                viewport: host.viewport_id,
                payload: payload("SAVE", Some("Plan")),
            },
        )
        .expect("VIEWTEMPLATE SAVE");
    host.session.view_extras.set_visual_style("XRAY").unwrap();
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document,
                viewport: host.viewport_id,
                payload: payload("SAVE", Some("Model")),
            },
        )
        .expect("VIEWTEMPLATE SAVE second");

    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], serde_json::json!("Model"));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("XRAY"));
    assert_eq!(rows[1]["name"], serde_json::json!("Plan"));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewtemplates.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .view_templates()
        .expect("reloaded table");
    assert_eq!(
        loaded.names(),
        vec!["Model".to_string(), "Plan".to_string()]
    );
    assert_eq!(loaded.get("Plan").unwrap().visual_style, "SHADED");
}

#[test]
fn malformed_view_template_rows_are_refused_at_load() {
    let (mut app, mut session) = fixture();
    run(&mut app, &mut session, "SAVE", Some("Plan")).expect("seed");
    let db_snapshot = snapshot(&app);
    let row = db_snapshot.tables.get(TableKind::ViewTemplates).unwrap()[0].clone();

    let mut empty_table = snapshot(&app);
    empty_table.tables.set(TableKind::ViewTemplates, Vec::new());
    let error = DrawingDatabase::from_snapshot(&empty_table).expect_err("empty table");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );

    let mut extra = snapshot(&app);
    let mut bad_row = row.clone();
    bad_row
        .as_object_mut()
        .unwrap()
        .insert("extra".into(), serde_json::json!(1));
    extra.tables.set(TableKind::ViewTemplates, vec![bad_row]);
    let error = DrawingDatabase::from_snapshot(&extra).expect_err("unknown field");
    assert!(
        format!("{error:?}").contains("tables/view-templates.json"),
        "{error:?}"
    );
}
