//! `DRAWNOTE ... PADDING <mm>`: the border padding follows the input (default
//! 1.0 mm; `PADDING 0` puts the border tight on the estimated text box), and
//! omitting it / `PADDING 1` keeps the legacy border geometry verbatim.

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
fn padding_note(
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

fn assert_corners(entities: &[&DbEntity], left: f64, right: f64, bottom: f64, top: f64) {
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    assert_eq!(entities.len(), 4, "four border LINEs");
    for (entity, (start, end)) in entities.iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
        assert_line(entity, start, end);
    }
}

#[test]
fn padding_two_uses_the_padding_for_every_justify() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    for (justify, expected_justify, left, right) in [
        (None, TextAlignH::Left, 33.0, 35.0 + width + 2.0),
        (
            Some(TextAlignH::Left),
            TextAlignH::Left,
            33.0,
            35.0 + width + 2.0,
        ),
        (
            Some(TextAlignH::Center),
            TextAlignH::Center,
            35.0 - width / 2.0 - 2.0,
            35.0 + width / 2.0 + 2.0,
        ),
        (
            Some(TextAlignH::Right),
            TextAlignH::Right,
            35.0 - width - 2.0,
            37.0,
        ),
    ] {
        let outcome = padding_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            text,
            None,
            true,
            None,
            None,
            justify,
            Some(2.0),
        )
        .expect("padded border note");
        assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
        assert_eq!(
            outcome.diagnostics[0].message,
            "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
             (4 paper lines); background masks, symbols and associative attachment are NOT \
             IMPLEMENTED"
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities = created_entities(&drawing, &outcome);
        let SemanticGeometry::Text { h_align, .. } = &entities[0].geometry else {
            panic!("a note is TEXT: {:?}", entities[0]);
        };
        assert_eq!(*h_align, expected_justify, "{justify:?}");
        assert_corners(&entities[1..], left, right, 198.0, 205.5);
    }
}

#[test]
fn padding_zero_puts_the_border_tight_on_the_text() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let outcome = padding_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        None,
        None,
        Some(0.0),
    )
    .expect("zero-padding border note");
    assert_eq!(outcome.objects.len(), 5);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    assert_corners(&entities[1..], 35.0, 35.0 + width, 200.0, 203.5);
}

#[test]
fn padding_one_hundred_maximum_is_kept_verbatim() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "NOTE";
    let outcome = padding_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        None,
        None,
        Some(1000.0),
    )
    .expect("maximum-padding border note");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    assert_corners(
        &entities[1..],
        35.0 - 1000.0,
        35.0 + width + 1000.0,
        200.0 - 1000.0,
        200.0 + 3.5 + 1000.0,
    );
}

#[test]
fn padding_one_matches_the_omitted_padding_verbatim() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (leader, border, height, angle, justify) in [
        (None, false, None, None, None),
        (None, true, None, None, None),
        (None, true, Some(5.0), Some(30.0), Some(TextAlignH::Center)),
        (
            Some([80.0, 220.0]),
            true,
            Some(5.0),
            Some(30.0),
            Some(TextAlignH::Right),
        ),
        (Some([80.0, 220.0]), false, None, None, None),
    ] {
        let omitted = padding_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "SEE DETAIL",
            leader,
            border,
            height,
            angle,
            justify,
            None,
        )
        .expect("default padding");
        let explicit = padding_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "SEE DETAIL",
            leader,
            border,
            height,
            angle,
            justify,
            Some(1.0),
        )
        .expect("explicit 1 mm padding");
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
    }
}

#[test]
fn padding_two_rotates_the_border_with_height_and_angle() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = padding_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        None,
        true,
        Some(5.0),
        Some(90.0),
        None,
        Some(2.0),
    )
    .expect("padded rotated border note");
    assert_eq!(outcome.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT \
         IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    // width = 10 characters * 5 mm * 0.7 = 35; left padding 2 -> unrotated
    // [33, 72] x [198, 207], rotated 90° about (35, 200).
    let expected = [
        ((37.0, 198.0), (37.0, 237.0)),
        ((37.0, 237.0), (28.0, 237.0)),
        ((28.0, 237.0), (28.0, 198.0)),
        ((28.0, 198.0), (37.0, 198.0)),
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
fn padding_does_not_change_the_leader_or_arrow() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let one = padding_note(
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
        Some(1.0),
    )
    .expect("1 mm padding leader note");
    let two = padding_note(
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
        Some(2.0),
    )
    .expect("2 mm padding leader note");
    assert_eq!(one.objects.len(), 8, "TEXT + leader + arrow legs + border");
    assert_eq!(two.objects.len(), 8, "TEXT + leader + arrow legs + border");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first = created_entities(&drawing, &one);
    let second = created_entities(&drawing, &two);
    let first_orders: Vec<i64> = first.iter().map(|entity| entity.draw_order).collect();
    let second_orders: Vec<i64> = second.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(first_orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    assert_eq!(second_orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    // TEXT and the leader/arrow geometry stay identical across padding values;
    // only the four border LINEs change.
    for (left, right) in first[..4].iter().zip(&second[..4]) {
        assert_eq!(left.geometry, right.geometry);
        assert_eq!(left.layer, right.layer);
        assert_eq!(left.space, right.space);
        assert_eq!(left.draw_order, right.draw_order);
    }
    assert_line(second[1], (35.0, 200.0), (80.0, 220.0));
    let width = "SEE DETAIL".chars().count() as f64 * 3.5 * 0.7;
    assert_corners(&second[4..], 33.0, 35.0 + width + 2.0, 198.0, 205.5);
}

#[test]
fn padding_without_a_border_has_no_effect() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let omitted = padding_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        None,
        false,
        None,
        None,
        None,
        None,
    )
    .expect("no border, default padding");
    let huge = padding_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        None,
        false,
        None,
        None,
        None,
        Some(999.0),
    )
    .expect("no border, explicit padding");
    assert_eq!(omitted.objects.len(), 1, "TEXT only");
    assert_eq!(huge.objects.len(), 1, "TEXT only");
    assert_eq!(omitted.diagnostics[0].message, huge.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first = created_entities(&drawing, &omitted);
    let second = created_entities(&drawing, &huge);
    assert_eq!(first[0].geometry, second[0].geometry);
}

#[test]
fn padding_invalid_values_are_refused_without_writing() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    for padding in [
        -1.0,
        -0.001,
        1000.1,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let error = padding_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "NOTE",
            None,
            true,
            None,
            None,
            None,
            Some(padding),
        )
        .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_padding"), "{padding}: {text}");
        assert!(
            text.contains("DRAWNOTE PADDING must be finite, at least 0 and at most 1000"),
            "{padding}: {text}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "invalid padding changes nothing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        before_count
    );
}
