//! The classic-panel projections of `cad_status`: drawing block definitions,
//! persisted groups and raster IMAGE entities, each copied from its authority.

use std::collections::BTreeSet;

use super::super::super::*;
use super::super::test_support::*;

fn line_entity(id: u128, space: cad_domain::SpaceId) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: cad_domain::LayerId(0),
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn image_entity(
    id: u128,
    space: cad_domain::SpaceId,
    file: Option<&str>,
    visible: bool,
    clip: Option<cad_domain::ImageClip>,
) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: cad_domain::ObjectId(id),
            type_key: "AcDbRasterImage".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: cad_domain::LayerId(0),
        space,
        geometry: SemanticGeometry::Image {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            u: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            v: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            pixels: [640.0, 480.0],
            file: file.map(str::to_string),
            clip,
            visible,
            adjust: if id == 20 {
                cad_domain::ImageAdjust {
                    brightness: 70,
                    contrast: 30,
                    fade: 25,
                    monochrome: true,
                }
            } else {
                cad_domain::ImageAdjust::default()
            },
        },
        draw_order: id as i64,
    }
}

fn session_with_classic_rows() -> CadSession {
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
    // Block 1 is named and carries two members; block 2 is deliberately unnamed
    // and carries one image member.
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(10), EntityId(11)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(
            cad_domain::BlockId(1),
            "Widget",
            Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
        )
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(2),
            entities: vec![EntityId(21)],
            dynamic_visibility: None,
        })
        .unwrap();
    for id in [10, 11] {
        builder
            .insert_entity(line_entity(
                id,
                cad_domain::SpaceId::Block(cad_domain::BlockId(1)),
            ))
            .unwrap();
    }
    builder
        .insert_entity(image_entity(
            20,
            cad_domain::SpaceId::Model,
            Some("logo.png"),
            true,
            Some(cad_domain::ImageClip {
                vertices: vec![[0.0, 0.0], [10.0, 10.0]],
                inside: true,
            }),
        ))
        .unwrap();
    builder
        .insert_entity(image_entity(
            21,
            cad_domain::SpaceId::Block(cad_domain::BlockId(2)),
            None,
            false,
            None,
        ))
        .unwrap();
    builder
        .set_groups(vec![cad_db::GroupRow::new(
            cad_db::GroupSeq(1),
            "Walls",
            vec![EntityId(20), EntityId(21)],
        )])
        .expect("group fixture");
    let drawing = builder.finish().expect("classic fixture builds");
    let document = {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = std::sync::Arc::new(drawing);
        document
    };
    let _ = document;
    session
}

