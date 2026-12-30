//! Round-17 BIM view filter parameter conditions: `VIEWFILTER ADD <name>
//! <category> PARAM <parameter> <value...>`, APPLY property matching and the
//! minor-110 row schema.
//!
//! Category-only filters and the pre-110 row format keep working; the condition
//! matches a pset property whose key equals the parameter exactly and whose
//! value text equals the value after trimming.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::undo_depth;
use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DrawingDatabase, DrawingDatabaseBuilder, Layer, TableKind, ViewFilter, ViewFilters,
};
use cad_domain::{DocumentId, EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use std::sync::Arc;

fn parameter_payload(
    action: &str,
    name: Option<&str>,
    category: Option<&str>,
    parameter: Option<&str>,
    value: Option<&str>,
) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ViewFilter(ViewFilterInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        category: category.map(str::to_string),
        parameter: parameter.map(str::to_string),
        value: value.map(str::to_string),
    }))
}

fn run_parameter(
    app: &mut Application,
    session: &mut SessionState,
    action: &str,
    name: Option<&str>,
    category: Option<&str>,
    parameter: Option<&str>,
    value: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::ViewFilter,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: parameter_payload(action, name, category, parameter, value),
        },
    )
}

fn run(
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
            payload: parameter_payload(action, name, category, None, None),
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

fn bim_element_with_psets(
    category: Option<&str>,
    psets: Vec<(&str, Vec<(&str, BimValue)>)>,
) -> BimElement {
    let mut element = bim_element(category);
    element.psets = psets
        .into_iter()
        .map(|(name, properties)| BimPropertySet {
            name: name.into(),
            properties: properties
                .into_iter()
                .map(|(name, value)| BimProperty {
                    name: name.into(),
                    value,
                })
                .collect(),
        })
        .collect();
    element
}

fn empty_builder() -> DrawingDatabaseBuilder {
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

/// * entity 1: `IfcWall`, `FireRating = "2h"`, `Storeys = 2` (integer)
/// * entity 2: `IfcWall`, `FireRating = "1h"`, `Storeys = 3`
/// * entity 3: `IfcDoor`, `FireRating = "2h"`
/// * entity 4: `IfcWall` with no psets
/// * entity 5: `IfcSlab`, `FireRating = " 2h "` (padded), `Height = 3.5` (real)
/// * entity 6: a plain non-BIM line
fn parameter_builder() -> DrawingDatabaseBuilder {
    let mut builder = empty_builder();
    let rows: Vec<(EntityId, Option<&str>, Vec<(&str, Vec<(&str, BimValue)>)>)> = vec![
        (
            EntityId(1),
            Some("IfcWall"),
            vec![(
                "Pset_WallCommon",
                vec![
                    ("FireRating", BimValue::Text("2h".into())),
                    ("Storeys", BimValue::Integer(2)),
                ],
            )],
        ),
        (
            EntityId(2),
            Some("IfcWall"),
            vec![(
                "Pset_WallCommon",
                vec![
                    ("FireRating", BimValue::Text("1h".into())),
                    ("Storeys", BimValue::Integer(3)),
                ],
            )],
        ),
        (
            EntityId(3),
            Some("IfcDoor"),
            vec![(
                "Pset_Door",
                vec![("FireRating", BimValue::Text("2h".into()))],
            )],
        ),
        (EntityId(4), Some("IfcWall"), Vec::new()),
        (
            EntityId(5),
            Some("IfcSlab"),
            vec![(
                "Pset_Slab",
                vec![
                    ("FireRating", BimValue::Text(" 2h ".into())),
                    (
                        "Height",
                        BimValue::Real {
                            value: 3.5,
                            ifc_type: None,
                            unit: Some("m".into()),
                        },
                    ),
                ],
            )],
        ),
    ];
    for (id, category, psets) in rows {
        builder.insert_entity(line(id)).unwrap();
        builder
            .set_entity_bim(id, bim_element_with_psets(category, psets))
            .unwrap();
    }
    builder.insert_entity(line(EntityId(6))).unwrap();
    builder
}

fn fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(empty_builder());
    (app, session)
}

fn parameter_fixture() -> (Application, SessionState) {
    let (app, session, _) = crate::tests::inquiry::app_from_builder(parameter_builder());
    (app, session)
}

fn stored(app: &Application) -> Option<ViewFilters> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .view_filters()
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

#[test]
fn add_with_param_creates_updates_and_identical_content_is_a_noop() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("2h"),
    )
    .expect("ADD with PARAM");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("Fire walls"), "{message}");
    assert!(message.contains("parameter=FireRating"), "{message}");
    assert!(message.contains("value=2h"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 0);
    let table = stored(&app).expect("table");
    let row = table.get("Fire walls").expect("row");
    assert_eq!(row.category, "IfcWall");
    assert_eq!(row.parameter.as_deref(), Some("FireRating"));
    assert_eq!(row.value.as_deref(), Some("2h"));
    assert_eq!(
        snapshot(&app)
            .tables
            .get(TableKind::ViewFilters)
            .expect("rows")[0],
        serde_json::json!({
            "name": "Fire walls",
            "category": "IfcWall",
            "parameter": "FireRating",
            "value": "2h"
        })
    );
    // Re-adding identical content (including the condition) is a no-op.
    let before = revision(&app);
    let outcome = run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("2h"),
    )
    .expect("same ADD");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(revision(&app), before);
    // Replacing the condition with a different value updates the row.
    let outcome = run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("1h"),
    )
    .expect("replace value");
    let message = diagnostic_message(&outcome, "viewfilter.added");
    assert!(message.contains("updated"), "{message}");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let row = stored(&app).unwrap().get("Fire walls").cloned().unwrap();
    assert_eq!(row.value.as_deref(), Some("1h"));
    // Replacing a condition row with a category-only row drops the condition.
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
    )
    .expect("replace with category-only");
    let row = stored(&app).unwrap().get("Fire walls").cloned().unwrap();
    assert_eq!(row.parameter, None);
    assert_eq!(row.value, None);
    assert_eq!(
        row.to_json(),
        serde_json::json!({ "name": "Fire walls", "category": "IfcWall" })
    );
}

