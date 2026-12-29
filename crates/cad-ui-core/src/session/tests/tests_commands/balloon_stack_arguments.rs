//! The typed `BALLOONSTACK <x> <y> <item>...` line: defaults, keyword order,
//! spacing/direction/shape/size/leader limits and stable refusal codes.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_balloonstack_argument;
use cad_app::{BalloonShape, BalloonSize, BalloonStackDirection};

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn balloonstack_argument_defaults_to_up_circle_with_two_mm_gaps() {
    let input = parse_balloonstack_argument("10 20 1 2 3", "BALLOONSTACK 10 20 1 2 3").unwrap();
    assert_eq!((input.x, input.y), (10.0, 20.0));
    assert_eq!(input.items, vec![1, 2, 3]);
    assert_eq!(input.direction, BalloonStackDirection::Up);
    assert_eq!(input.spacing, 2.0);
    assert_eq!(input.shape, BalloonShape::Circle);
    assert_eq!(input.size, None);
    assert_eq!(input.leaders, None);
}

#[test]
fn balloonstack_argument_accepts_keywords_in_any_order_case_insensitively() {
    let input = parse_balloonstack_argument(
        "10 20 1 2 direction down spacing 3.5 shape square size 8 leader 50 60 70 80",
        "BALLOONSTACK 10 20 1 2 direction down spacing 3.5 shape square size 8 leader 50 60 70 80",
    )
    .unwrap();
    assert_eq!(input.items, vec![1, 2]);
    assert_eq!(input.direction, BalloonStackDirection::Down);
    assert_eq!(input.spacing, 3.5);
    assert_eq!(input.shape, BalloonShape::Square);
    assert_eq!(input.size, Some(BalloonSize::Fixed(8.0)));
    assert_eq!(input.leaders, Some(vec![[50.0, 60.0], [70.0, 80.0]]));

    let reordered = parse_balloonstack_argument(
        "10 20 3 3 LEADER 1 2 3 4 SIZE TIGHT SHAPE BOX SPACING 0 DIRECTION LEFT",
        "BALLOONSTACK reordered",
    )
    .unwrap();
    assert_eq!(reordered.items, vec![3, 3]);
    assert_eq!(reordered.direction, BalloonStackDirection::Left);
    assert_eq!(reordered.spacing, 0.0);
    assert_eq!(reordered.shape, BalloonShape::Box);
    assert_eq!(reordered.size, Some(BalloonSize::Tight));
    assert_eq!(reordered.leaders, Some(vec![[1.0, 2.0], [3.0, 4.0]]));

    for (token, direction) in [
        ("UP", BalloonStackDirection::Up),
        ("DOWN", BalloonStackDirection::Down),
        ("LEFT", BalloonStackDirection::Left),
        ("RIGHT", BalloonStackDirection::Right),
    ] {
        let parsed = parse_balloonstack_argument(
            &format!("0 0 1 DIRECTION {token}"),
            "BALLOONSTACK direction",
        )
        .unwrap();
        assert_eq!(parsed.direction, direction, "{token}");
    }
}

#[test]
fn balloonstack_argument_accepts_every_balloon_shape_and_one_item() {
    for (token, shape) in [
        ("CIRCLE", BalloonShape::Circle),
        ("SQUARE", BalloonShape::Square),
        ("TRIANGLE", BalloonShape::Triangle),
        ("HEXAGON", BalloonShape::Hexagon),
        ("DIAMOND", BalloonShape::Diamond),
        ("FLAG", BalloonShape::Flag),
        ("PENTAGON", BalloonShape::Pentagon),
        ("FLAG_TRIANGLE", BalloonShape::FlagTriangle),
        ("CIRCULAR_SPLIT_LINE", BalloonShape::CircularSplitLine),
        ("BOX", BalloonShape::Box),
        ("SQUARE_SPLIT_LINE", BalloonShape::SquareSplitLine),
        ("NONE", BalloonShape::None),
        ("UNDERLINE", BalloonShape::Underline),
        (
            "SQUARE_CIRCLE_INSPECTION",
            BalloonShape::SquareCircleInspection,
        ),
    ] {
        let input = parse_balloonstack_argument(
            &format!("5 6 7 shape {token} size tight spacing 1000 leader 80 90"),
            "BALLOONSTACK shape",
        )
        .unwrap();
        assert_eq!(input.shape, shape, "{token}");
        assert_eq!(input.items, vec![7]);
        assert_eq!(input.spacing, 1000.0);
        assert_eq!(input.size, Some(BalloonSize::Tight));
        assert_eq!(input.leaders, Some(vec![[80.0, 90.0]]));
    }
}

