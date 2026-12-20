//! Real style-usage counts projected into `cad_status` for the three
//! `Styles in Use` filters (dimension, text and multileader styles).

use super::super::super::*;
use super::super::test_support::*;

use cad_domain::{
    BlockId, DimStyleId, LayerId, MLeaderStyleId, ObjectId, Revision, SpaceId, StyleId,
};

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn base_builder() -> cad_db::DrawingDatabaseBuilder {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
}

fn db_entity(
    id: u128,
    type_key: &str,
    space: SpaceId,
    geometry: SemanticGeometry,
) -> cad_db::DbEntity {
    cad_db::DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: id as i64,
    }
}

fn text_entity(id: u128, type_key: &str, space: SpaceId, style: StyleId) -> cad_db::DbEntity {
    db_entity(
        id,
        type_key,
        space,
        SemanticGeometry::Text {
            text: "note".into(),
            position: p3(0.0, 0.0, 0.0),
            style,
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
    )
}

fn dimension_entity(
    id: u128,
    style_name: &str,
    space: SpaceId,
    text_style: StyleId,
) -> cad_db::DbEntity {
    let template = cad_db::DimStyle::standard_metric(DimStyleId(0));
    let values = template.resolved(style_name.to_string(), text_style, None);
    let definition = cad_domain::DimensionDefinition {
        kind: cad_domain::DimensionKind::Linear { rotation: 0.0 },
        points: cad_domain::DimensionPoints::Linear {
            first: p3(0.0, 0.0, 0.0),
            second: p3(10.0, 0.0, 0.0),
            dimension_line: p3(0.0, 5.0, 0.0),
        },
        text_middle: p3(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p3(0.0, 0.0, 1.0),
    };
    let geometry = SemanticGeometry::Dimension(Box::new(
        cad_domain::DimensionGeometry::synthesized(
            definition,
            style_name.to_string(),
            values,
            None,
        )
        .expect("the fixture dimension synthesizes"),
    ));
    db_entity(id, "AcDbDimension", space, geometry)
}

fn multileader_entity(
    id: u128,
    style_name: &str,
    space: SpaceId,
    text_style: StyleId,
) -> cad_db::DbEntity {
    let (geometry, _reasons) = cad_domain::MultiLeaderGeometry::from_import(
        cad_domain::MultiLeaderParts {
            style: cad_domain::MLeaderStyleValues {
                path_type: cad_domain::MLeaderPathType::StraightLineSegments,
                enable_landing: true,
                enable_dogleg: true,
                landing_distance: 2.0,
                landing_gap: 0.1,
                arrowhead_size: 0.5,
                text_height: 0.2,
                text_style,
                text_style_name: "Standard".into(),
                text_font: None,
                scale_factor: 1.0,
                text_angle_type: cad_domain::MLeaderTextAngle::Horizontal,
            },
            style_name: style_name.to_string(),
            override_mask: 0,
            content: cad_domain::MLeaderContent::None,
            text: cad_domain::MLeaderText {
                string: String::new(),
                location: p3(10.0, 5.0, 0.0),
                rotation: 0.0,
                height: 0.2,
                width: 0.0,
                attachment_point: 2,
                left_attachment: 2,
            },
            roots: vec![cad_domain::MLeaderRoot {
                leader_index: 0,
                landing_point: p3(10.0, 5.0, 0.0),
                dogleg_vector: p3(1.0, 0.0, 0.0),
                dogleg_length: 2.0,
            }],
            lines: vec![cad_domain::MLeaderLine {
                root_index: 0,
                index: 0,
                points: vec![p3(0.0, 0.0, 0.0), p3(8.0, 0.0, 0.0)],
                path_type: cad_domain::MLeaderPathType::StraightLineSegments,
                override_flags: 0,
                arrowhead_size: 0.5,
                arrowhead_handle: None,
            }],
            reserved: cad_domain::MLeaderReserved::default(),
            plane: cad_domain::PlaneFrame::default(),
        },
    );
    db_entity(
        id,
        "AcDbMLeader",
        space,
        SemanticGeometry::MultiLeader(Box::new(geometry)),
    )
}

fn install_drawing(session: &CadSession, drawing: cad_db::DrawingDatabase) {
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

fn insert_table_rows(
    builder: &mut cad_db::DrawingDatabaseBuilder,
    extra_dim: bool,
    extra_mleader: bool,
    extra_styles: bool,
) {
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: vec!["txt.shx".into()],
        })
        .unwrap();
    if extra_styles {
        builder
            .insert_style(cad_db::Style {
                id: StyleId(1),
                name: "Note".into(),
                resource_keys: vec!["arial.ttf".into()],
            })
            .unwrap();
        builder
            .insert_style(cad_db::Style {
                id: StyleId(2),
                name: "Label".into(),
                resource_keys: vec!["arial.ttf".into()],
            })
            .unwrap();
    }
    builder
        .insert_dim_style(cad_db::DimStyle::standard_metric(DimStyleId(0)))
        .unwrap();
    if extra_dim {
        let mut detail = cad_db::DimStyle::standard_metric(DimStyleId(1));
        detail.name = "Detail".into();
        builder.insert_dim_style(detail).unwrap();
    }
    builder
        .insert_mleader_style(cad_db::MLeaderStyle::standard_metric(MLeaderStyleId(0)))
        .unwrap();
    if extra_mleader {
        let mut callout = cad_db::MLeaderStyle::standard_metric(MLeaderStyleId(1));
        callout.name = "Callout".into();
        builder.insert_mleader_style(callout).unwrap();
    }
}

#[test]
fn style_usage_counts_dimensions_text_mtext_mleaders_and_block_members() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = base_builder();
    insert_table_rows(&mut builder, true, true, true);

    // Model space: TEXT, MTEXT, a dimension and a multileader.
    builder
        .insert_entity(text_entity(1, "AcDbText", SpaceId::Model, StyleId(1)))
        .unwrap();
    builder
        .insert_entity(text_entity(2, "AcDbMText", SpaceId::Model, StyleId(2)))
        .unwrap();
    builder
        .insert_entity(dimension_entity(
            3,
            "Detail",
            SpaceId::Model,
            StyleId(0),
        ))
        .unwrap();
    builder
        .insert_entity(multileader_entity(
            4,
            "Callout",
            SpaceId::Model,
            StyleId(2),
        ))
        .unwrap();

    // Nested block definitions: the inner block carries a text entity and the
    // outer block carries a dimension plus an INSERT of the inner block.
    builder
        .insert_block(cad_db::BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(text_entity(
            10,
            "AcDbText",
            SpaceId::Block(BlockId(1)),
            StyleId(1),
        ))
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(20), EntityId(21)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(dimension_entity(
            20,
            "DETAIL",
            SpaceId::Block(BlockId(2)),
            StyleId(0),
        ))
        .unwrap();
    builder
        .insert_entity(db_entity(
            21,
            "AcDbBlockReference",
            SpaceId::Block(BlockId(2)),
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: cad_domain::Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();

    let drawing = builder.finish().expect("style usage fixture builds");
    install_drawing(&session, drawing);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.session.current_dim_style = "Detail".into();
        controller.session.current_mleader_style = "Callout".into();
    }
    let status = session.snapshot(None, None, 0);

    // Dimension styles: Detail is named by the model dimension and the block
    // definition's dimension (case-insensitive match); Standard has none.
    let detail = status
        .dim_styles
        .iter()
        .find(|row| row.name == "Detail")
        .expect("Detail row");
    assert_eq!(detail.usage_count, 2);
    assert!(detail.in_use);
    assert!(detail.current);
    let standard_dim = status
        .dim_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard dimension style row");
    assert_eq!(standard_dim.usage_count, 0);
    assert!(!standard_dim.in_use);
    assert!(!standard_dim.current);

    // Multileader styles: Callout is used by the model multileader; Standard
    // stays unused even though it is stored and not current.
    let callout = status
        .mleader_styles
        .iter()
        .find(|row| row.name == "Callout")
        .expect("Callout row");
    assert_eq!(callout.usage_count, 1);
    assert!(callout.in_use);
    assert!(callout.current);
    let standard_leader = status
        .mleader_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard multileader style row");
    assert_eq!(standard_leader.usage_count, 0);
    assert!(!standard_leader.in_use);

    // Text styles: Note = model TEXT + inner-block TEXT, Label = model MTEXT +
    // multileader resolved text style, Standard = both dimensions.
    let text_row = |name: &str| {
        status
            .text_styles
            .iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("missing text style row {name}"))
    };
    let note = text_row("Note");
    assert_eq!(note.usage_count, 2);
    assert!(note.in_use);
    let label = text_row("Label");
    assert_eq!(label.usage_count, 2);
    assert!(label.in_use);
    let standard_text = text_row("Standard");
    assert_eq!(standard_text.usage_count, 2);
    assert!(standard_text.in_use);

    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["dimStyles"][1]["usageCount"], 2);
    assert_eq!(value["dimStyles"][1]["inUse"], true);
    assert_eq!(value["mleaderStyles"][1]["usageCount"], 1);
    assert_eq!(value["mleaderStyles"][1]["inUse"], true);
    assert_eq!(value["textStyles"][1]["usageCount"], 2);
    assert_eq!(value["textStyles"][1]["inUse"], true);
}

