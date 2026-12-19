//! Selection cycling at the host boundary: the real overlap stack, the
//! `Shift+Space` step and the status projection it feeds.
//!
//! The sysvar itself (domain, `SETVAR`, `SYSVDLG`) is pinned in `cad-ui-core`;
//! these drive the host interaction: a hover records the real stack size, the
//! step selects a candidate the multi-candidate pick really found, the click
//! still selects `candidates[0]`, and a disabled variable or a single object is a
//! named no-op rather than an invented selection.

use super::*;

/// Two coincident horizontal lines at `y = 5000`, far from the demo room.
///
/// The demo document owns the `0..4000 x 0..3000` room (including a LINE along
/// `y = 0`), so the fixture is placed outside it: what matters is that **two
/// distinct entities** share the pickbox and nothing else does.
fn add_coincident_lines(core: &HostCore) -> (cad_domain::EntityId, cad_domain::EntityId) {
    let mut controller = core.controller.borrow_mut();
    let first = controller
        .create_line(p(5000.0, 5000.0), p(6000.0, 5000.0))
        .unwrap();
    let second = controller
        .create_line(p(5000.0, 5000.0), p(6000.0, 5000.0))
        .unwrap();
    (
        cad_domain::EntityId(first.objects[0].0),
        cad_domain::EntityId(second.objects[0].0),
    )
}

fn with_cycling(core: &HostCore, value: i32) {
    core.controller
        .borrow_mut()
        .session
        .set_selection_cycling(value)
        .expect("the value is inside the documented domain");
}

#[test]
fn a_hover_records_the_real_overlap_stack_even_before_any_step() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the drawing fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));

    dispatch_pointer(&core, hover_cursor(&core, pixel));

    let (candidates, index) = core.selection_cycling_candidates();
    assert_eq!(
        candidates, 2,
        "two distinct entities really share the pickbox"
    );
    assert!(
        index.is_none(),
        "a hover records the stack size but starts no cycling step"
    );
    assert!(
        core.controller.borrow().session.selection.is_empty(),
        "hovering never selects"
    );

    // With the variable off the same hover collects no stack at all: the feature
    // is not queried when it is disabled.
    let off = hover_core();
    let _lines = add_coincident_lines(&off);
    off.controller.borrow_mut().fit().expect("fits");
    with_cycling(&off, 0);
    let pixel = screen_of(&off, p(5500.0, 5000.0));
    dispatch_pointer(&off, hover_cursor(&off, pixel));
    assert_eq!(off.selection_cycling_candidates(), (0, None));
}

#[test]
fn shift_space_steps_through_the_real_candidates_and_shift_wraps() {
    let core = hover_core();
    let (first, second) = add_coincident_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the drawing fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));

    // The first step lands on candidate 1 (index 0 is what a click/hover already
    // selects), never on an invented identity.
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    let selected_once = {
        let c = core.controller.borrow();
        let refs = c.session.selection.refs().to_vec();
        assert_eq!(
            refs.len(),
            1,
            "a step replaces the selection with one object"
        );
        refs[0].entity
    };
    assert!(
        selected_once == first || selected_once == second,
        "the selected entity is one of the two real candidates"
    );
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));

    // A second step wraps to index 0 and selects the other candidate.
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    let selected_twice = {
        let c = core.controller.borrow();
        let refs = c.session.selection.refs().to_vec();
        assert_eq!(refs.len(), 1);
        refs[0].entity
    };
    assert_ne!(
        selected_twice, selected_once,
        "the step moves to a different candidate"
    );
    assert_eq!(core.selection_cycling_candidates(), (2, Some(0)));

    // A later `SETVAR`/Ctrl+W write owns a different setting, so the old step is
    // stale: the index is no longer reported and the next step restarts at 1.
    with_cycling(&core, 2);
    assert_eq!(
        core.selection_cycling_candidates().1,
        None,
        "a step taken under another SELECTIONCYCLING value is stale"
    );
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));
}

#[test]
fn a_click_still_selects_the_top_candidate_and_ends_the_step() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the drawing fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates().1, Some(1));

    let revision = core.request_context().metrics_revision.unwrap();
    dispatch_pointer(
        &core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision,
            },
            mode: SelectionMode::Replace,
        },
    );
    assert_eq!(
        core.selection_cycling_candidates(),
        (2, None),
        "a click ends the cycling step"
    );
    let selected = {
        let c = core.controller.borrow();
        let refs = c.session.selection.refs().to_vec();
        assert_eq!(refs.len(), 1);
        refs[0].clone()
    };
    let expected = picked_ref_at(&core, pixel);
    assert_eq!(
        selected, expected,
        "a click keeps today's single-hit behaviour (candidates[0])"
    );
}

#[test]
fn a_disabled_variable_or_a_single_object_is_a_named_no_op() {
    // Off: the step refuses by name and selects nothing.
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 0);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert!(
        core.controller.borrow().session.selection.is_empty(),
        "a disabled variable never selects"
    );
    let message = core.last_status().expect("a named status sentence");
    let text = format!("{message:?}");
    assert!(
        text.contains("selectioncycling.disabled"),
        "the refusal names the disabled variable: {text}"
    );

    // One object only: bytes the documented `1` but the stack has nothing to
    // cycle, so the host reports `selectioncycling.no_overlap` and selects
    // nothing.
    let single = hover_core();
    let _one = {
        let mut controller = single.controller.borrow_mut();
        controller
            .create_line(p(5000.0, 5000.0), p(6000.0, 5000.0))
            .unwrap()
    };
    single.controller.borrow_mut().fit().expect("fits");
    with_cycling(&single, 1);
    let pixel = screen_of(&single, p(5500.0, 5000.0));
    dispatch_pointer(&single, hover_cursor(&single, pixel));
    dispatch_pointer(&single, InteractionRequest::CycleSelection);
    assert!(
        single.controller.borrow().session.selection.is_empty(),
        "a single candidate is not a cycle and selects nothing"
    );
    let message = single.last_status().expect("a named status sentence");
    let text = format!("{message:?}");
    assert!(
        text.contains("selectioncycling.no_overlap"),
        "the no-op names the missing overlap: {text}"
    );
}
