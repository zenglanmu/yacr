//! Structural framing: `BEAM`, `BRACE` and `COLUMN`.
//!
//! The exact-solid kernel is replaced by the shared fake extrude modeler, so
//! these contracts pin the command layer (validation, section axes, one revision,
//! one undo step, BIM identity) independently of the kernel. A carrier with no
//! modeler refuses by name and writes nothing.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::{with_modeler, ExtrudeCall};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimValue};
use cad_domain::Registration;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn real(element: &BimElement, name: &str) -> f64 {
    match element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .find(|property| property.name == name)
        .map(|property| property.value.clone())
    {
        Some(BimValue::Real { value, .. }) => value,
        other => panic!("expected real `{name}`, got {other:?}"),
    }
}

#[test]
fn beam_creates_one_exact_member_with_bim_identity_in_one_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Beam,
        CommandPayload::Architecture(ArchCommand::Beam(MemberInput {
            start: p(0.0, 0.0, 2.0),
            end: p(6.0, 0.0, 2.0),
            width: 0.2,
            height: 0.4,
            name: Some("Beam A".into()),
        })),
    )
    .expect("BEAM");

    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    let entity = drawing(&app).entity(id).expect("beam body");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].curves, 4, "a rectangular section");
    assert_eq!(calls[0].distance, 6.0);
    assert_eq!(calls[0].direction, p(1.0, 0.0, 0.0));
    drop(calls);

    let element = drawing(&app).bim_element(id).expect("beam identity");
    assert_eq!(element.category.as_deref(), Some("beam"));
    assert_eq!(element.name.as_deref(), Some("Beam A"));
    assert_eq!(element.source.connector, "native");
    assert!((real(element, "Length") - 6.0).abs() < 1e-12);
    assert!((real(element, "Width") - 0.2).abs() < 1e-12);
    assert!((real(element, "Height") - 0.4).abs() < 1e-12);
    assert!((real(element, "Volume") - 0.48).abs() < 1e-12);
}

#[test]
fn brace_keeps_the_section_square_to_an_angled_baseline() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Brace,
        CommandPayload::Architecture(ArchCommand::Brace(MemberInput {
            start: p(0.0, 0.0, 0.0),
            end: p(3.0, 0.0, 3.0),
            width: 0.2,
            height: 0.2,
            name: Some("Brace 1".into()),
        })),
    )
    .expect("BRACE");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    let expected = 1.0 / 2.0f64.sqrt();
    assert!((calls[0].direction.x - expected).abs() < 1e-12);
    assert!((calls[0].direction.y).abs() < 1e-12);
    assert!((calls[0].direction.z - expected).abs() < 1e-12);
    assert!((calls[0].distance - (18.0f64).sqrt()).abs() < 1e-12);
    drop(calls);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("brace identity");
    assert_eq!(element.category.as_deref(), Some("brace"));
}

#[test]
fn column_extrudes_the_selected_closed_profile_up() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let lines = [
        line(921, p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)),
        line(922, p(2.0, 0.0, 0.0), p(2.0, 2.0, 0.0)),
        line(923, p(2.0, 2.0, 0.0), p(0.0, 2.0, 0.0)),
        line(924, p(0.0, 2.0, 0.0), p(0.0, 0.0, 0.0)),
    ];
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(91))
            .expect("fixture transaction");
        for entity in lines {
            staged.insert_entity(entity).expect("fixture row");
        }
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(921 + index)));
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Column,
        CommandPayload::Architecture(ArchCommand::Column(ColumnInput {
            height: 3.0,
            name: Some("Column A".into()),
        })),
    )
    .expect("COLUMN");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
    assert_eq!(calls[0].distance, 3.0);
    assert_eq!(calls[0].curves, 4);
    drop(calls);
    let element = drawing(&app)
        .bim_element(EntityId(outcome.objects[0].0))
        .expect("column identity");
    assert_eq!(element.category.as_deref(), Some("column"));
    assert!((real(element, "Area") - 4.0).abs() < 1e-12);
    assert!((real(element, "Volume") - 12.0).abs() < 1e-12);
}

#[test]
fn a_member_on_the_selected_line_uses_the_declared_default_section() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    {
        let drawing = Arc::make_mut(
            &mut app
                .workspace
                .documents
                .get_mut(&DocumentId(1))
                .unwrap()
                .drawing,
        );
        let mut staged = drawing
            .begin_drawing_transaction("fixture", TransactionId(92))
            .expect("fixture transaction");
        staged
            .insert_entity(line(931, p(1.0, 1.0, 0.0), p(4.0, 5.0, 0.0)))
            .expect("fixture row");
        staged.commit().expect("fixture commit");
    }
    session.selection = SelectionSet::from_refs([ref_of(931)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Beam,
        CommandPayload::None,
    )
    .expect("bare BEAM uses the selected line");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].distance, 5.0, "a 3-4-5 baseline");
    drop(calls);
    let element = drawing(&app)
        .bim_elements()
        .values()
        .find(|element| element.category.as_deref() == Some("beam"))
        .expect("beam identity");
    assert!((real(element, "Width") - 0.2).abs() < 1e-12);
    assert!((real(element, "Height") - 0.4).abs() < 1e-12);
}

#[test]
fn a_carrier_without_a_solid_modeler_refuses_by_name_and_writes_nothing() {
    let (mut app, mut session) = app();
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Beam,
        CommandPayload::Architecture(ArchCommand::Beam(MemberInput {
            start: p(0.0, 0.0, 0.0),
            end: p(2.0, 0.0, 0.0),
            width: 0.2,
            height: 0.4,
            name: None,
        })),
    )
    .expect_err("no modeler");
    assert!(
        error
            .to_string()
            .contains("unsupported-runtime: solid-modeler"),
        "{error}"
    );
    assert_eq!(drawing(&app).revision(), before);
}

#[test]
fn invalid_members_and_an_unselected_column_are_refused_by_name() {
    let (mut app, mut session) = app();
    let _calls = with_modeler(&mut app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Beam,
        CommandPayload::Architecture(ArchCommand::Beam(MemberInput {
            start: p(0.0, 0.0, 0.0),
            end: p(0.0, 0.0, 0.0),
            width: 0.2,
            height: 0.4,
            name: None,
        })),
    )
    .expect_err("a zero-length baseline");
    assert!(error.to_string().contains("beam.length"), "{error}");

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Column,
        CommandPayload::None,
    )
    .expect_err("no profile selection");
    assert!(error.to_string().contains("column.selection"), "{error}");
}

#[test]
fn beam_identity_is_in_the_document_snapshot_the_ymodel_writer_encodes() {
    use cad_domain::{DocumentIdentity, UnitContext};

    let (mut app, mut session) = app();
    let _calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Beam,
        CommandPayload::Architecture(ArchCommand::Beam(MemberInput {
            start: p(0.0, 0.0, 2.0),
            end: p(6.0, 0.0, 2.0),
            width: 0.2,
            height: 0.4,
            name: Some("Persisted Beam".into()),
        })),
    )
    .expect("BEAM");

    let db = drawing(&app);
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .expect("snapshot");
    assert!(
        snapshot.has_bim(),
        "the beam row's bim block must reach the snapshot"
    );
    let bim = snapshot
        .shards
        .iter()
        .flat_map(|shard| shard.elements.iter())
        .find_map(|element| element.payload.get("bim"))
        .expect("a snapshot element carries the beam bim block");
    assert_eq!(bim["category"], "beam");
    assert_eq!(bim["name"], "Persisted Beam");
    assert_eq!(bim["evidence"], "declared");
}
