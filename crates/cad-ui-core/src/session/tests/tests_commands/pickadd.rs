//! `PICKADD`: the session variable, its `SETVAR`/`SYSVDLG` pair, the
//! `cad_status.systemVariables` projection and the ordinary click add/replace
//! selection semantics (Shift and Ctrl preserved; command pre-selection and box
//! selection rules unchanged).

use super::super::super::*;
use super::super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn drawing(session: &CadSession) -> std::sync::Arc<cad_db::DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

fn selected(session: &CadSession) -> Vec<SelectionRef> {
    session
        .core
        .controller
        .borrow()
        .session
        .selection
        .refs()
        .to_vec()
}

fn status_row(session: &CadSession) -> (String, String) {
    let rows = session.snapshot(None, None, 0).system_variables;
    let row = rows
        .iter()
        .find(|row| row.name == "PICKADD")
        .expect("PICKADD is in the modelled closed set");
    (
        row.value.clone().expect("PICKADD always has a value"),
        row.kind.clone().expect("PICKADD is an integer"),
    )
}

/// A circle-rim pixel at 45°, away from the quadrant grips so a later click
/// never lands on a grip handle of the already-selected circle.
fn circle_pixel(session: &CadSession) -> [f64; 2] {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    screen_of(
        session,
        Point3 {
            x: 2000.0 + 800.0 * diagonal,
            y: 1500.0 + 800.0 * diagonal,
            z: 0.0,
        },
    )
}

/// A point on the bottom demo line, away from its endpoint/midpoint grips.
fn line_pixel(session: &CadSession) -> [f64; 2] {
    screen_of(
        session,
        Point3 {
            x: 1000.0,
            y: 0.0,
            z: 0.0,
        },
    )
}

fn click_at(session: &CadSession, pixel: [f64; 2], sequence: u64, shift: bool, control: bool) {
    let mut down = pointer_at(InputKind::PointerDown, sequence, pixel, None);
    let mut up = pointer_at(InputKind::PointerUp, sequence + 1, pixel, None);
    down.shift = Some(shift);
    up.shift = Some(shift);
    down.control = Some(control);
    up.control = Some(control);
    session
        .handle_input(&down)
        .unwrap_or_else(|error| panic!("the press is admitted: {error}"));
    session
        .handle_input(&up)
        .unwrap_or_else(|error| panic!("the release is admitted: {error}"));
}

#[test]
fn pickadd_defaults_to_two_and_projects_the_modelled_row() {
    let session = fresh_session();
    assert_eq!(
        session.core.controller.borrow().session.pickadd(),
        cad_app::SessionState::DEFAULT_PICKADD
    );
    assert_eq!(session.core.controller.borrow().session.pickadd(), 2);
    assert!(
        session.core.controller.borrow().session.pickadd_adds(),
        "the documented initial value 2 is add mode"
    );
    assert_eq!(
        status_row(&session),
        ("2".to_string(), "integer".to_string())
    );

    // The report form is admitted and reads the stored value.
    session
        .command("SETVAR PICKADD")
        .expect("the report form is admitted");
    assert_eq!(
        status_row(&session),
        ("2".to_string(), "integer".to_string())
    );

    // The wire row is the same modelled `systemVariables[]` entry the System
    // Variables dialog reads.
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).expect("serializes");
    let rows = wire["systemVariables"]
        .as_array()
        .expect("systemVariables is an array");
    let row = rows
        .iter()
        .find(|row| row["name"] == "PICKADD")
        .expect("PICKADD row on the wire");
    assert_eq!(row["value"], "2");
    assert_eq!(row["kind"], "integer");
    assert_eq!(row["absent"], serde_json::Value::Null);
}

