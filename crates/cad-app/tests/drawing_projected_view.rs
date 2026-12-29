//! `DRAWVIEW FRONT`: a second paper viewport plus its projected layer copies,
//! persisted and restored on open.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, DrawingViewInput, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn drawview(direction: &str, scale: f64) -> CommandPayload {
    CommandPayload::DrawingView(DrawingViewInput {
        direction: direction.into(),
        scale,
        rotate: None,
        hidden: false,
    })
}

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

fn controller_with_drawing() -> HostController {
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
    controller
}

/// The centre of a viewport's paper clip, as `(x, y)`.
fn paper_center(viewport: &cad_db::PaperViewport) -> (f64, f64) {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for point in &viewport.clip {
        min[0] = min[0].min(point.x);
        min[1] = min[1].min(point.y);
        max[0] = max[0].max(point.x);
        max[1] = max[1].max(point.y);
    }
    ((min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5)
}

/// The stored paper→model transform maps the clip centre to the model centre
/// of the projected copies, so scaling keeps the view centred.
fn centred_on_clip(viewport: &cad_db::PaperViewport, model_center: (f64, f64)) -> bool {
    let (paper_x, paper_y) = paper_center(viewport);
    let mapped = viewport.model_to_paper.apply_point(Point3 {
        x: paper_x,
        y: paper_y,
        z: 0.0,
    });
    (mapped.x - model_center.0).abs() < 1e-9 && (mapped.y - model_center.1).abs() < 1e-9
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
    run(&mut source, CommandId::DrawView, drawview("FRONT", 1.0));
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
fn a_duplicate_projected_direction_is_refused_by_name() {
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
    run(&mut controller, CommandId::DrawView, drawview("FRONT", 1.0));
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport: controller.viewport_id,
                payload: drawview("FRONT", 1.0),
            },
        )
        .expect_err("a repeated projected direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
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
            drawview(direction, 1.0),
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
        drawview("STANDARD", 1.0),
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

#[test]
fn drawview_front_scale_scales_only_the_side_viewport_and_keeps_centering() {
    let mut base = controller_with_drawing();
    run(&mut base, CommandId::DrawView, drawview("FRONT", 1.0));
    let base_drawing = base.drawing().expect("drawing");
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    let mut base_geometry: Vec<_> = base_drawing
        .entities()
        .filter(|entity| entity.layer.0 != 0)
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect();
    base_geometry.sort_by_key(|(id, _)| id.0);

    // The stored `model_to_paper` is a paper→model map, so doubling the
    // paper-per-model scale halves its diagonal; the view stays centred on the
    // clip and the top viewport keeps the untouched default fit.
    for (scale, stored_factor) in [(2.0_f64, 0.5_f64), (0.5_f64, 2.0_f64)] {
        let mut scaled = controller_with_drawing();
        run(&mut scaled, CommandId::DrawView, drawview("FRONT", scale));
        let drawing = scaled.drawing().expect("drawing");
        let layout = drawing.layouts().next().expect("sheet");
        assert_eq!(layout.viewports.len(), 2, "SCALE {scale}: top + front");
        assert_eq!(
            layout.viewports[0].model_to_paper, base_layout.viewports[0].model_to_paper,
            "SCALE {scale} leaves the top viewport at the default scale"
        );
        let base_matrix = base_layout.viewports[1].model_to_paper.matrix;
        let scaled_matrix = layout.viewports[1].model_to_paper.matrix;
        assert!(
            (scaled_matrix[0][0] - base_matrix[0][0] * stored_factor).abs() < 1e-12,
            "SCALE {scale}: x scale {} vs {}",
            scaled_matrix[0][0],
            base_matrix[0][0] * stored_factor
        );
        assert!(
            (scaled_matrix[1][1] - base_matrix[1][1] * stored_factor).abs() < 1e-12,
            "SCALE {scale}: y scale {} vs {}",
            scaled_matrix[1][1],
            base_matrix[1][1] * stored_factor
        );
        assert!(
            centred_on_clip(&layout.viewports[1], (50.0, 20.0)),
            "SCALE {scale}: the side view stays centred on its clip"
        );
        let mut geometry: Vec<_> = drawing
            .entities()
            .filter(|entity| entity.layer.0 != 0)
            .map(|entity| (entity.id, entity.geometry.clone()))
            .collect();
        geometry.sort_by_key(|(id, _)| id.0);
        assert_eq!(
            geometry, base_geometry,
            "SCALE {scale}: the projected copies keep their model-space coordinates"
        );
    }
}

#[test]
fn drawview_standard_scale_scales_all_three_viewports_and_keeps_centering() {
    let mut base = controller_with_drawing();
    run(&mut base, CommandId::DrawView, drawview("STANDARD", 1.0));
    let base_drawing = base.drawing().expect("drawing");
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    let mut base_geometry: Vec<_> = base_drawing
        .entities()
        .filter(|entity| entity.layer.0 != 0)
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect();
    base_geometry.sort_by_key(|(id, _)| id.0);

    let mut scaled = controller_with_drawing();
    run(&mut scaled, CommandId::DrawView, drawview("STANDARD", 2.0));
    let drawing = scaled.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "top + front + right");
    let centers = [(50.0, 30.0), (50.0, 20.0), (30.0, 20.0)];
    for (index, center) in centers.iter().enumerate() {
        let base_matrix = base_layout.viewports[index].model_to_paper.matrix;
        let scaled_matrix = layout.viewports[index].model_to_paper.matrix;
        assert!(
            (scaled_matrix[0][0] - base_matrix[0][0] * 0.5).abs() < 1e-12,
            "viewport {index}: x scale {} vs {}",
            scaled_matrix[0][0],
            base_matrix[0][0] * 0.5
        );
        assert!(
            (scaled_matrix[1][1] - base_matrix[1][1] * 0.5).abs() < 1e-12,
            "viewport {index}: y scale {} vs {}",
            scaled_matrix[1][1],
            base_matrix[1][1] * 0.5
        );
        assert!(
            centred_on_clip(&layout.viewports[index], *center),
            "viewport {index}: the view stays centred on its clip"
        );
    }
    let mut geometry: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer.0 != 0)
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect();
    geometry.sort_by_key(|(id, _)| id.0);
    assert_eq!(
        geometry, base_geometry,
        "STANDARD SCALE 2: the projected copies keep their model-space coordinates"
    );
}

