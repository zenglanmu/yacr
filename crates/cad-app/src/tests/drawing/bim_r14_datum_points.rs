//! Round-14 BIM datum points: `PROJECTBASEPOINT <x> <y> <z>` and
//! `SURVEYPOINT <x> <y> <z>`.
//!
//! Each command owns one model-space `POINT` marker (`AcDbPoint`) with a
//! declared native BIM identity (`project_base_point` / `survey_point`). The
//! contracts cover: first creation (coordinates, `Identity Data`/`Dimensions`
//! psets, layer/space/draw order, success diagnostic, revision +1, one undo
//! step and redo), in-place update of the same entity id (entity count stays
//! one, coordinates/psets update, undo restores the old position, redo), the
//! two datum points staying independent, the snapshot save/reopen round trip,
//! duplicate markers (smallest entity id is updated, custom name and unrelated
//! psets survive, other duplicates stay untouched), the inclusive extent bound,
//! and every refusal leaving revision, entities, BIM rows and undo untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::DatumPointInput;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{
    BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity, DbObject,
    DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder, Layer,
};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId,
};
use std::sync::Arc;

fn project_payload(x: f64, y: f64, z: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ProjectBasePoint(DatumPointInput { x, y, z }))
}

fn survey_payload(x: f64, y: f64, z: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::SurveyPoint(DatumPointInput { x, y, z }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, crate::tests::inquiry::command(id, payload))
}

fn host_command(
    document: DocumentId,
    viewport: ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

/// The no-modeler fixture: layer `0` and layer `5` (`DATUM`), no entities.
fn fixture() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(5), "DATUM")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    let (app, session, _) = crate::tests::inquiry::app_from_builder(builder);
    (app, session)
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn depths(app: &Application) -> (usize, usize) {
    app.history
        .get(&DocumentId(1))
        .map(|history| (history.undo_depth(), history.redo_depth()))
        .unwrap_or((0, 0))
}

#[derive(Debug, Clone, PartialEq)]
struct State {
    revision: Revision,
    entities: usize,
    bims: usize,
    undo: usize,
    redo: usize,
}

fn state(app: &Application) -> State {
    let db = drawing(app);
    let (undo, redo) = depths(app);
    State {
        revision: db.revision(),
        entities: db.entities().count(),
        bims: db.bim_elements().len(),
        undo,
        redo,
    }
}

