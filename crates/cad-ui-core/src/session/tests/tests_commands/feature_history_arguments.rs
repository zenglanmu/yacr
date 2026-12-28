//! The typed `FEATUREDELETE <order>` / `FEATUREREORDER <order> <new_order>`
//! lines: admission and the unsigned-order grammar.
//!
//! These tests pin only the session-side parse: the host owns whether the named
//! order exists. A parse refusal is the stable `feature.*_invalid` code; an
//! accepted line reaches the host, whose own refusal (e.g. a missing order) is a
//! different code.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn assert_parsed(result: Result<(), String>, invalid: &str) {
    if let Err(error) = result {
        assert!(
            !error.contains(invalid),
            "the typed form parsed but the host refused it: {error}"
        );
    }
}

#[test]
fn featuredelete_typed_form_admits_one_unsigned_order() {
    assert_eq!(
        normalize_command("FEATUREDELETE"),
        Some(CommandId::FeatureDelete)
    );
    assert_eq!(
        normalize_command("featuredelete"),
        Some(CommandId::FeatureDelete)
    );
    assert!(CommandId::FeatureDelete.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"FEATUREDELETE"));
    assert_eq!(
        typed_command_argument("FEATUREDELETE 3"),
        Some(("FEATUREDELETE", "3"))
    );

    let session = blank_session();
    assert_parsed(
        session.featuredelete_argument("0", "FEATUREDELETE 0"),
        "feature.delete_invalid",
    );
    for text in ["", "x", "-1", "1 2", "1.5"] {
        let error = session
            .featuredelete_argument(text, &format!("FEATUREDELETE {text}"))
            .unwrap_err();
        assert!(
            error.contains("feature.delete_invalid"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn featurereorder_typed_form_admits_two_distinct_unsigned_orders() {
    assert_eq!(
        normalize_command("FEATUREREORDER"),
        Some(CommandId::FeatureReorder)
    );
    assert_eq!(
        normalize_command("featurereorder"),
        Some(CommandId::FeatureReorder)
    );
    assert!(CommandId::FeatureReorder.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"FEATUREREORDER"));
    assert_eq!(
        typed_command_argument("FEATUREREORDER 1 2"),
        Some(("FEATUREREORDER", "1 2"))
    );

    let session = blank_session();
    assert_parsed(
        session.featurereorder_argument("1 2", "FEATUREREORDER 1 2"),
        "feature.reorder_invalid",
    );
    // Equal orders are refused at parse time: a reorder line always moves a row.
    for text in ["", "1", "1 2 3", "x 2", "1 x", "-1 2", "1 -2", "1 1"] {
        let error = session
            .featurereorder_argument(text, &format!("FEATUREREORDER {text}"))
            .unwrap_err();
        assert!(
            error.contains("feature.reorder_invalid"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn featureedit_typed_forms_admit_the_scalar_loft_and_sweep_grammars() {
    assert_eq!(
        normalize_command("FEATUREEDIT"),
        Some(CommandId::FeatureEdit)
    );
    assert_eq!(
        normalize_command("featureedit"),
        Some(CommandId::FeatureEdit)
    );
    assert!(CommandId::FeatureEdit.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"FEATUREEDIT"));
    assert_eq!(
        typed_command_argument("FEATUREEDIT 1 5"),
        Some(("FEATUREEDIT", "1 5"))
    );
    assert_eq!(
        typed_command_argument("FEATUREEDIT 1 LOFT CLOSED"),
        Some(("FEATUREEDIT", "1 LOFT CLOSED"))
    );
    assert_eq!(
        typed_command_argument("FEATUREEDIT 1 SWEEP TWIST 90 LAW 1"),
        Some(("FEATUREEDIT", "1 SWEEP TWIST 90 LAW 1"))
    );

    let session = blank_session();
    for text in [
        "0 1",
        "1 5",
        "2 -3.5",
        "3 0.25",
        "0 LOFT CLOSED",
        "1 loft open",
        "2 Loft Closed",
        "0 SWEEP TWIST 90 LAW 1",
        "1 sweep twist -3600 law 0",
        "2 SWEEP TWIST 3600 LAW 2",
        "3 Sweep Twist 0 Law 1",
    ] {
        let line = format!("FEATUREEDIT {text}");
        if let Err(error) = session.featureedit_argument(text, &line) {
            assert!(
                !error.contains("feature.edit_invalid"),
                "{text:?} parsed but was refused: {error}"
            );
        }
    }
}

#[test]
fn featureedit_typed_forms_refuse_malformed_modes_before_dispatch() {
    let session = blank_session();
    let sweep_shape = "FEATUREEDIT takes <order> SWEEP TWIST <deg> LAW <0|1|2>";
    let cases = [
        ("1 LOFT", "FEATUREEDIT takes <order> LOFT CLOSED|OPEN"),
        ("1 LOFT MAYBE", "the loft mode must be CLOSED or OPEN"),
        (
            "1 LOFT CLOSED X",
            "FEATUREEDIT takes <order> LOFT CLOSED|OPEN",
        ),
        (
            "1 LOFT CLOSED 2",
            "FEATUREEDIT takes <order> LOFT CLOSED|OPEN",
        ),
        ("x LOFT CLOSED", "the order must be an unsigned integer"),
        (
            "4294967296 LOFT OPEN",
            "the order must be an unsigned integer",
        ),
        ("1 SWEEP", sweep_shape),
        ("1 SWEEP TWIST 90", sweep_shape),
        ("1 SWEEP TWIST 90 LAW", sweep_shape),
        ("1 SWEEP LAW 1 TWIST 90", sweep_shape),
        ("1 SWEEP TWIST 90 LAW 1 2", sweep_shape),
        ("1 SWEEP TWIST 90 BOGUS 1", sweep_shape),
        (
            "1 SWEEP TWIST 90 LAW 3",
            "the sweep twist law must be 0 (linear), 1 (per segment) or 2 (eased)",
        ),
        (
            "1 SWEEP TWIST 90 LAW -1",
            "the sweep twist law must be 0 (linear), 1 (per segment) or 2 (eased)",
        ),
        (
            "1 SWEEP TWIST 90 LAW x",
            "the sweep twist law must be 0 (linear), 1 (per segment) or 2 (eased)",
        ),
        (
            "1 SWEEP TWIST NaN LAW 1",
            "the sweep twist must be finite and within ±3600 degrees",
        ),
        (
            "1 SWEEP TWIST inf LAW 1",
            "the sweep twist must be finite and within ±3600 degrees",
        ),
        (
            "1 SWEEP TWIST 3600.1 LAW 1",
            "the sweep twist must be finite and within ±3600 degrees",
        ),
        (
            "1 SWEEP TWIST -3600.1 LAW 2",
            "the sweep twist must be finite and within ±3600 degrees",
        ),
        (
            "1 SWEEP TWIST ninety LAW 1",
            "the sweep twist must be a number",
        ),
        (
            "x SWEEP TWIST 90 LAW 1",
            "the order must be an unsigned integer",
        ),
    ];
    for (text, needle) in cases {
        let line = format!("FEATUREEDIT {text}");
        let error = session
            .featureedit_argument(text, &line)
            .expect_err("a malformed FEATUREEDIT mode is refused at parse time");
        assert!(
            error.starts_with("feature.edit_invalid:"),
            "{text:?}: {error}"
        );
        assert!(error.contains(needle), "{text:?}: {error}");
    }
    // The historical scalar form keeps its old refusal texts verbatim.
    for text in [
        "",
        "1",
        "1 2 3",
        "a 1",
        "1 x",
        "1 0",
        "1 -0",
        "1 NaN",
        "-1 2",
        "4294967296 1",
    ] {
        let line = format!("FEATUREEDIT {text}");
        let error = session
            .featureedit_argument(text, &line)
            .expect_err("a malformed scalar FEATUREEDIT is refused at parse time");
        assert!(
            error.starts_with("feature.edit_invalid:"),
            "{text:?}: {error}"
        );
    }
    let error = session
        .featureedit_argument("1 0", "FEATUREEDIT 1 0")
        .unwrap_err();
    assert!(
        error.contains("the distance must be finite and non-zero"),
        "{error}"
    );
    let error = session
        .featureedit_argument("1 2 3", "FEATUREEDIT 1 2 3")
        .unwrap_err();
    assert!(
        error.contains("FEATUREEDIT takes <order> <distance>"),
        "{error}"
    );
}
