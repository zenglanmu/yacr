#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn body_entity(id: u128, exact: bool) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: if exact {
                BodyExact::Exact(Box::default())
            } else {
                BodyExact::Unavailable {
                    reason: "fixture has no exact B-rep".into(),
                }
            },
            display: BodyDisplay {
                mesh: cad_domain::Mesh {
                    vertices: Vec::new(),
                    triangles: Vec::new(),
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: id as i64,
    }
}
pub(crate) fn line_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}
pub(crate) fn circle_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
        },
        draw_order: id as i64,
    }
}
pub(crate) fn feature(id: u128, order: u32, operation: FeatureOperation) -> FeatureDefinition {
    FeatureDefinition {
        id: EntityId(id),
        order,
        operation,
        inputs: Vec::new(),
        parameters: ParamBindings::new(),
    }
}
pub(crate) fn tree_core() -> HostCore {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(body_entity(5, true)).expect("body 5");
    builder
        .insert_entity(body_entity(6, false))
        .expect("body 6");
    let mut features = FeatureDefinitions::new();
    features
        .insert(feature(6, 1, FeatureOperation::Extrude))
        .expect("feature 8");
    features
        .insert(feature(5, 0, FeatureOperation::Revolve))
        .expect("feature 7");
    builder.set_features(features).expect("features");
    let database: DrawingDatabase = builder.finish().expect("mechanical database");
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(database);
    }
    core
}
pub(crate) fn no_document_core() -> HostCore {
    let platform = HostPlatform {
        files: Rc::new(FakeFiles::default()),
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(UnsupportedResources),
        capabilities: capabilities(false),
    };
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    HostCore::new(options, platform, RenderSessionHandle::default()).expect("empty host core")
}
#[test]
pub(crate) fn features_come_first_in_evaluation_order_and_are_schema_only() {
    let tree = tree_core().mechanical_tree();
    assert_eq!(tree.total, 4, "two features plus two bodies");
    assert!(!tree.truncated);
    let rows = &tree.rows;
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows[..2]
            .iter()
            .map(|row| (row.kind, row.id, row.order))
            .collect::<Vec<_>>(),
        vec![("feature", 5, Some(0)), ("feature", 6, Some(1))],
        "features are ordered by `order`, not by entity id"
    );
    assert_eq!(rows[0].token, "revolve");
    assert_eq!(rows[1].token, "extrude");
    for row in &rows[..2] {
        assert_eq!(
            row.status, "schema_only",
            "P2 has no evaluator; a feature must not read as geometry"
        );
        assert_eq!(row.inputs, 0);
        assert_eq!(row.parameters, 0);
        assert!(
            !row.mirrored,
            "a feature row never claims a mirrored instance"
        );
    }
}
#[test]
pub(crate) fn bodies_follow_by_id_and_report_their_exactness() {
    let tree = tree_core().mechanical_tree();
    let bodies: Vec<_> = tree.rows.iter().filter(|row| row.kind == "body").collect();
    assert_eq!(bodies.len(), 2);
    assert_eq!((bodies[0].id, bodies[0].status), (5, "ready"));
    assert_eq!((bodies[1].id, bodies[1].status), (6, "unavailable"));
    for body in bodies {
        assert_eq!(body.token, "solid");
        assert_eq!(body.order, None);
        assert!(
            !body.mirrored,
            "a body row never claims a mirrored instance"
        );
    }
}
#[test]
pub(crate) fn no_document_is_an_explicit_empty_tree() {
    let tree = no_document_core().mechanical_tree();
    assert_eq!(tree.revision, 0);
    assert!(tree.rows.is_empty());
    assert_eq!(tree.total, 0);
    assert!(!tree.truncated);
}
#[test]
pub(crate) fn a_model_space_line_set_projects_one_sketch_node() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder.insert_entity(line_entity(3)).expect("line 3");
    builder.insert_entity(line_entity(4)).expect("line 4");
    builder.insert_entity(circle_entity(5)).expect("circle 5");
    let database = builder.finish().expect("sketch database");
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the host always has a document")
            .drawing = Arc::new(database);
        controller.session.constraint_relations = vec![ConstraintRelation {
            kind: SketchConstraint::Horizontal,
            entities: vec![EntityId(3)],
            value: None,
            fixed: Vec::new(),
        }];
    }
    let tree = core.mechanical_tree();
    assert_eq!(tree.total, 1, "the sketch is the only mechanical node");
    let sketch = &tree.rows[0];
    assert_eq!(sketch.kind, "sketch");
    assert_eq!(sketch.token, "sketch");
    assert_eq!(sketch.status, "ready");
    assert_eq!(sketch.inputs, 3, "two lines and one circle");
    assert_eq!(sketch.parameters, 1, "one session relation");
    assert_eq!(sketch.members, vec![3, 4, 5]);
    assert!(
        !sketch.mirrored,
        "a sketch row never claims a mirrored instance"
    );
}
#[test]
pub(crate) fn assembly_components_and_mates_project_into_the_tree() {
    use cad_app::AssemblyMate;
    use cad_db::BlockDefinition;
    use cad_domain::assembly::MateKind;
    use cad_domain::{BlockId, Transform3};

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member, at) in [
        (BlockId(10), "A", 20u128, [0.0, 0.0]),
        (BlockId(11), "B", 21u128, [5.0, 2.0]),
    ] {
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![EntityId(member)],
                dynamic_visibility: None,
            })
            .expect("block");
        builder
            .set_block_metadata(block, name, cad_domain::Point3::default())
            .expect("metadata");
        let mut member_entity = line_entity(member);
        member_entity.space = SpaceId::Block(block);
        builder.insert_entity(member_entity).expect("member");
        builder
            .insert_entity(DbEntity {
                space: SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block,
                    transform: Transform3::translation(cad_domain::Point3 {
                        x: at[0],
                        y: at[1],
                        z: 0.0,
                    }),
                    attributes: Vec::new(),
                },
                ..line_entity(member + 10)
            })
            .expect("insert");
    }
    let database = builder.finish().expect("assembly database");
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("document")
            .drawing = Arc::new(database);
        controller.session.assembly_mates = vec![
            AssemblyMate {
                kind: MateKind::Coincident,
                components: vec![EntityId(30), EntityId(31)],
                value: None,
                sub_elements: Vec::new(),
                flipped: false,
            },
            AssemblyMate {
                kind: MateKind::Distance,
                components: vec![EntityId(30), EntityId(31)],
                value: Some(6.0),
                sub_elements: Vec::new(),
                flipped: false,
            },
            AssemblyMate {
                kind: MateKind::Parallel,
                components: vec![EntityId(30), EntityId(31)],
                value: None,
                sub_elements: Vec::new(),
                flipped: false,
            },
        ];
    }
    let tree = core.mechanical_tree();
    assert_eq!(tree.total, 5);
    assert_eq!(tree.rows[0].kind, "component");
    assert_eq!(tree.rows[0].token, "A");
    assert!(
        !tree.rows[0].mirrored,
        "a translated placement is not mirrored"
    );
    assert_eq!(tree.rows[1].token, "B");
    assert!(
        !tree.rows[1].mirrored,
        "a translated placement is not mirrored"
    );
    assert_eq!(tree.rows[2].kind, "mate");
    assert_eq!(tree.rows[2].token, "coincident");
    assert_eq!(tree.rows[2].members, vec![30, 31]);
    assert_eq!(tree.rows[3].token, "distance");
    assert_eq!(tree.rows[4].token, "parallel");
}
#[test]
pub(crate) fn applied_feature_history_projects_before_schema_features_with_applied_status() {
    use cad_app::FeatureHistoryRow;

    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.feature_history = vec![
            FeatureHistoryRow {
                order: 0,
                operation: FeatureOperation::Extrude,
                target: EntityId(5),
                inputs: vec![EntityId(6)],
                value: Some(5.0),
                suppressed: false,
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::BooleanSubtract,
                target: EntityId(6),
                inputs: vec![EntityId(5)],
                value: Some(2.0),
                suppressed: false,
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
            },
            FeatureHistoryRow {
                order: 2,
                operation: FeatureOperation::Shell,
                target: EntityId(99),
                inputs: Vec::new(),
                value: None,
                suppressed: false,
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
            },
        ];
    }
    let tree = core.mechanical_tree();
    assert_eq!(
        tree.total, 6,
        "two applied rows plus two schema features and two bodies"
    );
    let applied: Vec<_> = tree
        .rows
        .iter()
        .filter(|row| row.status == "applied")
        .collect();
    assert_eq!(applied.len(), 2, "the dangling shell row is filtered");
    assert_eq!(
        applied
            .iter()
            .map(|row| (row.token.as_str(), row.order, row.inputs, row.parameters))
            .collect::<Vec<_>>(),
        vec![
            ("extrude", Some(0), 1, 1),
            ("boolean_subtract", Some(1), 1, 1)
        ]
    );
    assert_eq!(applied[0].id, 5);
    assert_eq!(tree.rows[0].status, "applied");
}