#[test]
fn classic_rows_are_projected_from_their_authorities() {
    let status = session_with_classic_rows().snapshot(None, None, 0);

    assert_eq!(status.blocks.len(), 2, "one row per block definition");
    assert_eq!(status.blocks[0].name.as_deref(), Some("Widget"));
    assert_eq!(status.blocks[0].member_count, 2);
    assert_eq!(status.blocks[0].base_point, Some([1.0, 2.0, 3.0]));
    assert_eq!(
        status.blocks[1].name, None,
        "an unnamed block invents no name"
    );
    assert_eq!(status.blocks[1].member_count, 1);
    assert_eq!(
        status.blocks[1].base_point, None,
        "missing metadata invents no zero base point"
    );
    // The block-attribute block is present with a document and honestly empty:
    // this fixture declares no `ATTDEF`, so no block belongs in the manager and
    // nothing is selected.
    let block_attributes = status
        .block_attributes
        .as_ref()
        .expect("a document reports the block-attribute read model");
    assert!(block_attributes.blocks.is_empty());
    assert!(block_attributes.selected_insert.is_none());
    let wire = serde_json::to_value(&status).unwrap();
    assert!(wire["blockAttributes"]["blocks"]
        .as_array()
        .expect("camelCase array")
        .is_empty());
    assert!(wire["blockAttributes"].get("selectedInsert").is_none());
    // Without a document the key is omitted entirely (never an empty claim).
    let document_less = unsupported_status(None);
    assert!(document_less.block_attributes.is_none());
    assert!(serde_json::to_value(&document_less)
        .unwrap()
        .get("blockAttributes")
        .is_none());

    assert_eq!(status.groups.len(), 1);
    assert_eq!(status.groups[0].name, "Walls");
    assert_eq!(status.groups[0].member_count, 2);
    assert_eq!(
        status.groups[0]
            .members
            .iter()
            .map(|member| member.entity_id.as_str())
            .collect::<Vec<_>>(),
        vec!["20", "21"]
    );
    assert!(status.groups[0]
        .members
        .iter()
        .all(|member| member.instance_path.is_empty()));

    assert_eq!(status.images.len(), 2, "one row per IMAGE entity");
    let first = &status.images[0];
    assert_eq!(first.id, "20");
    assert_eq!(first.space, "model");
    assert_eq!(first.space_id, None);
    assert_eq!(first.file.as_deref(), Some("logo.png"));
    assert_eq!(first.pixels, [640.0, 480.0]);
    assert!(first.visible);
    assert_eq!(
        first.clip,
        Some(CadImageClipStatus {
            vertex_count: 2,
            inside: true,
        })
    );
    assert_eq!(
        first.adjust,
        CadImageAdjustStatus {
            brightness: 70,
            contrast: 30,
            fade: 25,
            monochrome: true,
        }
    );
    let second = &status.images[1];
    assert_eq!(second.id, "21");
    assert_eq!(second.space, "block");
    assert_eq!(second.space_id, Some(2));
    assert_eq!(second.file, None);
    assert!(!second.visible);
    assert_eq!(second.clip, None);
    assert_eq!(
        second.adjust,
        CadImageAdjustStatus {
            brightness: 50,
            contrast: 50,
            fade: 0,
            monochrome: false,
        }
    );
}

