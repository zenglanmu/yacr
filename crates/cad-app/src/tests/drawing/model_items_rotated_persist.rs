//! Persisted `DRAWVIEW ... ROTATE <deg>` records
//! (`tables/drawing-view-rotations.json`, `.ymodel` minor 99): the rotated
//! projected-view record round-trips through a saved snapshot, is restored on
//! install, drives `DRAWMODELITEMS` after reopen exactly like before the save,
//! and is cleared by close/new. A document without rotations writes no table;
//! malformed rows and non-finite values are refused.

use super::*;
use crate::host::HostController;
use crate::PersistenceState;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, TableKind};
use std::sync::Arc;

fn host_with_line() -> HostController {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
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
            draw_order: 10,
        })
        .unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    host
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CommandOutcome {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn make_drawing_and_front_view(controller: &mut HostController, rotate: Option<f64>) {
    execute(controller, CommandId::MakeDrawing, CommandPayload::None);
    execute(
        controller,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate,
            hidden: false,
        }),
    );
}

fn layout_of(controller: &HostController) -> LayoutId {
    match controller.session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn layer_by_name(controller: &HostController, name: &str) -> LayerId {
    controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .drawing
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn view_copy(controller: &HostController, layer: LayerId) -> EntityId {
    controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .drawing
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .expect("missing view copy")
        .id
}

fn run_draw_model_items(
    controller: &mut HostController,
    layout: LayoutId,
    copy: EntityId,
) -> Vec<SemanticGeometry> {
    controller.session.active_space = SpaceId::Paper(layout);
    let document = controller.document_id;
    controller.session.selection.replace([SelectionRef {
        document,
        entity: copy,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = execute(controller, CommandId::DrawModelItems, CommandPayload::None);
    let drawing = &controller.application.workspace.documents[&document].drawing;
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing
                .entity(EntityId(object.0))
                .expect("written entity")
                .geometry
                .clone()
        })
        .collect()
}

#[test]
fn rotated_view_record_survives_snapshot_and_reinstall() {
    let mut source_host = host_with_line();
    make_drawing_and_front_view(&mut source_host, Some(90.0));
    let layout = layout_of(&source_host);
    let front_layer = layer_by_name(&source_host, "VIEW_FRONT");
    let copy = view_copy(&source_host, front_layer);
    let document = source_host.document_id;
    assert_eq!(
        source_host
            .application
            .drawing_view_rotations
            .get(&(document, layout, front_layer))
            .copied(),
        Some((90.0, (5.0, 0.0)))
    );

    let snapshot = source_host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .expect("rotation rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["layout"], serde_json::json!(layout.0 as u64));
    assert_eq!(rows[0]["layer"], serde_json::json!(front_layer.0 as u64));
    assert_eq!(rows[0]["degrees"].as_f64(), Some(90.0));
    assert_eq!(
        rows[0]["center"],
        serde_json::json!([5.0, 0.0]),
        "the pre-rotation projected bounds centre is persisted"
    );

    let before_save = run_draw_model_items(&mut source_host, layout, copy);

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank reopened");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("rotated-view.ymodel".into()),
        )
        .expect("install");
    assert_eq!(
        reopened
            .application
            .drawing_view_rotations
            .get(&(reopened.document_id, layout, front_layer))
            .copied(),
        Some((90.0, (5.0, 0.0))),
        "install restores the record into the application map"
    );
    let after_open = run_draw_model_items(&mut reopened, layout, copy);
    assert_eq!(
        after_open, before_save,
        "DRAWMODELITEMS after reopen matches the pre-save rotated projection"
    );
    assert!(
        before_save.iter().any(|geometry| matches!(
            geometry,
            SemanticGeometry::Text { text, .. } if text == "10.00"
        )),
        "the true model measurement is preserved"
    );

    let mut unrotated = host_with_line();
    make_drawing_and_front_view(&mut unrotated, None);
    let unrotated_layout = layout_of(&unrotated);
    let unrotated_copy = view_copy(&unrotated, layer_by_name(&unrotated, "VIEW_FRONT"));
    let plain = run_draw_model_items(&mut unrotated, unrotated_layout, unrotated_copy);
    assert_ne!(
        before_save, plain,
        "the reopened result uses the persisted rotation, not the old projection"
    );
}

#[test]
fn without_rotation_records_no_table_is_written() {
    let mut host = host_with_line();
    make_drawing_and_front_view(&mut host, None);
    assert!(host.application.drawing_view_rotations.is_empty());
    let snapshot = host.snapshot_document().expect("snapshot");
    assert!(snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .is_none());

    let mut other_document_only =
        HostController::with_blank_document([800.0, 600.0]).expect("blank");
    other_document_only
        .application
        .drawing_view_rotations
        .insert(
            (DocumentId(99), LayoutId(0), LayerId(0)),
            (30.0, (1.0, 2.0)),
        );
    let snapshot = other_document_only.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(TableKind::DrawingViewRotations)
            .is_none(),
        "rows of another document are filtered out"
    );
}

#[test]
fn rotation_rows_are_sorted_and_filtered_to_the_current_document() {
    let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = host.document_id;
    for (doc, layout, layer, degrees, center) in [
        (DocumentId(99), LayoutId(0), LayerId(0), 10.0, (7.0, 8.0)),
        (document, LayoutId(2), LayerId(9), 45.0, (1.0, 2.0)),
        (document, LayoutId(1), LayerId(7), 30.0, (3.0, 4.0)),
        (document, LayoutId(2), LayerId(1), 60.0, (5.0, 6.0)),
    ] {
        host.application
            .drawing_view_rotations
            .insert((doc, layout, layer), (degrees, center));
    }
    let snapshot = host.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .expect("rotation rows");
    let expected = vec![
        serde_json::json!({"layout": 1, "layer": 7, "degrees": 30.0, "center": [3.0, 4.0]}),
        serde_json::json!({"layout": 2, "layer": 1, "degrees": 60.0, "center": [5.0, 6.0]}),
        serde_json::json!({"layout": 2, "layer": 9, "degrees": 45.0, "center": [1.0, 2.0]}),
    ];
    assert_eq!(rows, expected.as_slice());
}

#[test]
fn malformed_rotation_rows_are_refused_on_install() {
    let base = HostController::with_blank_document([800.0, 600.0])
        .expect("blank")
        .snapshot_document()
        .expect("snapshot");
    let cases: Vec<(&str, Vec<serde_json::Value>, &str)> = vec![
        (
            "missing center",
            vec![serde_json::json!({"layout": 1, "layer": 2, "degrees": 90.0})],
            "center",
        ),
        (
            "missing layout",
            vec![serde_json::json!({"layer": 2, "degrees": 90.0, "center": [0.0, 0.0]})],
            "layout",
        ),
        (
            "non-numeric degrees",
            vec![
                serde_json::json!({"layout": 1, "layer": 2, "degrees": null, "center": [0.0, 0.0]}),
            ],
            "degrees",
        ),
        (
            "center is one number",
            vec![serde_json::json!({"layout": 1, "layer": 2, "degrees": 90.0, "center": [0.0]})],
            "center",
        ),
        (
            "center x is not numeric",
            vec![
                serde_json::json!({"layout": 1, "layer": 2, "degrees": 90.0, "center": ["x", 0.0]}),
            ],
            "center x",
        ),
        (
            "unknown key",
            vec![serde_json::json!({
                "layout": 1,
                "layer": 2,
                "degrees": 90.0,
                "center": [0.0, 0.0],
                "extra": 1
            })],
            "unknown key",
        ),
        (
            "duplicate layout/layer",
            vec![
                serde_json::json!({"layout": 1, "layer": 2, "degrees": 90.0, "center": [0.0, 0.0]}),
                serde_json::json!({"layout": 1, "layer": 2, "degrees": 30.0, "center": [5.0, 0.0]}),
            ],
            "duplicate",
        ),
    ];
    for (label, rows, fragment) in cases {
        let mut snapshot = base.clone();
        snapshot.tables.set(TableKind::DrawingViewRotations, rows);
        let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        let error = reopened
            .install_snapshot(
                &snapshot,
                PersistenceState::untitled(),
                Some("bad-rotations.ymodel".into()),
            )
            .expect_err("a malformed rotation row is refused");
        let message = format!("{error}");
        assert!(
            message.contains("drawing.view_rotation_row"),
            "{label}: {message}"
        );
        assert!(message.contains(fragment), "{label}: {message}");
        assert!(
            reopened.application.drawing_view_rotations.is_empty(),
            "{label}: the refused archive leaves the map unchanged"
        );
    }
}

#[test]
fn non_finite_rotation_records_are_refused_on_save() {
    for (label, record) in [
        ("nan degrees", (f64::NAN, (0.0, 0.0))),
        ("inf center", (30.0, (f64::INFINITY, 0.0))),
        ("nan center", (30.0, (0.0, f64::NAN))),
    ] {
        let mut host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        host.application
            .drawing_view_rotations
            .insert((host.document_id, LayoutId(1), LayerId(2)), record);
        let error = host
            .snapshot_document()
            .expect_err("a non-finite rotation record is refused");
        let message = format!("{error}");
        assert!(
            message.contains("drawing.view_rotation_row"),
            "{label}: {message}"
        );
        assert!(message.contains("not finite"), "{label}: {message}");
    }
}

#[test]
fn close_and_new_clear_persisted_view_rotations() {
    let mut source_host = host_with_line();
    make_drawing_and_front_view(&mut source_host, Some(90.0));
    let snapshot = source_host.snapshot_document().expect("snapshot");

    let mut closed = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    closed
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("close".into()),
        )
        .expect("install");
    assert_eq!(closed.application.drawing_view_rotations.len(), 1);
    closed.close_document().expect("close");
    assert!(closed.application.drawing_view_rotations.is_empty());

    let mut fresh = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    fresh
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("new".into()))
        .expect("install");
    assert_eq!(fresh.application.drawing_view_rotations.len(), 1);
    fresh.new_blank_document().expect("new");
    assert!(fresh.application.drawing_view_rotations.is_empty());
}