#[test]
pub(crate) fn mirrored_components_are_derived_from_the_insert_transform_determinant() {
    use cad_db::BlockDefinition;
    use cad_domain::{BlockId, Transform3, WorldAxis};

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_block(BlockDefinition {
            id: BlockId(20),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .expect("block");
    builder
        .set_block_metadata(BlockId(20), "Bracket", Point3::default())
        .expect("metadata");
    let placements = [
        (10u128, Transform3::identity()),
        (11, Transform3::reflection_axis(WorldAxis::X)),
        (
            12,
            Transform3::rotation_axis(WorldAxis::Z, std::f64::consts::FRAC_PI_2, Point3::default()),
        ),
        (
            13,
            Transform3::reflection_axis(WorldAxis::Y).matrix_mul(&Transform3::translation(
                Point3 {
                    x: 2.0,
                    y: -3.0,
                    z: 1.0,
                },
            )),
        ),
        (
            14,
            Transform3::scale(2.0).matrix_mul(&Transform3::translation(Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            })),
        ),
    ];
    for (id, transform) in placements {
        assert_eq!(
            transform.matrix[3],
            [0.0, 0.0, 0.0, 1.0],
            "fixture transforms are affine"
        );
        builder
            .insert_entity(DbEntity {
                space: SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block: BlockId(20),
                    transform,
                    attributes: Vec::new(),
                },
                ..line_entity(id)
            })
            .expect("insert");
    }
    let database = builder.finish().expect("assembly database");
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("document")
            .drawing = Arc::new(database);
    }
    let tree = core.mechanical_tree();
    assert_eq!(tree.total, 5, "five model-space components");
    let components: Vec<_> = tree
        .rows
        .iter()
        .map(|row| {
            assert_eq!(row.kind, "component");
            assert_eq!(row.token, "Bracket");
            assert_eq!(row.status, "ready");
            (row.id, row.mirrored)
        })
        .collect();
    assert_eq!(
        components,
        vec![
            (10, false),
            (11, true),
            (12, false),
            (13, true),
            (14, false),
        ],
        "only orientation-reversing placements are mirrored"
    );
}
