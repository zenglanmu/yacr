//! Round-22 BIM view-template active filters: `VIEWFILTER APPLY|CLEAR|DELETE`
//! tracks the session active view-filter names (`session.active_view_filters`,
//! projected as `cad_status.activeViewFilters`), `VIEWTEMPLATE SAVE` captures
//! that list in the optional `filters` row field (`tables/view-templates.json`,
//! `.ymodel` minor 113), and `VIEWTEMPLATE APPLY` pre-validates every name
//! against the drawing `tables/view-filters.json`, hides the matching BIM
//! elements (same `ViewFilter::matches` semantics as `VIEWFILTER APPLY`), and
//! replaces the session active list. Old template rows without `filters` stay
//! readable and leave the active list and hidden set untouched.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimSource, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Scale,
    TableKind, ViewFilter, ViewFilters, ViewTemplate, ViewTemplates,
};
use cad_domain::display::{DisplaySettings, ShadowSettings};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, ScaleId,
    SemanticGeometry, SpaceId, ViewCrop, ViewRange,
};
use std::sync::Arc;

fn view_template_payload(action: &str, name: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ViewTemplate(ViewTemplateInput {
        action: action.to_string(),
        name: name.map(str::to_string),
    }))
}

fn view_template(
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
            payload: view_template_payload(action, name),
        },
    )
}

fn view_filter_payload(action: &str, name: Option<&str>, category: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ViewFilter(ViewFilterInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        category: category.map(str::to_string),
        parameter: None,
        value: None,
    }))
}

fn view_filter(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: Option<&str>,
    category: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::ViewFilter,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: view_filter_payload(action, name, category),
        },
    )
}

fn line(id: EntityId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id.0 as i64,
    }
}

fn bim_element(category: Option<&str>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: None,
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn range(top: f64) -> ViewRange {
    ViewRange {
        top,
        cut: top / 2.0,
        bottom: 0.0,
        depth: -top / 2.0,
        crop: Some(ViewCrop {
            min_x: -100.0,
            min_y: -100.0,
            max_x: 100.0,
            max_y: 100.0,
        }),
    }
}

/// A seeded drawing with two scales, shadows enabled, an active `1:100` scale
/// and three BIM elements (entity 1 `IfcWall`, entity 2 `IfcDoor`, entity 3 no
/// category) plus a plain non-BIM line (entity 4).
fn seeded_bim_builder() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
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
    for (id, category) in [
        (EntityId(1), Some("IfcWall")),
        (EntityId(2), Some("IfcDoor")),
        (EntityId(3), None),
    ] {
        builder.insert_entity(line(id)).unwrap();
        builder.set_entity_bim(id, bim_element(category)).unwrap();
    }
    builder.insert_entity(line(EntityId(4))).unwrap();
    builder
}

fn fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(seeded_bim_builder());
    (app, session)
}

fn fixture_with_builder(builder: DrawingDatabaseBuilder) -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn stored_templates(app: &Application) -> Option<ViewTemplates> {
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

fn model_ref(entity: EntityId) -> cad_domain::SelectionRef {
    crate::selection::model_ref(DocumentId(1), entity)
}

fn active(session: &SessionState) -> Vec<String> {
    session.active_view_filters.clone()
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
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

fn add_filter(app: &mut Application, session: &mut SessionState, name: &str, category: &str) {
    view_filter(app, session, "ADD", Some(name), Some(category)).expect("VIEWFILTER ADD");
}

fn apply_filter(app: &mut Application, session: &mut SessionState, name: &str) {
    view_filter(app, session, "APPLY", Some(name), None).expect("VIEWFILTER APPLY");
}

#[test]
fn view_filter_apply_tracks_active_names_even_with_zero_matches() {
    let (mut app, mut session) = fixture();
    add_filter(&mut app, &mut session, "Walls", "IfcWall");
    add_filter(&mut app, &mut session, "Roofs", "IfcRoof");
    assert!(active(&session).is_empty(), "ADD never activates a filter");
    view_filter(&mut app, &mut session, "LIST", None, None).expect("LIST");
    assert!(active(&session).is_empty(), "LIST never activates a filter");

    let before = revision(&app);
    let outcome = view_filter(&mut app, &mut session, "APPLY", Some("Roofs"), None)
        .expect("APPLY with zero matches");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("matched 0"), "{message}");
    assert!(message.contains("newly hidden 0"), "{message}");
    assert!(
        message.contains("active 1"),
        "the message names the active count: {message}"
    );
    assert_eq!(revision(&app), before, "APPLY writes no document state");
    assert_eq!(active(&session), strings(&["Roofs"]));
    assert!(session.hidden_entities.is_empty());

    apply_filter(&mut app, &mut session, "Walls");
    assert_eq!(active(&session), strings(&["Roofs", "Walls"]));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(4))));

    // Applying an already active name keeps a single sorted entry.
    apply_filter(&mut app, &mut session, "Walls");
    assert_eq!(active(&session), strings(&["Roofs", "Walls"]));

    // A refused APPLY leaves the active list unchanged.
    let error = view_filter(&mut app, &mut session, "APPLY", Some("Missing"), None)
        .expect_err("missing filter refuses");
    assert!(format!("{error:?}").contains("viewfilter.not_found"));
    assert_eq!(active(&session), strings(&["Roofs", "Walls"]));
    assert_eq!(revision(&app), before);

    // DELETE removes the deleted name from the active list (no hidden undo).
    view_filter(&mut app, &mut session, "DELETE", Some("Roofs"), None).expect("DELETE Roofs");
    assert_eq!(active(&session), strings(&["Walls"]));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));

    // CLEAR empties both the hidden set and the active list.
    let before_clear = revision(&app);
    let outcome = view_filter(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    let message = diagnostic_message(&outcome, "viewfilter.cleared");
    assert!(message.contains("cleared 1"), "{message}");
    assert!(message.contains("1 active filter(s)"), "{message}");
    assert!(session.hidden_entities.is_empty());
    assert!(active(&session).is_empty());
    assert_eq!(
        revision(&app),
        before_clear,
        "CLEAR writes no document state"
    );
}