#[test]
fn classic_rows_serialize_as_camel_case_and_are_never_omitted() {
    let status = session_with_classic_rows().snapshot(None, None, 0);
    let value = serde_json::to_value(&status).expect("the status serializes");

    let block_keys: BTreeSet<&str> = value["blocks"][0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        block_keys,
        ["name", "memberCount", "basePoint"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    let group_keys: BTreeSet<&str> = value["groups"][0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        group_keys,
        ["name", "memberCount", "members"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    let image_keys: BTreeSet<&str> = value["images"][0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        image_keys,
        ["id", "space", "spaceId", "file", "pixels", "visible", "clip", "adjust"]
            .into_iter()
            .collect::<BTreeSet<_>>()
    );
    assert_eq!(value["images"][0]["clip"]["vertexCount"], 2);
    assert_eq!(value["images"][0]["clip"]["inside"], true);
    assert_eq!(value["images"][0]["adjust"]["brightness"], 70);
    assert_eq!(value["images"][0]["adjust"]["contrast"], 30);
    assert_eq!(value["images"][0]["adjust"]["fade"], 25);
    assert_eq!(value["images"][0]["adjust"]["monochrome"], true);

    let empty = serde_json::to_value(unsupported_status(None)).unwrap();
    assert_eq!(empty["blocks"], serde_json::json!([]));
    assert_eq!(empty["groups"], serde_json::json!([]));
    assert_eq!(empty["images"], serde_json::json!([]));
}

#[test]
fn dim_styles_project_the_table_and_the_session_current_flag() {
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
    let standard = cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0));
    let mut detail = standard.clone();
    detail.id = cad_domain::DimStyleId(1);
    detail.name = "Detail".into();
    detail.text_height = 3.5;
    detail.arrow_size = 4.0;
    detail.ext_offset = 0.75;
    detail.ext_beyond = 1.5;
    detail.text_gap = 0.5;
    detail.scale = 10.0;
    detail.decimals = 2;
    detail.center_mark = 1.25;
    detail.linear_factor = 2.0;
    detail.rounding = 0.01;
    detail.text_style_name = "Standard".into();
    detail.text_vertical = 4;
    detail.postfix = " mm".into();
    detail.suppress_ext1 = true;
    detail.suppress_ext2 = false;
    detail.suppress_dim1 = true;
    detail.suppress_dim2 = false;
    detail.text_vertical_position = 0.75;
    detail.zero_suppression = 4;
    detail.linear_unit_format = 2;
    detail.decimal_separator = 46;
    detail.text_justification = 2;
    detail.text_inside_horizontal = false;
    detail.text_outside_horizontal = true;
    detail.text_fit = 2;
    detail.text_inside_extensions = true;
    detail.text_outside_flow_line = false;
    detail.dim_line_color = 1;
    detail.ext_line_color = 2;
    detail.text_color = 3;
    detail.dim_line_extension = 0.5;
    detail.dim_line_increment = 5.0;
    detail.continue_mode = false;
    detail.dim_line_linetype = "DASHED".into();
    detail.dim_line_lineweight = "0.35".into();
    detail.ext_line_lineweight = "ByLayer".into();
    detail.text_fraction_scale = 1.5;
    detail.fraction_format = 2;
    detail.arc_length_symbol = 1;
    detail.arrow_block_1 = "PART".into();
    detail.arrow_block_2 = String::new();
    detail.leader_arrow_block = "PART".into();
    builder.insert_dim_style(standard).unwrap();
    builder.insert_dim_style(detail).unwrap();
    let drawing = builder.finish().expect("dimstyle fixture builds");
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
        controller.session.current_dim_style = "Detail".into();
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dim_style.as_deref(), Some("Detail"));
    assert_eq!(status.dim_styles.len(), 2, "one row per DIMSTYLE entry");
    assert_eq!(status.dim_styles[0].name, "Standard");
    assert!(!status.dim_styles[0].current);
    assert_eq!(status.dim_styles[1].name, "Detail");
    assert!(status.dim_styles[1].current);
    assert_eq!(status.dim_styles[1].text_height, 3.5);
    assert_eq!(status.dim_styles[1].arrow_size, 4.0);
    assert_eq!(status.dim_styles[1].scale, 10.0);
    assert_eq!(status.dim_styles[1].decimals, 2);
    assert_eq!(status.dim_styles[1].text_style_name, "Standard");
    assert_eq!(status.dim_styles[1].text_vertical, 4);
    assert_eq!(status.dim_styles[1].postfix, " mm");
    assert!(status.dim_styles[1].suppress_ext1);
    assert!(!status.dim_styles[1].suppress_ext2);
    assert!(status.dim_styles[1].suppress_dim1);
    assert!(!status.dim_styles[1].suppress_dim2);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["dimStyles"][1]["textHeight"], 3.5);
    assert_eq!(value["dimStyles"][1]["current"], true);
    assert_eq!(value["dimStyles"][1]["textVertical"], 4);
    assert_eq!(value["dimStyles"][1]["postfix"], " mm");
    assert_eq!(value["dimStyles"][1]["suppressExt1"], true);
    assert_eq!(status.dim_styles[1].text_vertical_position, 0.75);
    assert_eq!(status.dim_styles[1].zero_suppression, 4);
    assert_eq!(status.dim_styles[1].text_fit, 2);
    assert_eq!(status.dim_styles[1].dim_line_color, 1);
    assert_eq!(status.dim_styles[1].dim_line_increment, 5.0);
    assert!(!status.dim_styles[1].continue_mode);
    assert_eq!(value["dimStyles"][1]["textVerticalPosition"], 0.75);
    assert_eq!(value["dimStyles"][1]["linearUnitFormat"], 2);
    assert_eq!(value["dimStyles"][1]["dimLineColor"], 1);
    assert_eq!(value["dimStyles"][1]["continueMode"], false);
    assert_eq!(status.dim_styles[1].dim_line_linetype, "DASHED");
    assert_eq!(status.dim_styles[1].dim_line_lineweight, "0.35");
    assert_eq!(status.dim_styles[1].ext_line_lineweight, "ByLayer");
    assert_eq!(status.dim_styles[1].text_fraction_scale, 1.5);
    assert_eq!(status.dim_styles[1].fraction_format, 2);
    assert_eq!(status.dim_styles[1].arc_length_symbol, 1);
    assert_eq!(status.dim_styles[1].arrow_block_1, "PART");
    assert_eq!(status.dim_styles[1].arrow_block_2, "");
    assert_eq!(status.dim_styles[1].leader_arrow_block, "PART");
    assert_eq!(value["dimStyles"][1]["dimLineLinetype"], "DASHED");
    assert_eq!(value["dimStyles"][1]["dimLineLineweight"], "0.35");
    assert_eq!(value["dimStyles"][1]["extLineLineweight"], "ByLayer");
    assert_eq!(value["dimStyles"][1]["textFractionScale"], 1.5);
    assert_eq!(value["dimStyles"][1]["fractionFormat"], 2);
    assert_eq!(value["dimStyles"][1]["arcLengthSymbol"], 1);
    assert_eq!(value["dimStyles"][1]["arrowBlock1"], "PART");
    assert_eq!(value["dimStyles"][1]["arrowBlock2"], "");
    assert_eq!(value["dimStyles"][1]["leaderArrowBlock"], "PART");
}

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

