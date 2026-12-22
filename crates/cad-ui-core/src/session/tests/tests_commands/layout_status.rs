//! The wire projection of paper-layout tabs and the active drawing space.
//!
//! The tabs are derived from the authoritative drawing (the same descriptors
//! `cad_app::render_scene` renders), the synthetic `LayoutId(0)` "Model"
//! descriptor is filtered because model space is its own tab, and an unsupported
//! layout carries the descriptor's stable technical reason verbatim.

use super::super::super::*;
use super::super::test_support::*;
use cad_domain::{LayerId, LayoutId};

#[test]
fn layout_tabs_and_active_space_are_projected_from_the_authoritative_drawing() {
    let session = session_with_layouts(&[
        // The synthetic model layout must never become a paper tab.
        (0, "Model", None),
        (2, "Sheet One", None),
        (3, "Broken", Some("importer dropped height")),
    ]);
    session
        .command("SPACE #2")
        .expect("switch to the real paper layout");
    let status = session.snapshot(None, None, 0);

    assert_eq!(
        status.layouts.len(),
        2,
        "the synthetic model descriptor is filtered, paper order preserved"
    );
    assert_eq!(status.layouts[0].id, 2);
    assert_eq!(status.layouts[0].name, "Sheet One");
    assert!(status.layouts[0].supported);
    assert_eq!(status.layouts[0].reason, None);
    assert_eq!(status.layouts[0].viewport_count, 0);

    assert_eq!(status.layouts[1].id, 3);
    assert_eq!(status.layouts[1].name, "Broken");
    assert!(!status.layouts[1].supported);
    assert_eq!(status.layouts[1].viewport_count, 1);

    // The reason is exactly the descriptor's stable technical string, including
    // its code prefix — never a localized guess.
    let expected_reason = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the fixture drawing");
        cad_app::render_scene::layout_descriptors(drawing.as_ref())
            .into_iter()
            .find(|descriptor| descriptor.id.0 == 3)
            .expect("the broken layout descriptor")
            .reason
    };
    assert_eq!(
        status.layouts[1].reason.as_deref(),
        Some(expected_reason.as_str())
    );
    assert!(
        expected_reason.starts_with("viewport."),
        "the reason keeps its stable code prefix: {expected_reason:?}"
    );

    assert_eq!(status.active_space, CadActiveSpace::Paper { id: 2 });

    // Exact wire shape: additive camelCase keys, and the tagged active space.
    let value = serde_json::to_value(&status).expect("the status serializes");
    let object = value.as_object().expect("a JSON object");
    assert!(object.contains_key("layouts"), "wire key `layouts`");
    assert!(object.contains_key("activeSpace"), "wire key `activeSpace`");
    let layouts = value["layouts"].as_array().expect("an array");
    assert_eq!(layouts.len(), 2);
    assert_eq!(layouts[0]["id"], serde_json::json!(2));
    assert_eq!(layouts[0]["name"], "Sheet One");
    assert_eq!(layouts[0]["supported"], serde_json::json!(true));
    assert_eq!(layouts[0]["reason"], serde_json::Value::Null);
    assert_eq!(layouts[0]["viewportCount"], serde_json::json!(0));
    assert_eq!(
        layouts[1]["reason"].as_str(),
        Some(expected_reason.as_str()),
        "the technical reason passes through unchanged"
    );
    assert_eq!(
        value["activeSpace"],
        serde_json::json!({"kind": "paper", "id": 2})
    );
}

#[test]
fn no_document_reports_no_layout_tabs_and_model_space() {
    let status = unsupported_status(None);
    assert!(status.layouts.is_empty(), "no drawing means no paper tabs");
    assert_eq!(status.active_space, CadActiveSpace::Model);
    assert!(status.viewport.is_none());
    assert!(status.max_active_viewports.is_none());
    let value = serde_json::to_value(&status).expect("the status serializes");
    assert!(value.get("viewport").is_none(), "absent key is omitted");
    assert!(
        value.get("maxActiveViewports").is_none(),
        "absent key is omitted"
    );
    assert_eq!(value["layouts"], serde_json::json!([]));
    assert_eq!(value["activeSpace"], serde_json::json!({"kind": "model"}));
}

#[test]
fn the_synthetic_model_layout_is_not_selectable_as_a_paper_name() {
    // `MODEL` is handled by the grammar, and the synthetic layout is filtered
    // from the tab list, so its display name never resolves as a paper tab.
    let session = session_with_layouts(&[(0, "Model", None), (2, "Sheet One", None)]);
    session
        .command("SPACE model")
        .expect("MODEL switches to model space");
    assert_eq!(
        session.snapshot(None, None, 0).active_space,
        CadActiveSpace::Model
    );
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .layouts
            .iter()
            .map(|tab| tab.id)
            .collect::<Vec<_>>(),
        vec![2]
    );
}

