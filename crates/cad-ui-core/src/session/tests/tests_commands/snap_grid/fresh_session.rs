#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}
#[test]
pub(crate) fn snap_selector_toggles_the_projected_grid_snap_flag_only() {
    let session = fresh_session();
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    // A preference write would change the effective config's interaction leaves;
    // the settings snapshot also projects live session state, so it cannot stand
    // in for "nothing was persisted".
    let interaction_before = session.core.config_snapshot().effective.interaction;
    let status = session.snapshot(None, None, 0);
    assert!(
        !status.snap_grid_enabled,
        "SNAP defaults off (AutoCAD's initial state) and is projected"
    );
    assert_eq!(
        status.snap_spacing,
        cad_app::DEFAULT_SNAP_SPACING,
        "the spacing sysvar starts at the documented default"
    );

    // The selector flips the session flag and nothing else: object snap, the
    // display grid and ORTHO are independent switches.
    session.command("SNAP").expect("SNAP is admitted");
    let status = session.snapshot(None, None, 0);
    assert!(status.snap_grid_enabled);
    assert!(status.snap_enabled, "SNAP must not flip object snapping");
    assert!(
        !status.grid_enabled,
        "SNAP must not flip the display grid (it starts off)"
    );
    assert!(!status.ortho_enabled, "SNAP must not flip ORTHO");

    // Case-insensitive, and it toggles back off with the same selector.
    session.command("snap").expect("SNAP is case-insensitive");
    assert!(!session.snapshot(None, None, 0).snap_grid_enabled);

    // Session/display state only: no revision bump, no undo entry and no
    // persisted preference write.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert_eq!(
        session.core.config_snapshot().effective.interaction,
        interaction_before,
        "SNAP is session state; the selector writes no persisted preference"
    );
    assert!(!session.settings().grid);
    // Neither selector needs Work mode: both are Viewer-safe session state.
    assert!(!CommandId::ToggleSnapGrid.requires_work_mode());
    assert!(!CommandId::SetSnapSpacing.requires_work_mode());
}
#[test]
pub(crate) fn snapunit_sets_the_projected_spacing_and_stays_session_state() {
    let session = fresh_session();
    let (document, before) = {
        let c = session.core.controller.borrow();
        (c.document_id, c.drawing().unwrap())
    };
    let interaction_before = session.core.config_snapshot().effective.interaction;

    for (typed, expected) in [
        ("SNAPUNIT 25", 25.0),
        ("snapunit 0.5", 0.5),
        ("  SNAPUNIT\t2.5  ", 2.5),
        ("SnapUnit 10.0", 10.0),
    ] {
        session
            .command(typed)
            .unwrap_or_else(|error| panic!("{typed:?} refused: {error}"));
        assert_eq!(
            session.snapshot(None, None, 0).snap_spacing,
            expected,
            "{typed:?} must set exactly that spacing"
        );
        // The admitted selector name (never the typed value) is echoed.
        assert_eq!(
            session
                .snapshot(None, None, 0)
                .command_log
                .last()
                .and_then(|entry| entry.command.as_deref()),
            Some("SNAPUNIT"),
            "{typed:?} must echo the canonical selector"
        );
    }

    // The spacing sysvar never touches document state or preferences.
    let after = session.core.controller.borrow().drawing().unwrap();
    assert_eq!(after.revision(), before.revision());
    assert_eq!(after.entity_count(), before.entity_count());
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_undo(&document));
        assert!(!c.application.can_redo(&document));
    }
    assert_eq!(
        session.core.config_snapshot().effective.interaction,
        interaction_before,
        "SNAPUNIT is session state; the typed line writes no persisted preference"
    );
}
#[test]
pub(crate) fn a_snapunit_value_outside_the_grammar_is_refused_and_changes_nothing() {
    let session = fresh_session();
    session.command("SNAPUNIT 12").expect("12 is admitted");
    for typed in [
        "SNAPUNIT 0",
        "SNAPUNIT 0.0",
        "SNAPUNIT -5",
        "SNAPUNIT +5",
        "SNAPUNIT abc",
        "SNAPUNIT 2 3",
        "SNAPUNIT .5",
        "SNAPUNIT 5.",
        "SNAPUNIT 1e3",
        "SNAPUNIT ALL",
        "SNAPUNIT NaN",
    ] {
        let error = session
            .command(typed)
            .expect_err(&format!("{typed:?} must be refused"));
        assert!(
            error.contains("SNAPUNIT needs a positive decimal spacing"),
            "{typed:?} must carry the named reason, got {error:?}"
        );
        assert!(
            error.contains(typed.trim()),
            "{typed:?} must echo the typed line, got {error:?}"
        );
        assert_eq!(
            session.snapshot(None, None, 0).snap_spacing,
            12.0,
            "{typed:?} must leave the spacing untouched"
        );
        // The refusal is recorded for `cad_status.error`, never a silent ignore.
        assert_eq!(
            session.snapshot(None, None, 0).error.as_deref(),
            Some(error.as_str()),
            "{typed:?} must be visible in cad_status.error"
        );
    }
    let document = session.core.controller.borrow().document_id;
    assert!(
        !session
            .core
            .controller
            .borrow()
            .application
            .can_undo(&document),
        "a refused SNAPUNIT must not record an undo step"
    );
}
#[test]
pub(crate) fn bare_snapunit_keeps_the_name_only_payload_refusal() {
    let session = fresh_session();
    // `SNAPUNIT` alone is a payload-bearing selector: it is not given a
    // fabricated default spacing, and it does not silently become a no-op.
    let error = session
        .command("SNAPUNIT")
        .expect_err("bare SNAPUNIT is refused");
    assert!(
        error.contains("SNAPUNIT"),
        "the refusal names the command: {error:?}"
    );
    assert_eq!(
        session.snapshot(None, None, 0).snap_spacing,
        cad_app::DEFAULT_SNAP_SPACING,
        "a refusal never invents or changes a spacing"
    );
}
