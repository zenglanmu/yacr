//! The host's "Select objects" phase for point-capturing edit commands.
//!
//! Enter must **end the phase** (the next click is the command's first point),
//! not run the command against an empty selection. These are synthetic host
//! contracts only: no render/GPU evidence.
use super::capture_candidate::entity_ref;
use super::*;

#[test]
fn enter_ends_the_move_selection_phase_without_running_the_command() {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller.begin_draw_tool(DrawToolKind::Move).unwrap();
    }
    assert!(
        core.controller.borrow().session.selection_waiting(),
        "MOVE starts waiting for its objects"
    );
    assert!(
        !core.capturing(),
        "the Select objects phase does not own the pointer, so a click/box selects"
    );
    let reference = entity_ref(&core, 1);
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .session
            .adopt_selection(cad_app::SelectionSet::from_refs([reference]));
    }
    let revision = core.controller.borrow().drawing().unwrap().revision();

    dispatch_pointer(&core, InteractionRequest::Confirm);

    let controller = core.controller.borrow();
    assert!(
        controller.session.draw_preview().is_some(),
        "Enter during the Select objects phase keeps the capture"
    );
    assert!(
        !controller.session.selection_waiting(),
        "Enter leaves the Select objects phase"
    );
    assert_eq!(controller.session.selection.refs().len(), 1);
    assert_eq!(
        controller.drawing().unwrap().revision(),
        revision,
        "finishing the selection phase runs no command"
    );
}
