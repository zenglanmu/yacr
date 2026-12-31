//! `SPLINEDIT <option>` typed-argument grammar (Round 58; `ELEVATE` target
//! degree in Round 59).
//!
//! The session parser owns the syntax only: `MOVE`/`ADD`/`DELETE`/`CLOSE`/
//! `OPEN`/`REVERSE`/`WEIGHT` become the payload option the host executes,
//! `ELEVATE [<new_degree>]` becomes the real degree-elevation option (the
//! grammar bounds the target to 2..=8; whether it exceeds the selected spline's
//! degree is the host's call), and `FIT` parses into the host's named
//! `splinedit.unsupported` arm. Everything outside the grammar is `None` (the
//! caller answers `splinedit.argument`); the host remains the semantic
//! authority for indices, selection, closure, degree bounds and NURBS geometry.

use super::super::super::*;
use crate::session::splinedit::{
    invalid_splinedit_argument_reason, parse_splinedit_argument, SPLINEDIT_SELECTOR,
};
use cad_app::{CommandId, ExtendedCommandId, SplineEditCommand};
use cad_domain::Point3;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

#[test]
pub(crate) fn splinedit_is_an_admitted_typed_argument_selector() {
    assert!(ARGUMENT_SELECTORS.contains(&SPLINEDIT_SELECTOR));
    assert_eq!(
        normalize_command("SPLINEDIT"),
        Some(CommandId::Extended(ExtendedCommandId::SplineEdit))
    );
    assert_eq!(
        command_name(CommandId::Extended(ExtendedCommandId::SplineEdit)),
        Some("SPLINEDIT")
    );
    assert_eq!(
        typed_command_argument("SPLINEDIT MOVE 2 4 2.5"),
        Some(("SPLINEDIT", "MOVE 2 4 2.5"))
    );
    assert_eq!(
        typed_command_argument("  splinedit\tCLOSE  "),
        Some(("SPLINEDIT", "CLOSE"))
    );
    // A bare SPLINEDIT is never split: it keeps the name-only funnel and the
    // handler's named `splinedit.argument` refusal.
    assert_eq!(typed_command_argument("SPLINEDIT"), None);
}

#[test]
pub(crate) fn splinedit_parse_moves_and_inserts_control_points() {
    assert_eq!(
        parse_splinedit_argument("MOVE 2 4 2.5"),
        Some(SplineEditCommand::Move {
            index: 2,
            point: p(4.0, 2.5),
        })
    );
    assert_eq!(
        parse_splinedit_argument("move 2 -1.5 2 +3"),
        Some(SplineEditCommand::Move {
            index: 2,
            point: Point3 {
                x: -1.5,
                y: 2.0,
                z: 3.0,
            },
        })
    );
    assert_eq!(
        parse_splinedit_argument("ADD 1"),
        Some(SplineEditCommand::Add {
            index: 1,
            point: None,
        })
    );
    assert_eq!(
        parse_splinedit_argument("add 1 2 4"),
        Some(SplineEditCommand::Add {
            index: 1,
            point: Some(p(2.0, 4.0)),
        })
    );
    assert_eq!(
        parse_splinedit_argument("ADD 1 2 4 5"),
        Some(SplineEditCommand::Add {
            index: 1,
            point: Some(Point3 {
                x: 2.0,
                y: 4.0,
                z: 5.0,
            }),
        })
    );
    assert_eq!(
        parse_splinedit_argument("DELETE 2"),
        Some(SplineEditCommand::Delete { index: 2 })
    );
}

#[test]
pub(crate) fn splinedit_parse_closure_direction_weight_and_named_unsupported_options() {
    assert_eq!(
        parse_splinedit_argument("CLOSE"),
        Some(SplineEditCommand::Close)
    );
    assert_eq!(
        parse_splinedit_argument("open"),
        Some(SplineEditCommand::Open)
    );
    assert_eq!(
        parse_splinedit_argument("Reverse"),
        Some(SplineEditCommand::Reverse)
    );
    assert_eq!(
        parse_splinedit_argument("WEIGHT 2 2.5"),
        Some(SplineEditCommand::Weight {
            index: 2,
            weight: 2.5,
        })
    );
    // The parser only checks the decimal shape; a zero/negative weight is the
    // host's named `splinedit.weight` refusal.
    assert_eq!(
        parse_splinedit_argument("WEIGHT 2 -1"),
        Some(SplineEditCommand::Weight {
            index: 2,
            weight: -1.0,
        })
    );
    assert_eq!(
        parse_splinedit_argument("ELEVATE"),
        Some(SplineEditCommand::Elevate { degree: None })
    );
    assert_eq!(
        parse_splinedit_argument("ELEVATE 5"),
        Some(SplineEditCommand::Elevate { degree: Some(5) })
    );
    assert_eq!(
        parse_splinedit_argument("elevate 8"),
        Some(SplineEditCommand::Elevate { degree: Some(8) })
    );
    assert_eq!(
        parse_splinedit_argument("ELEVATE 2"),
        Some(SplineEditCommand::Elevate { degree: Some(2) })
    );
    assert_eq!(
        parse_splinedit_argument("FIT"),
        Some(SplineEditCommand::Unsupported { option: "FIT" })
    );
    assert_eq!(
        parse_splinedit_argument("fit join 1 2"),
        Some(SplineEditCommand::Unsupported { option: "FIT" })
    );
}

#[test]
pub(crate) fn splinedit_rejects_arguments_outside_the_grammar() {
    for bad in [
        "",
        " ",
        "MOVE",
        "MOVE 2 4",
        "MOVE 2 4 2.5 1 2",
        "MOVE x 4 2.5",
        "MOVE -1 4 2.5",
        "MOVE 2 4 nan",
        "MOVE 2 4 2.5x",
        "MOVE 2 4 infinity",
        "ADD",
        "ADD 1 2",
        "ADD 1 x 4",
        "ADD 1 2 4 5 6",
        "DELETE",
        "DELETE 1 2",
        "DELETE -1",
        "DELETE one",
        "CLOSE 1",
        "OPEN x",
        "REVERSE 1",
        "WEIGHT 2",
        "WEIGHT 2 2.5 1",
        "WEIGHT 2 two",
        "WEIGHT x 2.5",
        "ELEVATE 0",
        "ELEVATE 1",
        "ELEVATE 9",
        "ELEVATE -1",
        "ELEVATE x",
        "ELEVATE 5 6",
        "ELEVATE 2.5",
        "REFINE 1",
        "TANGENCY 1 2",
    ] {
        assert_eq!(parse_splinedit_argument(bad), None, "{bad:?}");
    }
    let reason = invalid_splinedit_argument_reason("SPLINEDIT MOVE 2");
    assert!(reason.starts_with("splinedit.argument:"), "{reason}");
    assert!(reason.contains("MOVE <index> <x> <y> [<z>]"), "{reason}");
    assert!(reason.contains("ELEVATE [<new_degree>]"), "{reason}");
    assert!(reason.contains("nothing was written"), "{reason}");
}
