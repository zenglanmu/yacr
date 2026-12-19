//! `SELECTIONCYCLING`: the sysvar, its `SETVAR` read/write pair and the
//! `cad_status.selectionCycling` projection.
//!
//! The real overlapping-candidate stack and the `Shift+Space` step live in the
//! host (`cad-host`'s `tests/selection_cycling.rs`); these pin the variable
//! itself and the status block the chrome reads.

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

#[test]
fn selection_cycling_defaults_off_and_projects_its_block() {
    let session = fresh_session();
    // AutoCAD's documented initial value is 0 (display options off), and the
    // value lives in the session/registry space, never in the drawing.
    assert_eq!(
        session.core.controller.borrow().session.selection_cycling(),
        cad_app::SessionState::DEFAULT_SELECTION_CYCLING
    );
    let status = session.snapshot(None, None, 0);
    let cycling = status
        .selection_cycling
        .as_ref()
        .expect("the session always reports the block");
    assert_eq!(cycling.value, 0);
    assert!(!cycling.enabled, "0 is off");
    assert_eq!(cycling.candidates, 0, "nothing overlaps until a hover runs");
    assert!(cycling.index.is_none(), "no cycling step is live");
    assert!(
        cycling.candidate_rows.is_empty(),
        "no candidates means no projected labels"
    );

    let wire = serde_json::to_value(&status).expect("status serializes");
    // Camel-case keys the frontend parses; `index` is `null`, never omitted, so a
    // reader cannot confuse "no step" with an older host.
    assert_eq!(wire["selectionCycling"]["value"], 0);
    assert_eq!(wire["selectionCycling"]["enabled"], false);
    assert_eq!(wire["selectionCycling"]["candidates"], 0);
    assert_eq!(wire["selectionCycling"]["index"], serde_json::Value::Null);
    assert!(
        wire["selectionCycling"].get("candidateRows").is_none(),
        "an empty stack omits the additive label array"
    );
}

#[test]
fn snapshot_projects_real_candidate_rows_from_the_overlapping_stack() {
    let session = hover_enabled_session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let p = |x: f64, y: f64| Point3 { x, y, z: 0.0 };
    {
        let mut controller = session.core.controller.borrow_mut();
        controller
            .create_line(p(5000.0, 5000.0), p(6000.0, 5000.0))
            .expect("first line");
        controller
            .create_line(p(5000.0, 5000.0), p(6000.0, 5000.0))
            .expect("coincident second line");
        controller.fit().expect("the drawing fits");
    }
    session
        .command("SETVAR SELECTIONCYCLING 1")
        .expect("cycling is enabled");
    let pixel = screen_of(&session, p(5500.0, 5000.0));
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 1, pixel, None))
        .expect("the hover move is admitted");

    let status = session.snapshot(None, None, 0);
    let cycling = status
        .selection_cycling
        .expect("the session always reports the block");
    assert_eq!(cycling.candidates, 2, "two distinct overlapping lines");
    assert!(cycling.index.is_none(), "a hover starts no cycling step");
    let refs = session.core.selection_cycling_candidate_refs();
    assert_eq!(
        cycling.candidate_rows.len(),
        cycling.candidates,
        "one label row per real candidate"
    );
    assert_eq!(cycling.candidate_rows.len(), refs.len());

    let c = session.core.controller.borrow();
    let drawing = c.drawing().expect("a drawing is open");
    for (position, (row, reference)) in cycling.candidate_rows.iter().zip(refs.iter()).enumerate() {
        let entity = drawing
            .entity(reference.entity)
            .expect("every live candidate resolves");
        assert_eq!(row.index, position);
        assert_eq!(row.kind, entity.object.type_key);
        assert_eq!(
            row.layer,
            drawing
                .layer(entity.layer)
                .expect("the candidate's layer")
                .name
        );
        assert_eq!(
            row.handle,
            entity
                .object
                .source_handle
                .clone()
                .filter(|handle| !handle.trim().is_empty())
        );
    }
    drop(c);

    let wire = serde_json::to_value(session.snapshot(None, None, 0)).expect("serializes");
    let rows = wire["selectionCycling"]["candidateRows"]
        .as_array()
        .expect("the additive candidateRows array is on the wire");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["index"], 0);
    assert_eq!(rows[1]["index"], 1);
    assert!(rows[0]["kind"].is_string());
    assert!(rows[0]["layer"].is_string());

    let mut cycle = probe(InputKind::CycleSelection);
    cycle.sequence = 2;
    session
        .handle_input(&cycle)
        .expect("the keyboard-only step is admitted");
    let cycled = session
        .snapshot(None, None, 0)
        .selection_cycling
        .expect("the block is projected");
    assert_eq!(cycled.index, Some(1), "the step lands on real candidate 1");
    assert_eq!(
        cycled.candidate_rows, cycling.candidate_rows,
        "cycling changes the highlighted index, not the candidate stack"
    );
}

