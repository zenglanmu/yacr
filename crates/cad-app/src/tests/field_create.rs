//! `FIELD` creation contract: one typed payload writes one MTEXT host and its
//! `tables/fields.json` row in one transaction / one undo step.
//!
//! The supported subset is `AcVar Date` plus the five Document summary
//! properties; unsupported categories/evaluators/formats refuse by name and
//! write nothing. The created field is evaluated by the same host hook
//! (`UPDATEFIELD`) and persists through the snapshot codec.

use super::*;
use crate::FieldCreate;
use cad_domain::{FieldRow, SelectionRef};

fn field_payload(
    category: &str,
    name: &str,
    format: &str,
    position: Option<Point3>,
    height: Option<f64>,
) -> CommandPayload {
    CommandPayload::Field(FieldCreate {
        category: category.into(),
        name: name.into(),
        format: format.into(),
        position,
        height,
    })
}

fn execute_field(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ExtendedCommandId::Field), payload),
    )
}

fn set_metadata(app: &mut Application, metadata: cad_db::DocumentMetadata) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document is open");
    let drawing = Arc::make_mut(&mut document.drawing);
    let _ = drawing.set_document_metadata(metadata, cad_domain::TransactionId(1), "test metadata");
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn text_entity(app: &Application, id: EntityId) -> (String, Point3, f64, Option<f64>) {
    let entity = drawing(app).entity(id).expect("the field host exists");
    match &entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            wrap_width,
            ..
        } => (text.clone(), *position, *height, *wrap_width),
        other => panic!("entity {:?} is not text: {other:?}", id),
    }
}

fn entity_of(outcome: &CommandOutcome) -> EntityId {
    EntityId(outcome.objects[0].0)
}

