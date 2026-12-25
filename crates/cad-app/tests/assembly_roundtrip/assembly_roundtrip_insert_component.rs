#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::CommandOutcome;
use cad_domain::CadError;

/// The fixture block's stored base point; a non-zero base proves the transform
/// is `T(insertion) · Rz(rotation) · T(-base)` and not a bare translation.
const BASE: Point3 = Point3 {
    x: 1.0,
    y: 2.0,
    z: 3.0,
};

fn database_with_base_point(base: Point3) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_block(BlockDefinition {
            id: BlockId(10),
            entities: vec![EntityId(20)],
            dynamic_visibility: None,
        })
        .expect("block");
    builder
        .set_block_metadata(BlockId(10), "COMP_Z", base)
        .expect("metadata");
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(20),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(20),
            layer: LayerId(0),
            space: SpaceId::Block(BlockId(10)),
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 2.0,
                    y: 0.0,
                    z: 0.0,
                },
            },
            draw_order: 20,
        })
        .expect("member");
    builder.finish().expect("database")
}

fn controller_with(database: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database);
    controller
}

fn execute_with(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> Result<CommandOutcome, CadError> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

fn execute(
    controller: &mut HostController,
    payload: CommandPayload,
) -> Result<CommandOutcome, CadError> {
    execute_with(controller, CommandId::InsertComponent, payload)
}

fn component(
    name: Option<&str>,
    insertion: Point3,
    rotation_deg: f64,
    scale: f64,
) -> CommandPayload {
    CommandPayload::InsertComponent(cad_app::AssemblyInsertComponent {
        name: name.map(str::to_string),
        insertion,
        rotation_deg,
        scale,
    })
}

fn assert_point_close(actual: Point3, expected: Point3, what: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{what}: got {actual:?}, expected {expected:?}"
    );
}

fn placed_point(controller: &HostController, outcome: &CommandOutcome, point: Point3) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("the stored reference");
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => transform.apply_point(point),
        other => panic!("expected an INSERT, got {other:?}"),
    }
}

#[test]
pub(crate) fn insert_component_places_the_base_point_at_the_xyz_insertion_and_rotation() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let document = controller.document_id;
    let depth_before = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let outcome = execute(
        &mut controller,
        component(
            Some("COMP_Z"),
            Point3 {
                x: 5.0,
                y: 6.0,
                z: 7.0,
            },
            90.0,
            1.0,
        ),
    )
    .expect("Z+ROTATE component");
    assert_eq!(outcome.objects.len(), 1, "one reference entity");
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert_eq!(
        controller
            .application
            .history
            .get(&document)
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        depth_before + 1,
        "one undo step"
    );
    // `T(5,6,7) · Rz(90) · T(-base)`: the stored base point lands on the
    // insertion point and a block-internal offset rotates in the XY plane.
    assert_point_close(
        placed_point(&controller, &outcome, BASE),
        Point3 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
        },
        "base point to insertion",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 2.0,
                z: 3.0,
            },
        ),
        Point3 {
            x: 5.0,
            y: 7.0,
            z: 7.0,
        },
        "block offset rotated 90 degrees",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 7.0,
            y: 5.0,
            z: 4.0,
        },
        "block origin corner",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 7.0,
            y: 7.0,
            z: 4.0,
        },
        "member end",
    );

    let entity_id = EntityId(outcome.objects[0].0);
    execute_with(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert!(
        controller
            .drawing()
            .expect("drawing")
            .entity(entity_id)
            .is_none(),
        "undo removes the one reference"
    );
    assert_eq!(
        controller
            .application
            .history
            .get(&document)
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        depth_before,
        "undo pops the one transaction"
    );
}

#[test]
pub(crate) fn insert_component_z_only_and_legacy_forms_match_the_block_transform() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let outcome = execute(
        &mut controller,
        component(
            Some("COMP_Z"),
            Point3 {
                x: 5.0,
                y: 6.0,
                z: 7.0,
            },
            0.0,
            1.0,
        ),
    )
    .expect("Z-only component");
    assert_point_close(
        placed_point(&controller, &outcome, BASE),
        Point3 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
        },
        "Z-only base point",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 4.0,
            y: 4.0,
            z: 4.0,
        },
        "Z-only block origin corner",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 6.0,
            y: 4.0,
            z: 4.0,
        },
        "Z-only member end",
    );

    // The legacy `INSERTCOMPONENT <name> <x> <y>` payload (z = 0, rotation = 0)
    // keeps the original plan-placement transform.
    let legacy = execute(
        &mut controller,
        component(
            Some("COMP_Z"),
            Point3 {
                x: 5.0,
                y: 6.0,
                z: 0.0,
            },
            0.0,
            1.0,
        ),
    )
    .expect("legacy component");
    assert_point_close(
        placed_point(&controller, &legacy, BASE),
        Point3 {
            x: 5.0,
            y: 6.0,
            z: 0.0,
        },
        "legacy base point",
    );
    assert_point_close(
        placed_point(
            &controller,
            &legacy,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 4.0,
            y: 4.0,
            z: -3.0,
        },
        "legacy block origin corner",
    );

    // Bare INSERTCOMPONENT (payload None) still inserts the first block at the
    // origin with zero rotation.
    let bare = execute(&mut controller, CommandPayload::None).expect("bare component");
    assert_point_close(
        placed_point(&controller, &bare, BASE),
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        "bare base point at origin",
    );
    assert_point_close(
        placed_point(
            &controller,
            &bare,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: -1.0,
            y: -2.0,
            z: -3.0,
        },
        "bare block is not rotated",
    );

    let inserts = controller
        .drawing()
        .expect("drawing")
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .count();
    assert_eq!(inserts, 3, "three component references placed");
}