fn snapshot(app: &Application) -> DocumentSnapshot {
    let db = drawing(app);
    db.snapshot(
        cad_domain::UnitContext::drawing_units(),
        cad_domain::DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}

fn marker_id(outcome: &CommandOutcome) -> EntityId {
    assert_eq!(outcome.objects.len(), 1, "one marker entity per command");
    EntityId(outcome.objects[0].0)
}

fn entity(app: &Application, id: EntityId) -> &DbEntity {
    drawing(app).entity(id).expect("marker entity")
}

fn bim(app: &Application, id: EntityId) -> &BimElement {
    drawing(app).bim_element(id).expect("marker BIM element")
}

fn point_of(entity: &DbEntity) -> Point3 {
    match &entity.geometry {
        SemanticGeometry::Point(point) => *point,
        _ => panic!("expected a POINT entity"),
    }
}

fn assert_point(actual: Point3, x: f64, y: f64, z: f64) {
    assert_eq!((actual.x, actual.y, actual.z), (x, y, z));
}

fn value<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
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

fn assert_text(element: &BimElement, set: &str, name: &str, expected: &str) {
    match value(element, set, name) {
        BimValue::Text(actual) => assert_eq!(actual.as_str(), expected),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn assert_real(element: &BimElement, set: &str, name: &str, expected: f64) {
    match value(element, set, name) {
        BimValue::Real { value, .. } => {
            assert!(
                (value - expected).abs() < 1e-9,
                "{set}.{name}: expected {expected}, got {value}"
            );
        }
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn assert_datum_element(
    element: &BimElement,
    category: &str,
    name: &str,
    x: f64,
    y: f64,
    z: f64,
) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_text(element, "Identity Data", "Category", category);
    assert_text(element, "Identity Data", "Name", name);
    for (axis, expected) in [("X", x), ("Y", y), ("Z", z)] {
        assert_real(element, "Identity Data", axis, expected);
        assert_real(element, "Dimensions", axis, expected);
    }
}

fn applied_diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic `{code}`"))
        .message
        .as_str()
}

fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    before_state: &State,
    before_snapshot: &DocumentSnapshot,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let error = run(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(
        state(app),
        *before_state,
        "a refusal changes revision, entity/BIM counts or undo history"
    );
    assert_eq!(
        snapshot(app),
        *before_snapshot,
        "a refusal writes nothing"
    );
}

fn marker_ids(db: &DrawingDatabase, category: &str) -> Vec<EntityId> {
    db.bim_elements()
        .iter()
        .filter(|(_, element)| element.category.as_deref() == Some(category))
        .map(|(id, _)| *id)
        .collect()
}

#[test]
fn project_base_point_creates_one_marker_with_psets_and_one_undo_step() {
    let (mut app, mut session) = fixture();
    session.active_layer = LayerId(5);
    assert_eq!(
        state(&app),
        State {
            revision: Revision(0),
            entities: 0,
            bims: 0,
            undo: 0,
            redo: 0,
        }
    );

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(1.25, -2.5, 3.75),
    )
    .expect("PROJECTBASEPOINT");
    let id = marker_id(&outcome);
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    assert!(outcome.changes.is_some());
    let message = applied_diagnostic(&outcome, "projectbasepoint.applied");
    assert!(message.contains("created"), "{message}");
    assert!(message.contains(&id.0.to_string()), "{message}");
    assert!(message.contains("(1.25, -2.5, 3.75)"), "{message}");

    let marker = entity(&app, id);
    assert_eq!(marker.id, id);
    assert_eq!(marker.object.type_key, "AcDbPoint");
    assert_eq!(marker.layer, LayerId(5));
    assert_eq!(marker.space, SpaceId::Model);
    assert_eq!(marker.draw_order, 0);
    assert_point(point_of(marker), 1.25, -2.5, 3.75);
    assert_datum_element(
        bim(&app, id),
        "project_base_point",
        "Project Base Point",
        1.25,
        -2.5,
        3.75,
    );
    assert_eq!(
        state(&app),
        State {
            revision: Revision(1),
            entities: 1,
            bims: 1,
            undo: 1,
            redo: 0,
        }
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (0, 0)
    );
    assert_eq!(depths(&app), (0, 1));

    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let restored = entity(&app, id);
    assert_eq!(restored.id, id);
    assert_eq!(restored.object.type_key, "AcDbPoint");
    assert_eq!(restored.layer, LayerId(5));
    assert_eq!(restored.space, SpaceId::Model);
    assert_eq!(restored.draw_order, 0);
    assert_point(point_of(restored), 1.25, -2.5, 3.75);
    assert_datum_element(
        bim(&app, id),
        "project_base_point",
        "Project Base Point",
        1.25,
        -2.5,
        3.75,
    );
    assert_eq!(depths(&app), (1, 0));
}

#[test]
fn survey_point_updates_in_place_and_undo_restores_the_old_position() {
    let (mut app, mut session) = fixture();
    session.active_layer = LayerId(5);
    let first = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(1.0, 2.0, 3.0),
    )
    .expect("create survey point");
    let id = marker_id(&first);
    let before = state(&app);
    assert_eq!((before.entities, before.bims, before.undo), (1, 1, 1));
    let original_order = entity(&app, id).draw_order;

    // Moving the active layer must not move the existing marker to another layer.
    session.active_layer = LayerId(0);
    let second = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(-10.5, 20.25, 30.125),
    )
    .expect("update survey point");
    assert_eq!(second.objects, vec![ObjectId(id.0)]);
    let message = applied_diagnostic(&second, "surveypoint.applied");
    assert!(message.contains("updated"), "{message}");
    assert!(message.contains(&id.0.to_string()), "{message}");
    assert!(message.contains("(1, 2, 3)"), "{message}");
    assert!(message.contains("(-10.5, 20.25, 30.125)"), "{message}");

    let after = state(&app);
    assert_eq!(after.revision, Revision(before.revision.0 + 1));
    assert_eq!((after.entities, after.bims), (1, 1));
    assert_eq!((after.undo, after.redo), (before.undo + 1, 0));
    let updated = entity(&app, id);
    assert_eq!(updated.id, id);
    assert_eq!(updated.object.type_key, "AcDbPoint");
    assert_eq!(updated.layer, LayerId(5));
    assert_eq!(updated.space, SpaceId::Model);
    assert_eq!(updated.draw_order, original_order);
    assert_point(point_of(updated), -10.5, 20.25, 30.125);
    assert_datum_element(
        bim(&app, id),
        "survey_point",
        "Survey Point",
        -10.5,
        20.25,
        30.125,
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo update");
    let restored = entity(&app, id);
    assert_eq!(restored.id, id);
    assert_eq!(restored.layer, LayerId(5));
    assert_eq!(restored.draw_order, original_order);
    assert_point(point_of(restored), 1.0, 2.0, 3.0);
    assert_datum_element(bim(&app, id), "survey_point", "Survey Point", 1.0, 2.0, 3.0);
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (1, 1)
    );
    assert_eq!(depths(&app), (1, 1));

    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo update");
    let redone = entity(&app, id);
    assert_eq!(redone.id, id);
    assert_eq!(redone.layer, LayerId(5));
    assert_point(point_of(redone), -10.5, 20.25, 30.125);
    assert_datum_element(
        bim(&app, id),
        "survey_point",
        "Survey Point",
        -10.5,
        20.25,
        30.125,
    );
    assert_eq!(
        (
            drawing(&app).entities().count(),
            drawing(&app).bim_elements().len()
        ),
        (1, 1)
    );
    assert_eq!(depths(&app), (2, 0));
}