#[test]
fn a_date_field_creates_mtext_with_the_cached_display_and_field_row() {
    let (mut app, mut session) = application_with_document();
    let before = drawing(&app).revision();
    let outcome = execute_field(
        &mut app,
        &mut session,
        field_payload(
            "date",
            "date",
            "yyyy-MM-dd",
            Some(point(10.0, 20.0)),
            Some(3.5),
        ),
    )
    .expect("FIELD DATE creates the host");
    assert_eq!(drawing(&app).revision().0, before.0 + 1, "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    assert_eq!(outcome.objects.len(), 1);
    let id = entity_of(&outcome);
    let entity = drawing(&app).entity(id).expect("the host row");
    assert_eq!(entity.object.type_key, "AcDbMText");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    let (text, position, height, wrap_width) = text_entity(&app, id);
    assert_eq!(text.len(), 10, "yyyy-MM-dd display: {text}");
    assert!(text.chars().all(|ch| ch.is_ascii_digit() || ch == '-'));
    assert_eq!(position, point(10.0, 20.0));
    assert_eq!(height, 3.5);
    assert_eq!(wrap_width, None);

    let row: &FieldRow = drawing(&app).field_row(id).expect("the field row");
    assert_eq!(row.entity, id);
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert!(row.mtext);
    assert_eq!(row.fields.len(), 1);
    let span = &row.fields[0];
    assert_eq!(span.evaluator, "AcVar");
    assert_eq!(span.code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
    assert_eq!(span.format, "yyyy-MM-dd");
    assert_eq!(span.evaluation_option, 32);
    assert_eq!(span.display, text);
    assert!(row.validate_against_text(&text));
    let changes = outcome.changes.as_ref().expect("a real ChangeSet");
    assert!(
        changes.scope.tables.contains(&cad_db::TableKind::Fields),
        "the Fields table must be in the dirty scope"
    );
}

#[test]
fn a_document_property_field_uses_the_real_summary_value_and_format() {
    let (mut app, mut session) = application_with_document();
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some("Pump Station".into());
    metadata.author = Some("lin".into());
    set_metadata(&mut app, metadata);

    let title = execute_field(
        &mut app,
        &mut session,
        field_payload("DOCUMENT", "Title", "", Some(point(1.0, 2.0)), None),
    )
    .expect("FIELD DOCUMENT Title creates the host");
    let title_id = entity_of(&title);
    let (text, _, height, _) = text_entity(&app, title_id);
    assert_eq!(text, "Pump Station");
    assert_eq!(height, 2.5, "the session TEXTSIZE default");
    let row = drawing(&app).field_row(title_id).expect("the field row");
    assert_eq!(row.fields[0].code, "\\AcVar Title");
    assert_eq!(row.fields[0].format, "");
    assert_eq!(row.fields[0].evaluation_option, 63);
    assert_eq!(row.fields[0].display, "Pump Station");

    let author = execute_field(
        &mut app,
        &mut session,
        field_payload(
            "DOCUMENT",
            "Author",
            "UPPERCASE",
            Some(point(3.0, 4.0)),
            Some(4.0),
        ),
    )
    .expect("FIELD DOCUMENT Author creates the host");
    let author_id = entity_of(&author);
    let (text, _, height, _) = text_entity(&app, author_id);
    assert_eq!(text, "LIN");
    assert_eq!(height, 4.0);
    let row = drawing(&app).field_row(author_id).expect("the field row");
    assert_eq!(row.fields[0].code, "\\AcVar Author \\f \"%tc1\"");
    assert_eq!(row.fields[0].format, "%tc1");
    assert_eq!(row.fields[0].display, "LIN");
}

#[test]
fn unsupported_evaluators_categories_and_formats_refuse_with_zero_writes() {
    let (mut app, mut session) = application_with_document();
    let before = drawing(&app).revision();
    let cases = [
        (
            field_payload("DOCUMENT", "Login", "", Some(point(0.0, 0.0)), None),
            "field.unsupported_evaluator:",
        ),
        (
            field_payload("DATE", "Login", "", Some(point(0.0, 0.0)), None),
            "field.unsupported_evaluator:",
        ),
        (
            field_payload("OBJECTS", "Title", "", Some(point(0.0, 0.0)), None),
            "field.unsupported_category:",
        ),
        (
            field_payload("DATE", "Date", "not-a-date", Some(point(0.0, 0.0)), None),
            "field.unsupported_format:",
        ),
        (
            field_payload("DOCUMENT", "Title", "bold", Some(point(0.0, 0.0)), None),
            "field.unsupported_format:",
        ),
    ];
    for (payload, marker) in cases {
        let error = execute_field(&mut app, &mut session, payload)
            .expect_err("an unsupported field is refused");
        match error {
            CadError::Unsupported(reason) => {
                assert!(reason.starts_with(marker), "{reason}");
                assert!(reason.contains("nothing was written"), "{reason}");
            }
            other => panic!("{marker} must be Unsupported, got {other:?}"),
        }
        assert_eq!(drawing(&app).revision(), before);
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(drawing(&app).fields().is_empty());
        assert!(drawing(&app).entities().next().is_none());
    }

    let missing_point = execute_field(
        &mut app,
        &mut session,
        field_payload("DATE", "Date", "yyyy-MM-dd", None, None),
    )
    .expect_err("no insertion point is invented");
    match missing_point {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("field.needs_point:"), "{reason}")
        }
        other => panic!("missing AT must be InvalidInput, got {other:?}"),
    }
    let bad_height = execute_field(
        &mut app,
        &mut session,
        field_payload(
            "DATE",
            "Date",
            "yyyy-MM-dd",
            Some(point(0.0, 0.0)),
            Some(0.0),
        ),
    )
    .expect_err("a non-positive height is refused");
    match bad_height {
        CadError::InvalidInput(reason) => {
            assert!(reason.starts_with("field.invalid_height:"), "{reason}")
        }
        other => panic!("invalid height must be InvalidInput, got {other:?}"),
    }
    let bare = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Field),
                CommandPayload::None,
            ),
        )
        .expect_err("a bare host FIELD has no payload");
    match bare {
        CadError::Unsupported(reason) => {
            assert!(reason.starts_with("field.needs_expression:"), "{reason}")
        }
        other => panic!("bare FIELD must be Unsupported, got {other:?}"),
    }
    assert_eq!(drawing(&app).revision(), before);
    assert!(!app.can_undo(&DocumentId(1)));
    assert!(drawing(&app).fields().is_empty());
}