#[test]
fn setvar_pickadd_accepts_zero_through_three_without_touching_the_drawing() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    for (text, expected) in [
        ("SETVAR PICKADD 0", 0),
        ("SETVAR PICKADD 1", 1),
        ("SETVAR PICKADD 2", 2),
        ("SETVAR PICKADD 3", 3),
    ] {
        session
            .command(text)
            .unwrap_or_else(|error| panic!("{text} is admitted: {error}"));
        assert_eq!(
            session.core.controller.borrow().session.pickadd(),
            expected,
            "{text}"
        );
        assert_eq!(
            status_row(&session),
            (expected.to_string(), "integer".to_string()),
            "{text}"
        );
        assert_eq!(
            drawing(&session).revision(),
            before,
            "{text}: a session/User-settings write never touches the drawing"
        );
    }

    // `SYSVDLG` applies through the same setter and refuses out-of-domain values.
    session
        .command("SYSVDLG PICKADD 1")
        .expect("SYSVDLG PICKADD write is admitted");
    assert_eq!(session.core.controller.borrow().session.pickadd(), 1);
    for bad in [
        "SETVAR PICKADD -1",
        "SETVAR PICKADD 4",
        "SETVAR PICKADD 10",
        "SETVAR PICKADD 1.0",
        "SETVAR PICKADD +1",
        "SETVAR PICKADD on",
        "SETVAR PICKADD 99999999999999999999",
        "SYSVDLG PICKADD 4",
        "SYSVDLG PICKADD -1",
        "SYSVDLG PICKADD 1.5",
        "SYSVDLG PICKADD ON",
    ] {
        let error = session.command(bad).expect_err("out-of-domain refused");
        assert!(
            error.contains("invalid_value"),
            "{bad}: the refusal names the domain: {error}"
        );
        assert_eq!(
            session.core.controller.borrow().session.pickadd(),
            1,
            "{bad}: the stored value must not change"
        );
    }
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn pickadd_two_adds_plain_shift_removes_and_empty_clicks_keep_the_selection() {
    let session = fresh_session();
    let circle_pixel = circle_pixel(&session);
    let line_pixel = line_pixel(&session);
    let circle = picked_ref_at(&session, circle_pixel);
    let line = picked_ref_at(&session, line_pixel);
    assert_ne!(circle, line, "the two fixtures are distinct entities");
    let empty = [2.0, 2.0];
    assert!(picks_nothing(&session, empty), "the corner is empty space");

    // PICKADD 2 (initial): plain clicks add; Shift removes.
    click_at(&session, circle_pixel, 1, false, false);
    assert_eq!(selected(&session), vec![circle.clone()]);
    click_at(&session, line_pixel, 3, false, false);
    assert_eq!(selected(&session), vec![circle.clone(), line.clone()]);
    click_at(&session, circle_pixel, 5, true, false);
    assert_eq!(
        selected(&session),
        vec![line.clone()],
        "Shift+click removes the existing object in add mode"
    );
    click_at(&session, empty, 7, false, false);
    assert_eq!(
        selected(&session),
        vec![line.clone()],
        "a plain click on empty space never clears the selection in add mode"
    );
    click_at(&session, empty, 9, true, false);
    assert_eq!(
        selected(&session),
        vec![line.clone()],
        "Shift+click on empty space removes nothing"
    );

    // Ctrl keeps its existing non-selection role: it is not an add/remove
    // modifier for clicks (the PressPull face-copy modifier is untouched).
    click_at(&session, circle_pixel, 11, false, true);
    assert_eq!(
        selected(&session),
        vec![line.clone(), circle],
        "Ctrl+click follows the same add rule as a plain click"
    );
}

#[test]
fn pickadd_survives_session_activity_and_a_new_session_starts_at_two() {
    let session = fresh_session();
    session
        .command("SETVAR PICKADD 3")
        .expect("PICKADD 3 is admitted");
    // A tool start/cancel does not reset the session token.
    session.command("LINE").expect("LINE starts");
    session.command("CANCEL").expect("CANCEL ends the tool");
    assert_eq!(session.core.controller.borrow().session.pickadd(), 3);
    // A document edit does not reset it either; it stays session state.
    session
        .core
        .controller
        .borrow_mut()
        .create_line(
            Point3 {
                x: 5000.0,
                y: 5000.0,
                z: 0.0,
            },
            Point3 {
                x: 6000.0,
                y: 5000.0,
                z: 0.0,
            },
        )
        .expect("a document edit commits");
    assert_eq!(session.core.controller.borrow().session.pickadd(), 3);
    // A fresh session rebuild resets to the documented initial value 2.
    assert_eq!(
        fresh_session().core.controller.borrow().session.pickadd(),
        2
    );
}

