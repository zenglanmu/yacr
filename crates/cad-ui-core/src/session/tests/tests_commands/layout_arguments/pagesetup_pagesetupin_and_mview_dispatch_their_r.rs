#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pagesetup_pagesetupin_and_mview_dispatch_their_real_writes() {
    let session = session_with_layouts(&[(2, "SheetOne", None), (3, "SheetTwo", None)]);

    session
        .command("PAGESETUP SheetOne A4 210 297 1:2 90")
        .expect("PAGESETUP writes the page setup");
    session
        .command("PSETUPIN SheetOne SheetTwo")
        .expect("PSETUPIN copies the stored page setup");
    let recorded: Vec<String> = session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter_map(|entry| entry.command.clone())
        .collect();
    assert!(recorded.contains(&"PAGESETUP".to_string()), "{recorded:?}");
    assert!(recorded.contains(&"PSETUPIN".to_string()), "{recorded:?}");

    session
        .command("LAYOUT SET SheetOne")
        .expect("switch to the paper layout");
    session
        .command("MVIEW 0 0 100 50")
        .expect("MVIEW writes one rectangular viewport");
    let status = session.snapshot(None, None, 0);
    let sheet = status
        .layouts
        .iter()
        .find(|layout| layout.id == 2)
        .expect("the paper layout tab");
    assert_eq!(sheet.viewport_count, 1, "one real viewport was appended");

    // Typed `MVIEW LOCK|UNLOCK` and `MVIEW HIDEPLOT ON|OFF` write the row's
    // stored flags; the typed polygonal `VPCLIP POLY` writes a real clip.
    session
        .command("MVIEW LOCK")
        .expect("MVIEW LOCK writes the viewport row");
    session
        .command("MVIEW HIDEPLOT ON 0")
        .expect("MVIEW HIDEPLOT ON writes hide_plot");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        let layout = drawing
            .layout(cad_domain::LayoutId(2))
            .expect("the paper layout");
        assert!(layout.viewports[0].locked, "MVIEW LOCK stored locked");
        assert!(
            layout.viewports[0].hide_plot,
            "MVIEW HIDEPLOT ON stored hide_plot"
        );
    }
    session
        .command("MVIEW UNLOCK")
        .expect("MVIEW UNLOCK clears the locked flag");
    session
        .command("VPCLIP POLY 0,0 10,0 10,10")
        .expect("VPCLIP POLY writes the triangle clip");
    session
        .command("MVIEW HIDEPLOT OFF")
        .expect("MVIEW HIDEPLOT OFF clears hide_plot");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        let layout = drawing
            .layout(cad_domain::LayoutId(2))
            .expect("the paper layout");
        assert!(!layout.viewports[0].locked);
        assert!(!layout.viewports[0].hide_plot);
        assert_eq!(
            layout.viewports[0].clip.len(),
            3,
            "typed VPCLIP POLY stored the triangle"
        );
    }
    let on_off = session
        .command("MVIEW ON")
        .expect_err("MVIEW ON has no backing field");
    assert!(on_off.contains("mview.on_off_not_implemented"), "{on_off}");
    let delete = session
        .command("VPCLIP DELETE")
        .expect_err("VPCLIP DELETE is a named refusal");
    assert!(delete.contains("vpclip.delete_not_implemented"), "{delete}");
    let object = session
        .command("VPCLIP OBJECT")
        .expect_err("VPCLIP OBJECT needs one selected boundary object");
    assert!(object.contains("vpclip.object_no_selection"), "{object}");

    let degenerate = session
        .command("MVIEW 10 10 10 50")
        .expect_err("a degenerate rectangle is refused");
    assert!(degenerate.contains("mview.invalid_rect"), "{degenerate}");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .layouts
            .iter()
            .find(|layout| layout.id == 2)
            .expect("the paper layout tab")
            .viewport_count,
        1,
        "the refusal changes nothing"
    );
}
#[test]
pub(crate) fn dash_psetupin_copies_the_same_stored_record_in_one_step() {
    // `-PSETUPIN` is the command-line spelling of the same copy: the typed line
    // must parse into the same `Layout(PageSetupIn)` payload and reach the same
    // write path, so the target layout really stores a copy of the source row in
    // exactly one revision.
    let session = session_with_layouts(&[(2, "SheetOne", None), (3, "SheetTwo", None)]);
    session
        .command("-PAGESETUP SheetOne A3 420 297")
        .expect("-PAGESETUP writes the source page setup");
    let revision_before = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the document")
        .revision();
    session
        .command("-PSETUPIN SheetOne SheetTwo")
        .expect("-PSETUPIN copies the stored page setup");

    let (paper, revision_after) = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        (
            drawing
                .plot_settings(cad_domain::LayoutId(3))
                .map(|record| record.paper_size_name.clone()),
            drawing.revision(),
        )
    };
    assert_eq!(
        paper.as_deref(),
        Some("A3"),
        "the target layout stores the source paper size"
    );
    assert_eq!(
        revision_after.0,
        revision_before.0 + 1,
        "one revision / one undo step for the copy"
    );

    let recorded: Vec<String> = session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter_map(|entry| entry.command.clone())
        .collect();
    assert!(
        recorded.contains(&"-PSETUPIN".to_string()),
        "the command-line spelling echoes its own selector: {recorded:?}"
    );
}
#[test]
pub(crate) fn bare_pagesetup_stays_a_report_while_bare_psetupin_and_mview_need_a_payload() {
    let session = session_with_layouts(&[(2, "SheetOne", None)]);
    session
        .command("PAGESETUP")
        .expect("bare PAGESETUP keeps the read-only report");
    session
        .command("-PAGESETUP")
        .expect("bare -PAGESETUP keeps the same report");

    let psetupin = session
        .command("PSETUPIN")
        .expect_err("bare PSETUPIN needs a Layout(PageSetupIn) payload");
    assert!(
        psetupin.contains("needs a Layout(PageSetupIn) payload"),
        "{psetupin}"
    );

    session
        .command("LAYOUT SET SheetOne")
        .expect("switch to the paper layout");
    let mview = session
        .command("MVIEW")
        .expect_err("bare MVIEW needs its two corners");
    assert!(mview.contains("mview.invalid_rect"), "{mview}");

    let no_source = session
        .command("PSETUPIN SheetOne SheetOne")
        .expect_err("the fixture stores no page setup to copy");
    assert!(no_source.contains("psetupin.no_source"), "{no_source}");
}
#[test]
pub(crate) fn pagesetup_writes_a_quoted_layout_and_paper_name_verbatim() {
    // A printed paper name (`ISO A4 (210.00 x 297.00 MM)`) and a layout name
    // with a space are real stored values. The quoted form is the same name
    // convention the drawing's other name arguments use, so the write reaches
    // the layout by name and stores the paper name unmodified.
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    session
        .command("PAGESETUP \"Sheet One\" \"ISO A4 (210.00 x 297.00 MM)\" 210 297 1:2 90")
        .expect("a quoted name is addressable");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("the document");
    let record = drawing
        .plot_settings(cad_domain::LayoutId(2))
        .expect("the page setup was written");
    assert_eq!(record.paper_size_name, "ISO A4 (210.00 x 297.00 MM)");
    assert_eq!((record.paper_width, record.paper_height), (210.0, 297.0));
    assert_eq!(
        (record.scale_numerator, record.scale_denominator),
        (1.0, 2.0)
    );
    assert_eq!(record.rotation, cad_db::PlotRotation::Degrees90);
    drop(controller);

    // A name that is not quoted cannot carry the spaces: the line is refused
    // before anything is written.
    let before = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        drawing.plot_settings(cad_domain::LayoutId(2)).cloned()
    };
    let spaced = session
        .command("PAGESETUP Sheet One A4 210 297")
        .expect_err("an unquoted name with a space is refused");
    assert!(spaced.contains("PAGESETUP"), "{spaced}");
    let after = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        drawing.plot_settings(cad_domain::LayoutId(2)).cloned()
    };
    assert_eq!(before, after, "the refusal changed nothing");
}