#[test]
fn one_undo_removes_the_host_and_redo_restores_text_and_row() {
    let (mut app, mut session) = application_with_document();
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some("Pump Station".into());
    set_metadata(&mut app, metadata);
    let outcome = execute_field(
        &mut app,
        &mut session,
        field_payload("DOCUMENT", "Title", "", Some(point(5.0, 6.0)), None),
    )
    .expect("FIELD creates the host");
    let id = entity_of(&outcome);
    assert_eq!(text_entity(&app, id).0, "Pump Station");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("one undo restores the pre-create state");
    assert!(drawing(&app).entity(id).is_none(), "the host is gone");
    assert!(
        drawing(&app).field_row(id).is_none(),
        "the host-less field row is not reported"
    );
    assert!(drawing(&app).fields().is_empty());
    let snapshot = {
        let document = &app.workspace.documents[&DocumentId(1)];
        document
            .drawing
            .snapshot(
                document.units.clone(),
                DocumentIdentity::Temporary(1),
                Vec::new(),
                document.drawing.revision(),
            )
            .expect("snapshot after undo")
    };
    assert!(
        snapshot.tables.get(cad_db::TableKind::Fields).is_none(),
        "a host-less field row is not persisted"
    );

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("one redo restores the host");
    let (text, _, _, _) = text_entity(&app, id);
    assert_eq!(text, "Pump Station");
    let row = drawing(&app)
        .field_row(id)
        .expect("the field row is restored");
    assert!(row.validate_against_text(&text));
}

#[test]
fn updatefield_updates_a_created_field_in_one_undo_step() {
    let (mut app, mut session) = application_with_document();
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some("Old Title".into());
    set_metadata(&mut app, metadata);
    let outcome = execute_field(
        &mut app,
        &mut session,
        field_payload("DOCUMENT", "Title", "", Some(point(1.0, 1.0)), None),
    )
    .expect("FIELD creates the host");
    let id = entity_of(&outcome);

    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.title = Some("New Title".into());
    set_metadata(&mut app, metadata);
    session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let updated = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::UpdateField),
                CommandPayload::None,
            ),
        )
        .expect("UPDATEFIELD evaluates the created field");
    assert!(
        updated
            .diagnostics
            .iter()
            .any(|row| row.code == "drawing.updatefield"),
        "{:?}",
        updated.diagnostics
    );
    assert_eq!(text_entity(&app, id).0, "New Title");
    let row = drawing(&app).field_row(id).expect("the field row");
    assert_eq!(row.fields[0].display, "New Title");
    assert!(row.validate_against_text("New Title"));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo restores the cached text");
    assert_eq!(text_entity(&app, id).0, "Old Title");
}

#[test]
fn the_created_field_row_round_trips_through_the_snapshot_codec() {
    let (mut app, mut session) = application_with_document();
    let mut metadata = cad_db::DocumentMetadata::default();
    metadata.subject = Some("Field persistence".into());
    set_metadata(&mut app, metadata);
    let outcome = execute_field(
        &mut app,
        &mut session,
        field_payload("DOCUMENT", "Subject", "", Some(point(7.0, 8.0)), Some(2.5)),
    )
    .expect("FIELD creates the host");
    let id = entity_of(&outcome);
    let snapshot = {
        let document = &app.workspace.documents[&DocumentId(1)];
        document
            .drawing
            .snapshot(
                document.units.clone(),
                document.identity.clone(),
                document.resource_keys.clone(),
                document.drawing.revision(),
            )
            .expect("snapshot")
    };
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Fields)
        .expect("tables/fields.json is present");
    assert_eq!(rows.len(), 1);
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let row = reopened.field_row(id).expect("the field row survives");
    assert_eq!(row.fields[0].code, "\\AcVar Subject");
    assert_eq!(row.fields[0].display, "Field persistence");
    assert_eq!(text_entity(&app, id).0, "Field persistence");
    assert!(row.validate_against_text("Field persistence"));
}