#[test]
pub(crate) fn insert_component_refuses_non_finite_placements_and_unknown_blocks_without_writing() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let document = controller.document_id;
    let entity_count = controller.drawing().expect("drawing").entity_count();
    let depth_before = controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let insertion = Point3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let cases = [
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: f64::NAN,
                    y: 0.0,
                    z: 0.0,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: 0.0,
                    y: f64::INFINITY,
                    z: 0.0,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(
                Some("COMP_Z"),
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: f64::NAN,
                },
                0.0,
                1.0,
            ),
            "insertcomponent.invalid",
        ),
        (
            component(Some("COMP_Z"), insertion, f64::NAN, 1.0),
            "insertcomponent.rotation",
        ),
        (
            component(Some("COMP_Z"), insertion, f64::INFINITY, 1.0),
            "insertcomponent.rotation",
        ),
        (
            component(Some("COMP_Z"), insertion, 1.0e6 + 1.0, 1.0),
            "insert.invalid_rotation",
        ),
        (
            component(Some("MISSING"), insertion, 0.0, 1.0),
            "insertcomponent.no_block",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, 0.0),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, -1.0),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, f64::NAN),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, f64::INFINITY),
            "insertcomponent.scale",
        ),
        (
            component(Some("COMP_Z"), insertion, 0.0, 1.0e6 + 1.0),
            "insert.scale_too_large",
        ),
    ];
    for (payload, code) in cases {
        let error = execute(&mut controller, payload).unwrap_err();
        match error {
            CadError::InvalidInput(message) => {
                assert!(message.contains(code), "expected {code}, got {message}")
            }
            other => panic!("expected InvalidInput({code}), got {other:?}"),
        }
        assert_eq!(
            controller.drawing().expect("drawing").entity_count(),
            entity_count,
            "{code} must not write"
        );
        assert_eq!(
            controller
                .application
                .history
                .get(&document)
                .map(|history| history.undo_depth())
                .unwrap_or(0),
            depth_before,
            "{code} must not record undo"
        );
    }
}

#[test]
pub(crate) fn insert_component_applies_uniform_scale_about_the_base_point() {
    let mut controller = controller_with(database_with_base_point(BASE));
    let insertion = Point3 {
        x: 5.0,
        y: 6.0,
        z: 7.0,
    };
    // `T(5,6,7) · Rz(90) · S(2) · T(-base)`: the scale is uniform, in block
    // axes, and applied about the base point before the rotation and insertion.
    let outcome = execute(
        &mut controller,
        component(Some("COMP_Z"), insertion, 90.0, 2.0),
    )
    .expect("scaled component");
    assert_point_close(
        placed_point(&controller, &outcome, BASE),
        insertion,
        "scaled base point to insertion",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 2.0,
                z: 3.0,
            },
        ),
        Point3 {
            x: 5.0,
            y: 8.0,
            z: 7.0,
        },
        "block offset doubled then rotated 90 degrees",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 9.0,
            y: 8.0,
            z: 1.0,
        },
        "member end scaled then rotated",
    );
    assert_point_close(
        placed_point(
            &controller,
            &outcome,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 9.0,
            y: 4.0,
            z: 1.0,
        },
        "block origin corner scaled then rotated",
    );

    // Explicit `SCALE 1` is the same placement as the legacy payload.
    let flat = Point3 {
        x: 5.0,
        y: 6.0,
        z: 0.0,
    };
    let explicit_one = execute(&mut controller, component(Some("COMP_Z"), flat, 0.0, 1.0))
        .expect("unit scale component");
    assert_point_close(
        placed_point(
            &controller,
            &explicit_one,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 4.0,
            y: 4.0,
            z: -3.0,
        },
        "SCALE 1 matches the legacy block origin corner",
    );
    assert_point_close(
        placed_point(
            &controller,
            &explicit_one,
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        Point3 {
            x: 6.0,
            y: 4.0,
            z: -3.0,
        },
        "SCALE 1 matches the legacy member end",
    );
}