#[test]
fn text_styles_project_the_table_and_resource_keys() {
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
    builder
        .insert_style(cad_db::Style {
            id: cad_domain::StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: cad_domain::StyleId(1),
            name: "Title".into(),
            resource_keys: vec!["fonts/noto-sans.ttf".into(), "fonts/noto-bold.ttf".into()],
        })
        .unwrap();
    // The extra fields are stored beside the row; the projection must carry them
    // verbatim (and default the row that has none).
    builder
        .set_style_attributes(
            cad_domain::StyleId(1),
            cad_db::StyleAttributes {
                font_name: Some("romans.shx".into()),
                font_style: Some("Bold".into()),
                big_font: Some("bigfont.shx".into()),
                height: 2.5,
                width_factor: 0.8,
                oblique_angle: 12.0,
                backwards: true,
                upside_down: false,
                vertical: true,
                annotative: true,
                match_orientation: true,
            },
        )
        .unwrap();
    let drawing = builder.finish().expect("text-style fixture builds");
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
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.text_styles.len(), 2, "one row per STYLE entry");
    assert_eq!(status.text_styles[0].name, "Standard");
    assert!(status.text_styles[0].resource_keys.is_empty());
    assert_eq!(status.text_styles[1].name, "Title");
    assert_eq!(
        status.text_styles[1].resource_keys,
        vec!["fonts/noto-sans.ttf", "fonts/noto-bold.ttf"]
    );
    // A row that stores no extra fields projects the documented defaults.
    assert_eq!(status.text_styles[0].font_name, None);
    assert_eq!(status.text_styles[0].height, 0.0);
    assert_eq!(status.text_styles[0].width_factor, 1.0);
    assert!(!status.text_styles[0].use_big_font);
    // The stored row projects every field verbatim.
    let title = &status.text_styles[1];
    assert_eq!(title.font_name.as_deref(), Some("romans.shx"));
    assert_eq!(title.font_style.as_deref(), Some("Bold"));
    assert_eq!(title.big_font.as_deref(), Some("bigfont.shx"));
    assert!(title.use_big_font);
    assert_eq!(title.height, 2.5);
    assert_eq!(title.width_factor, 0.8);
    assert_eq!(title.oblique_angle, 12.0);
    assert!(title.backwards);
    assert!(!title.upside_down);
    assert!(title.vertical);
    assert!(title.annotative);
    assert!(title.match_orientation);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["textStyles"][1]["name"], "Title");
    assert_eq!(
        value["textStyles"][1]["resourceKeys"][1],
        "fonts/noto-bold.ttf"
    );
    assert_eq!(value["textStyles"][1]["fontName"], "romans.shx");
    assert_eq!(value["textStyles"][1]["bigFont"], "bigfont.shx");
    assert_eq!(value["textStyles"][1]["useBigFont"], true);
    assert_eq!(value["textStyles"][1]["widthFactor"], 0.8);
    assert_eq!(value["textStyles"][1]["obliqueAngle"], 12.0);
    assert_eq!(value["textStyles"][1]["matchOrientation"], true);
    assert_eq!(value["textStyles"][0]["fontName"], serde_json::Value::Null);
}

