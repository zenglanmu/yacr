//! The MLEADERSTYLE status projection: the table row, the session current
//! flag and the 22 extended minor-70 fields (moved out of `classic_status.rs`
//! for the code-file size gate; no assertion was changed).

use super::super::super::*;
use super::super::test_support::*;

#[test]
fn mleader_styles_project_the_table_and_the_session_current_flag() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let standard = cad_db::MLeaderStyle::standard_metric(cad_domain::MLeaderStyleId(0));
    let mut callout = standard.clone();
    callout.id = cad_domain::MLeaderStyleId(1);
    callout.name = "Callout".into();
    callout.path_type = cad_domain::MLeaderPathType::Spline;
    callout.content_type = 2;
    callout.text_height = 3.5;
    callout.arrowhead_size = 2.0;
    callout.landing_gap = 0.5;
    callout.dogleg_length = 1.25;
    callout.text_style_name = "Standard".into();
    callout.left_attachment = 4;
    callout.text_angle_type = cad_domain::MLeaderTextAngle::Optimized;
    callout.leader_color = cad_domain::MLeaderColor {
        index: Some(3),
        true_color: None,
    };
    callout.leader_linetype = "DASHED".into();
    callout.leader_lineweight = "0.50".into();
    callout.arrowhead_block = "ARROW".into();
    callout.break_size = 0.25;
    callout.max_leader_points = 4;
    callout.first_segment_angle = 15.0;
    callout.second_segment_angle = 30.0;
    callout.enable_landing = false;
    callout.annotative = true;
    callout.scale_factor = 2.0;
    callout.default_text = "NOTE".into();
    callout.text_color = cad_domain::MLeaderColor {
        index: Some(1),
        true_color: None,
    };
    callout.text_always_left = true;
    callout.text_frame = true;
    callout.right_attachment = 2;
    callout.top_attachment = 9;
    callout.bottom_attachment = 10;
    callout.block_name = "PART".into();
    callout.block_connection = 1;
    callout.block_color = cad_domain::MLeaderColor {
        index: Some(256),
        true_color: None,
    };
    callout.block_scale = 0.5;
    builder.insert_mleader_style(standard).unwrap();
    builder.insert_mleader_style(callout).unwrap();
    let drawing = builder.finish().expect("mleader-style fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = std::sync::Arc::new(drawing);
        controller.session.current_mleader_style = "Callout".into();
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.mleader_styles.len(),
        2,
        "one row per MLEADERSTYLE entry"
    );
    assert_eq!(status.mleader_styles[0].name, "Standard");
    assert!(!status.mleader_styles[0].current);
    assert_eq!(status.mleader_styles[1].name, "Callout");
    assert!(status.mleader_styles[1].current);
    assert_eq!(status.mleader_styles[1].path_type, "SPLINE");
    assert_eq!(status.mleader_styles[1].content_type, 2);
    assert_eq!(status.mleader_styles[1].text_height, 3.5);
    assert_eq!(status.mleader_styles[1].left_attachment, 4);
    assert_eq!(status.mleader_styles[1].text_angle_type, "OPTIMIZED");
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["mleaderStyles"][1]["pathType"], "SPLINE");
    assert_eq!(value["mleaderStyles"][1]["textAngleType"], "OPTIMIZED");
    assert_eq!(value["mleaderStyles"][1]["current"], true);
    assert_eq!(status.mleader_styles[1].leader_color, "3");
    assert_eq!(status.mleader_styles[1].leader_linetype, "DASHED");
    assert_eq!(status.mleader_styles[1].leader_lineweight, "0.50");
    assert_eq!(status.mleader_styles[1].arrowhead_block, "ARROW");
    assert_eq!(status.mleader_styles[1].break_size, 0.25);
    assert_eq!(status.mleader_styles[1].max_leader_points, 4);
    assert_eq!(status.mleader_styles[1].first_segment_angle, 15.0);
    assert_eq!(status.mleader_styles[1].second_segment_angle, 30.0);
    assert!(!status.mleader_styles[1].auto_landing);
    assert!(status.mleader_styles[1].annotative);
    assert_eq!(status.mleader_styles[1].scale_factor, 2.0);
    assert_eq!(status.mleader_styles[1].default_text, "NOTE");
    assert_eq!(status.mleader_styles[1].text_color, "1");
    assert!(status.mleader_styles[1].always_left_justify);
    assert!(status.mleader_styles[1].frame_text);
    assert_eq!(status.mleader_styles[1].right_attachment, 2);
    assert_eq!(status.mleader_styles[1].top_attachment, 9);
    assert_eq!(status.mleader_styles[1].bottom_attachment, 10);
    assert_eq!(status.mleader_styles[1].block_name, "PART");
    assert_eq!(status.mleader_styles[1].block_connection, 1);
    assert_eq!(status.mleader_styles[1].block_color, "ByLayer");
    assert_eq!(status.mleader_styles[1].block_scale, 0.5);
    assert_eq!(value["mleaderStyles"][1]["leaderColor"], "3");
    assert_eq!(value["mleaderStyles"][1]["autoLanding"], false);
    assert_eq!(value["mleaderStyles"][1]["blockConnection"], 1);
    assert_eq!(value["mleaderStyles"][1]["textColor"], "1");
    assert_eq!(value["mleaderStyles"][1]["blockColor"], "ByLayer");
}
