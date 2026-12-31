//! The additive `cad_status.clipboard` projection.
//!
//! The block publishes the session's **in-process** clipboard size so the
//! drawing-area shortcut menu can disable the three paste rows when it is empty
//! (and enable them when it holds entries). A live session always reports the
//! real count (`0` is a real answer); a status assembled without a session omits
//! the block rather than inventing an empty clipboard.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::status::CadClipboard;

#[test]
pub(crate) fn an_uncopied_session_publishes_an_empty_clipboard_block() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));

    // A live session publishes the block even when nothing was copied: `0` is
    // the honest "nothing to paste", not an absent fact.
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.clipboard, Some(CadClipboard { length: 0 }));
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["clipboard"]["length"], 0, "{wire}");

    // Without a session (probe/unsupported status) the additive block is absent,
    // never a fabricated zero: the chrome then leaves paste to the host.
    let idle = unsupported_status(None);
    assert!(idle.clipboard.is_none());
    let names = super::super::super::tests_text::wire_field_names(&idle);
    assert!(
        !names.iter().any(|name| name == "clipboard"),
        "an absent clipboard block must not serialize: {names:?}"
    );
}

#[test]
pub(crate) fn copying_an_entity_publishes_its_length_and_new_clears_it() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .clipboard
            .map(|block| block.length),
        Some(0),
        "a fresh session starts with an empty clipboard"
    );

    // Select the demo geometry and run the real instant `COPYCLIP` command.
    let reference = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the session drawing");
        let entity = drawing.model_space().first().expect("demo geometry").id;
        cad_app::selection::model_ref(controller.document_id, entity)
    };
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([reference]);
    session.command("COPYCLIP").expect("COPYCLIP is admitted");

    let copied = session.snapshot(None, None, 0);
    assert_eq!(
        copied.clipboard,
        Some(CadClipboard { length: 1 }),
        "one copied entity is published as one clipboard entry"
    );
    let wire = serde_json::to_value(&copied).expect("the status serializes");
    assert_eq!(wire["clipboard"]["length"], 1, "{wire}");

    // Replacing the document clears the in-process clipboard (a paste can never
    // carry entities across drawings), so the next status publishes zero again.
    session.command("NEW").expect("NEW is admitted");
    let replaced = session.snapshot(None, None, 0);
    assert_eq!(
        replaced.clipboard,
        Some(CadClipboard { length: 0 }),
        "NEW replaces the session, which clears the clipboard"
    );
}