#[test]
fn drawview_refuses_an_out_of_range_scale_by_name() {
    for scale in [0.0, -1.0, f64::NAN, f64::INFINITY, 1000.5] {
        let mut controller = controller_with_drawing();
        let document = controller.document_id;
        let error = controller
            .application
            .execute(
                &mut controller.session,
                Command {
                    schema_version: 1,
                    id: CommandId::DrawView,
                    document,
                    viewport: controller.viewport_id,
                    payload: drawview("FRONT", scale),
                },
            )
            .expect_err("out-of-range scale");
        assert!(
            format!("{error}").contains("drawing.view_scale"),
            "scale {scale}: {error}"
        );
        let drawing = controller.drawing().expect("drawing");
        let layout = drawing.layouts().next().expect("sheet");
        assert_eq!(
            layout.viewports.len(),
            1,
            "scale {scale}: the sheet view is left alone"
        );
    }
    // The upper bound itself is accepted.
    let mut controller = controller_with_drawing();
    run(
        &mut controller,
        CommandId::DrawView,
        drawview("FRONT", 1000.0),
    );
    let drawing = controller.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "SCALE 1000 is within range");
}

/// One XY-plane circle and one XY-plane arc: the projected copies are a top
/// CIRCLE/ARC pair and an edge-on FRONT LINE pair.
fn curved_database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 5.0,
        },
        draw_order: 1,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(2),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(2),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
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
            radius: 3.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        draw_order: 2,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn drawview_projects_circles_and_arcs_and_survives_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(curved_database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(&mut source, CommandId::DrawView, drawview("FRONT", 1.0));
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("front layer");

    let mut top_rows: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .cloned()
        .collect();
    top_rows.sort_by_key(|entity| entity.id.0);
    assert_eq!(top_rows.len(), 2, "top CIRCLE + top ARC");
    assert!(matches!(
        &top_rows[0].geometry,
        SemanticGeometry::Circle {
            center,
            normal,
            radius
        } if (center.x - 10.0).abs() < 1e-9
            && (center.y - 20.0).abs() < 1e-9
            && normal.z.abs() > 1.0 - 1e-9
            && (*radius - 5.0).abs() < 1e-9
    ));
    assert!(matches!(
        &top_rows[1].geometry,
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep
        } if center.x.abs() < 1e-9
            && center.y.abs() < 1e-9
            && normal.z.abs() > 1.0 - 1e-9
            && (*radius - 3.0).abs() < 1e-9
            && start.abs() < 1e-9
            && (*sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9
    ));

    let front_lines: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => ((start.x, start.y), (end.x, end.y)),
            other => panic!("front copy is not a LINE: {other:?}"),
        })
        .collect();
    assert_eq!(front_lines.len(), 2, "two edge-on LINE copies");
    let has_segment = |a: (f64, f64), b: (f64, f64)| {
        front_lines.iter().any(|(start, end)| {
            let forward = (start.0 - a.0).abs() < 1e-9
                && (start.1 - a.1).abs() < 1e-9
                && (end.0 - b.0).abs() < 1e-9
                && (end.1 - b.1).abs() < 1e-9;
            let backward = (start.0 - b.0).abs() < 1e-9
                && (start.1 - b.1).abs() < 1e-9
                && (end.0 - a.0).abs() < 1e-9
                && (end.1 - a.1).abs() < 1e-9;
            forward || backward
        })
    };
    assert!(
        has_segment((5.0, 0.0), (15.0, 0.0)),
        "circle diameter line: {front_lines:?}"
    );
    assert!(
        has_segment((0.0, 0.0), (3.0, 0.0)),
        "arc span line: {front_lines:?}"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-curves".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("reopened top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("reopened front layer");
    assert!(drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (*radius - 5.0).abs() < 1e-9
        )));
    assert!(drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Arc { radius, .. } if (*radius - 3.0).abs() < 1e-9
        )));
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer == front_layer.id)
            .count(),
        2,
        "the two projected LINE copies survive the round trip"
    );
}