#[test]
fn add_with_param_trims_parameter_and_value_and_list_reports_them() {
    let (mut app, mut session) = fixture();
    run_parameter(
        &mut app,
        &mut session,
        "add",
        Some("  Fire walls  "),
        Some("IfcWall"),
        Some("  FireRating  "),
        Some("  2h  "),
    )
    .expect("padded PARAM");
    let table = stored(&app).expect("table");
    let row = table.get("Fire walls").expect("trimmed name");
    assert_eq!(row.category, "IfcWall");
    assert_eq!(row.parameter.as_deref(), Some("FireRating"));
    assert_eq!(row.value.as_deref(), Some("2h"));
    let outcome = run(&mut app, &mut session, "LIST", None, None).expect("LIST");
    let message = diagnostic_message(&outcome, "viewfilter.listed");
    assert!(
        message.contains("Fire walls (IfcWall, parameter=FireRating, value=2h)"),
        "{message}"
    );
}

#[test]
fn apply_with_parameter_condition_matches_only_elements_with_the_property() {
    let (mut app, mut session) = parameter_fixture();
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("2h"),
    )
    .expect("ADD");
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, "APPLY", Some("Fire walls"), None).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("parameter=FireRating"), "{message}");
    assert!(message.contains("value=2h"), "{message}");
    assert!(message.contains("matched 1"), "{message}");
    assert!(message.contains("hidden 1"), "{message}");
    assert!(message.contains("newly hidden 1"), "{message}");
    assert_eq!(revision(&app), before);
    // Entity 1 is IfcWall with FireRating 2h.
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    // Entity 2 is IfcWall but FireRating 1h.
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(2))));
    // Entity 3 has FireRating 2h but is IfcDoor.
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(3))));
    // Entity 4 is IfcWall with no psets.
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(4))));
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
}

