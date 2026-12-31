//! Round-19 `DETAIL <COARSE|MEDIUM|FINE>` router, parser and status-projection
//! contracts.
//!
//! The token itself lives in `cad-app`
//! (`SessionState::view_extras.detail_level`); these tests pin the session
//! side: the command table/selector-registry wiring, the typed parser (one
//! case-insensitive token), the `cad_status.detailLevel` projection
//! (`coarse`/`medium`/`fine`, default `medium`; absent without a session), and
//! the session-only discipline (no revision, history or undo entry, and a
//! refused value changes nothing).

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, CommandPayload, DetailLevel};

use crate::session::commands::{
    parse_detail_level_argument, ARGUMENT_SELECTORS, COMMAND_TABLE, DETAIL_SELECTOR,
};

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn detail_is_a_canonical_shared_base_command_with_one_table_row() {
    assert_eq!(command_name(CommandId::DetailLevel), Some("DETAIL"));
    assert_eq!(normalize_command("DETAIL"), Some(CommandId::DetailLevel));
    assert_eq!(normalize_command("detail"), Some(CommandId::DetailLevel));
    assert_eq!(canonical_command_name("DETAIL"), Some("DETAIL"));
    assert!(
        !CommandId::DetailLevel.requires_work_mode(),
        "DETAIL is session-only and Viewer-legal"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, mapped)| *name == "DETAIL" && *mapped == CommandId::DetailLevel)
            .count(),
        1,
        "one command-table row"
    );
    assert!(ARGUMENT_SELECTORS.contains(&DETAIL_SELECTOR));
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 15..ARGUMENT_SELECTORS.len() - 14],
        &[DETAIL_SELECTOR][..],
        "DETAIL stays directly before the round-20 selectors so no shipped selector row moves"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 14..ARGUMENT_SELECTORS.len() - 12],
        &["AREATAG", "SPACETAG"][..],
        "the round-20 selectors stay in place"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 12..ARGUMENT_SELECTORS.len() - 11],
        &["SCHEDULEREFRESH"][..],
        "the round-21 selector stays in place"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 11..ARGUMENT_SELECTORS.len() - 10],
        &["LEGENDREFRESH"][..],
        "the round-22 selector is appended last"
    );
}

#[test]
fn detail_parser_takes_one_case_insensitive_token() {
    for (argument, level) in [
        ("COARSE", DetailLevel::Coarse),
        ("coarse", DetailLevel::Coarse),
        ("  CoArSe  ", DetailLevel::Coarse),
        ("MEDIUM", DetailLevel::Medium),
        ("medium", DetailLevel::Medium),
        ("FINE", DetailLevel::Fine),
        ("fine", DetailLevel::Fine),
    ] {
        let payload = parse_detail_level_argument(argument)
            .unwrap_or_else(|error| panic!("{argument:?} refused: {error}"));
        assert!(
            matches!(payload, CommandPayload::DetailLevel(found) if found == level),
            "{argument:?} must parse as {level:?}"
        );
    }
    for bad in ["", "   ", "COARSE MEDIUM", "COARSE extra"] {
        let error = parse_detail_level_argument(bad)
            .err()
            .expect("payload refusal");
        assert!(error.contains("detaillevel.payload"), "{bad:?}: {error}");
    }
    for bad in ["EXTREME", "detail", "FINEST", "0", "1"] {
        let error = parse_detail_level_argument(bad)
            .err()
            .expect("value refusal");
        assert!(error.contains("detaillevel.value"), "{bad:?}: {error}");
    }
    assert_eq!(
        typed_command_argument("DETAIL COARSE"),
        Some(("DETAIL", "COARSE"))
    );
    assert_eq!(
        typed_command_argument("detail Fine"),
        Some(("DETAIL", "Fine"))
    );
    assert!(
        typed_command_argument("DETAIL").is_none(),
        "bare DETAIL has no argument"
    );
}

#[test]
fn detail_command_sets_the_session_token_only_and_projects_the_token() {
    let session = fresh_session();
    let (document, revision_before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap().revision())
    };
    assert_eq!(
        session.snapshot(None, None, 0).detail_level.as_deref(),
        Some("medium"),
        "the default session projects `detailLevel: \"medium\"`"
    );

    for (typed, token) in [
        ("DETAIL COARSE", "coarse"),
        ("detail fine", "fine"),
        ("DETAIL Medium", "medium"),
    ] {
        session
            .command(typed)
            .unwrap_or_else(|error| panic!("{typed:?} refused: {error}"));
        assert_eq!(
            session.snapshot(None, None, 0).detail_level.as_deref(),
            Some(token),
            "{typed:?} projects the lower-case token"
        );
    }

    // Session-only: no drawing write, revision bump or undo/redo entry.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), revision_before);
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }

    // An invalid value is refused by name and leaves the stored token intact.
    let error = session
        .command("DETAIL EXTREME")
        .expect_err("EXTREME is refused");
    assert!(error.contains("detaillevel.value"), "{error}");
    assert_eq!(
        session.snapshot(None, None, 0).detail_level.as_deref(),
        Some("medium")
    );
    // The bare selector needs its level token; direct dispatch is refused by
    // the handler's payload check as well.
    let bare = session
        .command("DETAIL")
        .expect_err("bare DETAIL is refused");
    assert!(bare.contains("detaillevel.payload"), "{bare}");
    assert_eq!(
        session.snapshot(None, None, 0).detail_level.as_deref(),
        Some("medium")
    );
}

#[test]
fn status_without_a_session_omits_the_detail_level() {
    assert_eq!(unsupported_status(None).detail_level, None);
    // `assemble_status`'s no-session input is also absent (the snapshot fills
    // it from the live session only).
    let status = fresh_session().snapshot(None, None, 0);
    assert!(status.detail_level.is_some());
}
