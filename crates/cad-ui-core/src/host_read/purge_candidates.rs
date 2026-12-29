
#[test]
fn the_purge_candidates_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::purge::{
        PurgeCandidateKind, PurgeCandidateRow, PurgeCandidatesResponse, PURGE_CANDIDATES_KIND,
        PURGE_CANDIDATES_UNSUPPORTED,
    };
    let request = HostReadRequest::PurgeCandidates;
    assert_eq!(request.kind(), PURGE_CANDIDATES_KIND);
    assert_eq!(PURGE_CANDIDATES_KIND, "purgeCandidates");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": PURGE_CANDIDATES_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::PurgeCandidates(PurgeCandidatesResponse {
        revision: 12,
        candidates: vec![
            PurgeCandidateRow {
                kind: PurgeCandidateKind::Block,
                name: "UNUSED".into(),
                purgeable: true,
                reason: None,
            },
            PurgeCandidateRow {
                kind: PurgeCandidateKind::Style,
                name: "Standard".into(),
                purgeable: false,
                reason: Some("style.standard_undeletable".into()),
            },
        ],
    });
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], PURGE_CANDIDATES_KIND);
    assert_eq!(value["revision"], 12);
    assert_eq!(value["candidates"][0]["kind"], "block");
    assert_eq!(value["candidates"][0]["purgeable"], true);
    assert!(value["candidates"][0].get("reason").is_none());
    assert_eq!(
        value["candidates"][1]["reason"],
        "style.standard_undeletable"
    );
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    for (kind, wire) in [
        (PurgeCandidateKind::Group, "group"),
        (PurgeCandidateKind::DimStyle, "dimstyle"),
        (PurgeCandidateKind::MLeaderStyle, "mleaderstyle"),
        (PurgeCandidateKind::Material, "material"),
    ] {
        let row = PurgeCandidateRow {
            kind,
            name: "ROW".into(),
            purgeable: true,
            reason: None,
        };
        assert_eq!(serde_json::to_value(row).unwrap()["kind"], wire);
    }

    let error = HostReadSeam::default()
        .read(&HostReadRequest::PurgeCandidates)
        .expect_err("no seam installed");
    assert_eq!(error, PURGE_CANDIDATES_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: purgeCandidates");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, PARAM_LIST_UNSUPPORTED);
}

#[test]
fn the_plot_style_table_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::plot_style::{
        PlotStyleEntryRow, PlotStyleTableResponse, PLOT_STYLE_TABLE_KIND,
        PLOT_STYLE_TABLE_UNSUPPORTED,
    };
    let request = HostReadRequest::PlotStyleTable {
        path: "/tmp/monochrome.ctb".into(),
    };
    assert_eq!(request.kind(), PLOT_STYLE_TABLE_KIND);
    assert_eq!(PLOT_STYLE_TABLE_KIND, "plotStyleTable");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(
        value,
        serde_json::json!({ "kind": PLOT_STYLE_TABLE_KIND, "path": "/tmp/monochrome.ctb" })
    );
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"plotStyleTable"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");

    let response = PlotStyleTableResponse {
        read_only: true,
        applied: false,
        path: "/tmp/monochrome.ctb".into(),
        name: "monochrome.ctb".into(),
        is_stb: false,
        description: "Mono".into(),
        scale_factor: 1.0,
        apply_factor: false,
        custom_lineweight_display_units: 0,
        lineweights: vec![0.0, 0.25],
        entries: vec![PlotStyleEntryRow {
            aci: Some(7),
            name: "Color_7".into(),
            localized_name: "Color_7".into(),
            description: String::new(),
            color: Some([0, 0, 0]),
            resolved_color: Some([0, 0, 0]),
            lineweight: 0,
            lineweight_mm: None,
            screening: 100,
            screening_factor: 1.0,
            color_policy: 1,
            grayscale: false,
            physical_pen_number: 0,
            virtual_pen_number: 0,
            linepattern_size: 0.5,
            linetype: 31,
            adaptive_linetype: true,
            fill_style: 73,
            end_style: 4,
            join_style: 5,
        }],
        load_warnings: Vec::new(),
    };
    let answer = HostReadAnswer::PlotStyleTable(response);
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], PLOT_STYLE_TABLE_KIND);
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["applied"], false);
    assert_eq!(value["entries"][0]["aci"], 7);
    assert_eq!(value["entries"][0]["lineweightMm"], serde_json::Value::Null);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&request)
        .expect_err("no seam installed");
    assert_eq!(error, PLOT_STYLE_TABLE_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: plotStyleTable");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, "unsupported-runtime: purgeCandidates");
}