#[test]
fn apply_with_parameter_condition_trims_value_text_and_is_case_sensitive() {
    let (mut app, mut session) = parameter_fixture();
    // The stored text of entity 5 is padded " 2h " and the filter value is
    // padded too; the app trims the stored condition and matching trims the
    // element's value text, so entity 1, 3 and 5 match under the wildcard.
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Any fire"),
        Some("*"),
        Some("FireRating"),
        Some("  2h  "),
    )
    .expect("ADD wildcard + condition");
    assert_eq!(
        stored(&app)
            .unwrap()
            .get("Any fire")
            .unwrap()
            .value
            .as_deref(),
        Some("2h")
    );
    let outcome = run(&mut app, &mut session, "APPLY", Some("Any fire"), None).expect("APPLY");
    let message = diagnostic_message(&outcome, "viewfilter.applied");
    assert!(message.contains("matched 3"), "{message}");
    for entity in [EntityId(1), EntityId(3), EntityId(5)] {
        assert!(
            session.hidden_entities.contains(&model_ref(entity)),
            "entity {} matches the wildcard condition",
            entity.0
        );
    }
    for entity in [EntityId(2), EntityId(4), EntityId(6)] {
        assert!(
            !session.hidden_entities.contains(&model_ref(entity)),
            "entity {} does not match",
            entity.0
        );
    }
    assert_eq!(outcome.objects, vec![ObjectId(1), ObjectId(3), ObjectId(5)]);
    run(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    // The parameter key is case-sensitive.
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Wrong key case"),
        Some("IfcWall"),
        Some("firerating"),
        Some("2h"),
    )
    .expect("ADD wrong key case");
    let outcome = run(
        &mut app,
        &mut session,
        "APPLY",
        Some("Wrong key case"),
        None,
    )
    .expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 0"));
    // The value is case-sensitive.
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Wrong value case"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("2H"),
    )
    .expect("ADD wrong value case");
    let outcome = run(
        &mut app,
        &mut session,
        "APPLY",
        Some("Wrong value case"),
        None,
    )
    .expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 0"));
    assert!(session.hidden_entities.is_empty());
}

#[test]
fn apply_with_parameter_condition_matches_integer_and_real_value_text() {
    let (mut app, mut session) = parameter_fixture();
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Two storeys"),
        Some("IfcWall"),
        Some("Storeys"),
        Some("2"),
    )
    .expect("ADD integer condition");
    let outcome = run(&mut app, &mut session, "APPLY", Some("Two storeys"), None).expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 1"));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(1))));
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(2))));
    run(&mut app, &mut session, "CLEAR", None, None).expect("CLEAR");
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("High slabs"),
        Some("IfcSlab"),
        Some("Height"),
        Some("3.5"),
    )
    .expect("ADD real condition");
    let outcome = run(&mut app, &mut session, "APPLY", Some("High slabs"), None).expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 1"));
    assert!(session.hidden_entities.contains(&model_ref(EntityId(5))));
}

#[test]
fn category_only_filters_still_apply_when_condition_filters_exist() {
    let (mut app, mut session) = parameter_fixture();
    run_parameter(
        &mut app,
        &mut session,
        "ADD",
        Some("Fire walls"),
        Some("IfcWall"),
        Some("FireRating"),
        Some("2h"),
    )
    .expect("ADD condition");
    run(
        &mut app,
        &mut session,
        "ADD",
        Some("All walls"),
        Some("IfcWall"),
    )
    .expect("ADD category-only");
    let outcome = run(&mut app, &mut session, "APPLY", Some("All walls"), None).expect("APPLY");
    assert!(diagnostic_message(&outcome, "viewfilter.applied").contains("matched 3"));
    for entity in [EntityId(1), EntityId(2), EntityId(4)] {
        assert!(session.hidden_entities.contains(&model_ref(entity)));
    }
    assert!(!session.hidden_entities.contains(&model_ref(EntityId(3))));
}

