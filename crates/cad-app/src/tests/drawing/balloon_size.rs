//! `BALLOON ... [SIZE TIGHT|<mm>]`: the optional outline radius tail.
//!
//! No `SIZE` (and `SIZE 10`) keeps the legacy 5 mm radius and its exact
//! diagnostics; `SIZE <mm>` uses `mm / 2`; `SIZE TIGHT` fits the item digits
//! with `max(2.5, digits·3.0·0.7/2 + 1.0)`. The borderless `None` and
//! `Underline` shapes accept `SIZE` but keep their text box/underline
//! geometry.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::BalloonSize;

const SYMBOL_ORDER: i64 = 810;
const ARROW_ORDER: i64 = 812;

fn balloon_app() -> (Application, SessionState) {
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

fn make_drawing(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("drawing sheet");
}

#[allow(clippy::too_many_arguments)]
fn run_balloon(
    app: &mut Application,
    session: &mut SessionState,
    item: u32,
    x: f64,
    y: f64,
    leader: Option<[f64; 2]>,
    shape: crate::BalloonShape,
    size: Option<BalloonSize>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Balloon,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Balloon(crate::BalloonInput {
                item,
                x,
                y,
                leader,
                shape,
                size,
            }),
        },
    )
}

fn created_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("an outline row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn circle_row(entity: &DbEntity) -> ((f64, f64), f64) {
    let SemanticGeometry::Circle { center, radius, .. } = &entity.geometry else {
        panic!("an outline row is a CIRCLE: {entity:?}");
    };
    ((center.x, center.y), *radius)
}

fn text_row(entity: &DbEntity) -> (&str, (f64, f64), f64) {
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entity.geometry
    else {
        panic!("expected the item TEXT: {entity:?}");
    };
    (text.as_str(), (position.x, position.y), *height)
}

fn close(actual: (f64, f64), expected: (f64, f64)) -> bool {
    (actual.0 - expected.0).abs() < 1e-9 && (actual.1 - expected.1).abs() < 1e-9
}

fn symbol_band_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(LayoutId(1))
                && (SYMBOL_ORDER..=ARROW_ORDER + 1).contains(&entity.draw_order)
        })
        .count()
}

#[test]
fn fixed_size_uses_half_the_millimetre_diameter() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Circle,
        Some(BalloonSize::Fixed(12.5)),
    )
    .expect("fixed size circle");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 2);
    let (center, radius) = circle_row(&entities[0]);
    assert!(close(center, (35.0, 200.0)));
    assert!((radius - 6.25).abs() < 1e-12, "SIZE 12.5 keeps R=6.25");
    let (label, position, height) = text_row(&entities[1]);
    assert_eq!(label, "7");
    assert!(close(position, (35.0, 200.0)));
    assert!((height - 3.0).abs() < 1e-12);
    assert!(outcome.diagnostics[0]
        .message
        .contains("6.25 mm paper circle"));
}

#[test]
fn fixed_ten_matches_the_omitted_size_geometry_and_message() {
    for shape in [
        crate::BalloonShape::Circle,
        crate::BalloonShape::Square,
        crate::BalloonShape::Box,
        crate::BalloonShape::SquareSplitLine,
        crate::BalloonShape::SquareCircleInspection,
        crate::BalloonShape::None,
        crate::BalloonShape::Underline,
    ] {
        let (mut app_none, mut session_none) = balloon_app();
        make_drawing(&mut app_none, &mut session_none);
        let legacy = run_balloon(
            &mut app_none,
            &mut session_none,
            7,
            35.0,
            200.0,
            None,
            shape,
            None,
        )
        .expect("legacy balloon");
        let legacy_entities = created_entities(&app_none, &legacy);

        let (mut app_ten, mut session_ten) = balloon_app();
        make_drawing(&mut app_ten, &mut session_ten);
        let explicit = run_balloon(
            &mut app_ten,
            &mut session_ten,
            7,
            35.0,
            200.0,
            None,
            shape,
            Some(BalloonSize::Fixed(10.0)),
        )
        .expect("SIZE 10 balloon");
        let explicit_entities = created_entities(&app_ten, &explicit);
        assert_eq!(
            legacy_entities, explicit_entities,
            "SIZE 10 geometry matches the default 5 mm radius for {shape:?}"
        );
        assert_eq!(
            legacy.diagnostics[0].message, explicit.diagnostics[0].message,
            "SIZE 10 keeps the legacy diagnostic for {shape:?}"
        );
    }
}

#[test]
fn no_size_keeps_the_legacy_circle_message_verbatim() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 220.0]),
        crate::BalloonShape::Circle,
        None,
    )
    .expect("legacy circle");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 5 mm paper circle at (35 , 200) with a leader line \
         and V arrow to (80 , 220); associative BOM links and a symbol library are NOT \
         IMPLEMENTED"
    );
    let entities = created_entities(&app, &outcome);
    let (center, radius) = circle_row(&entities[0]);
    assert!(close(center, (35.0, 200.0)));
    assert!((radius - 5.0).abs() < 1e-12);
}