#[test]
fn both_datum_points_are_independent_and_do_not_overwrite_each_other() {
    let (mut app, mut session) = fixture();
    let base = run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(1.0, 2.0, 3.0),
    )
    .expect("project base point");
    let base_id = marker_id(&base);
    let survey = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(4.0, 5.0, 6.0),
    )
    .expect("survey point");
    let survey_id = marker_id(&survey);
    assert_ne!(base_id, survey_id);
    assert_eq!(drawing(&app).entities().count(), 2);
    assert_eq!(drawing(&app).bim_elements().len(), 2);
    assert_datum_element(
        bim(&app, base_id),
        "project_base_point",
        "Project Base Point",
        1.0,
        2.0,
        3.0,
    );
    assert_datum_element(
        bim(&app, survey_id),
        "survey_point",
        "Survey Point",
        4.0,
        5.0,
        6.0,
    );

    let moved_base = run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(7.0, 8.0, 9.0),
    )
    .expect("move project base point");
    assert_eq!(marker_id(&moved_base), base_id);
    assert_eq!(drawing(&app).entities().count(), 2);
    assert_point(point_of(entity(&app, base_id)), 7.0, 8.0, 9.0);
    assert_datum_element(
        bim(&app, base_id),
        "project_base_point",
        "Project Base Point",
        7.0,
        8.0,
        9.0,
    );
    assert_point(point_of(entity(&app, survey_id)), 4.0, 5.0, 6.0);
    assert_datum_element(
        bim(&app, survey_id),
        "survey_point",
        "Survey Point",
        4.0,
        5.0,
        6.0,
    );

    let moved_survey = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(10.0, 11.0, 12.0),
    )
    .expect("move survey point");
    assert_eq!(marker_id(&moved_survey), survey_id);
    assert_eq!(drawing(&app).entities().count(), 2);
    assert_point(point_of(entity(&app, base_id)), 7.0, 8.0, 9.0);
    assert_datum_element(
        bim(&app, base_id),
        "project_base_point",
        "Project Base Point",
        7.0,
        8.0,
        9.0,
    );
    assert_point(point_of(entity(&app, survey_id)), 10.0, 11.0, 12.0);
    assert_datum_element(
        bim(&app, survey_id),
        "survey_point",
        "Survey Point",
        10.0,
        11.0,
        12.0,
    );
}

#[test]
fn invalid_payloads_and_coordinates_are_refused_with_zero_writes() {
    let (mut app, mut session) = fixture();
    run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(1.0, 2.0, 3.0),
    )
    .expect("seed project base point");
    run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(4.0, 5.0, 6.0),
    )
    .expect("seed survey point");
    let before_state = state(&app);
    let before_snapshot = snapshot(&app);

    // Missing and crossed payloads.
    assert_refused(
        &mut app,
        &mut session,
        &before_state,
        &before_snapshot,
        CommandId::ProjectBasePoint,
        CommandPayload::None,
        "projectbasepoint.payload",
    );
    assert_refused(
        &mut app,
        &mut session,
        &before_state,
        &before_snapshot,
        CommandId::SurveyPoint,
        CommandPayload::None,
        "surveypoint.payload",
    );
    assert_refused(
        &mut app,
        &mut session,
        &before_state,
        &before_snapshot,
        CommandId::ProjectBasePoint,
        survey_payload(1.0, 2.0, 3.0),
        "projectbasepoint.payload",
    );
    assert_refused(
        &mut app,
        &mut session,
        &before_state,
        &before_snapshot,
        CommandId::SurveyPoint,
        project_payload(1.0, 2.0, 3.0),
        "surveypoint.payload",
    );

    // Project base point: NaN, infinities and over-limit values on every axis.
    for (payload, marker) in [
        (project_payload(f64::NAN, 0.0, 0.0), "projectbasepoint.x"),
        (
            project_payload(0.0, f64::INFINITY, 0.0),
            "projectbasepoint.y",
        ),
        (
            project_payload(0.0, 0.0, f64::NEG_INFINITY),
            "projectbasepoint.z",
        ),
        (
            project_payload(1_000_000.5, 0.0, 0.0),
            "projectbasepoint.x",
        ),
        (
            project_payload(0.0, -1_000_000.5, 0.0),
            "projectbasepoint.y",
        ),
        (project_payload(0.0, 0.0, f64::MAX), "projectbasepoint.z"),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            &before_state,
            &before_snapshot,
            CommandId::ProjectBasePoint,
            payload,
            marker,
        );
    }

    // Survey point: the same checks with the survey markers.
    for (payload, marker) in [
        (survey_payload(f64::NAN, 0.0, 0.0), "surveypoint.x"),
        (survey_payload(0.0, f64::NEG_INFINITY, 0.0), "surveypoint.y"),
        (survey_payload(0.0, 0.0, f64::INFINITY), "surveypoint.z"),
        (survey_payload(-1_000_000.5, 0.0, 0.0), "surveypoint.x"),
        (survey_payload(0.0, 1_000_000.5, 0.0), "surveypoint.y"),
        (survey_payload(0.0, 0.0, -f64::MAX), "surveypoint.z"),
    ] {
        assert_refused(
            &mut app,
            &mut session,
            &before_state,
            &before_snapshot,
            CommandId::SurveyPoint,
            payload,
            marker,
        );
    }
}