/// One XY-plane full ellipse: the projected copies are a top ELLIPSE and an
/// edge-on FRONT LINE.
fn ellipse_database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbEllipse".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Ellipse {
            center: Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: 8.0,
                y: 0.0,
                z: 0.0,
            },
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        draw_order: 1,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn drawview_projects_an_ellipse_and_survives_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(ellipse_database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(&mut source, CommandId::DrawView, drawview("FRONT", 1.0));
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("front layer");
    let top: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .collect();
    assert_eq!(top.len(), 1, "top ellipse copy");
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    match &top[0].geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert!(
                (center.x - 10.0).abs() < 1e-9
                    && (center.y - 20.0).abs() < 1e-9
                    && center.z.abs() < 1e-9,
                "top center {center:?}"
            );
            assert!(
                normal.x.abs() < 1e-9 && normal.y.abs() < 1e-9 && normal.z.abs() > 1.0 - 1e-9,
                "top normal {normal:?}"
            );
            assert!(
                (major_axis.x - 8.0).abs() < 1e-9
                    && major_axis.y.abs() < 1e-9
                    && major_axis.z.abs() < 1e-9,
                "top major axis {major_axis:?}"
            );
            assert!((*ratio - 0.5).abs() < 1e-9, "top ratio {ratio}");
            assert!(
                start.abs() < 1e-9 && (*sweep - std::f64::consts::TAU).abs() < 1e-9,
                "top parameter range {start} {sweep}"
            );
        }
        other => panic!("top copy is not an ELLIPSE: {other:?}"),
    }
    let front: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .collect();
    assert_eq!(front.len(), 1, "front line copy");
    assert_eq!(front[0].object.type_key, "AcDbLine");
    match &front[0].geometry {
        SemanticGeometry::Line { start, end } => {
            let mut xs = [start.x, end.x];
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                (xs[0] - 2.0).abs() < 1e-9
                    && (xs[1] - 18.0).abs() < 1e-9
                    && start.y.abs() < 1e-9
                    && end.y.abs() < 1e-9,
                "front line {start:?} {end:?}"
            );
        }
        other => panic!("front copy is not a LINE: {other:?}"),
    }

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-ellipse".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("reopened top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("reopened front layer");
    let top_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .collect();
    assert_eq!(top_rows.len(), 1, "one projected ellipse survives reopen");
    assert_eq!(top_rows[0].object.type_key, "AcDbEllipse");
    assert!(matches!(
        &top_rows[0].geometry,
        SemanticGeometry::Ellipse { .. }
    ));
    let front_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .collect();
    assert_eq!(front_rows.len(), 1, "one projected LINE survives reopen");
    assert_eq!(front_rows[0].object.type_key, "AcDbLine");
}