#[test]
fn setvar_reads_and_writes_selection_cycling_without_touching_the_drawing() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    let undo_before = session.snapshot(None, None, 0).system_variables.len();

    // The report form is admitted and reports the stored value.
    session
        .command("SETVAR SELECTIONCYCLING")
        .expect("the report form is admitted");
    let rows = session.snapshot(None, None, 0).system_variables;
    let row = rows
        .iter()
        .find(|row| row.name == "SELECTIONCYCLING")
        .expect("SELECTIONCYCLING is in the modelled closed set");
    assert_eq!(row.value.as_deref(), Some("0"));
    assert_eq!(row.kind.as_deref(), Some("integer"));
    assert_eq!(rows.len(), undo_before, "a report writes nothing");

    // Every value in the closed domain is stored verbatim — the negative values
    // are the documented "off, but the setting is stored" state.
    for (text, expected) in [
        ("SETVAR SELECTIONCYCLING 1", 1),
        ("SETVAR SELECTIONCYCLING 2", 2),
        ("SETVAR SELECTIONCYCLING -1", -1),
        ("SETVAR SELECTIONCYCLING -2", -2),
        ("SETVAR SELECTIONCYCLING 0", 0),
    ] {
        session
            .command(text)
            .expect("an in-domain write is admitted");
        let value = session.core.controller.borrow().session.selection_cycling();
        assert_eq!(value, expected, "{text}");
        let status = session.snapshot(None, None, 0);
        let cycling = status.selection_cycling.expect("the block is projected");
        assert_eq!(cycling.value, expected, "{text}");
        assert_eq!(
            cycling.enabled,
            expected > 0,
            "{text}: only a positive value enables the display options"
        );
        assert_eq!(
            drawing(&session).revision(),
            before,
            "{text}: a session/registry write never touches the drawing"
        );
    }

    // A positive value survives the snapshot round-trip on the wire.
    session
        .command("SETVAR SELECTIONCYCLING 2")
        .expect("badge + dialog value is stored");
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).expect("serializes");
    assert_eq!(wire["selectionCycling"]["value"], 2);
    assert_eq!(wire["selectionCycling"]["enabled"], true);
    assert!(wire["selectionCycling"]["index"].is_null());
}

#[test]
fn setvar_refuses_values_outside_the_documented_domain() {
    let session = fresh_session();
    session
        .command("SETVAR SELECTIONCYCLING 1")
        .expect("a valid value first");
    for bad in [
        "SETVAR SELECTIONCYCLING 3",
        "SETVAR SELECTIONCYCLING -3",
        "SETVAR SELECTIONCYCLING 1.5",
        "SETVAR SELECTIONCYCLING +1",
        "SETVAR SELECTIONCYCLING on",
        "SETVAR SELECTIONCYCLING 99999999999999999999",
    ] {
        session
            .command(bad)
            .expect_err("an out-of-domain value is refused by name");
        assert_eq!(
            session.core.controller.borrow().session.selection_cycling(),
            1,
            "{bad}: the stored value must not change"
        );
    }
}

#[test]
fn selection_cycling_block_is_reported_without_a_document() {
    let session = fresh_session();
    session
        .command("SETVAR SELECTIONCYCLING 2")
        .expect("an enabled value is stored");
    session.command("CLOSE").expect("CLOSE is admitted");
    let status = session.snapshot(None, None, 0);
    assert!(status.document_label.is_none(), "no document is open");
    // `SELECTIONCYCLING` is session state: closing the drawing installs a fresh
    // session, so the block is still projected with the documented initial value
    // and an empty stack — never a stale value from the closed document, and
    // never an absent block that would read as a host capability gap.
    let cycling = status
        .selection_cycling
        .expect("the block does not depend on a document");
    assert_eq!(cycling.value, 0);
    assert!(!cycling.enabled);
    assert_eq!(cycling.candidates, 0);
    assert!(cycling.index.is_none());
}

#[test]
fn sysvdlg_reads_and_applies_selection_cycling() {
    let session = fresh_session();
    session
        .command("SYSVDLG SELECTIONCYCLING")
        .expect("SYSVDLG reads a modelled variable");
    session
        .command("SYSVDLG SELECTIONCYCLING 2")
        .expect("SYSVDLG applies the value through the same setter");
    assert_eq!(
        session.core.controller.borrow().session.selection_cycling(),
        2
    );
    let rows = session.snapshot(None, None, 0).system_variables;
    assert_eq!(
        rows.iter()
            .find(|row| row.name == "SELECTIONCYCLING")
            .and_then(|row| row.value.as_deref()),
        Some("2")
    );
    session
        .command("SYSVDLG SELECTIONCYCLING 9")
        .expect_err("an out-of-domain value is refused by the same grammar");
    assert_eq!(
        session.core.controller.borrow().session.selection_cycling(),
        2
    );
}
