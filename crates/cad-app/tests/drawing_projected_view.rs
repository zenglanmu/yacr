//! `DRAWVIEW FRONT`: a second paper viewport plus its projected layer copies,
//! persisted and restored on open.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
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
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

fn database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // A 100 x 60 x 40 wireframe box.
    for (index, (a, c)) in [
        ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        ([100.0, 0.0, 0.0], [100.0, 60.0, 0.0]),
        ([100.0, 60.0, 0.0], [0.0, 60.0, 0.0]),
        ([0.0, 60.0, 0.0], [0.0, 0.0, 0.0]),
        ([0.0, 0.0, 40.0], [100.0, 0.0, 40.0]),
        ([100.0, 0.0, 40.0], [100.0, 60.0, 40.0]),
        ([100.0, 60.0, 40.0], [0.0, 60.0, 40.0]),
        ([0.0, 60.0, 40.0], [0.0, 0.0, 40.0]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, 40.0]),
        ([100.0, 0.0, 0.0], [100.0, 0.0, 40.0]),
        ([100.0, 60.0, 0.0], [100.0, 60.0, 40.0]),
        ([0.0, 60.0, 0.0], [0.0, 60.0, 40.0]),
    ]
    .iter()
    .enumerate()
    {
        b.insert_entity(line(index as u128 + 1, *a, *c)).unwrap();
    }
    b.finish().unwrap()
}

fn run(controller: &mut HostController, id: CommandId, payload: CommandPayload) {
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
        .expect("drawing command");
}

#[test]
fn drawview_front_adds_a_second_viewport_and_projected_layer_and_survives_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::DrawView,
        CommandPayload::DrawingView("FRONT".into()),
    );
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    assert!(!layout.viewports[1].layer_overrides.is_empty());
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("projected layer");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top projection layer");
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&front_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&top_layer.id),
        Some(&true)
    );
    assert_eq!(layout.viewports[0].layer_overrides.get(&top_layer.id), None);
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&front_layer.id),
        Some(&true)
    );
    let projected = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id || entity.layer == top_layer.id)
        .count();
    assert_eq!(
        projected, 16,
        "8 top + 8 front lines (edge-on lines skipped)"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("views".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    assert!(drawing.layers().any(|layer| layer.name == "VIEW_FRONT"));
    assert!(drawing.layers().any(|layer| layer.name == "VIEW_TOP"));
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer.0 != 0)
            .count(),
        16
    );
}

#[test]
fn a_second_projected_view_is_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    run(
        &mut controller,
        CommandId::DrawView,
        CommandPayload::DrawingView("FRONT".into()),
    );
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::DrawingView("RIGHT".into()),
            },
        )
        .expect_err("only one projected view");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
}

/// The `VIEW_<direction>` copies' paper-space extent (width, height).
fn projected_extent(drawing: &cad_db::DrawingDatabase, layer_name: &str) -> (f64, f64) {
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)
        .unwrap_or_else(|| panic!("missing {layer_name}"));
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for entity in drawing.entities().filter(|entity| entity.layer == layer.id) {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            continue;
        };
        for point in [start, end] {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
        }
    }
    (max[0] - min[0], max[1] - min[1])
}

#[test]
fn every_supported_orthographic_direction_projects_on_its_own_axes() {
    // The 100 × 60 × 40 box: right/left span y=60, back spans x=100, bottom spans
    // the plan 100 × 60, and every one keeps the 40-unit height or depth.
    for (direction, layer_name, extent) in [
        ("RIGHT", "VIEW_RIGHT", (60.0, 40.0)),
        ("LEFT", "VIEW_LEFT", (60.0, 40.0)),
        ("BACK", "VIEW_BACK", (100.0, 40.0)),
        ("BOTTOM", "VIEW_BOTTOM", (100.0, 60.0)),
    ] {
        let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("document")
            .drawing = Arc::new(database());
        run(
            &mut controller,
            CommandId::MakeDrawing,
            CommandPayload::None,
        );
        run(
            &mut controller,
            CommandId::DrawView,
            CommandPayload::DrawingView(direction.into()),
        );
        let drawing = controller.drawing().expect("drawing");
        let layout = drawing.layouts().next().expect("sheet");
        assert_eq!(layout.viewports.len(), 2, "{direction}");
        assert!(
            drawing.layers().any(|layer| layer.name == "VIEW_TOP"),
            "{direction}: the plan copy stays"
        );
        let (width, height) = projected_extent(drawing.as_ref(), layer_name);
        assert!(
            (width - extent.0).abs() < 1e-9 && (height - extent.1).abs() < 1e-9,
            "{direction}: expected {extent:?}, got ({width}, {height})"
        );
    }
}

