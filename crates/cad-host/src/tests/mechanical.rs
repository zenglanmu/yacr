//! The mechanical FeatureManager tree read (ADR-0053 mechanical stage).
//!
//! These contracts pin the projection, not a renderer: features come first in
//! evaluation order with the honest `schema_only` status (this build has the
//! schema half of ADR-0043 P2 only), bodies follow by entity id with `ready` /
//! `unavailable` reflecting the exact B-rep, and a host with no document answers
//! an explicit empty tree.

use super::*;

use cad_app::{ConstraintRelation, SketchConstraint};
use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, FeatureDefinition,
    FeatureDefinitions, FeatureOperation, Layer,
};
use cad_domain::param::ParamBindings;
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, LayerId,
    ObjectId, Point3, Precision, Revision, SemanticGeometry, SpaceId,
};

fn body_entity(id: u128, exact: bool) -> DbEntity {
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

fn line_entity(id: u128) -> DbEntity {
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

fn circle_entity(id: u128) -> DbEntity {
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

fn feature(id: u128, order: u32, operation: FeatureOperation) -> FeatureDefinition {
    FeatureDefinition {
        id: EntityId(id),
        order,
        operation,
        inputs: Vec::new(),
        parameters: ParamBindings::new(),
    }
}

fn tree_core() -> HostCore {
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

fn no_document_core() -> HostCore {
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
fn features_come_first_in_evaluation_order_and_are_schema_only() {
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
    }
}

#[test]
fn bodies_follow_by_id_and_report_their_exactness() {
    let tree = tree_core().mechanical_tree();
    let bodies: Vec<_> = tree.rows.iter().filter(|row| row.kind == "body").collect();
    assert_eq!(bodies.len(), 2);
    assert_eq!((bodies[0].id, bodies[0].status), (5, "ready"));
    assert_eq!((bodies[1].id, bodies[1].status), (6, "unavailable"));
    for body in bodies {
        assert_eq!(body.token, "solid");
        assert_eq!(body.order, None);
    }
}

#[test]
fn no_document_is_an_explicit_empty_tree() {
    let tree = no_document_core().mechanical_tree();
    assert_eq!(tree.revision, 0);
    assert!(tree.rows.is_empty());
    assert_eq!(tree.total, 0);
    assert!(!tree.truncated);
}

#[test]
fn a_model_space_line_set_projects_one_sketch_node() {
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
}

#[test]
fn assembly_components_and_mates_project_into_the_tree() {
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
            },
            AssemblyMate {
                kind: MateKind::Distance,
                components: vec![EntityId(30), EntityId(31)],
                value: Some(6.0),
                sub_elements: Vec::new(),
            },
            AssemblyMate {
                kind: MateKind::Parallel,
                components: vec![EntityId(30), EntityId(31)],
                value: None,
                sub_elements: Vec::new(),
            },
        ];
    }
    let tree = core.mechanical_tree();
    assert_eq!(tree.total, 5);
    assert_eq!(tree.rows[0].kind, "component");
    assert_eq!(tree.rows[0].token, "A");
    assert_eq!(tree.rows[1].token, "B");
    assert_eq!(tree.rows[2].kind, "mate");
    assert_eq!(tree.rows[2].token, "coincident");
    assert_eq!(tree.rows[2].members, vec![30, 31]);
    assert_eq!(tree.rows[3].token, "distance");
    assert_eq!(tree.rows[4].token, "parallel");
}

#[test]
fn applied_feature_history_projects_before_schema_features_with_applied_status() {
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
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::BooleanSubtract,
                target: EntityId(6),
                inputs: vec![EntityId(5)],
                value: Some(2.0),
                suppressed: false,
            },
            FeatureHistoryRow {
                order: 2,
                operation: FeatureOperation::Shell,
                target: EntityId(99),
                inputs: Vec::new(),
                value: None,
                suppressed: false,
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
fn a_suppressed_feature_hides_its_body_and_filters_downstream_rows() {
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
                value: Some(8.0),
                suppressed: true,
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::Shell,
                target: EntityId(5),
                inputs: Vec::new(),
                value: None,
                suppressed: false,
            },
        ];
    }
    let tree = core.mechanical_tree();
    let suppressed: Vec<_> = tree
        .rows
        .iter()
        .filter(|row| row.status == "suppressed")
        .collect();
    assert_eq!(suppressed.len(), 1);
    assert_eq!(suppressed[0].id, 5);
    assert!(
        !tree
            .rows
            .iter()
            .any(|row| row.kind == "feature" && row.token == "shell"),
        "the downstream row on the same target is filtered"
    );
    assert!(
        !tree
            .rows
            .iter()
            .any(|row| row.kind == "body" && row.id == 5),
        "the suppressed body is hidden from the tree"
    );
    assert!(tree
        .rows
        .iter()
        .any(|row| row.kind == "body" && row.id == 6));
}