#[test]
fn layout_paper_status_projects_pagesetup_defaults_and_authored_writes() {
    let session = session_with_layouts(&[(0, "Model", None), (4, "Sheet1", None)]);
    let before = session.snapshot(None, None, 0);
    let paper = before.layouts[0]
        .paper
        .as_ref()
        .expect("default page setup is reported");
    assert_eq!(paper.name, "ISO_A4_(210.00_x_297.00_MM)");
    assert_eq!(paper.width, 210.0);
    assert_eq!(paper.height, 297.0);
    assert_eq!(paper.scale_numerator, 1.0);
    assert_eq!(paper.scale_denominator, 1.0);
    assert_eq!(paper.rotation, 0);
    assert_eq!(paper.provenance, "default");
    assert_eq!(paper.plot_device, None);
    assert_eq!(paper.plot_style, None);
    assert_eq!(paper.plot_type.as_deref(), Some("layout"));
    assert_eq!(
        paper.margins,
        Some(CadPlotMargins {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0
        }),
        "the fallback page reflects its documented layout/zero-margin row"
    );

    session
        .command("PAGESETUP Sheet1 A3 420 297 1:2 90 AREA extents")
        .expect("PAGESETUP writes the authored page setup");
    let after = session.snapshot(None, None, 0);
    let paper = after.layouts[0]
        .paper
        .as_ref()
        .expect("authored page setup is reported");
    assert_eq!(paper.name, "A3");
    assert_eq!(paper.width, 420.0);
    assert_eq!(paper.height, 297.0);
    assert_eq!(paper.scale_numerator, 1.0);
    assert_eq!(paper.scale_denominator, 2.0);
    assert_eq!(paper.rotation, 90);
    assert_eq!(paper.provenance, "authored");
    assert_eq!(paper.plot_type.as_deref(), Some("extents"));
    assert_eq!(
        paper.margins,
        Some(CadPlotMargins {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0
        })
    );
    let value = serde_json::to_value(&after).unwrap();
    assert_eq!(value["layouts"][0]["paper"]["name"], "A3");
    assert_eq!(value["layouts"][0]["paper"]["rotation"], 90);
    assert_eq!(value["layouts"][0]["paper"]["plotType"], "extents");
    assert_eq!(
        value["layouts"][0]["paper"]["margins"],
        serde_json::json!({"left": 0.0, "top": 0.0, "right": 0.0, "bottom": 0.0})
    );
    // No stored device/style: the additive keys are omitted, not written null.
    assert!(value["layouts"][0]["paper"].get("plotDevice").is_none());
    assert!(value["layouts"][0]["paper"].get("plotStyle").is_none());

    // A stored record with real read-only names projects them verbatim.
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .set_plot_settings(cad_db::PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A4".into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: cad_db::PlotMargins {
                left: 4.0,
                bottom: 6.0,
                right: 8.0,
                top: 10.0,
            },
            rotation: cad_db::PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: cad_db::PlotType::Limits,
            paper_units: cad_db::PlotPaperUnits::Millimeters,
            device_name: Some("DWG To PDF.pc3".into()),
            plot_style_sheet: Some("monochrome.ctb".into()),
            page_setup_name: None,
            provenance: cad_db::PlotProvenance::Imported,
        })
        .unwrap();
    let drawing = builder.finish().unwrap();
    let session = session_with_layouts(&[(0, "Model", None), (1, "Sheet1", None)]);
    {
        let mut controller = session.core.controller.borrow_mut();
        let document_id = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the session's document")
            .drawing = std::sync::Arc::new(drawing);
    }
    let status = session.snapshot(None, None, 0);
    let paper = status.layouts[0]
        .paper
        .as_ref()
        .expect("stored page setup is reported");
    assert_eq!(paper.plot_device.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(paper.plot_style.as_deref(), Some("monochrome.ctb"));
    assert_eq!(paper.plot_type.as_deref(), Some("limits"));
    assert_eq!(
        paper.margins,
        Some(CadPlotMargins {
            left: 4.0,
            top: 10.0,
            right: 8.0,
            bottom: 6.0
        })
    );
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["layouts"][0]["paper"]["plotDevice"], "DWG To PDF.pc3");
    assert_eq!(value["layouts"][0]["paper"]["plotStyle"], "monochrome.ctb");
    assert_eq!(value["layouts"][0]["paper"]["plotType"], "limits");
    assert_eq!(
        value["layouts"][0]["paper"]["margins"],
        serde_json::json!({"left": 4.0, "top": 10.0, "right": 8.0, "bottom": 6.0})
    );
}

#[test]
fn status_projects_the_current_viewport_off_and_max_active_viewports() {
    let session = session_with_layouts(&[(0, "Model", None), (5, "Sheet5", None)]);
    let model = session.snapshot(None, None, 0);
    assert_eq!(model.max_active_viewports, Some(64));
    assert!(
        model.viewport.is_none(),
        "model space has no layout viewport to report"
    );

    session
        .command("SPACE #5")
        .expect("switch to the paper layout");
    session
        .command("MVIEW 0 0 10 10")
        .expect("create one viewport");
    let on = session.snapshot(None, None, 0);
    assert_eq!(on.viewport, Some(CadStatusViewport { off: false }));

    session.command("MVIEW OFF").expect("MVIEW OFF stores off");
    let off = session.snapshot(None, None, 0);
    assert_eq!(off.viewport, Some(CadStatusViewport { off: true }));
    let value = serde_json::to_value(&off).unwrap();
    assert_eq!(value["viewport"], serde_json::json!({"off": true}));
    assert_eq!(value["maxActiveViewports"], serde_json::json!(64));

    session
        .command("SETVAR MAXACTVP 2")
        .expect("SETVAR writes the drawing header");
    let after = session.snapshot(None, None, 0);
    assert_eq!(after.max_active_viewports, Some(2));
    assert_eq!(
        serde_json::to_value(&after).unwrap()["maxActiveViewports"],
        serde_json::json!(2)
    );
}