#[test]
fn multiline_styles_project_the_session_store_and_current_flag() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("MLSTYLE SET Wall 2.5")
        .expect("MLSTYLE SET stores a session style");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.multiline_styles.len(), 2);
    let standard = status
        .multiline_styles
        .iter()
        .find(|row| row.name == "STANDARD")
        .expect("the default STANDARD row");
    assert_eq!(standard.spacing, 1.0);
    assert!(!standard.current);
    let wall = status
        .multiline_styles
        .iter()
        .find(|row| row.name == "Wall")
        .expect("the named row keeps its spelling");
    assert_eq!(wall.spacing, 2.5);
    assert!(wall.current);

    let value = serde_json::to_value(&status).unwrap();
    let rows = value["multilineStyles"]
        .as_array()
        .expect("camelCase array");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["name"], "Wall");
    assert_eq!(rows[1]["spacing"], 2.5);
    assert_eq!(rows[1]["current"], true);
}

#[test]
fn runtime_aliases_project_the_validated_runtime_table_into_cad_status() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("ALIASEDIT ADD QQ FIT")
        .expect("ALIASEDIT ADD persists the runtime row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.runtime_aliases.len(), 1);
    assert_eq!(status.runtime_aliases[0].alias, "QQ");
    assert_eq!(status.runtime_aliases[0].command, "FIT");
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["runtimeAliases"][0]["alias"], "QQ");
    assert_eq!(value["runtimeAliases"][0]["command"], "FIT");

    session
        .command("ALIASEDIT REMOVE QQ")
        .expect("ALIASEDIT REMOVE drops the runtime row");
    let after = session.snapshot(None, None, 0);
    assert!(after.runtime_aliases.is_empty());
    let value = serde_json::to_value(&after).unwrap();
    assert!(
        value.get("runtimeAliases").is_none(),
        "empty list is omitted"
    );
}

#[test]
fn system_variables_project_live_values_absent_reasons_and_watch_flags() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session.command("PDMODE 3").expect("PDMODE write");
    session
        .command("SYSVARMONITOR ADD PDMODE")
        .expect("watch PDMODE");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.system_variables.len(),
        cad_app::MODELLED_SYSTEM_VARIABLES.len()
    );
    let pdmode = status
        .system_variables
        .iter()
        .find(|row| row.name == "PDMODE")
        .expect("PDMODE row");
    assert_eq!(pdmode.value.as_deref(), Some("3"));
    assert_eq!(pdmode.kind.as_deref(), Some("integer"));
    assert!(pdmode.absent.is_none());
    assert!(pdmode.watched);
    let cvport = status
        .system_variables
        .iter()
        .find(|row| row.name == "CVPORT")
        .expect("CVPORT row");
    assert!(cvport.value.is_none());
    assert!(cvport
        .absent
        .as_deref()
        .is_some_and(|reason| reason.contains("not_stored")));
    let value = serde_json::to_value(&status).unwrap();
    let rows = value["systemVariables"]
        .as_array()
        .expect("camelCase array");
    assert!(rows
        .iter()
        .any(|row| row["name"] == "PDMODE" && row["value"] == "3" && row["watched"] == true));
    assert!(rows
        .iter()
        .any(|row| row["name"] == "CVPORT" && row["value"].is_null()));
}