#[test]
fn the_design_center_folder_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::design_center::{
        DesignCenterEntryRow, DesignCenterFolderResponse, DESIGN_CENTER_FOLDER_KIND,
        DESIGN_CENTER_FOLDER_UNSUPPORTED,
    };
    let request = HostReadRequest::DesignCenterFolder {
        path: "/work/drawings".into(),
    };
    assert_eq!(request.kind(), DESIGN_CENTER_FOLDER_KIND);
    assert_eq!(DESIGN_CENTER_FOLDER_KIND, "designCenterFolder");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(
        value,
        serde_json::json!({ "kind": DESIGN_CENTER_FOLDER_KIND, "path": "/work/drawings" })
    );
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"designCenterFolder"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");

    let response = DesignCenterFolderResponse {
        read_only: true,
        path: "/work/drawings".into(),
        parent: Some("/work".into()),
        entries: vec![
            DesignCenterEntryRow {
                name: "blocks".into(),
                is_directory: true,
                size: None,
            },
            DesignCenterEntryRow {
                name: "plan.dwg".into(),
                is_directory: false,
                size: Some(2048),
            },
        ],
        truncated: true,
    };
    let answer = HostReadAnswer::DesignCenterFolder(response);
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], DESIGN_CENTER_FOLDER_KIND);
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["path"], "/work/drawings");
    assert_eq!(value["parent"], "/work");
    assert_eq!(value["truncated"], true);
    assert_eq!(value["entries"][0]["name"], "blocks");
    assert_eq!(value["entries"][0]["isDirectory"], true);
    assert_eq!(value["entries"][0]["size"], serde_json::Value::Null);
    assert_eq!(value["entries"][1]["isDirectory"], false);
    assert_eq!(value["entries"][1]["size"], 2048);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&request)
        .expect_err("no seam installed");
    assert_eq!(error, DESIGN_CENTER_FOLDER_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: designCenterFolder");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, "unsupported-runtime: plotStyleTable");

    // The unknown-kind refusal names the new kind in its accepted list.
    let unknown = serde_json::from_str::<HostReadRequest>(r#"{"kind":"designCenterIndex"}"#)
        .expect_err("an unknown kind is refused by name");
    assert!(unknown
        .to_string()
        .starts_with(crate::host_read::HOST_READ_UNKNOWN_KIND));
    assert!(unknown.to_string().contains("designCenterFolder"));
}

#[test]
fn the_design_center_content_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::design_center::{
        DesignCenterBlockRow, DesignCenterContentCounts, DesignCenterContentResponse,
        DESIGN_CENTER_CONTENT_KIND, DESIGN_CENTER_CONTENT_UNSUPPORTED,
    };
    let request = HostReadRequest::DesignCenterContent {
        path: "/work/drawings/plan.dwg".into(),
    };
    assert_eq!(request.kind(), DESIGN_CENTER_CONTENT_KIND);
    assert_eq!(DESIGN_CENTER_CONTENT_KIND, "designCenterContent");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(
        value,
        serde_json::json!({ "kind": DESIGN_CENTER_CONTENT_KIND, "path": "/work/drawings/plan.dwg" })
    );
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"designCenterContent"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");

    let response = DesignCenterContentResponse {
        read_only: true,
        path: "/work/drawings/plan.dwg".into(),
        format: "dwg".into(),
        blocks: vec![DesignCenterBlockRow {
            name: "TITLE".into(),
            member_count: 2,
        }],
        layers: Vec::new(),
        linetypes: Vec::new(),
        text_styles: Vec::new(),
        dim_styles: Vec::new(),
        counts: DesignCenterContentCounts {
            blocks: 1,
            layers: 0,
            linetypes: 0,
            text_styles: 0,
            dim_styles: 0,
        },
        truncated: true,
    };
    let answer = HostReadAnswer::DesignCenterContent(response);
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], DESIGN_CENTER_CONTENT_KIND);
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["path"], "/work/drawings/plan.dwg");
    assert_eq!(value["format"], "dwg");
    assert_eq!(value["blocks"][0]["name"], "TITLE");
    assert_eq!(value["blocks"][0]["memberCount"], 2);
    assert_eq!(value["counts"]["blocks"], 1);
    assert_eq!(value["truncated"], true);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&request)
        .expect_err("no seam installed");
    assert_eq!(error, DESIGN_CENTER_CONTENT_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: designCenterContent");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, "unsupported-runtime: designCenterFolder");

    // The unknown-kind refusal names the new kind in its accepted list.
    let unknown = serde_json::from_str::<HostReadRequest>(r#"{"kind":"designCenterIndex"}"#)
        .expect_err("an unknown kind is refused by name");
    assert!(unknown
        .to_string()
        .starts_with(crate::host_read::HOST_READ_UNKNOWN_KIND));
    assert!(unknown.to_string().contains("designCenterContent"));
}

#[test]
fn the_sheet_set_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::sheet_set::{
        SheetSetNodeRow, SheetSetProjectRow, SheetSetReferenceRow, SheetSetResponse,
        SheetSetSheetRow, SHEET_SET_KIND, SHEET_SET_UNSUPPORTED,
    };
    let request = HostReadRequest::SheetSet {
        path: "/tmp/project.dst".into(),
    };
    assert_eq!(request.kind(), SHEET_SET_KIND);
    assert_eq!(SHEET_SET_KIND, "sheetSet");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(
        value,
        serde_json::json!({ "kind": SHEET_SET_KIND, "path": "/tmp/project.dst" })
    );
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
    let missing = serde_json::from_str::<HostReadRequest>(r#"{"kind":"sheetSet"}"#)
        .expect_err("a missing path is refused");
    assert!(missing.to_string().contains("path"), "{missing}");

    let response = SheetSetResponse {
        read_only: true,
        path: "/tmp/project.dst".into(),
        file_name: "project.dst".into(),
        name: Some("Fixture Set".into()),
        description: None,
        file_revision: Some(4),
        project: SheetSetProjectRow {
            name: Some("Tower".into()),
            number: None,
            phase: None,
            milestone: None,
        },
        custom_properties: Vec::new(),
        publish_options: Vec::new(),
        view_categories: Vec::new(),
        nodes: vec![SheetSetNodeRow::Sheet(SheetSetSheetRow {
            id: Some("gS1".into()),
            number: Some("A-101".into()),
            title: Some("Plan".into()),
            description: None,
            revision_number: None,
            revision_date: None,
            issue_purpose: None,
            category: None,
            number_and_title: Some("A-101 - Plan".into()),
            layout: Some(SheetSetReferenceRow {
                file_name: Some("C:\\work\\plan.dwg".into()),
                relative_file_name: Some(".\\plan.dwg".into()),
                name: Some("Layout1".into()),
                handle: Some("6F".into()),
            }),
            custom_properties: Vec::new(),
            sheet_views: Vec::new(),
        })],
        warnings: Vec::new(),
    };
    let answer = HostReadAnswer::SheetSet(response);
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], SHEET_SET_KIND);
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["fileRevision"], 4);
    assert_eq!(value["project"]["number"], serde_json::Value::Null);
    assert_eq!(value["nodes"][0]["kind"], "sheet");
    assert_eq!(
        value["nodes"][0]["layout"]["fileName"],
        "C:\\work\\plan.dwg"
    );
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&request)
        .expect_err("no seam installed");
    assert_eq!(error, SHEET_SET_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: sheetSet");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, "unsupported-runtime: plotStyleTable");

    let unknown = serde_json::from_str::<HostReadRequest>(r#"{"kind":"sheetSetIndex"}"#)
        .expect_err("an unknown kind is refused by name");
    assert!(unknown
        .to_string()
        .starts_with(crate::host_read::HOST_READ_UNKNOWN_KIND));
    assert!(unknown.to_string().contains("sheetSet"));
}

#[test]
fn the_xref_attach_info_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::xref_attach_info::{
        XrefAttachInfoResponse, XREF_ATTACH_INFO_KIND, XREF_ATTACH_INFO_UNSUPPORTED,
    };
    let request = HostReadRequest::XrefAttachInfo {
        path: "refs/site.dxf".into(),
        path_type: "relative".into(),
    };
    assert_eq!(request.kind(), XREF_ATTACH_INFO_KIND);
    assert_eq!(XREF_ATTACH_INFO_KIND, "xrefAttachInfo");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "xrefAttachInfo",
            "path": "refs/site.dxf",
            "pathType": "relative",
        })
    );
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let missing_path = serde_json::from_str::<HostReadRequest>(
        r#"{"kind":"xrefAttachInfo","pathType":"relative"}"#,
    )
    .expect_err("a missing path is refused");
    assert!(missing_path.to_string().contains("path"), "{missing_path}");
    let missing_type = serde_json::from_str::<HostReadRequest>(
        r#"{"kind":"xrefAttachInfo","path":"refs/site.dxf"}"#,
    )
    .expect_err("a missing pathType is refused");
    assert!(
        missing_type.to_string().contains("pathType"),
        "{missing_type}"
    );

    let response = XrefAttachInfoResponse {
        read_only: true,
        path: "refs/site.dxf".into(),
        path_type: "relative".into(),
        resolved_path: Some("/drawings/refs/site.dxf".into()),
        found_in: Some("/drawings/refs".into()),
        saved_path: Some("refs/site.dxf".into()),
        format: Some("dxf".into()),
        source_unit: "mm".into(),
        host_unit: "in".into(),
        factor: Some(1.0 / 25.4),
        factor_known: true,
        preview: Some(crate::xref_attach_info::XrefAttachPreview {
            entity_count: 1,
            segment_count: 1,
            truncated: false,
            bounds: [0.0, 0.0, 1.0, 0.0],
            paths: vec![crate::xref_attach_info::XrefAttachPreviewPath {
                closed: false,
                points: vec![[0.0, 0.5], [1.0, 0.5]],
            }],
        }),
    };
    let answer = HostReadAnswer::XrefAttachInfo(response);
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], XREF_ATTACH_INFO_KIND);
    assert_eq!(value["readOnly"], true);
    assert_eq!(value["pathType"], "relative");
    assert_eq!(value["resolvedPath"], "/drawings/refs/site.dxf");
    assert_eq!(value["foundIn"], "/drawings/refs");
    assert_eq!(value["savedPath"], "refs/site.dxf");
    assert_eq!(value["sourceUnit"], "mm");
    assert_eq!(value["hostUnit"], "in");
    assert_eq!(value["factorKnown"], true);
    assert_eq!(value["preview"]["entityCount"], 1);
    assert_eq!(value["preview"]["segmentCount"], 1);
    assert_eq!(value["preview"]["truncated"], false);
    assert_eq!(
        value["preview"]["bounds"],
        serde_json::json!([0.0, 0.0, 1.0, 0.0])
    );
    assert_eq!(value["preview"]["paths"][0]["closed"], false);
    assert_eq!(
        value["preview"]["paths"][0]["points"][1],
        serde_json::json!([1.0, 0.5])
    );
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    // Additive field: an older answer with no `preview` still decodes as null.
    let mut legacy = serde_json::to_value(&answer).expect("serialize");
    legacy
        .as_object_mut()
        .expect("object")
        .remove("preview")
        .expect("preview was present");
    let decoded: HostReadAnswer = serde_json::from_value(legacy).expect("legacy decode");
    match decoded {
        HostReadAnswer::XrefAttachInfo(response) => assert_eq!(response.preview, None),
        other => panic!("expected XrefAttachInfo, got {other:?}"),
    }

    let error = HostReadSeam::default()
        .read(&request)
        .expect_err("no seam installed");
    assert_eq!(error, XREF_ATTACH_INFO_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: xrefAttachInfo");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, "unsupported-runtime: designCenterContent");

    let unknown = serde_json::from_str::<HostReadRequest>(r#"{"kind":"xrefAttachInfoIndex"}"#)
        .expect_err("an unknown kind is refused by name");
    assert!(unknown
        .to_string()
        .starts_with(crate::host_read::HOST_READ_UNKNOWN_KIND));
    assert!(unknown.to_string().contains("xrefAttachInfo"));
}