#[test]
fn style_usage_keeps_current_and_standard_styles_unused_without_entities() {
    let style_session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = base_builder();
    insert_table_rows(&mut builder, true, true, true);
    let drawing = builder.finish().expect("unused style fixture builds");
    install_drawing(&style_session, drawing);
    {
        let mut controller = style_session.core.controller.borrow_mut();
        controller.session.current_dim_style = "Detail".into();
        controller.session.current_mleader_style = "Callout".into();
    }
    let status = style_session.snapshot(None, None, 0);
    for row in &status.dim_styles {
        assert_eq!(row.usage_count, 0, "dimension style {}", row.name);
        assert!(!row.in_use, "dimension style {}", row.name);
    }
    assert!(
        status
            .dim_styles
            .iter()
            .find(|row| row.name == "Detail")
            .expect("Detail row")
            .current,
        "current is a separate flag from usage"
    );
    assert!(
        !status
            .dim_styles
            .iter()
            .find(|row| row.name == "Standard")
            .expect("Standard row")
            .in_use,
        "the default Standard row is not marked in use without a referencing dimension"
    );
    for row in &status.mleader_styles {
        assert_eq!(row.usage_count, 0, "multileader style {}", row.name);
        assert!(!row.in_use, "multileader style {}", row.name);
    }
    assert!(
        status
            .mleader_styles
            .iter()
            .find(|row| row.name == "Callout")
            .expect("Callout row")
            .current
    );
    for row in &status.text_styles {
        assert_eq!(row.usage_count, 0, "text style {}", row.name);
        assert!(!row.in_use, "text style {}", row.name);
    }

    // An empty drawing: no text-style rows are invented and the builder's
    // default dimension/multileader Standard rows report zero usage.
    let empty_session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let empty_drawing = base_builder().finish().expect("empty drawing builds");
    install_drawing(&empty_session, empty_drawing);
    let empty = empty_session.snapshot(None, None, 0);
    assert!(empty.text_styles.is_empty());
    assert_eq!(empty.dim_styles.len(), 1);
    assert_eq!(empty.dim_styles[0].usage_count, 0);
    assert!(!empty.dim_styles[0].in_use);
    assert_eq!(empty.mleader_styles.len(), 1);
    assert_eq!(empty.mleader_styles[0].usage_count, 0);
    assert!(!empty.mleader_styles[0].in_use);
}

