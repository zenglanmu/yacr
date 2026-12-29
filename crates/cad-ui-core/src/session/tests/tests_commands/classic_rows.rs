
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
    detail.fixed_length_ext = true;
    detail.fixed_length_ext_length = 2.0;
    detail.radius_jog_angle = 60.0;
    detail.text_fill = 2;
    detail.text_fill_color = 3;
    detail.text_direction = true;
    detail.suppress_outside_arrows = true;
    detail.text_move = 2;
    detail.place_text_manually = true;
    detail.angular_unit_format = 3;
    detail.angular_decimals = 4;
    detail.angular_zero_suppression = 3;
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
    // Batch A1 stored-only fields (minor 71) project verbatim.
    assert!(status.dim_styles[1].fixed_length_ext);
    assert_eq!(status.dim_styles[1].fixed_length_ext_length, 2.0);
    assert_eq!(status.dim_styles[1].radius_jog_angle, 60.0);
    assert_eq!(status.dim_styles[1].text_fill, 2);
    assert_eq!(status.dim_styles[1].text_fill_color, 3);
    assert!(status.dim_styles[1].text_direction);
    assert!(status.dim_styles[1].suppress_outside_arrows);
    assert_eq!(status.dim_styles[1].text_move, 2);
    assert!(status.dim_styles[1].place_text_manually);
    assert_eq!(status.dim_styles[1].angular_unit_format, 3);
    assert_eq!(status.dim_styles[1].angular_decimals, 4);
    assert_eq!(status.dim_styles[1].angular_zero_suppression, 3);
    assert_eq!(value["dimStyles"][1]["fixedLengthExt"], true);
    assert_eq!(value["dimStyles"][1]["fixedLengthExtLength"], 2.0);
    assert_eq!(value["dimStyles"][1]["radiusJogAngle"], 60.0);
    assert_eq!(value["dimStyles"][1]["textFill"], 2);
    assert_eq!(value["dimStyles"][1]["textFillColor"], 3);
    assert_eq!(value["dimStyles"][1]["textDirection"], true);
    assert_eq!(value["dimStyles"][1]["suppressOutsideArrows"], true);
    assert_eq!(value["dimStyles"][1]["textMove"], 2);
    assert_eq!(value["dimStyles"][1]["placeTextManually"], true);
    assert_eq!(value["dimStyles"][1]["angularUnitFormat"], 3);
    assert_eq!(value["dimStyles"][1]["angularDecimals"], 4);
    assert_eq!(value["dimStyles"][1]["angularZeroSuppression"], 3);
}
