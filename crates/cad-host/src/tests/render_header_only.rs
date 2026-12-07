#![allow(unused_imports, unused_macros)]
use super::*;

/// A document-header-only write must not touch the drawing at all.
///
/// `set_application_domain` / `set_embed_resources` live on the document slot,
/// so the drawing `Arc` and the published scene are untouched (no O(document)
/// clone, no reprepare); a real edit still republishes.
#[test]
fn a_header_only_domain_write_keeps_the_published_scene() {
    let (core, render) = core_with_config_and_render(Rc::new(FakeConfig));
    core.sync_render().expect("baseline publication");
    let input_before = render.input_revision();
    let drawing_before = core.controller.borrow().drawing().expect("drawing");

    core.controller
        .borrow_mut()
        .set_application_domain("bim")
        .expect("the domain write commits");
    core.sync_render().expect("header-only publication");

    assert_eq!(
        render.input_revision(),
        input_before,
        "the scene identity must not advance for a header-only write"
    );
    let drawing_after = core.controller.borrow().drawing().expect("drawing");
    assert!(
        Arc::ptr_eq(&drawing_before, &drawing_after),
        "the drawing must not be copied or replaced by a header-only write"
    );

    // A real scene change must still invalidate the published base.
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 0.0), p(5.0, 0.0))
        .expect("a line commits");
    core.sync_render().expect("real-edit publication");
    assert!(
        render.input_revision() > input_before,
        "a real edit still republishes the scene"
    );
}
