//! `DRAWNOTE`: paper annotations persist in the `.ymodel`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 2], b: [f64; 2]) -> DbEntity {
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
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: 0.0,
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (index, (a, c)) in [
        ([0.0, 0.0], [100.0, 0.0]),
        ([100.0, 0.0], [100.0, 60.0]),
        ([100.0, 60.0], [0.0, 60.0]),
        ([0.0, 60.0], [0.0, 0.0]),
    ]
    .iter()
    .enumerate()
    {
        b.insert_entity(line(index as u128 + 1, *a, *c)).unwrap();
    }
    b.finish().unwrap()
}

pub(crate) fn note(controller: &mut HostController, x: f64, y: f64, text: &str) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawNote,
                document,
                viewport,
                payload: CommandPayload::DrawNote(cad_app::DrawNoteInput {
                    x,
                    y,
                    leader: None,
                    text: text.into(),
                    border: false,
                    height: None,
                    angle: None,
                    justify: None,
                    padding: None,
                    border_shape: None,
                }),
            },
        )
        .expect("note");
}

fn note_with_leader(controller: &mut HostController, x: f64, y: f64, text: &str, tx: f64, ty: f64) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawNote,
                document,
                viewport,
                payload: CommandPayload::DrawNote(cad_app::DrawNoteInput {
                    x,
                    y,
                    leader: Some([tx, ty]),
                    text: text.into(),
                    border: false,
                    height: None,
                    angle: None,
                    justify: None,
                    padding: None,
                    border_shape: None,
                }),
            },
        )
        .expect("leader note");
}

fn border_note(controller: &mut HostController, x: f64, y: f64, text: &str) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawNote,
                document,
                viewport,
                payload: CommandPayload::DrawNote(cad_app::DrawNoteInput {
                    x,
                    y,
                    leader: None,
                    text: text.into(),
                    border: true,
                    height: None,
                    angle: None,
                    justify: None,
                    padding: None,
                    border_shape: None,
                }),
            },
        )
        .expect("border note");
}

#[test]
fn paper_notes_survive_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("sheet");
    let paper_lines = |drawing: &cad_db::DrawingDatabase| {
        drawing
            .entities()
            .filter(|entity| {
                matches!(entity.space, SpaceId::Paper(_))
                    && matches!(&entity.geometry, SemanticGeometry::Line { .. })
            })
            .count()
    };
    let lines_before = paper_lines(&source.drawing().expect("drawing"));
    note(&mut source, 35.0, 200.0, "ROUGH MACHINED FINISH");
    note(&mut source, 35.0, 195.0, "TOLERANCE ISO 2768-m");
    note_with_leader(&mut source, 35.0, 190.0, "SEE DETAIL", 80.0, 160.0);
    let lines_after = paper_lines(&source.drawing().expect("drawing"));
    assert_eq!(
        lines_after,
        lines_before + 3,
        "the leader note adds one leader line and two arrow legs"
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("notes".into()),
        )
        .expect("install");
    let texts: Vec<String> = reopened
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "ROUGH MACHINED FINISH"));
    assert!(texts.iter().any(|text| text == "TOLERANCE ISO 2768-m"));
    assert!(texts.iter().any(|text| text == "SEE DETAIL"));
    // `draw_order` is a runtime value (the snapshot decode does not carry it),
    // so the persisted leader is counted by its paper LINE geometry instead.
    assert_eq!(
        paper_lines(&reopened.drawing().expect("drawing")),
        lines_after,
        "leader line and two arrow legs persist"
    );
}

#[test]
fn border_note_lines_survive_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("sheet");
    let paper_lines = |drawing: &cad_db::DrawingDatabase| {
        drawing
            .entities()
            .filter(|entity| {
                matches!(entity.space, SpaceId::Paper(_))
                    && matches!(&entity.geometry, SemanticGeometry::Line { .. })
            })
            .count()
    };
    let lines_before = paper_lines(&source.drawing().expect("drawing"));
    border_note(&mut source, 35.0, 200.0, "FRAME NOTE");
    let lines_after = paper_lines(&source.drawing().expect("drawing"));
    assert_eq!(
        lines_after,
        lines_before + 4,
        "a border note adds four paper LINEs"
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("border-note".into()),
        )
        .expect("install");
    assert_eq!(
        paper_lines(&reopened.drawing().expect("drawing")),
        lines_after,
        "the four border LINEs persist"
    );
    let texts: Vec<String> = reopened
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "FRAME NOTE"));
}
