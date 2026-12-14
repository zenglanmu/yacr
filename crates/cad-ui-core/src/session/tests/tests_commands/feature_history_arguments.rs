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