#[test]
fn pickadd_zero_and_three_replace_on_plain_click_and_shift_adds() {
    for value in [0, 3] {
        let session = fresh_session();
        session
            .command(&format!("SETVAR PICKADD {value}"))
            .expect("replace mode is admitted");
        let circle_pixel = circle_pixel(&session);
        let line_pixel = line_pixel(&session);
        let circle = picked_ref_at(&session, circle_pixel);
        let line = picked_ref_at(&session, line_pixel);
        let empty = [2.0, 2.0];
        assert!(picks_nothing(&session, empty));

        // From no selection, a plain click selects the one object.
        click_at(&session, circle_pixel, 1, false, false);
        assert_eq!(selected(&session), vec![circle.clone()]);
        // A second plain click replaces the selection.
        click_at(&session, line_pixel, 3, false, false);
        assert_eq!(
            selected(&session),
            vec![line.clone()],
            "PICKADD {value}: plain click replaces"
        );
        // Shift adds (the existing Shift role in replace mode).
        click_at(&session, circle_pixel, 5, true, false);
        assert_eq!(
            selected(&session),
            vec![line.clone(), circle.clone()],
            "PICKADD {value}: Shift+click adds"
        );
        // A plain click on empty space clears the selection.
        click_at(&session, empty, 7, false, false);
        assert!(
            selected(&session).is_empty(),
            "PICKADD {value}: replacing with an empty pick clears the selection"
        );
        // Ctrl still does not alter the selection mode.
        click_at(&session, circle_pixel, 9, false, false);
        click_at(&session, line_pixel, 11, false, true);
        assert_eq!(
            selected(&session),
            vec![line],
            "PICKADD {value}: Ctrl+click follows the plain replace rule"
        );
    }
}

#[test]
fn pickadd_one_shares_the_add_mode_rules_of_two() {
    let session = fresh_session();
    session
        .command("SETVAR PICKADD 1")
        .expect("PICKADD 1 is admitted");
    let circle_pixel = circle_pixel(&session);
    let line_pixel = line_pixel(&session);
    let circle = picked_ref_at(&session, circle_pixel);
    let line = picked_ref_at(&session, line_pixel);

    click_at(&session, circle_pixel, 1, false, false);
    click_at(&session, line_pixel, 3, false, false);
    assert_eq!(selected(&session), vec![circle.clone(), line.clone()]);
    click_at(&session, circle_pixel, 5, true, false);
    assert_eq!(selected(&session), vec![line]);
}

#[test]
fn pickadd_does_not_change_the_additive_command_preselection_rule() {
    let session = fresh_session();
    session
        .command("SETVAR PICKADD 0")
        .expect("PICKADD 0 is admitted");
    session
        .command("MOVE")
        .expect("MOVE starts the Select objects pre-selection phase");
    assert!(
        session.core.controller.borrow().session.selection_waiting(),
        "MOVE with nothing selected waits for its selection"
    );
    let circle_pixel = circle_pixel(&session);
    let line_pixel = line_pixel(&session);
    let circle = picked_ref_at(&session, circle_pixel);
    let line = picked_ref_at(&session, line_pixel);

    // Even in replace mode, the command's pre-selection phase accumulates the
    // objects it will consume; PICKADD governs ordinary idle clicks only.
    click_at(&session, circle_pixel, 1, false, false);
    click_at(&session, line_pixel, 3, false, false);
    assert_eq!(
        selected(&session),
        vec![circle.clone(), line.clone()],
        "the command pre-selection keeps its additive rule under PICKADD 0"
    );
    // Shift still removes in the pre-selection phase (existing Shift rule).
    click_at(&session, circle_pixel, 5, true, false);
    assert_eq!(selected(&session), vec![line]);
}
