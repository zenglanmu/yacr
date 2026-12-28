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
}

fn note_with_leader(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    tx: f64,
    ty: f64,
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
}

/// A border note: `border = true`, with an optional leader target.
fn note_with_border(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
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
                leader,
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
}

#[test]
fn drawnote_writes_one_paper_text_and_undoes_in_one_step() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = note(&mut app, &mut session, 35.0, 200.0, "ROUGH MACHINED FINISH").expect("note");
    assert_eq!(outcome.objects.len(), 1, "a plain note is one TEXT");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.note_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200); background masks, \
         symbols and associative attachment are NOT IMPLEMENTED",
        "a plain note keeps its diagnostic message verbatim"
    );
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
    assert_eq!(note.layer, LayerId(0));
    assert_eq!(note.draw_order, 800);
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

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("a leader row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn close(pair: (f64, f64), expected: (f64, f64)) -> bool {
    (pair.0 - expected.0).abs() < 1e-9 && (pair.1 - expected.1).abs() < 1e-9
}

#[test]
fn drawnote_leader_adds_a_paper_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = note_with_leader(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        80.0,
        220.0,
    )
    .expect("leader note");
    assert_eq!(
        outcome.objects.len(),
        4,
        "TEXT + leader LINE + two arrow legs"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    for entity in &entities {
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(entity.layer, LayerId(0));
    }
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert!(matches!(
        &entities[0].geometry,
        SemanticGeometry::Text { text, .. } if text == "SEE DETAIL"
    ));
    assert_eq!(entities[0].draw_order, 800);
    assert_eq!(entities[1].object.type_key, "AcDbLine");
    assert_eq!(entities[2].object.type_key, "AcDbLine");
    assert_eq!(entities[3].object.type_key, "AcDbLine");
    assert_eq!(entities[1].draw_order, 790, "leader line band");
    assert_eq!(entities[2].draw_order, 791, "first arrow leg");
    assert_eq!(entities[3].draw_order, 792, "second arrow leg");
    let (start, end) = line_points(entities[1]);
    assert!(
        close(start, (35.0, 200.0)),
        "the leader starts on the note insertion point: {start:?}"
    );
    assert!(
        close(end, (80.0, 220.0)),
        "the leader ends on the leader target: {end:?}"
    );
    // The anchor runs from the target back toward the note; both 3 mm legs
    // leave the target at ±15° around it.
    let dx = 35.0_f64 - 80.0;
    let dy = 200.0 - 220.0;
    let distance = dx.hypot(dy);
    let (ux, uy) = (dx / distance, dy / distance);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (entity, sign) in [(entities[2], 1.0_f64), (entities[3], -1.0_f64)] {
        let (start, end) = line_points(entity);
        assert!(
            close(start, (80.0, 220.0)),
            "an arrow leg starts at the target: {start:?}"
        );
        let s = sign * sin;
        let expected = (
            80.0 + 3.0 * (ux * cos - uy * s),
            220.0 + 3.0 * (ux * s + uy * cos),
        );
        assert!(
            close(end, expected),
            "arrow leg {sign} ends at {expected:?}, got {end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader note is still one transaction"
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "one undo removes leader row {id:?}"
        );
    }
}

#[test]
fn drawnote_refuses_non_finite_or_coincident_leader_targets() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (tx, ty) in [
        (f64::NAN, 50.0),
        (50.0, f64::INFINITY),
        (f64::NEG_INFINITY, 50.0),
    ] {
        let error = note_with_leader(&mut app, &mut session, 40.0, 40.0, "NOTE", tx, ty)
            .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_leader"), "{text}");
        assert!(text.contains("finite"), "{text}");
    }
    for (tx, ty) in [(40.0, 40.0), (40.0 + 1e-9, 40.0 - 1e-9)] {
        let error = note_with_leader(&mut app, &mut session, 40.0, 40.0, "NOTE", tx, ty)
            .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_leader"), "{text}");
        assert!(text.contains("must differ"), "{text}");
    }
    let error = note_with_leader(&mut app, &mut session, 40.0, 40.0, "   ", 80.0, 80.0)
        .expect_err("empty text");
    assert!(format!("{error}").contains("drawing.note_empty"), "{error}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refused leader notes change nothing"
    );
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

