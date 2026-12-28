//! `DRAWNOTE BORDER <style>`: the optional border outline style
//! (`BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON`) writes the matching paper
//! geometry from the same estimated text box, shares the text rotation about
//! `(x, y)`, and keeps the legacy `BOX`/no-shape four-LINE border verbatim.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::BorderShape;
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
fn border_note(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    border: bool,
    border_shape: Option<BorderShape>,
    leader: Option<[f64; 2]>,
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
                border_shape,
                height,
                angle,
                justify,
                padding,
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

fn close(pair: (f64, f64), expected: (f64, f64)) -> bool {
    (pair.0 - expected.0).abs() < 1e-9 && (pair.1 - expected.1).abs() < 1e-9
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("a border edge is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn assert_line(entity: &DbEntity, start: (f64, f64), end: (f64, f64)) {
    let (got_start, got_end) = line_points(entity);
    assert!(
        close(got_start, start),
        "line start {got_start:?} != {start:?}"
    );
    assert!(close(got_end, end), "line end {got_end:?} != {end:?}");
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
    assert_eq!(entity.draw_order, 795);
}

fn rotate_about(point: (f64, f64), origin: (f64, f64), angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let dx = point.0 - origin.0;
    let dy = point.1 - origin.1;
    (
        origin.0 + dx * cos - dy * sin,
        origin.1 + dx * sin + dy * cos,
    )
}

fn rotate_vector(vector: (f64, f64), angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    (
        vector.0 * cos - vector.1 * sin,
        vector.0 * sin + vector.1 * cos,
    )
}

struct Frame {
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
}

impl Frame {
    fn new(x: f64, y: f64, text: &str, height: f64, padding: f64, justify: TextAlignH) -> Self {
        let width = text.chars().count() as f64 * height * 0.7;
        let (left, right) = match justify {
            TextAlignH::Left => (x - padding, x + width + padding),
            TextAlignH::Center => (x - width / 2.0 - padding, x + width / 2.0 + padding),
            TextAlignH::Right => (x - width - padding, x + padding),
        };
        Self {
            left,
            right,
            bottom: y - padding,
            top: y + height + padding,
        }
    }

    fn width(&self) -> f64 {
        self.right - self.left
    }

    fn height(&self) -> f64 {
        self.top - self.bottom
    }

    fn cx(&self) -> f64 {
        (self.left + self.right) / 2.0
    }

    fn cy(&self) -> f64 {
        (self.bottom + self.top) / 2.0
    }
}

fn assert_closed_loop(
    entities: &[&DbEntity],
    vertices: &[(f64, f64)],
    origin: (f64, f64),
    rotation: f64,
) {
    assert_eq!(entities.len(), vertices.len());
    for index in 0..vertices.len() {
        let start = rotate_about(vertices[index], origin, rotation);
        let end = rotate_about(vertices[(index + 1) % vertices.len()], origin, rotation);
        assert_line(entities[index], start, end);
    }
}

#[allow(clippy::too_many_arguments)]
fn shape_note(
    app: &mut Application,
    session: &mut SessionState,
    shape: BorderShape,
    text: &str,
    height: Option<f64>,
    angle: Option<f64>,
    justify: Option<TextAlignH>,
    padding: Option<f64>,
) -> Vec<EntityId> {
    let outcome = border_note(
        app,
        session,
        35.0,
        200.0,
        text,
        true,
        Some(shape),
        None,
        height,
        angle,
        justify,
        padding,
    )
    .expect("border style note");
    outcome.objects.iter().map(|id| EntityId(id.0)).collect()
}

#[test]
fn drawnote_border_box_and_none_write_the_legacy_four_lines_verbatim() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        true,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .expect("legacy border");
    let explicit = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        true,
        Some(BorderShape::Box),
        None,
        None,
        None,
        None,
        None,
    )
    .expect("explicit BOX border");
    assert_eq!(
        plain.diagnostics[0].message, explicit.diagnostics[0].message,
        "BORDER BOX keeps the legacy diagnostic verbatim"
    );
    assert_eq!(
        plain.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first = created_entities(&drawing, &plain);
    let second = created_entities(&drawing, &explicit);
    assert_eq!(first.len(), 5, "TEXT + four border LINEs");
    assert_eq!(first.len(), second.len());
    for (left, right) in first.iter().zip(&second) {
        assert_eq!(left.object.type_key, right.object.type_key);
        assert_eq!(left.geometry, right.geometry);
        assert_eq!(left.draw_order, right.draw_order);
    }
    let frame = Frame::new(35.0, 200.0, "SEE DETAIL", 3.5, 1.0, TextAlignH::Left);
    let corners = [
        (frame.left, frame.bottom),
        (frame.right, frame.bottom),
        (frame.right, frame.top),
        (frame.left, frame.top),
    ];
    assert_closed_loop(&first[1..], &corners, (35.0, 200.0), 0.0);
}

#[test]
fn drawnote_border_shapes_circle_uses_one_bounding_box_ellipse() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (text, height, expected_major, expected_ratio) in [
        ("SEE DETAIL", 3.5, (14.25, 0.0), 7.5 / 28.5),
        ("X", 10.0, (0.0, 7.0), 11.0 / 14.0),
    ] {
        let frame = Frame::new(35.0, 200.0, text, height, 2.0, TextAlignH::Left);
        let outcome = border_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            text,
            true,
            Some(BorderShape::Circle),
            None,
            Some(height),
            None,
            None,
            Some(2.0),
        )
        .expect("circle border");
        assert_eq!(outcome.objects.len(), 2, "TEXT + one border ELLIPSE");
        assert_eq!(
            outcome.diagnostics[0].message,
            format!(
                "DRAWNOTE: wrote a {height} mm paper annotation at (35 , 200) with a circular \
                 border (1 paper ellipse); background masks, symbols and associative attachment \
                 are NOT IMPLEMENTED"
            )
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities = created_entities(&drawing, &outcome);
        assert_eq!(entities[0].object.type_key, "AcDbText");
        assert_eq!(entities[0].draw_order, 800);
        assert_eq!(entities[1].object.type_key, "AcDbEllipse");
        assert_eq!(entities[1].layer, LayerId(0));
        assert_eq!(entities[1].space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(entities[1].draw_order, 795);
        let SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } = &entities[1].geometry
        else {
            panic!("the circular border is one ELLIPSE: {:?}", entities[1]);
        };
        assert!(close((center.x, center.y), (frame.cx(), frame.cy())));
        assert_eq!(center.z, 0.0);
        assert!(close((normal.x, normal.y), (0.0, 0.0)));
        assert_eq!(normal.z, 1.0);
        assert!(close((major_axis.x, major_axis.y), expected_major));
        assert_eq!(major_axis.z, 0.0);
        assert!((ratio - expected_ratio).abs() < 1e-12, "ratio {ratio}");
        assert!(*ratio > 0.0 && *ratio <= 1.0);
        assert_eq!(*start, 0.0);
        assert!((sweep - std::f64::consts::TAU).abs() < 1e-12);
        // Bounding box equals the border rectangle.
        let half_x = major_axis.x.hypot(major_axis.y * ratio);
        let half_y = major_axis.y.hypot(major_axis.x * ratio);
        assert!(close(
            (center.x - half_x, center.y - half_y),
            (frame.left, frame.bottom)
        ));
        assert!(close(
            (center.x + half_x, center.y + half_y),
            (frame.right, frame.top)
        ));
    }
}

