//! `DRAWNOTE`: a persisted free-text paper annotation.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn note_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

pub(crate) fn note(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DrawNote,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawNote(crate::DrawNoteInput {
                x,
                y,
                text: text.into(),
            }),
        },
    )
}

#[test]
fn drawnote_writes_one_paper_text_and_undoes_in_one_step() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    note(&mut app, &mut session, 35.0, 200.0, "ROUGH MACHINED FINISH").expect("note");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let notes: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "ROUGH MACHINED FINISH")
        })
        .collect();
    assert_eq!(notes.len(), 1);
    let note = notes[0];
    assert_eq!(note.space, SpaceId::Paper(LayoutId(1)));
    let SemanticGeometry::Text {
        position, height, ..
    } = &note.geometry
    else {
        panic!("a note is TEXT");
    };
    assert!((position.x - 35.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.5).abs() < 1e-9);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(!app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .any(|entity| matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "ROUGH MACHINED FINISH")));
}

#[test]
fn drawnote_keeps_inner_spaces_and_refuses_empty_long_or_control_text() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    note(&mut app, &mut session, 40.0, 40.0, "TWO  SPACES").expect("note");
    assert!(app.workspace.documents[&DocumentId(1)].drawing.entities().any(
        |entity| matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text == "TWO  SPACES")
    ));
    for (text, code) in [
        ("   ".to_string(), "drawing.note_empty"),
        ("x".repeat(257), "drawing.note_too_long"),
        ("BAD\nLINE".to_string(), "drawing.note_text"),
    ] {
        let error = note(&mut app, &mut session, 40.0, 40.0, &text).expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    let error = note(&mut app, &mut session, f64::NAN, 40.0, "BAD POSITION").expect_err("refused");
    assert!(
        format!("{error}").contains("drawing.note_position"),
        "{error}"
    );
}

#[test]
fn drawnote_requires_an_active_paper_sheet() {
    let (mut app, mut session) = note_app();
    let error = note(&mut app, &mut session, 35.0, 40.0, "NO SHEET").expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}
