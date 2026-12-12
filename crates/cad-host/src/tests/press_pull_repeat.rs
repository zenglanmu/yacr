//! The PressPull double-click repeat: named no-ops before any write.
//!
//! The positive path (a selected face + a last distance) is covered by the
//! command-layer copy/offset contracts and the Web/native click evidence; here
//! the host refuses the two missing preconditions instead of fabricating a
//! command.
use super::*;

fn repeat(core: &HostCore) {
    dispatch_pointer(
        core,
        InteractionRequest::RepeatPressPull {
            point: PointInput::World(cad_domain::Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }),
        },
    );
}

fn status_text(core: &HostCore) -> String {
    match core.last_status().expect("a status sentence") {
        cad_engine::protocol::StatusMessage::ExternalText(text) => text,
        other => panic!("expected external text, got {other:?}"),
    }
}

#[test]
fn a_double_click_without_a_previous_distance_is_a_named_no_op() {
    let core = core();
    repeat(&core);
    assert!(
        status_text(&core).contains("presspull.repeat_no_distance"),
        "{}",
        status_text(&core)
    );
}

#[test]
fn a_double_click_with_no_selection_is_a_named_no_op() {
    let core = core();
    core.controller
        .borrow_mut()
        .session
        .record_press_pull_distance(2.0);
    repeat(&core);
    assert!(
        status_text(&core).contains("presspull.repeat_no_selection"),
        "{}",
        status_text(&core)
    );
}