#[test]
fn table_style_projects_the_selected_table_snapshot_and_tracks_tablestyle_writes() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("TABLE 3 2 5 2 10 20")
        .expect("the typed TABLE creates one table");
    let table_id = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("a drawing is open");
        drawing
            .model_space()
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Table(_)))
            .map(|entity| entity.id)
            .expect("the created table")
    };
    session
        .select_entities(&[table_id])
        .expect("select the single table");

    let status = session.snapshot(None, None, 0);
    let style = status
        .table_style
        .as_ref()
        .expect("the selected table style");
    assert_eq!(style.table_id, table_id.0.to_string());
    assert_eq!(style.name, "Standard");
    assert_eq!(style.description, "");
    assert!((style.horizontal_margin - 0.06).abs() < 1e-9);
    assert!((style.vertical_margin - 0.06).abs() < 1e-9);
    assert!((style.data_row.text_height - 2.5).abs() < 1e-9);
    assert_eq!(style.data_row.text_style_name, "Standard");
    assert_eq!(style.data_row.alignment, "MC");
    // The new additive row blocks: no colour override, no fill, visible single
    // borders with no colour/lineweight override, and the same on every edge.
    assert!(style.data_row.text_color.is_none());
    assert!(style.data_row.fill_color.is_none());
    for edge in [
        &style.data_row.borders.top,
        &style.data_row.borders.right,
        &style.data_row.borders.bottom,
        &style.data_row.borders.left,
    ] {
        assert!(edge.visible);
        assert_eq!(edge.double_spacing, 0.0);
        assert!(edge.color.is_none());
        assert!(edge.lineweight_hundredths.is_none());
    }
    assert!(style.title_row.is_none());
    assert!(style.header_row.is_none());
    assert!(!style.title_suppressed);
    assert!(!style.header_suppressed);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableStyle"]["name"], "Standard");
    assert_eq!(value["tableStyle"]["dataRow"]["alignment"], "MC");
    assert!(
        value["tableStyle"]["dataRow"].get("textColor").is_none(),
        "an absent colour override is omitted, not serialized as null"
    );
    assert!(value["tableStyle"]["dataRow"].get("fillColor").is_none());
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["visible"],
        true
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["doubleSpacing"],
        0.0
    );

    session
        .command(
            "TABLESTYLE Report MARGIN 0.2 0.3 ROW DATA HEIGHT 4 TEXTSTYLE Standard ALIGN TC \
             ROW TITLE HEIGHT 6 ALIGN TL TITLE OFF",
        )
        .expect("TABLESTYLE writes the selected table style");
    let after = session.snapshot(None, None, 0);
    let style = after.table_style.as_ref().expect("style after write");
    assert_eq!(style.name, "Report");
    assert!((style.horizontal_margin - 0.2).abs() < 1e-9);
    assert!((style.vertical_margin - 0.3).abs() < 1e-9);
    assert!((style.data_row.text_height - 4.0).abs() < 1e-9);
    assert_eq!(style.data_row.alignment, "TC");
    let title = style.title_row.as_ref().expect("distinct title row");
    assert!((title.text_height - 6.0).abs() < 1e-9);
    assert_eq!(title.alignment, "TL");
    assert!(style.title_suppressed);

    // The row appearance fields are projected too: text colour, fill, per-edge
    // border colour/lineweight, visibility and double-line spacing.
    session
        .command(
            "TABLESTYLE ROW DATA COLOR 1 FILL 2 BORDERCOLOR 5 LINEWEIGHT 0.50 \
             BORDER TOP DOUBLE 0.25 BORDER LEFT OFF ROW TITLE COLOR 3",
        )
        .expect("TABLESTYLE writes the row appearance");
    let with_appearance = session.snapshot(None, None, 0);
    let style = with_appearance
        .table_style
        .as_ref()
        .expect("style after the appearance write");
    let text_color = style.data_row.text_color.expect("data text colour");
    assert_eq!(text_color.rgb, [255, 0, 0]);
    assert_eq!(text_color.aci, Some(1));
    let fill = style.data_row.fill_color.expect("data fill");
    assert_eq!(fill.rgb, [255, 255, 0]);
    assert_eq!(fill.aci, Some(2));
    let borders = &style.data_row.borders;
    assert!(borders.top.visible);
    assert!((borders.top.double_spacing - 0.25).abs() < 1e-9);
    let border_color = borders.top.color.expect("border colour");
    assert_eq!(border_color.rgb, [0, 0, 255]);
    assert_eq!(border_color.aci, Some(5));
    assert_eq!(borders.top.lineweight_hundredths, Some(50));
    assert!(!borders.left.visible);
    assert_eq!(
        borders.left.color.map(|color| color.rgb),
        Some([0, 0, 255]),
        "the four-edge border colour reaches the hidden edge too"
    );
    let title = style.title_row.as_ref().expect("distinct title row");
    assert_eq!(
        title.text_color.map(|color| color.aci),
        Some(Some(3)),
        "the title row's own text colour is a distinct row set"
    );
    let value = serde_json::to_value(&with_appearance).unwrap();
    assert_eq!(
        value["tableStyle"]["dataRow"]["textColor"]["rgb"],
        serde_json::json!([255, 0, 0])
    );
    assert_eq!(value["tableStyle"]["dataRow"]["textColor"]["aci"], 1);
    assert_eq!(value["tableStyle"]["dataRow"]["fillColor"]["aci"], 2);
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["doubleSpacing"],
        0.25
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["lineweightHundredths"],
        50
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["color"]["aci"],
        5
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["left"]["visible"],
        false
    );
    assert_eq!(value["tableStyle"]["titleRow"]["textColor"]["aci"], 3);

    // A field this build does not model is refused as a whole line before any
    // write: the projection stays exactly as it was.
    let error = session
        .command("TABLESTYLE ROW DATA LINETYPE Continuous")
        .unwrap_err();
    assert!(error.contains("tablestyle.argument"), "{error}");
    let unchanged = session.snapshot(None, None, 0);
    assert_eq!(unchanged.table_style, with_appearance.table_style);

    // Clearing the selection removes the selected-table projection.
    session.select_entities(&[]).expect("clear selection");
    let empty = session.snapshot(None, None, 0);
    assert!(empty.table_style.is_none());
}