#[test]
fn viewtemplate_save_captures_active_filters_with_the_other_fields() {
    let (mut app, mut session) = fixture();
    add_filter(&mut app, &mut session, "Zeta", "*");
    add_filter(&mut app, &mut session, "Alpha", "IfcWall");
    apply_filter(&mut app, &mut session, "Zeta");
    apply_filter(&mut app, &mut session, "Alpha");
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    session.view_extras.set_detail_level("fine").unwrap();
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .view_range = Some(range(2400.0));

    view_template(&mut app, &mut session, "SAVE", Some("Plan")).expect("SAVE Plan");
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows")
        .to_vec();
    assert_eq!(rows[0]["name"], serde_json::json!("Plan"));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("WIREFRAME"));
    assert_eq!(rows[0]["shadows_enabled"], serde_json::json!(true));
    assert_eq!(rows[0]["shadows_cast"], serde_json::json!(false));
    assert_eq!(rows[0]["scale"], serde_json::json!("1:100"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));
    assert_eq!(rows[0]["filters"], serde_json::json!(["Alpha", "Zeta"]));
    assert_eq!(rows[0]["view_range"]["top"], serde_json::json!(2400.0));
    assert!(snapshot(&app).has_view_template_filters());
    assert_eq!(
        stored_templates(&app).unwrap().get("Plan").unwrap().filters,
        Some(strings(&["Alpha", "Zeta"]))
    );

    // An identical SAVE (including filters) is a no-op.
    let before = revision(&app);
    let outcome = view_template(&mut app, &mut session, "SAVE", Some("Plan")).expect("same SAVE");
    assert!(diagnostic_message(&outcome, "viewtemplate.saved").contains("nothing was written"));
    assert_eq!(revision(&app), before);

    // Changing only the active filters is a real table write.
    view_filter(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    view_template(&mut app, &mut session, "SAVE", Some("Plan")).expect("changed filters");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows")
        .to_vec();
    assert_eq!(rows[0]["filters"], serde_json::json!([]));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("WIREFRAME"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));

    // A fresh save with no active filter still writes the key as an empty array.
    view_template(&mut app, &mut session, "SAVE", Some("Bare")).expect("SAVE Bare");
    let table = stored_templates(&app).expect("table");
    assert_eq!(
        table.get("Plan").unwrap().filters,
        Some(Vec::new()),
        "SAVE always records filters, even empty"
    );
    assert_eq!(
        table.get("Bare").unwrap().filters,
        Some(Vec::new()),
        "a fresh save records an empty filters array"
    );
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows")
        .to_vec();
    assert_eq!(rows[1]["filters"], serde_json::json!([]));
}

