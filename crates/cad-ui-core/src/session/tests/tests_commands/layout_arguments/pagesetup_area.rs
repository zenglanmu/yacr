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
