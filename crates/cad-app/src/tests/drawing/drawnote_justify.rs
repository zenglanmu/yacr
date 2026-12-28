//! `DRAWNOTE ... JUSTIFY LEFT|CENTER|RIGHT`: the paper TEXT `h_align` follows
//! the alignment and the border estimate is anchored on the note origin (`x`);
//! `LEFT` (and omitting `JUSTIFY`) keeps the legacy geometry verbatim.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_domain::TextAlignH;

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

#[allow(clippy::too_many_arguments)]
fn justify_note(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
    border: bool,
    height: Option<f64>,
    angle: Option<f64>,
    justify: Option<TextAlignH>,
    padding: Option<f64>,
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
                height,
                angle,
                justify,
                padding,
                border_shape: None,
            }),
        },
    )
}

fn created_entities<'a>(
    drawing: &'a cad_db::DrawingDatabase,
    outcome: &CommandOutcome,
) -> Vec<&'a DbEntity> {
    outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect()
}

fn text_align(entity: &DbEntity) -> TextAlignH {
    let SemanticGeometry::Text { h_align, .. } = &entity.geometry else {
        panic!("a note is TEXT: {entity:?}");
    };
    *h_align
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("an edge is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn assert_line(entity: &DbEntity, start: (f64, f64), end: (f64, f64)) {
    let (got_start, got_end) = line_points(entity);
    assert!(
        (got_start.0 - start.0).abs() < 1e-9 && (got_start.1 - start.1).abs() < 1e-9,
        "line start {got_start:?} != {start:?}"
    );
    assert!(
        (got_end.0 - end.0).abs() < 1e-9 && (got_end.1 - end.1).abs() < 1e-9,
        "line end {got_end:?} != {end:?}"
    );
}

#[test]
fn justify_center_aligns_the_text_and_centers_the_border() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome = justify_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        None,
        Some(TextAlignH::Center),
        None,
    )
    .expect("centered border note");
    assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.note_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT \
         IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    let SemanticGeometry::Text {
        position, height, ..
    } = &entities[0].geometry
    else {
        panic!("a note is TEXT: {:?}", entities[0]);
    };
    assert_eq!(text_align(entities[0]), TextAlignH::Center);
    assert!((position.x - 35.0).abs() < 1e-9);
    assert!((position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.5).abs() < 1e-9);
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    let left = 35.0 - width / 2.0 - 1.0;
    let right = 35.0 + width / 2.0 + 1.0;
    let bottom = 200.0 - 1.0;
    let top = 200.0 + 3.5 + 1.0;
    assert!((left - 21.75).abs() < 1e-9);
    assert!((right - 48.25).abs() < 1e-9);
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[1..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_line(entity, start, end);
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(drawing.entity(EntityId(id.0)).is_none());
    }
}

#[test]
fn justify_right_aligns_the_text_and_ends_the_border_at_the_origin() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let outcome = justify_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        None,
        Some(TextAlignH::Right),
        None,
    )
    .expect("right-aligned border note");
    assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT \
         IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    assert_eq!(text_align(entities[0]), TextAlignH::Right);
    let SemanticGeometry::Text { position, .. } = &entities[0].geometry else {
        panic!("a note is TEXT: {:?}", entities[0]);
    };
    assert!((position.x - 35.0).abs() < 1e-9);
    assert!((position.y - 200.0).abs() < 1e-9);
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    let left = 35.0 - width - 1.0;
    let right: f64 = 35.0 + 1.0;
    let bottom = 200.0 - 1.0;
    let top = 200.0 + 3.5 + 1.0;
    assert!((left - 9.5).abs() < 1e-9);
    assert!((right - 36.0).abs() < 1e-9);
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[1..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_line(entity, start, end);
    }
}