#[test]
fn invalid_parameter_payloads_are_refused_with_zero_changes() {
    let (mut app, mut session) = parameter_fixture();
    run(&mut app, &mut session, "ADD", Some("Seed"), Some("IfcWall")).expect("seed");
    let before = revision(&app);
    let before_table = stored(&app);
    let undo = undo_depth(&app);
    let hidden_before = session.hidden_entities.len();
    // Half-pairs are payload refusals.
    for (label, parameter, value) in [
        ("parameter without value", Some("FireRating"), None),
        ("value without parameter", None, Some("2h")),
    ] {
        let error = run_parameter(
            &mut app,
            &mut session,
            "ADD",
            Some("Bad"),
            Some("IfcWall"),
            parameter,
            value,
        )
        .expect_err(label);
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{label}: {error:?}"
        );
    }
    let too_long_parameter = "p".repeat(65);
    for parameter in ["", "   ", "bad\nparam", too_long_parameter.as_str()] {
        let error = run_parameter(
            &mut app,
            &mut session,
            "ADD",
            Some("Bad"),
            Some("IfcWall"),
            Some(parameter),
            Some("2h"),
        )
        .expect_err("bad parameter");
        assert!(
            format!("{error:?}").contains("viewfilter.parameter"),
            "{parameter:?}: {error:?}"
        );
    }
    let too_long_value = "v".repeat(129);
    for value in ["", "   ", "bad\nvalue", too_long_value.as_str()] {
        let error = run_parameter(
            &mut app,
            &mut session,
            "ADD",
            Some("Bad"),
            Some("IfcWall"),
            Some("FireRating"),
            Some(value),
        )
        .expect_err("bad value");
        assert!(
            format!("{error:?}").contains("viewfilter.value"),
            "{value:?}: {error:?}"
        );
    }
    // Non-ADD actions refuse a parameter condition.
    for action in ["DELETE", "APPLY"] {
        let error = run_parameter(
            &mut app,
            &mut session,
            action,
            Some("Seed"),
            None,
            Some("FireRating"),
            Some("2h"),
        )
        .expect_err("parameter on name action");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
    }
    for action in ["CLEAR", "LIST"] {
        let error = run_parameter(
            &mut app,
            &mut session,
            action,
            None,
            None,
            Some("FireRating"),
            Some("2h"),
        )
        .expect_err("parameter on no-argument action");
        assert!(
            format!("{error:?}").contains("viewfilter.payload"),
            "{action}: {error:?}"
        );
    }
    assert_eq!(revision(&app), before);
    assert_eq!(stored(&app), before_table);
    assert_eq!(undo_depth(&app), undo);
    assert_eq!(session.hidden_entities.len(), hidden_before);
}

#[test]
fn parameter_view_filters_round_trip_through_save_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(empty_builder().finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: parameter_payload(
                    "ADD",
                    Some("Fire walls"),
                    Some("IfcWall"),
                    Some("FireRating"),
                    Some("2h"),
                ),
            },
        )
        .expect("VIEWFILTER ADD with PARAM");
    host.application
        .execute(
            &mut host.session,
            Command {
                schema_version: 1,
                id: CommandId::ViewFilter,
                document,
                viewport: host.viewport_id,
                payload: parameter_payload("ADD", Some("Everything"), Some("*"), None, None),
            },
        )
        .expect("VIEWFILTER ADD category-only");
    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("view filter rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        serde_json::json!({ "name": "Everything", "category": "*" })
    );
    assert_eq!(
        rows[1],
        serde_json::json!({
            "name": "Fire walls",
            "category": "IfcWall",
            "parameter": "FireRating",
            "value": "2h"
        })
    );
    assert!(snapshot.has_view_filter_params());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("viewfilters-params.ymodel".into()),
        )
        .expect("install");
    let loaded = reopened.application.workspace.documents[&reopened.document_id]
        .drawing
        .view_filters()
        .expect("reloaded table");
    assert_eq!(
        loaded.names(),
        vec!["Everything".to_string(), "Fire walls".to_string()]
    );
    let fire = loaded.get("Fire walls").unwrap();
    assert_eq!(fire.category, "IfcWall");
    assert_eq!(fire.parameter.as_deref(), Some("FireRating"));
    assert_eq!(fire.value.as_deref(), Some("2h"));
    assert_eq!(loaded.get("Everything").unwrap().parameter, None);
}

#[test]
fn malformed_parameter_rows_are_refused_at_load() {
    let (app, _session) = fixture();
    for (label, bad_row) in [
        (
            "parameter without value",
            serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating"
            }),
        ),
        (
            "value without parameter",
            serde_json::json!({
                "name": "Plan", "category": "IfcWall", "value": "2h"
            }),
        ),
        (
            "empty parameter",
            serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "", "value": "2h"
            }),
        ),
        (
            "non-string value",
            serde_json::json!({
                "name": "Plan", "category": "IfcWall", "parameter": "FireRating", "value": 2
            }),
        ),
    ] {
        let mut bad = snapshot(&app);
        bad.tables.set(TableKind::ViewFilters, vec![bad_row]);
        let error = DrawingDatabase::from_snapshot(&bad).expect_err(label);
        assert!(
            format!("{error:?}").contains("tables/view-filters.json"),
            "{label}: {error:?}"
        );
    }
}