#[test]
fn coordinates_at_the_inclusive_extent_bound_are_accepted() {
    let (mut app, mut session) = fixture();
    let base = run(
        &mut app,
        &mut session,
        CommandId::ProjectBasePoint,
        project_payload(1_000_000.0, -1_000_000.0, 1_000_000.0),
    )
    .expect("bound project base point");
    let base_id = marker_id(&base);
    assert_point(
        point_of(entity(&app, base_id)),
        1_000_000.0,
        -1_000_000.0,
        1_000_000.0,
    );
    assert_datum_element(
        bim(&app, base_id),
        "project_base_point",
        "Project Base Point",
        1_000_000.0,
        -1_000_000.0,
        1_000_000.0,
    );

    let survey = run(
        &mut app,
        &mut session,
        CommandId::SurveyPoint,
        survey_payload(-1_000_000.0, 1_000_000.0, -1_000_000.0),
    )
    .expect("bound survey point");
    let survey_id = marker_id(&survey);
    assert_point(
        point_of(entity(&app, survey_id)),
        -1_000_000.0,
        1_000_000.0,
        -1_000_000.0,
    );
    assert_datum_element(
        bim(&app, survey_id),
        "survey_point",
        "Survey Point",
        -1_000_000.0,
        1_000_000.0,
        -1_000_000.0,
    );
}

#[test]
fn datum_points_round_trip_through_snapshot_and_reopen() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::ProjectBasePoint,
                project_payload(12.5, -3.5, 0.25),
            ),
        )
        .expect("PROJECTBASEPOINT");
    host.application
        .execute(
            &mut host.session,
            host_command(
                document,
                host.viewport_id,
                CommandId::SurveyPoint,
                survey_payload(-100.0, 200.0, 300.0),
            ),
        )
        .expect("SURVEYPOINT");

    let snapshot = host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("reopen");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("datum-points.ymodel".into()),
        )
        .expect("install");

    let reopened_document = reopened.document_id;
    let db = &reopened.application.workspace.documents[&reopened_document].drawing;
    let base_ids = marker_ids(db, "project_base_point");
    let survey_ids = marker_ids(db, "survey_point");
    assert_eq!(base_ids.len(), 1, "one persisted project base point");
    assert_eq!(survey_ids.len(), 1, "one persisted survey point");
    assert_ne!(base_ids[0], survey_ids[0]);

    let base_entity = db.entity(base_ids[0]).expect("base marker entity");
    assert_point(point_of(base_entity), 12.5, -3.5, 0.25);
    assert_datum_element(
        db.bim_element(base_ids[0]).expect("base BIM identity"),
        "project_base_point",
        "Project Base Point",
        12.5,
        -3.5,
        0.25,
    );

    let survey_entity = db.entity(survey_ids[0]).expect("survey marker entity");
    assert_point(point_of(survey_entity), -100.0, 200.0, 300.0);
    assert_datum_element(
        db.bim_element(survey_ids[0]).expect("survey BIM identity"),
        "survey_point",
        "Survey Point",
        -100.0,
        200.0,
        300.0,
    );
}


include!("bim_r14_datum_points/duplicates.rs");