#[test]
fn drawnote_border_shapes_write_the_closed_polygon_vertex_loops() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let frame = Frame::new(35.0, 200.0, text, 3.5, 1.0, TextAlignH::Left);
    let w = frame.width();
    let h = frame.height();
    let cx = frame.cx();
    let cy = frame.cy();
    let cases: Vec<(BorderShape, Vec<(f64, f64)>, &str)> = vec![
        (
            BorderShape::Triangle,
            vec![
                (frame.left, frame.bottom),
                (frame.right, frame.bottom),
                (cx, frame.top),
            ],
            "triangular border (3 paper lines)",
        ),
        (
            BorderShape::Diamond,
            vec![
                (cx, frame.top),
                (frame.right, cy),
                (cx, frame.bottom),
                (frame.left, cy),
            ],
            "diamond border (4 paper lines)",
        ),
        (
            BorderShape::Hexagon,
            vec![
                (frame.left + 0.25 * w, frame.bottom),
                (frame.left + 0.75 * w, frame.bottom),
                (frame.right, cy),
                (frame.left + 0.75 * w, frame.top),
                (frame.left + 0.25 * w, frame.top),
                (frame.left, cy),
            ],
            "hexagonal border (6 paper lines)",
        ),
        (
            BorderShape::Pentagon,
            vec![
                (cx, frame.top),
                (frame.right, frame.top - 0.25 * h),
                (frame.left + 0.8 * w, frame.bottom),
                (frame.left + 0.2 * w, frame.bottom),
                (frame.left, frame.top - 0.25 * h),
            ],
            "pentagonal border (5 paper lines)",
        ),
    ];
    for (shape, vertices, detail) in cases {
        let ids = shape_note(&mut app, &mut session, shape, text, None, None, None, None);
        assert_eq!(ids.len(), vertices.len() + 1, "{shape:?}: TEXT + outline");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities: Vec<&DbEntity> = ids
            .iter()
            .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
            .collect();
        assert_eq!(entities[0].object.type_key, "AcDbText");
        assert_eq!(entities[0].draw_order, 800);
        assert_closed_loop(&entities[1..], &vertices, (35.0, 200.0), 0.0);
        let outcome = border_note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            text,
            true,
            Some(shape),
            None,
            None,
            None,
            None,
            None,
        )
        .expect("shape diagnostic");
        assert!(
            outcome.diagnostics[0].message.contains(detail),
            "{shape:?}: {}",
            outcome.diagnostics[0].message
        );
    }
}