#[test]
fn a_rollback_marker_marks_downstream_applied_rows() {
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
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::BooleanSubtract,
                target: EntityId(5),
                inputs: vec![EntityId(6)],
                value: Some(2.0),
                suppressed: false,
            },
        ];
        controller.session.feature_rollback = vec![cad_app::FeatureRollbackMark {
            target: EntityId(5),
            order: 0,
        }];
    }
    let tree = core.mechanical_tree();
    let history: Vec<(u32, &str)> = tree
        .rows
        .iter()
        .filter(|row| row.order.is_some() && row.status != "schema_only")
        .map(|row| (row.order.unwrap_or(0), row.status))
        .collect();
    assert_eq!(history, vec![(0, "applied"), (1, "rolled_back")]);
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.feature_rollback.clear();
    }
    let tree = core.mechanical_tree();
    assert!(tree
        .rows
        .iter()
        .filter(|row| row.order.is_some() && row.status != "schema_only")
        .all(|row| row.status == "applied"));
}

#[test]
fn weldment_members_project_as_their_own_folder_rows() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weldment_members = vec![cad_app::WeldmentMember {
            entity: EntityId(5),
            line: EntityId(6),
            size: 5.0,
            profile: None,
            end_trim: None,
        }];
    }
    let tree = core.mechanical_tree();
    let weldment = tree
        .rows
        .iter()
        .find(|row| row.kind == "weldment")
        .expect("weldment row");
    assert_eq!(weldment.token, "structural_member");
    assert_eq!(weldment.status, "ready");
    assert_eq!(weldment.value, Some(5.0));
    assert_eq!(weldment.members, vec![6]);
    assert_eq!(weldment.id, 5);
}

#[test]
fn weldment_end_caps_project_next_to_their_members() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weldment_members = vec![cad_app::WeldmentMember {
            entity: EntityId(5),
            line: EntityId(6),
            size: 5.0,
            profile: None,
            end_trim: None,
        }];
        controller.session.weldment_caps = vec![cad_app::WeldmentEndCap {
            entity: EntityId(7),
            member: EntityId(5),
            thickness: 3.0,
        }];
    }
    let tree = core.mechanical_tree();
    let rows: Vec<(&str, Option<f64>, Vec<u64>)> = tree
        .rows
        .iter()
        .filter(|row| row.kind == "weldment")
        .map(|row| (row.token.as_str(), row.value, row.members.clone()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("structural_member", Some(5.0), vec![6]),
            ("end_cap", Some(3.0), vec![5]),
        ]
    );
}

#[test]
fn weldment_gussets_project_as_their_own_rows() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weldment_members = vec![
            cad_app::WeldmentMember {
                entity: EntityId(5),
                line: EntityId(6),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
            cad_app::WeldmentMember {
                entity: EntityId(7),
                line: EntityId(8),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
        ];
        controller.session.weldment_gussets = vec![cad_app::WeldmentGusset {
            entity: EntityId(9),
            member_a: EntityId(5),
            member_b: EntityId(7),
            height: 40.0,
            thickness: 4.0,
        }];
    }
    let tree = core.mechanical_tree();
    let gusset = tree
        .rows
        .iter()
        .find(|row| row.token == "gusset")
        .expect("gusset row");
    assert_eq!(gusset.kind, "weldment");
    assert_eq!(gusset.value, Some(40.0));
    assert_eq!(gusset.parameters, 2);
    assert_eq!(gusset.members, vec![5, 7]);
}