#[test]
fn viewtemplate_apply_hides_matches_and_replaces_the_active_filter_list() {
    let (mut app, mut session) = fixture();
    add_filter(&mut app, &mut session, "Walls", "IfcWall");
    add_filter(&mut app, &mut session, "Doors", "IfcDoor");
    apply_filter(&mut app, &mut session, "Walls");
    view_template(&mut app, &mut session, "SAVE", Some("Walls")).expect("SAVE Walls");
    view_filter(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    assert!(session.hidden_entities.is_empty());
    assert!(active(&session).is_empty());

    // Pre-existing hiding from another filter must survive the template APPLY:
    // the hidden set is additive, while the active list is replaced.
    apply_filter(&mut app, &mut session, "Doors");
    assert!(session.hidden_entities.contains(&model_ref(EntityId(2))));
    let before = revision(&app);
    let outcome =
        view_template(&mut app, &mut session, "APPLY", Some("Walls")).expect("APPLY Walls");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(
        message.contains(
            "filters applied 1 filter(s), matched 1, newly hidden 1; existing hidden entities \
             are not cleared"
        ),
        "{message}"
    );
    assert_eq!(revision(&app), before, "APPLY writes no document state");
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(
        session.hidden_entities.contains(&model_ref(EntityId(2))),
        "the template APPLY does not un-hide previously hidden entities"
    );
    assert_eq!(
        active(&session),
        strings(&["Walls"]),
        "the active list is replaced with the template's list"
    );

    // A template with an empty filter list clears the active list while leaving
    // the hidden set alone (no un-hide).
    view_filter(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR again");
    view_template(&mut app, &mut session, "SAVE", Some("NoFilters")).expect("SAVE NoFilters");
    apply_filter(&mut app, &mut session, "Doors");
    apply_filter(&mut app, &mut session, "Walls");
    assert_eq!(active(&session), strings(&["Doors", "Walls"]));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(2))));
    let outcome =
        view_template(&mut app, &mut session, "APPLY", Some("NoFilters")).expect("APPLY NoFilters");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(
        message.contains("filters applied 0 filter(s), matched 0, newly hidden 0"),
        "{message}"
    );
    assert!(active(&session).is_empty());
    assert!(
        session.hidden_entities.contains(&model_ref(EntityId(1)))
            && session.hidden_entities.contains(&model_ref(EntityId(2))),
        "an empty template filters array does not un-hide existing entities"
    );

    // CLEAR is the way to drop the whole session hidden set.
    view_filter(&mut app, &mut session, "CLEAR", None, None).expect("final CLEAR");
    assert!(session.hidden_entities.is_empty());
    assert!(active(&session).is_empty());
}

#[test]
fn viewtemplate_with_an_unlisted_active_scale_still_applies_filters_and_other_fields() {
    let mut builder = seeded_bim_builder();
    builder.set_active_annotation_scale("1:1", 1.0).unwrap();
    let (mut app, mut session) = fixture_with_builder(builder);
    add_filter(&mut app, &mut session, "Walls", "IfcWall");
    apply_filter(&mut app, &mut session, "Walls");
    session.view_extras.set_visual_style("WIREFRAME").unwrap();
    session.view_extras.set_detail_level("fine").unwrap();
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .view_range = Some(range(2400.0));

    let outcome = view_template(&mut app, &mut session, "SAVE", Some("Default")).expect("SAVE");
    let unlisted = diagnostic_message(&outcome, "viewtemplate.scale_unlisted");
    assert!(unlisted.contains("1:1"), "{unlisted}");
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows")
        .to_vec();
    assert_eq!(rows[0]["scale"], serde_json::json!(null));
    assert_eq!(rows[0]["visual_style"], serde_json::json!("WIREFRAME"));
    assert_eq!(rows[0]["detail_level"], serde_json::json!("fine"));
    assert_eq!(rows[0]["filters"], serde_json::json!(["Walls"]));

    // Move away from every captured session/workspace value.
    view_filter(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    session.view_extras.set_visual_style("SHADED").unwrap();
    session.view_extras.set_detail_level("medium").unwrap();
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .view_range = None;
    assert!(session.hidden_entities.is_empty());
    assert!(active(&session).is_empty());

    let before = revision(&app);
    let outcome = view_template(&mut app, &mut session, "APPLY", Some("Default")).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("scale not recorded"), "{message}");
    assert!(message.contains("visual style changed"), "{message}");
    assert!(message.contains("detail level changed"), "{message}");
    assert!(message.contains("view range changed"), "{message}");
    assert!(
        message.contains("filters applied 1 filter(s), matched 1, newly hidden 1"),
        "{message}"
    );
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
        Some(range(2400.0))
    );
    assert_eq!(active(&session), strings(&["Walls"]));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
}

