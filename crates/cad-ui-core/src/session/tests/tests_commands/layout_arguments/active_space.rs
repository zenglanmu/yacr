#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn active_space(session: &CadSession) -> CadActiveSpace {
    session.snapshot(None, None, 0).active_space
}
pub(crate) fn switch_to_sheet(session: &CadSession) {
    session
        .command("LAYOUT SET Sheet One")
        .expect("LAYOUT SET resolves the paper layout");
}
#[test]
pub(crate) fn layout_list_and_set_are_typed_forms_of_one_selector() {
    let session = session_with_layouts(&[(2, "Sheet One", None), (3, "Sheet Two", None)]);
    session
        .command("LAYOUT LIST")
        .expect("LAYOUT LIST is admitted");
    assert_eq!(active_space(&session), CadActiveSpace::Model);
    session
        .command("LAYOUT SET Sheet Two")
        .expect("LAYOUT SET switches the active space");
    assert_eq!(active_space(&session), CadActiveSpace::Paper { id: 3 });

    let error = session
        .command("LAYOUT SET Nowhere")
        .expect_err("an unknown layout is refused");
    assert!(error.contains("layout.unknown"), "{error}");
    assert_eq!(active_space(&session), CadActiveSpace::Paper { id: 3 });
}
#[test]
pub(crate) fn layout_grammar_rejects_missing_options_and_illegal_names() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    for text in ["LAYOUT BOGUS", "LAYOUT NEW", "LAYOUT RENAME One"] {
        let error = session.command(text).expect_err(text);
        assert!(error.contains("expected"), "{text}: {error}");
    }
    let duplicate = session
        .command("LAYOUT NEW sheet one")
        .expect_err("a case-insensitive duplicate is refused");
    assert!(duplicate.contains("layout.duplicate_name"), "{duplicate}");
    let illegal = session
        .command("LAYOUT NEW Bad/Name")
        .expect_err("an illegal name is refused");
    assert!(illegal.contains("layout.invalid_name"), "{illegal}");
    session
        .command("LAYOUT NEW Sheet Two")
        .expect("a valid name creates the layout");
}
#[test]
pub(crate) fn layout_copy_is_a_typed_duplicate_and_template_is_a_named_refusal() {
    let session = session_with_layouts(&[(2, "Sheet1", None)]);

    // `COPY` needs both names; the source is the first token.
    let missing = session
        .command("LAYOUT COPY Sheet1")
        .expect_err("COPY needs a new name");
    assert!(missing.contains("LAYOUT COPY needs"), "{missing}");

    // A real duplicate: the tab set grows and the source is kept.
    session
        .command("LAYOUT COPY Sheet1 Copy1")
        .expect("LAYOUT COPY duplicates the layout");
    let status = session.snapshot(None, None, 0);
    let names: Vec<&str> = status.layouts.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["Sheet1", "Copy1"],
        "source first, copy appended"
    );

    // The copy is a layout row like any other: a duplicate name is refused.
    let duplicate = session
        .command("LAYOUT COPY Sheet1 Copy1")
        .expect_err("the copied name is taken");
    assert!(duplicate.contains("layout.duplicate_name"), "{duplicate}");

    // `TEMPLATE` (a DWT/DXF template import) is NOT IMPLEMENTED and must not be
    // mapped onto `COPY`: it refuses by name and creates nothing.
    let template = session
        .command("LAYOUT TEMPLATE SomeTemplate")
        .expect_err("LAYOUT TEMPLATE is a named refusal");
    assert!(
        template.contains("layout.template_not_implemented"),
        "{template}"
    );
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.layouts.len(), 2, "the refusal created no layout");
}
#[test]
pub(crate) fn layoutmerge_and_layoutwizard_apply_and_keep_their_name_grammar() {
    let session = session_with_layouts(&[
        (2, "Sheet One", None),
        (3, "Sheet Two", None),
        (4, "Dup", None),
    ]);
    let same = session
        .command("LAYOUTMERGE Dup Dup")
        .expect_err("same layouts are refused");
    assert!(same.contains("layoutmerge.same_layout"), "{same}");
    session
        .command("LAYOUTMERGE Dup Sheet One")
        .expect("LAYOUTMERGE moves and deletes the source row");

    session
        .command("LAYOUTWIZARD SheetThree A4 210 297")
        .expect("LAYOUTWIZARD creates the layout and reports the paper boundary");
    let bad_paper = session
        .command("LAYOUTWIZARD SheetThree A4 0 297")
        .expect_err("a zero paper width is refused before dispatch");
    assert!(bad_paper.contains("finite numbers > 0"), "{bad_paper}");

    session
        .command("LAYOUTWIZARD SheetArranged A5 148 210 arrange two-vertical")
        .expect("the bounded ARRANGE option creates the layout and its cells");
    let unknown_arrangement = session
        .command("LAYOUTWIZARD SheetUnknown A4 210 297 ARRANGE ThreeRight")
        .expect_err("an arrangement outside the bounded set is refused by name");
    assert!(
        unknown_arrangement.contains("layoutwizard.unknown_arrangement"),
        "{unknown_arrangement}"
    );
    let unknown_option = session
        .command("LAYOUTWIZARD SheetOption A4 210 297 FOO bar")
        .expect_err("an unknown wizard key is refused instead of ignored");
    assert!(
        unknown_option.contains("layoutwizard.unknown_option"),
        "{unknown_option}"
    );
    session
        .command("LAYOUTWIZARD SheetDevice A4 210 297 PLOTDEVICE DWG_To_PDF.pc3")
        .expect("the unavailable plot-device step is reported, not silently dropped");
}
#[test]
pub(crate) fn vports_typed_form_and_the_dash_vports_alias_share_one_path() {
    assert_eq!(
        normalize_command("-VPORTS"),
        Some(CommandId::Vports),
        "the dash spelling is an alias, not a second command"
    );
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    let invalid = session
        .command("VPORTS 0 2")
        .expect_err("a zero row count is refused");
    assert!(
        invalid.contains("VPORTS needs <rows> <cols> >= 1"),
        "{invalid}"
    );
    let model = session
        .command("VPORTS 2 3")
        .expect_err("model space cannot host paper viewports");
    assert!(model.contains("vports.paper_space_required"), "{model}");

    switch_to_sheet(&session);
    for text in ["VPORTS 2 3", "-VPORTS 2 3"] {
        session
            .command(text)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
}
#[test]
pub(crate) fn vports_standard_configurations_are_typed_and_unmodelled_forms_refuse_by_name() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    // The standard form parses and dispatches, so model space reports the same
    // explicit paper-space refusal as the grid form.
    let single = session
        .command("VPORTS SINGLE")
        .expect_err("model space cannot host paper viewports");
    assert!(single.contains("vports.paper_space_required"), "{single}");

    switch_to_sheet(&session);
    for text in [
        "VPORTS SINGLE",
        "VPORTS 2 VERTICAL",
        "VPORTS two:horizontal",
        "VPORTS 3 vertical",
        "VPORTS 3 HORIZONTAL",
        "VPORTS 4",
        "VPORTS four:equal",
        "-VPORTS 4 EQUAL",
    ] {
        session
            .command(text)
            .unwrap_or_else(|error| panic!("{text}: {error}"));
    }
    for (text, code) in [
        ("VPORTS 2", "vports.orientation_required"),
        ("VPORTS 3", "vports.orientation_required"),
        (
            "VPORTS 3 LEFT",
            "vports.asymmetric_configuration_not_implemented",
        ),
        (
            "VPORTS FOUR BELOW",
            "vports.asymmetric_configuration_not_implemented",
        ),
        (
            "VPORTS SAVE MyView",
            "vports.named_configuration_not_implemented",
        ),
        (
            "VPORTS RESTORE MyView",
            "vports.named_configuration_not_implemented",
        ),
        (
            "VPORTS DELETE MyView",
            "vports.named_configuration_not_implemented",
        ),
        ("VPORTS JOIN", "vports.named_configuration_not_implemented"),
        (
            "VPORTS MyView",
            "vports.named_configuration_not_implemented",
        ),
    ] {
        let error = session.command(text).expect_err(text);
        assert!(error.contains(code), "{text}: {error}");
    }
}
#[test]
pub(crate) fn vpclip_rect_is_the_only_grammar_and_degenerate_rects_are_named() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    // Outside paper space every accepted clip form reaches the space check;
    // a malformed polygon is refused by the parser before dispatch.
    let malformed = session
        .command("VPCLIP POLY 0 0 100 50")
        .expect_err("two polygon points are not a boundary");
    assert!(malformed.contains("vpclip.invalid_polygon"), "{malformed}");
    let polygon = session
        .command("VPCLIP POLY 0,0 10,0 10,10")
        .expect_err("a polygonal clip in model space needs paper space");
    assert!(polygon.contains("vpclip.paper_space_required"), "{polygon}");
    let object = session
        .command("VPCLIP OBJECT")
        .expect_err("VPCLIP OBJECT in model space needs paper space");
    assert!(object.contains("vpclip.paper_space_required"), "{object}");
    let delete = session
        .command("VPCLIP DELETE")
        .expect_err("VPCLIP DELETE in model space needs paper space");
    assert!(delete.contains("vpclip.paper_space_required"), "{delete}");
    let unknown = session
        .command("VPCLIP BOGUS 0 0 100 50")
        .expect_err("an unknown VPCLIP option is refused by name");
    assert!(unknown.contains("vpclip.unknown_option"), "{unknown}");
    let degenerate = session
        .command("VPCLIP RECT 0 0 0 10")
        .expect_err("a zero-width rectangle is degenerate");
    assert!(
        degenerate.contains("vpclip.degenerate_rect"),
        "{degenerate}"
    );

    switch_to_sheet(&session);
    let valid = session
        .command("VPCLIP RECT 0 0 100 50")
        .expect_err("the fixture layout has no viewport to clip");
    assert!(valid.contains("vpclip.no_viewport"), "{valid}");
    let polygon = session
        .command("VPCLIP POLY 0 0 10 0 10 10")
        .expect_err("the fixture layout has no viewport to clip");
    assert!(polygon.contains("vpclip.no_viewport"), "{polygon}");
    let object = session
        .command("VPCLIP OBJECT")
        .expect_err("the empty fixture has no viewport to clip");
    assert!(
        object.contains("vpclip.object_no_selection") || object.contains("vpclip.no_viewport"),
        "{object}"
    );
    let delete = session
        .command("VPCLIP DELETE")
        .expect_err("VPCLIP DELETE is a named refusal");
    assert!(delete.contains("vpclip.delete_not_implemented"), "{delete}");
}
#[test]
pub(crate) fn vpscale_refuses_zero_non_finite_and_unknown_before_the_write() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    for (text, code) in [
        ("VPSCALE 0", "vpscale.zero_scale"),
        ("VPSCALE 1:0", "vpscale.zero_scale"),
        ("VPSCALE NaN", "vpscale.non_finite_scale"),
        ("VPSCALE -2", "vpscale.invalid_scale"),
    ] {
        let error = session.command(text).expect_err(text);
        assert!(error.contains(code), "{text}: {error}");
    }
    switch_to_sheet(&session);
    let ratio = session
        .command("VPSCALE 2:1")
        .expect_err("the fixture layout has no viewport to scale");
    assert!(ratio.contains("vpscale.no_viewport"), "{ratio}");
    let unknown = session
        .command("VPSCALE NOPE")
        .expect_err("an unknown named scale is refused");
    assert!(unknown.contains("vpscale.unknown_scale"), "{unknown}");
}
#[test]
pub(crate) fn layvpi_is_parsed_and_refused_without_ever_freezing_globally() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    switch_to_sheet(&session);
    let unknown = session
        .command("LAYVPI WALLS")
        .expect_err("this fixture has no such layer");
    assert!(unknown.contains("layvpi.unknown_layer"), "{unknown}");
    let empty = session
        .command("LAYVPI WALLS,")
        .expect_err("an empty comma entry is refused");
    assert!(empty.contains("comma-separated layer names"), "{empty}");
}
#[test]
pub(crate) fn vpmax_and_vpmin_are_payload_free_session_commands() {
    let session = session_with_layouts(&[(2, "Sheet One", None)]);
    let model = session
        .command("VPMAX")
        .expect_err("VPMAX needs a paper layout");
    assert!(model.contains("vpmax.paper_space_required"), "{model}");
    session
        .command("VPMIN")
        .expect("VPMIN with an empty state is a named no-op, not an error");
}
#[test]
pub(crate) fn pagesetup_grammar_parses_paper_and_optional_scale_and_rotation() {
    use crate::session::commands::parse_pagesetup_argument;
    use cad_app::{LayoutPayload, PaperSetup};
    use cad_db::PlotRotation;

    assert_eq!(
        parse_pagesetup_argument("SheetOne A4 210 297").expect("the minimal form parses"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        }
    );
    assert_eq!(
        parse_pagesetup_argument("SheetOne A3 420 297 1:2 90").expect("the full form parses"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A3".into(),
                width: 420.0,
                height: 297.0,
            },
            scale: Some((1.0, 2.0)),
            rotation: PlotRotation::Degrees90,
            plot_type: None,
        },
        "unquoted layout and paper are single tokens, like LAYOUTWIZARD"
    );
    let spaced = parse_pagesetup_argument("Sheet One A3 420 297")
        .expect_err("an unquoted layout name with a space is not addressable here");
    assert!(spaced.contains("finite numbers > 0"), "{spaced}");
    // A **quoted** name may contain spaces: a printed paper name such as
    // `ISO A4 (210.00 x 297.00 MM)` is what a drawing's PLOTSETTINGS really
    // stores, so the write form must be able to carry it back.
    assert_eq!(
        parse_pagesetup_argument("\"Sheet One\" \"ISO A4 (210.00 x 297.00 MM)\" 210 297 1:2 90")
            .expect("quoted names parse"),
        LayoutPayload::PageSetup {
            layout: "Sheet One".into(),
            paper: PaperSetup {
                name: "ISO A4 (210.00 x 297.00 MM)".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: Some((1.0, 2.0)),
            rotation: PlotRotation::Degrees90,
            plot_type: None,
        },
        "a quoted name is one name token, like the drawing's other name arguments"
    );
    for unclosed in [
        "\"Sheet One A3 420 297",
        "SheetOne \"A4 210 297",
        "\"\" A4 210 297",
    ] {
        assert!(
            parse_pagesetup_argument(unclosed).is_err(),
            "an unclosed or empty quoted name is refused: {unclosed}"
        );
    }
    assert_eq!(
        parse_pagesetup_argument("SheetOne A4 210 297 270").expect("rotation without scale"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::Degrees270,
            plot_type: None,
        }
    );
    assert_eq!(
        parse_pagesetup_argument("SheetOne A4 210 297 1:1 180").expect("upside-down turn"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: Some((1.0, 1.0)),
            rotation: PlotRotation::Degrees180,
            plot_type: None,
        }
    );
    // The quarter turns are exact: a value between them is refused by name.
    for invalid in ["SheetOne A4 210 297 180.5", "SheetOne A4 210 297 -180"] {
        let error = parse_pagesetup_argument(invalid).expect_err(invalid);
        assert!(
            error.contains("pagesetup.invalid_rotation"),
            "{invalid}: {error}"
        );
    }

    for (argument, expected) in [
        ("SheetOne A4 0 297", "finite numbers > 0"),
        ("SheetOne A4 210 NaN", "finite numbers > 0"),
        ("SheetOne A4 210 297 1:0", "pagesetup.invalid_scale"),
        ("SheetOne A4 210 297 0:1", "pagesetup.invalid_scale"),
        ("SheetOne A4 210 297 45", "pagesetup.invalid_rotation"),
        ("SheetOne A4 210 297 90 180", "at most one rotation"),
        ("SheetOne A4 210 297 1:2 2:1", "at most one"),
    ] {
        let error = parse_pagesetup_argument(argument).expect_err(argument);
        assert!(error.contains(expected), "{argument}: {error}");
    }
    assert!(parse_pagesetup_argument("SheetOne A4 210").is_err());
}
#[test]
pub(crate) fn pagesetup_area_option_maps_all_tokens_and_refuses_bad_shapes() {
    use crate::session::commands::parse_pagesetup_argument;
    use cad_app::{LayoutPayload, PaperSetup};
    use cad_db::{PlotRotation, PlotType};

    // Every kind is accepted case-insensitively after the existing scale and
    // rotation tail; `display` is the command spelling of LastScreenDisplay.
    for (token, expected) in [
        ("layout", PlotType::Layout),
        ("Layout", PlotType::Layout),
        ("extents", PlotType::Extents),
        ("EXTENTS", PlotType::Extents),
        ("limits", PlotType::Limits),
        ("view", PlotType::View),
        ("Window", PlotType::Window),
        ("display", PlotType::LastScreenDisplay),
        ("DISPLAY", PlotType::LastScreenDisplay),
    ] {
        let argument = format!("SheetOne A4 210 297 1:2 90 AREA {token}");
        match parse_pagesetup_argument(&argument).expect(&argument) {
            LayoutPayload::PageSetup {
                layout,
                paper,
                scale,
                rotation,
                plot_type,
            } => {
                assert_eq!(layout, "SheetOne");
                assert_eq!(paper.name, "A4");
                assert_eq!((paper.width, paper.height), (210.0, 297.0));
                assert_eq!(scale, Some((1.0, 2.0)));
                assert_eq!(rotation, PlotRotation::Degrees90);
                assert_eq!(plot_type, Some(expected), "{argument}");
            }
            other => panic!("expected the record form for {argument}, got {other:?}"),
        }
    }
    // The AREA keyword itself is case-insensitive and may appear without the
    // optional scale/rotation.
    assert_eq!(
        parse_pagesetup_argument("SheetOne A4 210 297 area extents").expect("AREA only"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: Some(PlotType::Extents),
        }
    );
    assert_eq!(
        parse_pagesetup_argument("SheetOne A4 210 297 90 AREA display").expect("rotation + AREA"),
        LayoutPayload::PageSetup {
            layout: "SheetOne".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::Degrees90,
            plot_type: Some(PlotType::LastScreenDisplay),
        }
    );
    // A missing value, an unknown kind, a duplicate and any option after AREA
    // are all the stable `pagesetup.invalid_area` grammar refusal.
    for argument in [
        "SheetOne A4 210 297 AREA",
        "SheetOne A4 210 297 1:2 90 AREA",
        "SheetOne A4 210 297 AREA nope",
        "SheetOne A4 210 297 AREA AREA",
        "SheetOne A4 210 297 AREA extents AREA layout",
        "SheetOne A4 210 297 AREA extents 90",
        "SheetOne A4 210 297 AREA extents 1:2",
    ] {
        let error = parse_pagesetup_argument(argument).expect_err(argument);
        assert!(
            error.contains("pagesetup.invalid_area"),
            "{argument}: {error}"
        );
    }
    // A layout or paper literally named AREA is still addressable in the two
    // positional name slots; the keyword is only recognised in the tail.
    assert_eq!(
        parse_pagesetup_argument("AREA AREA 210 297").expect("positional AREA names"),
        LayoutPayload::PageSetup {
            layout: "AREA".into(),
            paper: PaperSetup {
                name: "AREA".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        }
    );
}
#[test]
pub(crate) fn psetupin_and_mview_grammars_are_exact() {
    use crate::session::commands::{parse_mview_argument, parse_psetupin_argument};
    use cad_app::LayoutPayload;
    use cad_domain::Point3;

    assert_eq!(
        parse_psetupin_argument("Source Target").expect("two tokens parse"),
        LayoutPayload::PageSetupIn {
            source: "Source".into(),
            target: "Target".into(),
        }
    );
    assert_eq!(
        parse_psetupin_argument("LIST /tmp/source.ymodel").expect("listing parses"),
        LayoutPayload::PageSetupImportList {
            source: "/tmp/source.ymodel".into(),
        }
    );
    assert_eq!(
        parse_psetupin_argument("LIST \"/tmp/my source.ymodel\"").expect("quoted path parses"),
        LayoutPayload::PageSetupImportList {
            source: "/tmp/my source.ymodel".into(),
        }
    );
    assert_eq!(
        parse_psetupin_argument("FROM /tmp/source.ymodel PlotA3 \"Plot A4\"")
            .expect("named import parses"),
        LayoutPayload::PageSetupImport {
            source: "/tmp/source.ymodel".into(),
            names: vec!["PlotA3".into(), "Plot A4".into()],
            redefine: false,
        }
    );
    assert_eq!(
        parse_psetupin_argument("FROM /tmp/source.ymodel * REDEFINE")
            .expect("wildcard redefine parses"),
        LayoutPayload::PageSetupImport {
            source: "/tmp/source.ymodel".into(),
            names: vec!["*".into()],
            redefine: true,
        }
    );
    // A quoted `"REDEFINE"` is a setup name, never the flag.
    assert_eq!(
        parse_psetupin_argument("FROM /tmp/source.ymodel \"REDEFINE\"")
            .expect("quoted keyword name parses"),
        LayoutPayload::PageSetupImport {
            source: "/tmp/source.ymodel".into(),
            names: vec!["REDEFINE".into()],
            redefine: false,
        }
    );
    for argument in [
        "LIST",
        "LIST one two",
        "FROM /tmp/source.ymodel",
        "FROM /tmp/source.ymodel REDEFINE",
        "FROM \"/tmp/unclosed.ymodel name",
    ] {
        assert!(
            parse_psetupin_argument(argument).is_err(),
            "{argument} is not a complete PSETUPIN form"
        );
    }
    for argument in ["Source", "Source Target Extra", ""] {
        assert!(
            parse_psetupin_argument(argument).is_err(),
            "{argument} is not exactly two names"
        );
    }

    let (min, max) = parse_mview_argument("10 20 60.5 80").expect("four signed decimals parse");
    assert_eq!(
        min,
        Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        }
    );
    assert_eq!(
        max,
        Point3 {
            x: 60.5,
            y: 80.0,
            z: 0.0,
        }
    );
    for argument in ["10 20 60", "10 20 10 80", "10 20 60 20", "10 20 NaN 80"] {
        let error = parse_mview_argument(argument).expect_err(argument);
        assert!(error.contains("mview.invalid_rect"), "{argument}: {error}");
    }

    use crate::session::commands::{parse_mview_command, MViewCommandArgument};
    let layout = |payload| MViewCommandArgument::Layout(payload);
    assert_eq!(
        parse_mview_command("10 20 60.5 80").expect("rectangle parses"),
        MViewCommandArgument::Points(vec![min, max])
    );
    assert_eq!(
        parse_mview_command("POLY 0,0 10,0 10,10").expect("polygon parses"),
        MViewCommandArgument::Points(vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 10.0,
                y: 10.0,
                z: 0.0
            },
        ])
    );
    assert_eq!(
        parse_mview_command("LOCK").expect("LOCK parses"),
        layout(LayoutPayload::ViewportState {
            locked: Some(true),
            hide_plot: None,
            off: None,
            viewport: None,
        })
    );
    assert_eq!(
        parse_mview_command("UNLOCK 2").expect("UNLOCK with index parses"),
        layout(LayoutPayload::ViewportState {
            locked: Some(false),
            hide_plot: None,
            off: None,
            viewport: Some(2),
        })
    );
    assert_eq!(
        parse_mview_command("HIDEPLOT ON 1").expect("HIDEPLOT ON parses"),
        layout(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: Some(true),
            off: None,
            viewport: Some(1),
        })
    );
    assert_eq!(
        parse_mview_command("HIDEPLOT OFF").expect("HIDEPLOT OFF parses"),
        layout(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: Some(false),
            off: None,
            viewport: None,
        })
    );
    assert_eq!(
        parse_mview_command("ON").expect("MVIEW ON parses"),
        layout(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: None,
            off: Some(false),
            viewport: None,
        })
    );
    assert_eq!(
        parse_mview_command("OFF 2").expect("MVIEW OFF with index parses"),
        layout(LayoutPayload::ViewportState {
            locked: None,
            hide_plot: None,
            off: Some(true),
            viewport: Some(2),
        })
    );
    for (argument, code) in [
        ("SHADEPLOT", "mview.shadeplot_not_implemented"),
        ("FIT", "mview.fit_not_implemented"),
        ("RESTORE", "mview.restore_not_implemented"),
        ("LAYER", "mview.layer_not_implemented"),
        ("OBJECT", "mview.object_not_implemented"),
        ("LOCK x", "mview.invalid_index"),
        ("ON x", "mview.invalid_index"),
        ("OFF 1 2", "mview.invalid_argument"),
        ("HIDEPLOT MAYBE", "mview.invalid_argument"),
        ("POLY 0 0 10", "mview.invalid_polygon"),
    ] {
        let error = parse_mview_command(argument).expect_err(argument);
        assert!(error.contains(code), "{argument}: {error}");
    }
}