#[test]
fn weld_beads_project_with_leg_and_member_members() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weldment_members = vec![
            cad_app::WeldmentMember {
                entity: EntityId(5),
                line: EntityId(6),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
            cad_app::WeldmentMember {
                entity: EntityId(7),
                line: EntityId(8),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
        ];
        controller.session.weldment_welds = vec![cad_app::WeldmentWeld {
            entity: EntityId(9),
            member_a: EntityId(5),
            member_b: EntityId(7),
            leg: 6.0,
            length: 40.0,
        }];
    }
    let tree = core.mechanical_tree();
    let weld = tree
        .rows
        .iter()
        .find(|row| row.token == "weld_bead")
        .expect("weld row");
    assert_eq!(weld.kind, "weldment");
    assert_eq!(weld.value, Some(6.0));
    assert_eq!(weld.parameters, 2);
    assert_eq!(weld.members, vec![5, 7]);
}

#[test]
fn weldment_cut_list_projects_grouped_rows() {
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".to_string(),
                visible: true,
            })
            .expect("layer");
        builder.insert_entity(body_entity(5, true)).expect("body");
        for (id, end) in [(1u128, 100.0), (2, 60.0)] {
            builder
                .insert_entity(DbEntity {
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
                            x: 0.0,
                            y: 0.0,
                            z: end,
                        },
                    },
                    draw_order: id as i64,
                })
                .expect("line");
        }
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("document")
            .drawing = Arc::new(builder.finish().expect("drawing"));
        controller.session.weldment_members = vec![
            cad_app::WeldmentMember {
                entity: EntityId(5),
                line: EntityId(1),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
            cad_app::WeldmentMember {
                entity: EntityId(5),
                line: EntityId(2),
                size: 5.0,
                profile: None,
                end_trim: None,
            },
        ];
    }
    let tree = core.mechanical_tree();
    let cut = tree
        .rows
        .iter()
        .find(|row| row.kind == "cutlist")
        .expect("cut-list row");
    assert_eq!(cut.token, "SQUARE 5");
    assert_eq!(cut.inputs, 2);
    assert_eq!(cut.value, Some(160.0));
}

#[test]
fn weldment_end_trims_project_as_their_own_rows() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weldment_members = vec![cad_app::WeldmentMember {
            entity: EntityId(5),
            line: EntityId(6),
            size: 5.0,
            profile: None,
            end_trim: Some(20.0),
        }];
    }
    let tree = core.mechanical_tree();
    let trim = tree
        .rows
        .iter()
        .find(|row| row.token == "end_trim")
        .expect("trim row");
    assert_eq!(trim.kind, "weldment");
    assert_eq!(trim.value, Some(20.0));
    assert_eq!(trim.members, vec![5]);
}

#[test]
fn a_multi_body_rollback_marks_only_the_matching_targets() {
    use cad_app::FeatureHistoryRow;

    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.feature_history = vec![
            FeatureHistoryRow {
                order: 0,
                operation: FeatureOperation::Extrude,
                target: EntityId(5),
                inputs: Vec::new(),
                value: Some(5.0),
                suppressed: false,
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::Extrude,
                target: EntityId(6),
                inputs: Vec::new(),
                value: Some(5.0),
                suppressed: false,
            },
        ];
        controller.session.feature_rollback = vec![cad_app::FeatureRollbackMark {
            target: EntityId(6),
            order: 0,
        }];
    }
    let tree = core.mechanical_tree();
    let rows: Vec<(u64, &str)> = tree
        .rows
        .iter()
        .filter(|row| row.kind == "feature" && row.status != "schema_only")
        .map(|row| (row.id, row.status))
        .collect();
    assert_eq!(rows, vec![(5, "applied"), (6, "rolled_back")]);
}

#[test]
fn weld_symbols_project_as_their_own_rows() {
    let core = tree_core();
    {
        let mut controller = core.controller.borrow_mut();
        controller.session.weld_symbols = vec![cad_app::WeldSymbol {
            member: EntityId(9),
            kind: "FILLET".into(),
            length: 40.0,
            angle: 45.0,
        }];
    }
    let tree = core.mechanical_tree();
    let symbol = tree
        .rows
        .iter()
        .find(|row| row.token == "weld_symbol")
        .expect("symbol row");
    assert_eq!(symbol.kind, "weldment");
    assert_eq!(symbol.value, Some(40.0));
    assert_eq!(symbol.members, vec![9]);
}