#[test]
fn tight_size_fits_the_item_digit_count() {
    for (item, radius) in [(1u32, 2.5), (12, 3.1), (123, 4.15), (1234, 5.2)] {
        let (mut app, mut session) = balloon_app();
        make_drawing(&mut app, &mut session);
        let outcome = run_balloon(
            &mut app,
            &mut session,
            item,
            35.0,
            200.0,
            None,
            crate::BalloonShape::Circle,
            Some(BalloonSize::Tight),
        )
        .expect("tight circle");
        let entities = created_entities(&app, &outcome);
        let (center, actual) = circle_row(&entities[0]);
        assert!(close(center, (35.0, 200.0)));
        assert!(
            (actual - radius).abs() < 1e-9,
            "item {item} tight radius: expected {radius}, got {actual}"
        );
        let (label, position, height) = text_row(&entities[1]);
        assert_eq!(label, item.to_string());
        assert!(close(position, (35.0, 200.0)));
        assert!((height - 3.0).abs() < 1e-12);
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("{radius} mm paper circle")),
            "tight message names the fitted radius: {}",
            outcome.diagnostics[0].message
        );
    }
}

#[test]
fn fixed_size_scales_the_square_and_box_outlines() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Square,
        Some(BalloonSize::Fixed(12.5)),
    )
    .expect("fixed square");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 5);
    let half = 6.25 / std::f64::consts::SQRT_2;
    let expected = [
        (35.0 - half, 200.0 - half),
        (35.0 + half, 200.0 - half),
        (35.0 + half, 200.0 + half),
        (35.0 - half, 200.0 + half),
    ];
    for (index, row) in entities[..4].iter().enumerate() {
        let (start, end) = line_points(row);
        assert!(close(start, expected[index]), "square edge {index} start");
        assert!(
            close(end, expected[(index + 1) % 4]),
            "square edge {index} end"
        );
    }

    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        12,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Box,
        Some(BalloonSize::Tight),
    )
    .expect("tight box");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 5);
    let radius = 3.1;
    let half_height = radius / 2.0;
    let expected = [
        (35.0 - radius, 200.0 - half_height),
        (35.0 + radius, 200.0 - half_height),
        (35.0 + radius, 200.0 + half_height),
        (35.0 - radius, 200.0 + half_height),
    ];
    for (index, row) in entities[..4].iter().enumerate() {
        let (start, end) = line_points(row);
        assert!(close(start, expected[index]), "box edge {index} start");
        assert!(
            close(end, expected[(index + 1) % 4]),
            "box edge {index} end"
        );
    }
}

#[test]
fn size_scales_the_inspection_circle_and_the_split_lines() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        1,
        35.0,
        200.0,
        None,
        crate::BalloonShape::SquareCircleInspection,
        Some(BalloonSize::Tight),
    )
    .expect("tight inspection");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 6);
    let half = 2.5 / std::f64::consts::SQRT_2;
    assert!(close(
        line_points(&entities[0]).0,
        (35.0 - half, 200.0 - half)
    ));
    let (center, radius) = circle_row(&entities[4]);
    assert!(close(center, (35.0, 200.0)));
    assert!((radius - half).abs() < 1e-12, "inspection radius R/√2");

    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::SquareSplitLine,
        Some(BalloonSize::Fixed(8.0)),
    )
    .expect("fixed square split");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 6);
    let half = 4.0 / std::f64::consts::SQRT_2;
    let (start, end) = line_points(&entities[4]);
    assert!(close(start, (35.0 - half, 200.0)));
    assert!(close(end, (35.0 + half, 200.0)));

    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::CircularSplitLine,
        Some(BalloonSize::Fixed(8.0)),
    )
    .expect("fixed circular split");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 3);
    let (_, radius) = circle_row(&entities[0]);
    assert!((radius - 4.0).abs() < 1e-12);
    let (start, end) = line_points(&entities[1]);
    assert!(close(start, (31.0, 200.0)));
    assert!(close(end, (39.0, 200.0)));
}

#[test]
fn size_scales_a_polygon_outline_vertex_radius() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        123,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Triangle,
        Some(BalloonSize::Tight),
    )
    .expect("tight triangle");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 4);
    let radius = 4.15;
    let half = radius / 2.0;
    let dx = half * 3.0_f64.sqrt();
    let expected = [
        (35.0, 200.0 + radius),
        (35.0 - dx, 200.0 - half),
        (35.0 + dx, 200.0 - half),
    ];
    for (index, row) in entities[..3].iter().enumerate() {
        let (start, end) = line_points(row);
        assert!(close(start, expected[index]), "triangle vertex {index}");
        assert!(close(end, expected[(index + 1) % 3]));
    }
}