#[test]
fn drawview_standard_adds_three_layers_viewports_and_extents_in_one_undo() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let before_undo = controller.application.history[&document].undo_depth();
    run(
        &mut controller,
        CommandId::DrawView,
        CommandPayload::DrawingView("STANDARD".into()),
    );
    let drawing = controller.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "top + front + right viewports");
    let layer = |name: &str| {
        drawing
            .layers()
            .find(|layer| layer.name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    let top = layer("VIEW_TOP");
    let front = layer("VIEW_FRONT");
    let right = layer("VIEW_RIGHT");
    // Deterministic, non-overlapping paper layout: top upper-left, front
    // lower-left, right full-height on the right.
    let bounds = |viewport: &cad_db::PaperViewport| {
        let min = viewport
            .clip
            .iter()
            .fold([f64::INFINITY; 2], |m, p| [m[0].min(p.x), m[1].min(p.y)]);
        let max = viewport.clip.iter().fold([f64::NEG_INFINITY; 2], |m, p| {
            [m[0].max(p.x), m[1].max(p.y)]
        });
        (min, max)
    };
    for (viewport, expected) in [
        (&layout.viewports[0], ([30.0, 118.0], [150.0, 190.0])),
        (&layout.viewports[1], ([30.0, 60.0], [150.0, 110.0])),
        (&layout.viewports[2], ([160.0, 60.0], [277.0, 190.0])),
    ] {
        let (min, max) = bounds(viewport);
        assert_eq!(min, expected.0, "clip min");
        assert_eq!(max, expected.1, "clip max");
    }
    // Each viewport shows exactly its own layer (the other two are frozen).
    assert_eq!(layout.viewports[0].layer_overrides.get(&top.id), None);
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&front.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&right.id),
        Some(&true)
    );
    assert_eq!(layout.viewports[1].layer_overrides.get(&front.id), None);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&top.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&right.id),
        Some(&true)
    );
    assert_eq!(layout.viewports[2].layer_overrides.get(&right.id), None);
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&top.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&front.id),
        Some(&true)
    );
    // Per-direction paper extents of the 100 × 60 × 40 box.
    for (name, expected) in [
        ("VIEW_TOP", (100.0, 60.0)),
        ("VIEW_FRONT", (100.0, 40.0)),
        ("VIEW_RIGHT", (60.0, 40.0)),
    ] {
        let (width, height) = projected_extent(drawing.as_ref(), name);
        assert!(
            (width - expected.0).abs() < 1e-9 && (height - expected.1).abs() < 1e-9,
            "{name}: expected {expected:?}, got ({width}, {height})"
        );
    }
    let projected = drawing
        .entities()
        .filter(|entity| {
            entity.layer == top.id || entity.layer == front.id || entity.layer == right.id
        })
        .count();
    assert_eq!(projected, 24, "8 top + 8 front + 8 right lines");
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo + 1,
        "the three views are one undo entry"
    );

    // One undo removes all three layers and restores the single sheet view.
    run(&mut controller, CommandId::Undo, CommandPayload::None);
    let drawing = controller.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 1, "the sheet view comes back alone");
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
    assert!(!drawing.entities().any(|entity| entity.layer == top.id
        || entity.layer == front.id
        || entity.layer == right.id));
}