#[test]
fn balloonstack_argument_refuses_malformed_items_and_coordinates() {
    let session = blank_session();
    for (argument, code) in [
        ("", "drawing.balloonstack_argument"),
        ("10 20", "drawing.balloonstack_argument"),
        ("10 20 DIRECTION UP", "drawing.balloonstack_argument"),
        ("10 20 abc", "drawing.balloon_item"),
        ("10 20 0", "drawing.balloon_item"),
        ("10 20 -1", "drawing.balloon_item"),
        ("10 20 1.5", "drawing.balloon_item"),
        ("10 NaN 1", "drawing.symbol_position"),
        ("10 20 1 TRAILER", "drawing.balloonstack_argument"),
    ] {
        let text = format!("BALLOONSTACK {argument}");
        let error = session
            .balloonstack_argument(argument, &text)
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
    let mut sixty_five = String::from("10 20");
    for _ in 0..65 {
        sixty_five.push_str(" 1");
    }
    let error = session
        .balloonstack_argument(&sixty_five, &format!("BALLOONSTACK {sixty_five}"))
        .expect_err("sixty-five items");
    assert!(error.contains("drawing.balloonstack_argument"), "{error}");
    let mut sixty_four = String::from("10 20");
    for _ in 0..64 {
        sixty_four.push_str(" 1");
    }
    let input = parse_balloonstack_argument(&sixty_four, "BALLOONSTACK 64 items").unwrap();
    assert_eq!(input.items.len(), 64);
}

#[test]
fn balloonstack_argument_refuses_bad_direction_spacing_shape_and_size() {
    let session = blank_session();
    for (argument, code) in [
        ("10 20 1 DIRECTION", "drawing.balloonstack_argument"),
        (
            "10 20 1 DIRECTION SIDEWAYS",
            "drawing.balloonstack_argument",
        ),
        (
            "10 20 1 DIRECTION UP DIRECTION DOWN",
            "drawing.balloonstack_argument",
        ),
        ("10 20 1 SPACING", "drawing.balloonstack_argument"),
        ("10 20 1 SPACING -0.1", "drawing.balloonstack_spacing"),
        ("10 20 1 SPACING 1000.1", "drawing.balloonstack_spacing"),
        ("10 20 1 SPACING NaN", "drawing.balloonstack_spacing"),
        ("10 20 1 SPACING inf", "drawing.balloonstack_spacing"),
        (
            "10 20 1 SPACING 2 SPACING 3",
            "drawing.balloonstack_argument",
        ),
        ("10 20 1 SHAPE", "drawing.balloonstack_argument"),
        ("10 20 1 SHAPE NOPE", "drawing.balloonstack_argument"),
        (
            "10 20 1 SHAPE BOX SHAPE CIRCLE",
            "drawing.balloonstack_argument",
        ),
        ("10 20 1 SIZE", "drawing.balloonstack_argument"),
        ("10 20 1 SIZE 0", "drawing.balloon_size"),
        ("10 20 1 SIZE 1000.1", "drawing.balloon_size"),
        ("10 20 1 SIZE NaN", "drawing.balloon_size"),
        ("10 20 1 SIZE LEADER 1 2", "drawing.balloonstack_argument"),
        (
            "10 20 1 SIZE TIGHT SIZE TIGHT",
            "drawing.balloonstack_argument",
        ),
    ] {
        let text = format!("BALLOONSTACK {argument}");
        let error = session
            .balloonstack_argument(argument, &text)
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
}

#[test]
fn balloonstack_argument_refuses_wrong_leader_counts_and_non_finite_targets() {
    let session = blank_session();
    for (argument, code) in [
        ("10 20 1 LEADER", "drawing.balloonstack_argument"),
        ("10 20 1 LEADER 80", "drawing.balloonstack_argument"),
        ("10 20 1 2 LEADER 1 2 3", "drawing.balloonstack_argument"),
        (
            "10 20 1 2 LEADER 1 2 3 4 5",
            "drawing.balloonstack_argument",
        ),
        ("10 20 1 LEADER 80 NaN", "drawing.balloonstack_argument"),
        ("10 20 1 LEADER 80 inf", "drawing.balloonstack_argument"),
        (
            "10 20 1 LEADER 80 90 LEADER 1 2",
            "drawing.balloonstack_argument",
        ),
    ] {
        let text = format!("BALLOONSTACK {argument}");
        let error = session
            .balloonstack_argument(argument, &text)
            .expect_err("refused");
        assert!(error.contains(code), "{argument}: {error}");
    }
}

#[test]
fn balloonstack_argument_reaches_the_host_sheet_gate() {
    let session = blank_session();
    for argument in [
        "10 20 1",
        "10 20 1 2 3",
        "10 20 1 2 3 DIRECTION RIGHT SPACING 0 SHAPE NONE SIZE TIGHT LEADER 50 60 70 80 90 100",
        "0 0 7 shape underline size 10 leader 50 60",
    ] {
        let error = session
            .balloonstack_argument(argument, &format!("BALLOONSTACK {argument}"))
            .expect_err("a blank session stops at the sheet gate");
        assert!(
            !error.contains("drawing.balloonstack_argument")
                && !error.contains("drawing.balloon_item")
                && !error.contains("drawing.balloonstack_spacing")
                && !error.contains("drawing.balloon_size")
                && !error.contains("drawing.symbol_position"),
            "{argument} parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.missing_layer"),
            "{argument} reaches the host: {error}"
        );
    }
}
