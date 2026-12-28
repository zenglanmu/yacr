#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_suppressed_feature_hides_its_body_and_filters_downstream_rows() {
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
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::Shell,
                target: EntityId(5),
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
pub(crate) fn a_rollback_marker_marks_downstream_applied_rows() {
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
                target: EntityId(5),
                inputs: vec![EntityId(6)],
                value: Some(2.0),
                suppressed: false,
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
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
pub(crate) fn weldment_members_project_as_their_own_folder_rows() {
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
pub(crate) fn weldment_end_caps_project_next_to_their_members() {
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
pub(crate) fn weldment_gussets_project_as_their_own_rows() {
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
pub(crate) fn weld_beads_project_with_leg_and_member_members() {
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
pub(crate) fn weldment_cut_list_projects_grouped_rows() {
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
pub(crate) fn weldment_end_trims_project_as_their_own_rows() {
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
pub(crate) fn a_multi_body_rollback_marks_only_the_matching_targets() {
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
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
            },
            FeatureHistoryRow {
                order: 1,
                operation: FeatureOperation::Extrude,
                target: EntityId(6),
                inputs: Vec::new(),
                value: Some(5.0),
                suppressed: false,
                symmetric: false,
                opening: None,
                loft_closed: None,
                sweep_twist: None,
                sweep_twist_law: None,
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
pub(crate) fn weld_symbols_project_as_their_own_rows() {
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