#[test]
fn drawnote_border_shapes_follow_justify_padding_and_height() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let frame = Frame::new(35.0, 200.0, text, 5.0, 2.0, TextAlignH::Right);
    let ids = shape_note(
        &mut app,
        &mut session,
        BorderShape::Triangle,
        text,
        Some(5.0),
        None,
        Some(TextAlignH::Right),
        Some(2.0),
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = ids
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
        .collect();
    let vertices = [
        (frame.left, frame.bottom),
        (frame.right, frame.bottom),
        (frame.cx(), frame.top),
    ];
    assert_closed_loop(&entities[1..], &vertices, (35.0, 200.0), 0.0);
    let SemanticGeometry::Text {
        h_align, height, ..
    } = &entities[0].geometry
    else {
        panic!("a note is TEXT");
    };
    assert_eq!(*h_align, TextAlignH::Right);
    assert!((height - 5.0).abs() < 1e-9);
}

#[test]
fn drawnote_border_shapes_rotate_polygons_and_the_circle_about_the_origin() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let frame = Frame::new(35.0, 200.0, text, 3.5, 1.0, TextAlignH::Left);
    let w = frame.width();
    let h = frame.height();
    let cx = frame.cx();
    let cy = frame.cy();
    let origin = (35.0, 200.0);
    let rotation = std::f64::consts::FRAC_PI_2;
    for (shape, vertices) in [
        (
            BorderShape::Triangle,
            vec![
                (frame.left, frame.bottom),
                (frame.right, frame.bottom),
                (cx, frame.top),
            ],
        ),
        (
            BorderShape::Diamond,
            vec![
                (cx, frame.top),
                (frame.right, cy),
                (cx, frame.bottom),
                (frame.left, cy),
            ],
        ),
        (
            BorderShape::Hexagon,
            vec![
                (frame.left + 0.25 * w, frame.bottom),
                (frame.left + 0.75 * w, frame.bottom),
                (frame.right, cy),
                (frame.left + 0.75 * w, frame.top),
                (frame.left + 0.25 * w, frame.top),
                (frame.left, cy),
            ],
        ),
        (
            BorderShape::Pentagon,
            vec![
                (cx, frame.top),
                (frame.right, frame.top - 0.25 * h),
                (frame.left + 0.8 * w, frame.bottom),
                (frame.left + 0.2 * w, frame.bottom),
                (frame.left, frame.top - 0.25 * h),
            ],
        ),
    ] {
        let ids = shape_note(
            &mut app,
            &mut session,
            shape,
            text,
            None,
            Some(90.0),
            None,
            None,
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities: Vec<&DbEntity> = ids
            .iter()
            .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
            .collect();
        assert_closed_loop(&entities[1..], &vertices, origin, rotation);
    }
    // CIRCLE: the ellipse center and major axis rotate about `(x, y)`.
    let frame = Frame::new(35.0, 200.0, text, 3.5, 1.0, TextAlignH::Left);
    let ids = shape_note(
        &mut app,
        &mut session,
        BorderShape::Circle,
        text,
        None,
        Some(90.0),
        None,
        None,
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = ids
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
        .collect();
    let SemanticGeometry::Ellipse {
        center,
        major_axis,
        ratio,
        ..
    } = &entities[1].geometry
    else {
        panic!("the circular border is one ELLIPSE");
    };
    let expected_center = rotate_about((frame.cx(), frame.cy()), origin, rotation);
    assert!(close((center.x, center.y), expected_center));
    let expected_axis = rotate_vector((frame.width() / 2.0, 0.0), rotation);
    assert!(close((major_axis.x, major_axis.y), expected_axis));
    assert!((ratio - frame.height() / frame.width()).abs() < 1e-12);
}

#[test]
fn drawnote_border_shapes_keep_the_leader_and_undo_in_one_step() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        true,
        Some(BorderShape::Hexagon),
        Some([80.0, 220.0]),
        None,
        None,
        None,
        None,
    )
    .expect("hexagon leader note");
    assert_eq!(
        outcome.objects.len(),
        10,
        "TEXT + 3 leader rows + 6 border lines"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    let orders: Vec<i64> = entities.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(
        orders,
        vec![800, 790, 791, 792, 795, 795, 795, 795, 795, 795]
    );
    assert_eq!(entities[0].object.type_key, "AcDbText");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
    assert_eq!(entities[2].object.type_key, "AcDbLine");
    assert_eq!(entities[3].object.type_key, "AcDbLine");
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
fn drawnote_border_shape_has_no_effect_without_a_border() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        false,
        Some(BorderShape::Circle),
        None,
        None,
        None,
        None,
        None,
    )
    .expect("shape without border");
    assert_eq!(outcome.objects.len(), 1, "no border means only the TEXT");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
}