#[test]
fn table_cell_projects_the_picked_cell_and_only_for_the_selected_table() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("TABLE 3 2 5 2 10 20")
        .expect("the typed TABLE creates one table");
    let table_id = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("a drawing is open");
        drawing
            .model_space()
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Table(_)))
            .map(|entity| entity.id)
            .expect("the created table")
    };
    // Nothing picked yet: no cell, and the block is omitted from the wire.
    let fresh = session.snapshot(None, None, 0);
    assert!(fresh.table_cell.is_none());
    assert!(
        serde_json::to_value(&fresh)
            .unwrap()
            .get("tableCell")
            .is_none(),
        "an unpicked session omits the block entirely"
    );

    session
        .select_entities(&[table_id])
        .expect("select the single table");
    // A selection alone is not a cell: only a pick names one.
    assert!(session.snapshot(None, None, 0).table_cell.is_none());

    let cell = cad_app::table_cell::TableCellSelection::new(table_id, 2, 2);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    let status = session.snapshot(None, None, 0);
    let block = status
        .table_cell
        .clone()
        .expect("the picked cell is projected");
    assert_eq!(block.entity_id, table_id.0.to_string());
    assert_eq!((block.row, block.col), (2, 2), "the address is 1-based");
    assert_eq!(
        (block.rows, block.cols),
        (Some(3), Some(2)),
        "the reported grid is the table's own"
    );
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableCell"]["entityId"], table_id.0.to_string());
    assert_eq!(value["tableCell"]["row"], 2);
    assert_eq!(value["tableCell"]["col"], 2);
    assert_eq!(value["tableCell"]["rows"], 3);
    assert_eq!(value["tableCell"]["cols"], 2);

    // An address the live grid cannot hold is dropped, never clamped to a
    // neighbour: the chrome must not be able to name a cell that does not exist.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cad_app::table_cell::TableCellSelection::new(
            table_id, 2, 9,
        )));
    assert!(session.snapshot(None, None, 0).table_cell.is_none());

    // A cell whose table is no longer the **single** selection is dropped too.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    session.select_entities(&[]).expect("clear the selection");
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    assert!(
        session.snapshot(None, None, 0).table_cell.is_none(),
        "an empty selection has no current cell even if one were stored"
    );
}
