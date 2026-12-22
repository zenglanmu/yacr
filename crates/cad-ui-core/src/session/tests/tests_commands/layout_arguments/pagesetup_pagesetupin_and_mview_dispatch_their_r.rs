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
    session
        .command("MVIEW OFF")
        .expect("MVIEW OFF writes the display off flag");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        let layout = drawing
            .layout(cad_domain::LayoutId(2))
            .expect("the paper layout");
        assert!(layout.viewports[0].off, "MVIEW OFF stored off");
    }
    session
        .command("MVIEW ON")
        .expect("MVIEW ON clears the display off flag");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        let layout = drawing
            .layout(cad_domain::LayoutId(2))
            .expect("the paper layout");
        assert!(!layout.viewports[0].off, "MVIEW ON cleared off");
    }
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
#[test]
pub(crate) fn pagesetup_area_dispatch_writes_the_kind_and_invalid_area_writes_nothing() {
    let session = session_with_layouts(&[(2, "SheetOne", None)]);
    let read = || {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        (
            drawing.revision(),
            drawing.plot_settings(cad_domain::LayoutId(2)).cloned(),
        )
    };

    // The canonical selector stores the chosen kind.
    session
        .command("PAGESETUP SheetOne A4 210 297 AREA extents")
        .expect("PAGESETUP AREA writes the plot type");
    let (revision_after, record) = read();
    let record = record.expect("the record was written");
    assert_eq!(record.plot_type, cad_db::PlotType::Extents);
    assert_eq!(record.paper_size_name, "A4");
    assert!(record.margins.is_zero());
    assert_eq!(record.provenance, cad_db::PlotProvenance::Authored);

    // Every malformed AREA on either selector is refused by name and leaves
    // the drawing and its revision untouched.
    for line in [
        "PAGESETUP SheetOne A5 148 210 AREA bogus",
        "PAGESETUP SheetOne A5 148 210 AREA",
        "PAGESETUP SheetOne A5 148 210 AREA extents AREA layout",
        "PAGESETUP SheetOne A5 148 210 AREA extents 90",
        "-PAGESETUP SheetOne A5 148 210 AREA bogus",
        "-PAGESETUP SheetOne A5 148 210 AREA",
        "-PAGESETUP SheetOne A5 148 210 AREA view AREA window",
        "-PAGESETUP SheetOne A5 148 210 AREA limits 1:2",
    ] {
        let error = session.command(line).expect_err(line);
        assert!(error.contains("pagesetup.invalid_area"), "{line}: {error}");
    }
    let (revision_after_refusals, unchanged) = read();
    assert_eq!(
        revision_after_refusals, revision_after,
        "refusals write nothing"
    );
    assert_eq!(unchanged, Some(record));

    // `-PAGESETUP` is the same grammar: the record form keeps the existing
    // margins and adopts the new AREA kind.
    session
        .command("-PAGESETUP SheetOne A5 148 210 1:2 90 AREA layout")
        .expect("-PAGESETUP shares the AREA grammar");
    let (_, record) = read();
    let record = record.expect("the record");
    assert_eq!(record.plot_type, cad_db::PlotType::Layout);
    assert_eq!(record.paper_size_name, "A5");
    assert_eq!((record.paper_width, record.paper_height), (148.0, 210.0));
    assert_eq!(
        (record.scale_numerator, record.scale_denominator),
        (1.0, 2.0)
    );
    assert_eq!(record.rotation, cad_db::PlotRotation::Degrees90);
    assert!(record.margins.is_zero(), "existing margins are preserved");
}

#[test]
pub(crate) fn setvar_and_sysvdlg_maxactvp_write_the_drawing_header() {
    let session = session_with_layouts(&[(2, "SheetOne", None)]);
    session
        .command("SETVAR MAXACTVP")
        .expect("SETVAR MAXACTVP reports the header value");
    session
        .command("SETVAR MAXACTVP 2")
        .expect("SETVAR MAXACTVP writes the header");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        assert_eq!(drawing.max_act_viewports(), 2);
    }
    session
        .command("SYSVDLG MAXACTVP 3")
        .expect("SYSVDLG MAXACTVP writes the same header");
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        assert_eq!(drawing.max_act_viewports(), 3);
    }
    let revision = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("the document").revision()
    };
    for invalid in [
        "SETVAR MAXACTVP 0",
        "SETVAR MAXACTVP 257",
        "SETVAR MAXACTVP x",
    ] {
        let error = session.command(invalid).expect_err("out-of-range MAXACTVP");
        assert!(error.contains("1..=256"), "{invalid}: {error}");
    }
    {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the document");
        assert_eq!(drawing.max_act_viewports(), 3);
        assert_eq!(drawing.revision(), revision, "refusals change nothing");
    }
}
