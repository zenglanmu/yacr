//! Typed-argument contracts for `SLOT`, `MIRROR3D` and `ROTATE3D`.

use super::super::super::*;
use cad_app::{Mirror3DInput, Rotate3DInput, SlotInput};
use cad_domain::WorldAxis;

use crate::session::commands::{
    parse_mirror3d_argument, parse_rotate3d_argument, parse_slot_argument, ARGUMENT_SELECTORS,
    MIRROR3D_SELECTOR, ROTATE3D_SELECTOR, SLOT_SELECTOR,
};

#[test]
fn the_draw3_selectors_are_admitted_argument_forms() {
    for selector in [SLOT_SELECTOR, MIRROR3D_SELECTOR, ROTATE3D_SELECTOR] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an argument selector"
        );
    }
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