#[test]
fn drawnote_border_wraps_the_text_box_in_four_paper_lines() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome =
        note_with_border(&mut app, &mut session, 35.0, 200.0, text, None).expect("border note");
    assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    for entity in &entities {
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(entity.layer, LayerId(0));
    }
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    assert!(matches!(
        &entities[0].geometry,
        SemanticGeometry::Text { text: stored, .. } if stored == text
    ));
    // Declared estimate: every character is 0.7 * 3.5 mm, padding is 1 mm.
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    let left = 35.0 - 1.0;
    let bottom = 200.0 - 1.0;
    let right = 35.0 + width + 1.0;
    let top = 200.0 + 3.5 + 1.0;
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[1..].iter().zip(expected) {
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.draw_order, 795, "shared border band");
        let SemanticGeometry::Line {
            start: got_start,
            end: got_end,
        } = &entity.geometry
        else {
            panic!("a border edge is a LINE: {entity:?}");
        };
        assert_eq!(got_start.z, 0.0);
        assert_eq!(got_end.z, 0.0);
        assert!(
            close((got_start.x, got_start.y), start) && close((got_end.x, got_end.y), end),
            "border edge {start:?}->{end:?} got {got_start:?}->{got_end:?}"
        );
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.note_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("rectangular border"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a border note is one transaction"
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "one undo removes border row {id:?}"
        );
    }
    execute(&mut app, &mut session, CommandId::Redo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_some(),
            "redo restores border row {id:?}"
        );
    }
}

#[test]
fn drawnote_border_with_leader_keeps_text_leader_then_border_order() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome = note_with_border(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
    )
    .expect("border leader note");
    assert_eq!(
        outcome.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    assert_eq!(entities[1].draw_order, 790, "leader line band");
    assert_eq!(entities[2].draw_order, 791, "first arrow leg");
    assert_eq!(entities[3].draw_order, 792, "second arrow leg");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    let left = 35.0 - 1.0;
    let bottom = 200.0 - 1.0;
    let right = 35.0 + width + 1.0;
    let top = 200.0 + 3.5 + 1.0;
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[4..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        let (got_start, got_end) = line_points(entity);
        assert!(
            close(got_start, start) && close(got_end, end),
            "border edge {start:?}->{end:?} got {got_start:?}->{got_end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "undo removes {id:?}"
        );
    }
    execute(&mut app, &mut session, CommandId::Redo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_some(),
            "redo restores {id:?}"
        );
    }
}

#[test]
fn drawnote_border_refusals_write_nothing() {
    let (mut app, mut session) = note_app();
    let error = note_with_border(&mut app, &mut session, 35.0, 40.0, "NO SHEET", None)
        .expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (x, y, text, leader, code) in [
        (35.0, 40.0, "   ", None, "drawing.note_empty"),
        (f64::NAN, 40.0, "NOTE", None, "drawing.note_position"),
        (
            40.0,
            40.0,
            "NOTE",
            Some([f64::NAN, 50.0]),
            "drawing.note_leader",
        ),
        (
            40.0,
            40.0,
            "NOTE",
            Some([40.0, 40.0]),
            "drawing.note_leader",
        ),
    ] {
        let error =
            note_with_border(&mut app, &mut session, x, y, text, leader).expect_err("refused");
        assert!(format!("{error}").contains(code), "{code}: {error}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refused border notes change nothing"
    );
}

#[test]
fn drawnote_payload_mismatch_names_the_border_field() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DrawNote,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("payload mismatch");
    let text = format!("{error}");
    assert!(text.contains("drawing.note_payload"), "{text}");
    assert!(
        text.contains(
            "DrawNote { x, y, leader, text, border, border_shape, height, angle, justify, padding }"
        ),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
}

fn note_with_height(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
    border: bool,
    height: f64,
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
                leader,
                text: text.into(),
                border,
                height: Some(height),
                angle: None,
                justify: None,
                padding: None,
                border_shape: None,
            }),
        },
    )
}