#[test]
fn justify_left_matches_the_omitted_justify_geometry_verbatim() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (leader, border, height, angle) in [
        (None, false, None, None),
        (None, true, None, None),
        (Some([80.0, 220.0]), true, Some(5.0), Some(30.0)),
    ] {
        let omitted = justify_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "SEE DETAIL",
            leader,
            border,
            height,
            angle,
            None,
            None,
        )
        .expect("default note");
        let explicit = justify_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "SEE DETAIL",
            leader,
            border,
            height,
            angle,
            Some(TextAlignH::Left),
            None,
        )
        .expect("left note");
        assert_eq!(omitted.objects.len(), explicit.objects.len());
        assert_eq!(
            omitted.diagnostics[0].message,
            explicit.diagnostics[0].message
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let first = created_entities(&drawing, &omitted);
        let second = created_entities(&drawing, &explicit);
        for (left, right) in first.iter().zip(&second) {
            assert_eq!(left.object.type_key, right.object.type_key);
            assert_eq!(left.layer, right.layer);
            assert_eq!(left.space, right.space);
            assert_eq!(left.draw_order, right.draw_order);
            assert_eq!(left.geometry, right.geometry);
        }
        assert_eq!(text_align(first[0]), TextAlignH::Left);
    }
}

#[test]
fn justify_center_combines_with_border_height_and_angle() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = justify_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        None,
        true,
        Some(5.0),
        Some(90.0),
        Some(TextAlignH::Center),
        None,
    )
    .expect("centered rotated border note");
    assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT \
         IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    assert_eq!(text_align(entities[0]), TextAlignH::Center);
    let SemanticGeometry::Text {
        height, rotation, ..
    } = &entities[0].geometry
    else {
        panic!("a note is TEXT: {:?}", entities[0]);
    };
    assert!((height - 5.0).abs() < 1e-9);
    assert!((rotation - 90.0_f64.to_radians()).abs() < 1e-12);
    // width = 10 characters * 5 mm * 0.7 = 35; center around x = 35 with 1 mm
    // padding -> unrotated [16.5, 53.5] x [199, 206], rotated 90° about (35, 200).
    let expected = [
        ((36.0, 181.5), (36.0, 218.5)),
        ((36.0, 218.5), (29.0, 218.5)),
        ((29.0, 218.5), (29.0, 181.5)),
        ((29.0, 181.5), (36.0, 181.5)),
    ];
    for (entity, (start, end)) in entities[1..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_line(entity, start, end);
    }
    let orders: Vec<i64> = entities.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(orders, vec![800, 795, 795, 795, 795]);
}

#[test]
fn justify_right_keeps_the_legacy_leader_and_arrow_geometry() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let left = justify_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        true,
        None,
        None,
        None,
        None,
    )
    .expect("left leader note");
    let right = justify_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        true,
        None,
        None,
        Some(TextAlignH::Right),
        None,
    )
    .expect("right leader note");
    assert_eq!(left.objects.len(), 8, "TEXT + leader + arrow legs + border");
    assert_eq!(
        right.objects.len(),
        8,
        "TEXT + leader + arrow legs + border"
    );
    assert_eq!(left.diagnostics[0].message, right.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let left_entities = created_entities(&drawing, &left);
    let right_entities = created_entities(&drawing, &right);
    assert_eq!(text_align(left_entities[0]), TextAlignH::Left);
    assert_eq!(text_align(right_entities[0]), TextAlignH::Right);
    let left_orders: Vec<i64> = left_entities
        .iter()
        .map(|entity| entity.draw_order)
        .collect();
    let right_orders: Vec<i64> = right_entities
        .iter()
        .map(|entity| entity.draw_order)
        .collect();
    assert_eq!(left_orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    assert_eq!(right_orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    // Leader line and both arrow legs start from the note origin (35, 200) and
    // are independent of the horizontal alignment.
    for (first, second) in left_entities[1..4].iter().zip(&right_entities[1..4]) {
        assert_eq!(first.geometry, second.geometry);
        assert_eq!(first.layer, second.layer);
        assert_eq!(first.space, second.space);
        assert_eq!(first.draw_order, second.draw_order);
    }
    assert_line(right_entities[1], (35.0, 200.0), (80.0, 220.0));
    // The right-aligned border still ends at the note origin (x = 35).
    let width = "SEE DETAIL".chars().count() as f64 * 3.5 * 0.7;
    let left_x = 35.0 - width - 1.0;
    let right_x = 35.0 + 1.0;
    let bottom = 199.0;
    let top = 204.5;
    let expected = [
        ((left_x, bottom), (right_x, bottom)),
        ((right_x, bottom), (right_x, top)),
        ((right_x, top), (left_x, top)),
        ((left_x, top), (left_x, bottom)),
    ];
    for (entity, (start, end)) in right_entities[4..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_line(entity, start, end);
    }
}
