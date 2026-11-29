#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn set_view_admission_is_bounded_and_refuses_probe_mode_and_the_modal_gate() {
    use cad_app::{ViewPlacement, ViewPreset};
    let placement = ViewPlacement::Preset(ViewPreset::Plan);
    let mut queue: VecDeque<ViewPlacement> = VecDeque::new();
    assert_eq!(
        admit_set_view(&mut queue, false, false, placement).unwrap_err(),
        "CAD is disabled in probe mode"
    );
    assert!(queue.is_empty());
    assert_eq!(
        admit_set_view(&mut queue, true, true, placement).unwrap_err(),
        POPUP_MODAL_OPEN
    );
    assert!(queue.is_empty());

    admit_set_view(&mut queue, true, false, placement).unwrap();
    for _ in 1..CAD_SET_VIEW_CAP {
        admit_set_view(&mut queue, true, false, placement).unwrap();
    }
    assert_eq!(
        admit_set_view(&mut queue, true, false, placement).unwrap_err(),
        "CAD set-view queue is full"
    );
    // The modal gate is still checked first when the queue is also full.
    assert_eq!(
        admit_set_view(&mut queue, true, true, placement).unwrap_err(),
        POPUP_MODAL_OPEN
    );

    let mut applied = Vec::new();
    let refusals = drain_set_views(&mut queue, |placement| {
        applied.push(placement);
        Ok(())
    });
    assert!(refusals.is_empty());
    assert!(queue.is_empty());
    assert_eq!(applied.len(), CAD_SET_VIEW_CAP);
}
#[test]
pub(crate) fn setview_names_the_missing_payload_on_the_text_funnel() {
    use super::super::test_support::{session, FakeFiles};
    use std::cell::RefCell;
    use std::rc::Rc;

    // `SETVIEW` is a selector only so the vocabulary contract has a name for
    // `CommandId::SetView`; the typed `cad_set_view` channel is the real entry.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("SETVIEW").unwrap_err();
    assert!(
        error.contains("SetView needs a placement payload"),
        "{error}"
    );
}