#[test]
fn drawnote_height_scales_the_text_and_border_but_not_the_leader() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome = note_with_height(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
        true,
        5.0,
    )
    .expect("height note");
    assert_eq!(
        outcome.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200) with a leader line and arrow to \
         (80 , 220) with a rectangular border (4 paper lines); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    let SemanticGeometry::Text { height, .. } = &entities[0].geometry else {
        panic!("a note is TEXT");
    };
    assert!((height - 5.0).abs() < 1e-9);
    assert_eq!(entities[1].draw_order, 790, "leader line band");
    assert_eq!(entities[2].draw_order, 791, "first arrow leg");
    assert_eq!(entities[3].draw_order, 792, "second arrow leg");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
    let dx = 35.0_f64 - 80.0;
    let dy = 200.0 - 220.0;
    let distance = dx.hypot(dy);
    let (ux, uy) = (dx / distance, dy / distance);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (entity, sign) in [(entities[2], 1.0_f64), (entities[3], -1.0_f64)] {
        let (start, end) = line_points(entity);
        assert!(close(start, (80.0, 220.0)));
        let s = sign * sin;
        let expected = (
            80.0 + 3.0 * (ux * cos - uy * s),
            220.0 + 3.0 * (ux * s + uy * cos),
        );
        assert!(close(end, expected), "arrow legs keep the 3 mm length");
    }
    let width = text.chars().count() as f64 * 5.0 * 0.7;
    let left = 35.0 - 1.0;
    let bottom = 200.0 - 1.0;
    let right = 35.0 + width + 1.0;
    let top = 200.0 + 5.0 + 1.0;
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[4..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        let (got_start, got_end) = line_points(entity);
        assert!(
            close(got_start, start) && close(got_end, end),
            "border edge {start:?}->{end:?} got {got_start:?}->{got_end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "undo removes {id:?}"
        );
    }
}

#[test]
fn drawnote_height_without_border_scales_only_the_text() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = note_with_height(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "NOTE",
        None,
        false,
        2.5,
    )
    .expect("height note");
    assert_eq!(outcome.objects.len(), 1, "a plain height note is one TEXT");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 2.5 mm paper annotation at (35 , 200); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entity = drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("created entity");
    let SemanticGeometry::Text { height, .. } = &entity.geometry else {
        panic!("a note is TEXT");
    };
    assert!((height - 2.5).abs() < 1e-9);
    assert_eq!(entity.draw_order, 800);
}

#[test]
fn drawnote_default_and_explicit_default_height_are_identical() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "NOTE";
    let default =
        note_with_border(&mut app, &mut session, 35.0, 200.0, text, None).expect("default height");
    let explicit = note_with_height(&mut app, &mut session, 35.0, 200.0, text, None, true, 3.5)
        .expect("explicit default height");
    assert_eq!(
        default.diagnostics[0].message,
        explicit.diagnostics[0].message
    );
    assert_eq!(default.objects.len(), explicit.objects.len());
    assert_eq!(
        default.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let outcomes = [&default, &explicit];
    let entities: Vec<Vec<&DbEntity>> = outcomes
        .iter()
        .map(|outcome| {
            outcome
                .objects
                .iter()
                .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
                .collect()
        })
        .collect();
    for (left, right) in entities[0].iter().zip(&entities[1]) {
        assert_eq!(left.geometry, right.geometry);
        assert_eq!(left.draw_order, right.draw_order);
    }
}

#[test]
fn drawnote_refuses_invalid_heights_with_zero_writes_and_no_revision() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    for height in [
        0.0,
        -1.0,
        1000.1,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let error = note_with_height(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "NOTE",
            None,
            true,
            height,
        )
        .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_height"), "{height}: {text}");
        assert!(
            text.contains("DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000"),
            "{height}: {text}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "invalid heights change nothing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        before_count
    );
}
