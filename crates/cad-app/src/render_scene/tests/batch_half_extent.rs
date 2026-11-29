#![allow(unused_imports, unused_macros)]
use super::*;

/// The world-space half-extent of the largest X/Y span of a batch, independent
/// of where it sits (a marker glyph's half-size).
pub(crate) fn batch_half_extent(batch: &cad_scene::RenderBatch) -> f64 {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for vertex in &batch.vertices {
        let x = batch.local_origin.x + f64::from(vertex[0]);
        let y = batch.local_origin.y + f64::from(vertex[1]);
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    (max_x - min_x).max(max_y - min_y) * 0.5
}
/// The object-snap marker's world size is a fixed **screen** size: the same pixel
/// size at a larger view scale must produce a proportionally larger world size,
/// so the glyph stays legible under any zoom (defect #2).
#[test]
pub(crate) fn snap_marker_size_is_a_fixed_screen_size_through_the_scene_assembly() {
    use cad_domain::Point3;
    let db = db_with_line();
    let layers = LayerOverrideSet::new();
    let hint = snap_hint(
        cad_measure::SnapKind::Endpoint,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let build = |scale: f64| {
        let overlays = OverlayInputs {
            snap_hints_input: vec![hint.clone()],
            view_scale: Some(scale),
            visibility: OverlayVisibility {
                axes: false,
                grid: false,
                snap_hints: true,
                selection_highlight: false,
            },
            ..OverlayInputs::default()
        };
        let mut controller = CadSceneController::default();
        controller
            .prepare_with_overlays(
                Some(&db),
                DocumentId(73),
                None,
                &layers,
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        let batch = controller
            .ready
            .as_ref()
            .unwrap()
            .highlight
            .added
            .iter()
            .find(|batch| batch.draw_order == crate::render_scene::SNAP_HINT_DRAW_ORDER)
            .expect("a snap-hint batch");
        batch_half_extent(batch)
    };
    let small = build(0.1);
    let large = build(0.4);
    assert!(
        (small - crate::render_scene::SNAP_MARKER_HALF_EXTENT_PIXELS * 0.1).abs() < 1e-6,
        "half-extent = marker pixels × scale: {small}"
    );
    assert!(
        (large / small - 4.0).abs() < 1e-6,
        "the same pixel size at 4× the scale is 4× the world size: {large} vs {small}"
    );
}
/// The pointer cursor is a **renderer transient**, not scene content (ADR
/// 0028): the scene assembly must emit no `CURSOR_DRAW_ORDER` batch, while the
/// pure `cursor_geometry` still produces the legacy segment pairs/colour/order.
#[test]
pub(crate) fn the_pointer_cursor_is_a_renderer_transient_not_a_scene_batch() {
    use cad_domain::Point3;
    let db = db_with_line();
    let layers = LayerOverrideSet::new();
    let bounds = Some((
        Point3 {
            x: -10.0,
            y: -5.0,
            z: 0.0,
        },
        Point3 {
            x: 10.0,
            y: 5.0,
            z: 0.0,
        },
    ));
    let cursor = Point3 {
        x: 1.0,
        y: 2.0,
        z: 0.0,
    };
    let prepare = |bounds, view_scale| {
        let overlays = OverlayInputs {
            viewport_bounds: bounds,
            view_scale,
            visibility: OverlayVisibility {
                axes: false,
                grid: false,
                ..OverlayVisibility::default()
            },
            ..OverlayInputs::default()
        };
        let mut controller = CadSceneController::default();
        controller
            .prepare_with_overlays(
                Some(&db),
                DocumentId(73),
                None,
                &layers,
                SpaceSelection::Model,
                &overlays,
            )
            .unwrap();
        controller.ready.as_ref().unwrap().clone()
    };

    // Even a 2D view with bounds and a scale no longer commits a cursor batch:
    // the renderer owns that geometry now.
    let ready = prepare(bounds, Some(0.25));
    assert!(
        ready
            .highlight
            .added
            .iter()
            .all(|batch| batch.draw_order != crate::render_scene::CURSOR_DRAW_ORDER),
        "the pointer cursor must not be a scene/preparation/commit batch"
    );

    // The pure geometry still describes the historical batch exactly: two
    // crosshair arms spanning the view + four pickbox sides at the pick radius.
    let geometry = crate::render_scene::cursor_geometry(
        Some(cursor),
        bounds,
        Some(0.25),
        cad_domain::TolerancePolicy::default().pickbox_logical_pixels,
        100,
    )
    .expect("a valid 2D cursor has transient geometry");
    assert_eq!(geometry.draw_order, crate::render_scene::CURSOR_DRAW_ORDER);
    let [r, g, b] = cad_scene::sanitize_color(crate::render_scene::CURSOR_COLOR);
    assert_eq!(geometry.color, [r, g, b, 1.0]);
    assert_eq!(geometry.segments.len(), 6);
    assert_eq!(
        [geometry.segments[0][0].x, geometry.segments[0][0].y],
        [-10.0, 2.0],
        "crosshair arm 1 starts at the view's min x"
    );
    assert_eq!(
        [geometry.segments[0][1].x, geometry.segments[0][1].y],
        [10.0, 2.0],
        "crosshair arm 1 ends at the view's max x"
    );
    assert_eq!(
        [geometry.segments[1][0].x, geometry.segments[1][0].y],
        [1.0, -5.0]
    );
    assert_eq!(
        [geometry.segments[1][1].x, geometry.segments[1][1].y],
        [1.0, 5.0]
    );
    // Pickbox half-side = 3 px × 0.25 world/px = 0.75 around the cursor.
    let pickbox_xs: Vec<f64> = geometry
        .segments
        .iter()
        .skip(2)
        .flat_map(|segment| segment.iter().map(|point| point.x))
        .collect();
    let half = (pickbox_xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
        - pickbox_xs.iter().cloned().fold(f64::INFINITY, f64::min))
        * 0.5;
    assert!(
        (half - 0.75).abs() < 1e-9,
        "pinned pickbox geometry: {half}"
    );

    // No cursor point or no view rectangle is an explicit empty, never a batch.
    assert!(crate::render_scene::cursor_geometry(
        None,
        bounds,
        Some(0.25),
        cad_domain::TolerancePolicy::default().pickbox_logical_pixels,
        100
    )
    .is_none());
    assert!(crate::render_scene::cursor_geometry(
        Some(cursor),
        None,
        Some(0.25),
        cad_domain::TolerancePolicy::default().pickbox_logical_pixels,
        100
    )
    .is_none());
    // A 3D view (no bounds) still commits no cursor batch either.
    assert!(prepare(None, None)
        .highlight
        .added
        .iter()
        .all(|batch| batch.draw_order != crate::render_scene::CURSOR_DRAW_ORDER));
}
