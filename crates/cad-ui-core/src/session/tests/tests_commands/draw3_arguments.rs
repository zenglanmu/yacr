//! Typed-argument contracts for `SLOT`, `SKETCHFILLET`, `SKETCHCHAMFER`,
//! `MIRROR3D` and `ROTATE3D`.

use super::super::super::*;
use cad_app::{Mirror3DInput, Rotate3DInput, SketchChamferInput, SlotInput};
use cad_domain::WorldAxis;

use crate::session::commands::{
    parse_mirror3d_argument, parse_rotate3d_argument, parse_sketch_chamfer_argument,
    parse_sketch_fillet_argument, parse_slot_argument, ARGUMENT_SELECTORS, MIRROR3D_SELECTOR,
    ROTATE3D_SELECTOR, SKETCHCHAMFER_SELECTOR, SKETCHFILLET_SELECTOR, SLOT_SELECTOR,
};

#[test]
fn the_draw3_selectors_are_admitted_argument_forms() {
    for selector in [
        SLOT_SELECTOR,
        SKETCHFILLET_SELECTOR,
        SKETCHCHAMFER_SELECTOR,
        MIRROR3D_SELECTOR,
        ROTATE3D_SELECTOR,
    ] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an argument selector"
        );
    }
}

#[test]
fn sketch_fillet_argument_is_one_positive_finite_radius() {
    assert_eq!(parse_sketch_fillet_argument("2"), Some(2.0));
    assert_eq!(parse_sketch_fillet_argument(" 0.5 "), Some(0.5));
    for refused in [
        "", "2 3", "0", "-1", "+2", "NaN", "inf", "x", "1e3", "2 3 4", "2.", ".5",
    ] {
        assert_eq!(parse_sketch_fillet_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn sketch_fillet_typed_line_reaches_the_host_selection_gate() {
    use super::super::test_support::*;
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("SKETCHFILLET 2").unwrap_err();
    assert!(
        error.contains("sketchfillet.selection"),
        "the typed line reaches the host selection gate: {error}"
    );
    let error = session.command("SKETCHFILLET 2 3").unwrap_err();
    assert!(
        error.contains("sketchfillet.argument"),
        "extra tokens are refused by the typed grammar: {error}"
    );
    let error = session.command("SKETCHFILLET -1").unwrap_err();
    assert!(
        error.contains("sketchfillet.argument"),
        "a non-positive radius is outside the typed grammar: {error}"
    );
}

#[test]
fn sketch_chamfer_argument_is_one_or_two_positive_finite_distances() {
    assert_eq!(
        parse_sketch_chamfer_argument("2"),
        Some(SketchChamferInput {
            first: 2.0,
            second: 2.0,
        }),
        "one distance is symmetric"
    );
    assert_eq!(
        parse_sketch_chamfer_argument(" 0.5 "),
        Some(SketchChamferInput {
            first: 0.5,
            second: 0.5,
        })
    );
    assert_eq!(
        parse_sketch_chamfer_argument("1 3"),
        Some(SketchChamferInput {
            first: 1.0,
            second: 3.0,
        })
    );
    assert_eq!(
        parse_sketch_chamfer_argument(" 2.5  0.25 "),
        Some(SketchChamferInput {
            first: 2.5,
            second: 0.25,
        })
    );
    for refused in [
        "", "0", "-1", "+2", "NaN", "inf", "x", "1e3", "2.", ".5", "2 3 4", "2 0", "2 -1", "2 x",
        "2 3 4 5",
    ] {
        assert_eq!(parse_sketch_chamfer_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn sketch_chamfer_typed_line_reaches_the_host_selection_gate() {
    use super::super::test_support::*;
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("SKETCHCHAMFER 2").unwrap_err();
    assert!(
        error.contains("sketchchamfer.selection"),
        "the typed line reaches the host selection gate: {error}"
    );
    let error = session.command("SKETCHCHAMFER 1 3").unwrap_err();
    assert!(
        error.contains("sketchchamfer.selection"),
        "the two-distance line is admitted and reaches the host: {error}"
    );
    let error = session.command("SKETCHCHAMFER 2 3 4").unwrap_err();
    assert!(
        error.contains("sketchchamfer.argument"),
        "extra tokens are refused by the typed grammar: {error}"
    );
    let error = session.command("SKETCHCHAMFER -1").unwrap_err();
    assert!(
        error.contains("sketchchamfer.argument"),
        "a non-positive distance is outside the typed grammar: {error}"
    );
    // A bare name-only selector keeps the host's payload refusal (the typed
    // grammar's own missing-argument shape is covered by the parser test above).
    let error = session.command("SKETCHCHAMFER").unwrap_err();
    assert!(
        error.contains("sketchchamfer.payload"),
        "a bare selector keeps the payload refusal: {error}"
    );
}

#[test]
fn slot_argument_is_five_numbers_with_a_positive_width() {
    assert_eq!(
        parse_slot_argument("1 2 3 4 0.5"),
        Some(SlotInput {
            start: cad_domain::Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0,
            },
            end: cad_domain::Point3 {
                x: 3.0,
                y: 4.0,
                z: 0.0,
            },
            width: 0.5,
        })
    );
    assert_eq!(
        parse_slot_argument("-1.5 2.25 3 -4.5 2"),
        Some(SlotInput {
            start: cad_domain::Point3 {
                x: -1.5,
                y: 2.25,
                z: 0.0
            },
            end: cad_domain::Point3 {
                x: 3.0,
                y: -4.5,
                z: 0.0
            },
            width: 2.0,
        })
    );
    for refused in [
        "1 2 3 4",
        "1 2 3 4 5 6",
        "1 2 3 4 0",
        "1 2 3 4 -2",
        "1 2 3 x 2",
    ] {
        assert_eq!(parse_slot_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn mirror3d_and_rotate3d_arguments_take_a_world_axis() {
    assert_eq!(
        parse_mirror3d_argument("Y"),
        Some(Mirror3DInput {
            plane: WorldAxis::Y
        })
    );
    assert_eq!(
        parse_mirror3d_argument(" z "),
        Some(Mirror3DInput {
            plane: WorldAxis::Z
        })
    );
    for refused in ["", "X Y", "Q"] {
        assert_eq!(parse_mirror3d_argument(refused), None, "{refused:?}");
    }

    assert_eq!(
        parse_rotate3d_argument("Z 90"),
        Some(Rotate3DInput {
            axis: WorldAxis::Z,
            degrees: 90.0,
            base: None,
        })
    );
    assert_eq!(
        parse_rotate3d_argument("x -45.5"),
        Some(Rotate3DInput {
            axis: WorldAxis::X,
            degrees: -45.5,
            base: None,
        })
    );
    for refused in ["Z", "Q 90", "Z nope", "Z 90 1"] {
        assert_eq!(parse_rotate3d_argument(refused), None, "{refused:?}");
    }
}
