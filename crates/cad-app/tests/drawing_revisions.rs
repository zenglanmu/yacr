//! Drawing revision rows (`REVISION`) and their static paper table
//! (`REVISIONTABLE`): label assignment, persistence, no-op clear, the table's
//! own draw-order band and the documented undo boundary (paper geometry only).

use cad_app::host::HostController;
use cad_app::{
    next_revision_label, Command, CommandId, CommandPayload, PersistenceState, RevisionInput,
    RevisionRow,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, TableKind};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use std::sync::Arc;

fn run(controller: &mut HostController, id: CommandId, payload: CommandPayload) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("drawing command");
}

fn add(controller: &mut HostController, description: &str) {
    run(
        controller,
        CommandId::Revision,
        CommandPayload::Revision(RevisionInput {
            action: "ADD".into(),
            text: description.into(),
        }),
    );
}

fn controller_with_model_line() -> HostController {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 100.0,
                    y: 60.0,
                    z: 0.0,
                },
            },
            draw_order: 1,
        })
        .expect("model line");
    let database = builder.finish().expect("database");
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database);
    controller
}

fn revision_texts(controller: &HostController) -> Vec<String> {
    controller
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn next_revision_label_follows_bijective_base_26() {
    let rows = |labels: &[&str]| {
        labels
            .iter()
            .map(|label| RevisionRow {
                label: (*label).to_string(),
                description: "row".into(),
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(next_revision_label(&rows(&[])), "A");
    assert_eq!(next_revision_label(&rows(&["A"])), "B");
    assert_eq!(next_revision_label(&rows(&["Z"])), "AA");
    assert_eq!(next_revision_label(&rows(&["AZ"])), "BA");
    assert_eq!(next_revision_label(&rows(&["ZZ"])), "AAA");
    assert_eq!(next_revision_label(&rows(&["A", "AA", "Z"])), "AB");
}

#[test]
fn revision_rows_are_assigned_in_order_and_survive_save_and_reinstall() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    add(&mut controller, "  Initial release  ");
    add(&mut controller, "Tightened tolerance");
    assert_eq!(
        controller
            .session
            .revisions
            .iter()
            .map(|row| (row.label.as_str(), row.description.as_str()))
            .collect::<Vec<_>>(),
        vec![("A", "Initial release"), ("B", "Tightened tolerance")]
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::DrawingRevisions)
        .expect("revision rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["label"], "B");

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("revisions".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.revisions.len(), 2);
    assert_eq!(reopened.session.revisions[0].label, "A");
    assert_eq!(
        reopened.session.revisions[1].description,
        "Tightened tolerance"
    );
}

#[test]
fn revision_add_delete_and_clear_follow_the_named_refusals_and_no_op() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    add(&mut controller, "Initial release");
    add(&mut controller, "Tightened tolerance");

    // A lower-case label is normalized to upper case and removes that row.
    run(
        &mut controller,
        CommandId::Revision,
        CommandPayload::Revision(RevisionInput {
            action: "DELETE".into(),
            text: "b".into(),
        }),
    );
    assert_eq!(controller.session.revisions.len(), 1);
    assert_eq!(controller.session.revisions[0].label, "A");

    // An unknown label is refused by name.
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Revision,
                document,
                viewport,
                payload: CommandPayload::Revision(RevisionInput {
                    action: "DELETE".into(),
                    text: "Z".into(),
                }),
            },
        )
        .expect_err("unknown revision label");
    assert!(
        format!("{error}").contains("drawing.revision_label"),
        "{error}"
    );

    // A non-empty CLEAR clears the rows and bumps the document revision.
    let before = controller
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .revision();
    run(
        &mut controller,
        CommandId::Revision,
        CommandPayload::Revision(RevisionInput {
            action: "CLEAR".into(),
            text: String::new(),
        }),
    );
    assert!(controller.session.revisions.is_empty());
    let after_clear = controller
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .revision();
    assert_eq!(after_clear.0, before.0 + 1);

    // An empty CLEAR is an unchanged no-op: no revision bump and no rows.
    run(
        &mut controller,
        CommandId::Revision,
        CommandPayload::Revision(RevisionInput {
            action: "CLEAR".into(),
            text: String::new(),
        }),
    );
    let after_noop = controller
        .application
        .workspace
        .documents
        .get(&document)
        .expect("document")
        .revision();
    assert_eq!(after_noop, after_clear);
    assert!(controller.session.revisions.is_empty());
}

#[test]
fn revision_table_writes_rows_replaces_its_own_band_and_undo_keeps_the_rows() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    add(&mut controller, "Initial release");
    add(&mut controller, "Tightened tolerance");

    let table = |x: f64, y: f64| {
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x, y },
        ))
    };
    run(&mut controller, CommandId::RevisionTable, table(10.0, 10.0));
    let first = revision_texts(&controller);
    assert!(first.iter().any(|text| text == "REV"));
    assert!(first.iter().any(|text| text == "DESCRIPTION"));
    assert_eq!(
        first
            .iter()
            .filter(|text| text.as_str() == "Initial release")
            .count(),
        1
    );

    // A re-run replaces this command's own band instead of duplicating rows.
    run(&mut controller, CommandId::RevisionTable, table(20.0, 20.0));
    let second = revision_texts(&controller);
    assert_eq!(
        second
            .iter()
            .filter(|text| text.as_str() == "Initial release")
            .count(),
        1
    );
    assert_eq!(
        second
            .iter()
            .filter(|text| text.as_str() == "Tightened tolerance")
            .count(),
        1
    );

    // Undo restores the previous paper geometry only; the revision rows stay.
    let revisions_before = controller.session.revisions.clone();
    run(&mut controller, CommandId::Undo, CommandPayload::None);
    assert_eq!(controller.session.revisions, revisions_before);
}

#[test]
fn revision_table_refuses_an_empty_revision_set() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::RevisionTable,
                document,
                viewport,
                payload: CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
                    cad_app::PaperTableInput { x: 10.0, y: 10.0 },
                )),
            },
        )
        .expect_err("empty revision set");
    assert!(
        format!("{error}").contains("drawing.revisions_empty"),
        "{error}"
    );
}