#[test]
fn style_usage_ignores_dangling_style_references() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = base_builder();
    insert_table_rows(&mut builder, false, false, false);
    builder
        .insert_entity(dimension_entity(
            1,
            "MissingDim",
            SpaceId::Model,
            StyleId(99),
        ))
        .unwrap();
    builder
        .insert_entity(multileader_entity(
            2,
            "MissingLeader",
            SpaceId::Model,
            StyleId(99),
        ))
        .unwrap();
    builder
        .insert_entity(text_entity(3, "AcDbText", SpaceId::Model, StyleId(99)))
        .unwrap();
    let drawing = builder.finish().expect("dangling fixture builds");
    install_drawing(&session, drawing);
    let status = session.snapshot(None, None, 0);
    let standard_dim = status
        .dim_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard dimension style");
    assert_eq!(
        standard_dim.usage_count, 0,
        "a dangling dimension style name is not attributed to Standard"
    );
    assert!(!standard_dim.in_use);
    let standard_leader = status
        .mleader_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard multileader style");
    assert_eq!(standard_leader.usage_count, 0);
    assert!(!standard_leader.in_use);
    let standard_text = status
        .text_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard text style");
    assert_eq!(standard_text.usage_count, 0);
    assert!(!standard_text.in_use);
}

#[test]
fn style_usage_recounts_after_erasing_the_referencing_entity() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = base_builder();
    insert_table_rows(&mut builder, true, false, false);
    builder
        .insert_entity(dimension_entity(
            1,
            "Detail",
            SpaceId::Model,
            StyleId(0),
        ))
        .unwrap();
    let drawing = builder.finish().expect("erase fixture builds");
    install_drawing(&session, drawing);
    let before = session.snapshot(None, None, 0);
    assert_eq!(
        before
            .dim_styles
            .iter()
            .find(|row| row.name == "Detail")
            .expect("Detail row")
            .usage_count,
        1
    );
    assert_eq!(
        before
            .text_styles
            .iter()
            .find(|row| row.name == "Standard")
            .expect("Standard text row")
            .usage_count,
        1
    );

    let reference = {
        let controller = session.core.controller.borrow();
        let drawing = controller.drawing().expect("the session drawing");
        let entity = drawing.model_space().first().expect("the dimension").id;
        cad_app::selection::model_ref(controller.document_id, entity)
    };
    session
        .core
        .controller
        .borrow_mut()
        .session
        .selection
        .replace([reference]);
    session.command("ERASE").expect("ERASE is admitted");
    session.tick().expect("tick");
    let after = session.snapshot(None, None, 0);
    let detail = after
        .dim_styles
        .iter()
        .find(|row| row.name == "Detail")
        .expect("Detail row");
    assert_eq!(detail.usage_count, 0);
    assert!(!detail.in_use);
    let standard_text = after
        .text_styles
        .iter()
        .find(|row| row.name == "Standard")
        .expect("Standard text row");
    assert_eq!(standard_text.usage_count, 0);
    assert!(!standard_text.in_use);
}
