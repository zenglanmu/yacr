//! The "Select objects" phase of point-capturing edit commands.
//!
//! AutoCAD's MOVE/COPY/ROTATE/SCALE/MIRROR/OFFSET/ARRAYPOLAR/ALIGN/LENGTHEN/
//! BLOCK/COPYBASE/CUTBASE begin with a selection phase when nothing is
//! preselected: clicks add objects until Enter, and only then does the base
//! point prompt begin. These tests pin that the host's capture routes the picks
//! into the same selection set the command will consume, and that Enter (not a
//! click) leaves the phase.
use super::hatch::{circle, hatch_app};
use super::*;
use crate::draw_tool::DrawToolKind;

#[test]
fn a_move_started_with_nothing_selected_collects_objects_then_its_points() {
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.begin_draw(DrawToolKind::Move).expect("MOVE starts");
    let preview = session.draw_preview().unwrap();
    assert!(
        preview.awaits_selection(),
        "MOVE starts in the Select objects phase when nothing is selected"
    );
    assert!(!preview.can_confirm(), "no objects and no points yet");

    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .expect("selection is admitted");

    let preview = session.draw_preview().unwrap();
    assert!(
        preview.awaits_selection(),
        "one pick does not end the Select objects phase"
    );
    assert_eq!(preview.selection_count, 1);
    assert!(!preview.can_confirm(), "the base point is still missing");

    assert!(
        session.finish_preselection(),
        "Enter ends the Select objects phase"
    );
    let preview = session.draw_preview().unwrap();
    assert!(
        !preview.awaits_selection(),
        "after Enter the next click is a point"
    );
    assert_eq!(preview.selection_count, 1);

    session.capture_point(p3(1.0, 2.0, 0.0)).unwrap();
    session.capture_point(p3(4.0, 6.0, 0.0)).unwrap();
    let intent = session.draw_intent().expect("MOVE is defined");
    assert!(
        matches!(&intent, DrawIntent::Move { delta } if *delta == p3(3.0, 4.0, 0.0)),
        "the two captured points are the displacement, got {intent:?}"
    );
}

#[test]
fn a_move_started_with_a_selection_goes_straight_to_its_points() {
    let (_app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.selection = SelectionSet::from_refs([ref_of(1)]);
    session.begin_draw(DrawToolKind::Move).expect("MOVE starts");
    assert!(
        !session.draw_preview().unwrap().awaits_selection(),
        "an existing selection is already the command's input"
    );

    session.capture_point(p3(1.0, 2.0, 0.0)).unwrap();
    let preview = session.draw_preview().unwrap();
    assert!(
        !preview.awaits_selection(),
        "a point did not move the capture back into selecting"
    );
    assert_eq!(preview.points, vec![p3(1.0, 2.0, 0.0)]);
    assert_eq!(preview.selection_count, 1);
}

#[test]
fn a_live_point_target_still_opens_the_selection_phase() {
    // LENGTHEN's captured complement depends on its live mode; that plan must
    // not make the command skip the Select objects phase when nothing is
    // selected.
    let (mut app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session
        .begin_draw(DrawToolKind::Lengthen)
        .expect("LENGTHEN starts");
    assert!(session.draw_preview().unwrap().awaits_selection());

    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .expect("selection is admitted");
    assert!(session.draw_preview().unwrap().awaits_selection());

    assert!(session.finish_preselection());
    assert!(!session.draw_preview().unwrap().awaits_selection());
}

#[test]
fn enter_with_nothing_selected_keeps_the_selection_phase_waiting() {
    let (_app, mut session) = hatch_app(vec![circle(1, 0.0, 0.0, 0.0, 5.0)]);
    session.begin_draw(DrawToolKind::Move).expect("MOVE starts");
    assert!(
        !session.finish_preselection(),
        "Enter cannot end a Select objects phase with an empty selection"
    );
    assert!(session.selection_waiting());
}