#[test]
fn an_old_template_without_filters_leaves_active_and_hidden_unchanged() {
    let mut builder = seeded_bim_builder();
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
    let (mut app, mut session) = fixture_with_builder(builder);
    add_filter(&mut app, &mut session, "Walls", "IfcWall");
    apply_filter(&mut app, &mut session, "Walls");
    session.view_extras.set_detail_level("fine").unwrap();
    let rows = snapshot(&app)
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows")
        .to_vec();
    assert!(rows[0].get("filters").is_none(), "{:?}", rows[0]);
    assert!(!snapshot(&app).has_view_template_filters());

    let before = revision(&app);
    let outcome =
        view_template(&mut app, &mut session, "APPLY", Some("Legacy")).expect("APPLY Legacy");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(
        message.contains("filters skipped (not recorded)"),
        "{message}"
    );
    assert!(
        message.contains("no document state was written"),
        "{message}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(active(&session), strings(&["Walls"]));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
}

fn missing_filter_builder(with_filter_table: bool) -> DrawingDatabaseBuilder {
    let mut builder = seeded_bim_builder();
    if with_filter_table {
        builder
            .set_view_filters(Some(
                ViewFilters::new(vec![ViewFilter::new("Walls", "IfcWall").unwrap()]).unwrap(),
            ))
            .unwrap();
    }
    builder
        .set_view_templates(Some(
            ViewTemplates::new(vec![ViewTemplate::new_with_detail_level(
                "Broken",
                "WIREFRAME",
                false,
                true,
                Some("1:50".into()),
                Some(range(900.0)),
                Some("fine".into()),
            )
            .unwrap()
            .with_filters(Some(vec!["Missing".into()]))
            .unwrap()])
            .unwrap(),
        ))
        .unwrap();
    builder
}

#[test]
fn viewtemplate_apply_refuses_a_missing_filter_with_zero_state_changes() {
    for with_filter_table in [true, false] {
        let (mut app, mut session) =
            fixture_with_builder(missing_filter_builder(with_filter_table));
        if with_filter_table {
            add_filter(&mut app, &mut session, "Walls", "IfcWall");
            apply_filter(&mut app, &mut session, "Walls");
        }
        // A stale template row (the filter row was renamed or deleted in a
        // reopened file) must refuse before any shadow/scale/style write.
        let before = revision(&app);
        let undo = undo_depth(&app);
        let shadow_before = shadows(&app);
        let range_before = app.workspace.viewports[&ViewportId(1)].view_range;
        let hidden_before = session.hidden_entities.len();
        let active_before = active(&session);
        let error = view_template(&mut app, &mut session, "APPLY", Some("Broken"))
            .expect_err("missing filter refuses");
        assert!(
            format!("{error:?}").contains("viewtemplate.filter_missing"),
            "{error:?}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), undo);
        assert_eq!(shadows(&app), shadow_before);
        assert_eq!(active_scale(&app).as_deref(), Some("1:100"));
        assert_eq!(session.view_extras.visual_style.name(), "SHADED");
        assert_eq!(session.view_extras.detail_level(), DetailLevel::Medium);
        assert_eq!(
            app.workspace.viewports[&ViewportId(1)].view_range,
            range_before
        );
        assert_eq!(session.hidden_entities.len(), hidden_before);
        assert_eq!(active(&session), active_before);
    }
}

#[test]
fn viewtemplate_filters_round_trip_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(seeded_bim_builder().finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: view_filter_payload("ADD", Some("Walls"), Some("IfcWall")),
            },
        )
        .expect("VIEWFILTER ADD");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: view_filter_payload("APPLY", Some("Walls"), None),
            },
        )
        .expect("VIEWFILTER APPLY");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document,
                viewport: host.viewport_id,
                payload: view_template_payload("SAVE", Some("Plan")),
            },
        )
        .expect("VIEWTEMPLATE SAVE");

    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot.has_view_template_filters());
    let rows = snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(rows[0]["filters"], serde_json::json!(["Walls"]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewtemplates-filters.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .view_templates()
        .expect("reloaded table");
    assert_eq!(
        loaded.get("Plan").unwrap().filters,
        Some(strings(&["Walls"]))
    );
    // Applying the reopened template hides the matching element and replaces
    // the fresh session's active filter list.
    let outcome = reopened
        .application
        .execute(
            &mut reopened.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewTemplate,
                document: reopened.document_id,
                viewport: reopened.viewport_id,
                payload: view_template_payload("APPLY", Some("Plan")),
            },
        )
        .expect("VIEWTEMPLATE APPLY after reopen");
    let message = diagnostic_message(&outcome, "viewtemplate.applied");
    assert!(message.contains("filters applied 1 filter(s)"), "{message}");
    assert_eq!(reopened.session.active_view_filters, strings(&["Walls"]));
    assert!(reopened
        .session
        .hidden_entities
        .contains(&crate::selection::model_ref(
            reopened.document_id,
            EntityId(1)
        )));
}