#[test]
fn size_scales_the_leader_rim() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 200.0]),
        crate::BalloonShape::Circle,
        Some(BalloonSize::Fixed(8.0)),
    )
    .expect("fixed circle leader");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 5);
    let (start, end) = line_points(&entities[2]);
    assert!(close(start, (39.0, 200.0)), "circle rim uses R=4");
    assert!(close(end, (80.0, 200.0)));

    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_balloon(
        &mut app,
        &mut session,
        12,
        35.0,
        200.0,
        Some([80.0, 200.0]),
        crate::BalloonShape::Box,
        Some(BalloonSize::Tight),
    )
    .expect("tight box leader");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 8);
    let (start, end) = line_points(&entities[5]);
    assert!(close(start, (38.1, 200.0)), "box rim uses half-width R=3.1");
    assert!(close(end, (80.0, 200.0)));
}

#[test]
fn borderless_shapes_keep_their_geometry_and_leader_rim_with_size() {
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        let (mut app_none, mut session_none) = balloon_app();
        make_drawing(&mut app_none, &mut session_none);
        let legacy = run_balloon(
            &mut app_none,
            &mut session_none,
            1,
            35.0,
            200.0,
            Some([80.0, 200.0]),
            shape,
            None,
        )
        .expect("borderless leader");
        let legacy_entities = created_entities(&app_none, &legacy);

        let (mut app_size, mut session_size) = balloon_app();
        make_drawing(&mut app_size, &mut session_size);
        let sized = run_balloon(
            &mut app_size,
            &mut session_size,
            1,
            35.0,
            200.0,
            Some([80.0, 200.0]),
            shape,
            Some(BalloonSize::Fixed(50.0)),
        )
        .expect("borderless sized leader");
        let sized_entities = created_entities(&app_size, &sized);
        assert_eq!(
            legacy_entities, sized_entities,
            "SIZE has no geometry effect on {shape:?}"
        );
        assert_eq!(legacy.diagnostics[0].message, sized.diagnostics[0].message);
        let leader_index = match shape {
            crate::BalloonShape::None => 1,
            crate::BalloonShape::Underline => 2,
            _ => unreachable!(),
        };
        let (start, _) = line_points(&sized_entities[leader_index]);
        assert!(
            close(start, (37.05, 200.0)),
            "the text-box rim half-width stays 2.05 mm"
        );
    }
}

#[test]
fn invalid_size_refuses_before_writing() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for size in [
        BalloonSize::Fixed(0.0),
        BalloonSize::Fixed(-1.0),
        BalloonSize::Fixed(1000.0001),
        BalloonSize::Fixed(f64::NAN),
        BalloonSize::Fixed(f64::INFINITY),
        BalloonSize::Fixed(f64::NEG_INFINITY),
    ] {
        let error = run_balloon(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            None,
            crate::BalloonShape::Circle,
            Some(size),
        )
        .expect_err("invalid size");
        assert!(
            format!("{error}").contains("drawing.balloon_size"),
            "{size:?}: {error}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let error = run_balloon(
        &mut app,
        &mut session,
        0,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Circle,
        Some(BalloonSize::Tight),
    )
    .expect_err("zero item");
    assert!(format!("{error}").contains("drawing.balloon_item"));
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn size_can_be_mixed_with_every_shape_and_undo_removes_the_placement() {
    for shape in [
        crate::BalloonShape::Circle,
        crate::BalloonShape::Square,
        crate::BalloonShape::Triangle,
        crate::BalloonShape::Hexagon,
        crate::BalloonShape::Diamond,
        crate::BalloonShape::Flag,
        crate::BalloonShape::Pentagon,
        crate::BalloonShape::FlagTriangle,
        crate::BalloonShape::CircularSplitLine,
        crate::BalloonShape::Box,
        crate::BalloonShape::SquareSplitLine,
        crate::BalloonShape::None,
        crate::BalloonShape::Underline,
        crate::BalloonShape::SquareCircleInspection,
    ] {
        let (mut app, mut session) = balloon_app();
        make_drawing(&mut app, &mut session);
        let outcome = run_balloon(
            &mut app,
            &mut session,
            9,
            35.0,
            200.0,
            Some([80.0, 220.0]),
            shape,
            Some(BalloonSize::Fixed(14.0)),
        )
        .expect("sized shape");
        assert!(!outcome.objects.is_empty(), "{shape:?} writes rows");
        assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
        assert!(symbol_band_count(&app) > 0);
        undo(&mut app, &mut session);
        assert_eq!(symbol_band_count(&app), 0, "one undo removes {shape:?}");
    }
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
}
