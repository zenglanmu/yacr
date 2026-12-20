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

/// The real multi-candidate stack at `pixel`, resolved exactly as the hover
/// and `Shift+Space` paths do.
fn picked_candidates_at(core: &HostCore, pixel: [f64; 2]) -> Vec<cad_domain::SelectionRef> {
    let policy = core.tolerance_policy();
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    cad_app::picking::pick_candidates_at_screen(
        &drawing,
        c.document_id,
        &viewport.camera,
        pixel,
        viewport.logical_size,
        &policy,
        cad_app::BackFacePolicy::Cull,
        &c.session.layer_overrides,
        &c.session.hidden_entities,
        c.application.vendor_representations.as_deref(),
    )
    .expect("the pixel produces a pick")
    .candidates
    .into_iter()
    .map(|hit| hit.source)
    .collect()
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
    assert_eq!(
        core.selection_cycling_candidate_refs(),
        picked_candidates_at(&core, pixel),
        "the projected refs are the same multi-candidate pick stack, in order"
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
    assert!(
        off.selection_cycling_candidate_refs().is_empty(),
        "a disabled variable exposes no candidate labels"
    );
}

#[test]
fn candidate_labels_name_the_same_real_stack() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the drawing fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));

    let refs = core.selection_cycling_candidate_refs();
    let rows = {
        let c = core.controller.borrow();
        let drawing = c.drawing().expect("the demo document");
        cad_app::selection::selection_cycle_candidate_rows(&drawing, &refs)
            .expect("every live candidate resolves in the current drawing")
    };
    assert_eq!(rows.len(), refs.len(), "one label row per real candidate");
    let c = core.controller.borrow();
    let drawing = c.drawing().expect("the demo document");
    for (position, (row, reference)) in rows.iter().zip(refs.iter()).enumerate() {
        let entity = drawing
            .entity(reference.entity)
            .expect("resolved candidate");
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
                .filter(|h| !h.trim().is_empty())
        );
    }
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
    assert_eq!(
        core.selection_cycling_candidate_refs(),
        picked_candidates_at(&core, pixel),
        "a cycling step keeps the same real stack order for the labels"
    );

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

#[test]
fn a_step_without_a_live_cursor_is_refused_by_name() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 1);
    // No MoveCursor has been dispatched, so there is no live cursor to resolve
    // a pickbox at; the step refuses by name instead of selecting anything.
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert!(
        core.controller.borrow().session.selection.is_empty(),
        "no live cursor means no candidate is selected"
    );
    let message = core.last_status().expect("a named status sentence");
    let text = format!("{message:?}");
    assert!(
        text.contains("selectioncycling.no_cursor"),
        "the refusal names the missing cursor: {text}"
    );
    assert_eq!(core.selection_cycling_candidates(), (0, None));
}

#[test]
fn moving_the_cursor_off_the_overlap_clears_the_live_step_and_stack() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 1);
    let overlap = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, overlap));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));

    // The same pointer moved into empty space (well outside the pickbox): the
    // step belongs to the old pickbox, and the real new hover stack is empty.
    let empty = screen_of(&core, p(500.0, 4500.0));
    dispatch_pointer(&core, hover_cursor(&core, empty));
    assert_eq!(
        core.selection_cycling_candidates(),
        (0, None),
        "the status/list stop reporting the old index and stack"
    );
    assert!(
        core.selection_cycling_candidate_refs().is_empty(),
        "no stale candidate labels survive a cursor move beyond the aperture"
    );
}

#[test]
fn turning_cycling_off_forgets_the_live_step_and_hover_stack() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));

    // `Ctrl+W`/`SETVAR` stores the remembered-off negative value: nothing may
    // be reported while it is off, and switching it back on never resurrects
    // the old index or stack.
    with_cycling(&core, -1);
    assert_eq!(core.selection_cycling_candidates(), (0, None));
    with_cycling(&core, 1);
    assert_eq!(
        core.selection_cycling_candidates(),
        (0, None),
        "turning cycling off forgets the step and the recorded overlap"
    );
    assert!(core.selection_cycling_candidate_refs().is_empty());
}

#[test]
fn escape_ends_the_live_cycling_step_without_fabricating_an_index() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));

    dispatch_pointer(&core, InteractionRequest::Cancel);
    assert_eq!(
        core.selection_cycling_candidates(),
        (0, None),
        "Esc ends the live step and clears the hover overlay it described"
    );
}

#[test]
fn a_drawing_edit_invalidates_the_step_identity() {
    let core = hover_core();
    let _lines = add_coincident_lines(&core);
    core.controller.borrow_mut().fit().expect("fits");
    with_cycling(&core, 1);
    let pixel = screen_of(&core, p(5500.0, 5000.0));
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    dispatch_pointer(&core, InteractionRequest::CycleSelection);
    assert_eq!(core.selection_cycling_candidates(), (2, Some(1)));

    // Any drawing edit changes the scene identity the step was resolved
    // against: the old index no longer names the current stack.
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .create_line(p(8000.0, 8000.0), p(8100.0, 8000.0))
            .unwrap();
    }
    assert_eq!(
        core.selection_cycling_candidates().1,
        None,
        "a step from another scene identity is not reported as live"
    );
}
