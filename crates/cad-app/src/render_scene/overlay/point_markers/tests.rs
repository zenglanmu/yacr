#![allow(unused_imports, unused_macros)]
use super::*;

use super::*;
use crate::render_scene::CadSceneController;
use crate::viewer_config::OverlayVisibility;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{BlockId, DatabaseId, EntityId, LayerId, ObjectId, Revision, SpaceId};
use std::sync::Arc;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// The half-extent of the marker cross in world units, independent of where
/// the point sits: half of the larger world-space X/Y span of the batch.
fn batch_extent(batch: &RenderBatch) -> f64 {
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

fn viewport(height: f64) -> Option<(Point3, Point3)> {
    Some((p(0.0, 0.0), p(100.0, height)))
}

/// `$PDMODE = 2` (plus) with the default viewport-relative size: the shape
/// that pins the historical `PDSIZE = 0` formula without the mode-0 dot
/// approximation's diagnostic in the way.
const PLUS_STYLE: PointDisplayStyle = PointDisplayStyle { mode: 2, size: 0.0 };

#[test]
fn point_marker_overlay_draws_one_batch_and_scales_with_the_viewport_height() {
    let points = [p(0.0, 0.0)];
    let small = point_marker_overlay(&points, viewport(100.0), PLUS_STYLE, DocumentId(1));
    let large = point_marker_overlay(&points, viewport(400.0), PLUS_STYLE, DocumentId(1));
    assert_eq!(small.drawn(), 1, "all points share one bounded batch");
    assert_eq!(large.drawn(), 1);
    assert_eq!(small.batches[0].topology, RenderTopology::Lines);
    assert_eq!(small.batches[0].draw_order, POINT_MARKER_DRAW_ORDER);
    assert_eq!(small.batches[0].color, POINT_MARKER_COLOR);
    assert!(!small.batches[0].color_unresolved);
    // One plus marker => two segments => four vertices.
    assert_eq!(small.batches[0].vertices.len(), 4);
    // 5% of the viewport height as a full cross: half-extent = 0.025 * height.
    let small_extent = batch_extent(&small.batches[0]);
    let large_extent = batch_extent(&large.batches[0]);
    assert!((small_extent - 2.5).abs() < 1e-4, "{small_extent}");
    assert!(
        (large_extent / small_extent - 4.0).abs() < 1e-3,
        "a 4x taller viewport must give a 4x larger marker: {large_extent} vs {small_extent}"
    );
    assert_eq!(
        small.diagnostics.len(),
        0,
        "a supported base mode with the default size reports nothing"
    );
    assert_eq!(small.completeness, Completeness::Complete);
}

#[test]
fn point_marker_overlay_stops_at_the_cap_with_exactly_one_diagnostic() {
    let at_cap: Vec<Point3> = (0..POINT_MARKER_LIMIT as u64)
        .map(|i| p(i as f64, 0.0))
        .collect();
    let overlay = point_marker_overlay(&at_cap, viewport(100.0), PLUS_STYLE, DocumentId(1));
    assert_eq!(overlay.drawn(), 1);
    assert_eq!(overlay.batches[0].vertices.len(), POINT_MARKER_LIMIT * 4);
    assert!(
        overlay.diagnostics.is_empty(),
        "no diagnostic at exactly the cap"
    );
    assert_eq!(overlay.completeness, Completeness::Complete);

    let over_cap: Vec<Point3> = (0..(POINT_MARKER_LIMIT as u64 + 1))
        .map(|i| p(i as f64, 0.0))
        .collect();
    let overlay = point_marker_overlay(&over_cap, viewport(100.0), PLUS_STYLE, DocumentId(1));
    assert_eq!(overlay.drawn(), 1);
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_LIMIT * 4,
        "the first {POINT_MARKER_LIMIT} markers are drawn, not fewer"
    );
    assert_eq!(
        overlay.diagnostics.len(),
        1,
        "exactly one diagnostic, never one per point"
    );
    assert_eq!(overlay.diagnostics[0].code, "overlay.point-marker-limit");
    assert!(
        overlay.diagnostics[0].message.contains("4001"),
        "the diagnostic names the real count: {}",
        overlay.diagnostics[0].message
    );
    assert!(overlay.diagnostics[0].message.contains("4000"));
    assert!(matches!(overlay.completeness, Completeness::Partial(_)));
}

/// The cap-sized build is **structurally bounded**, and only sanity-checked
/// for wall-clock so the docs' µs claim is not left unsupported.
///
/// Structural bound: **one** batch, exactly four vertices per drawn marker
/// (two `LineList` segment pairs for the fixed plus), and no cap diagnostic
/// at the cap. No per-point allocation beyond the single capacity-reserved
/// vertex vector is enforced by construction in [`point_marker_overlay`]
/// (`Vec::with_capacity(drawn.len() * 4)` plus one `line_batch`), and pinned
/// here by the exact vertex count.
///
/// The wall-clock ceiling is a **sanity bound, not a performance target**:
/// the build is tens of microseconds, so 250 ms is roughly four orders of
/// magnitude of headroom and cannot flake on scheduler noise. It only trips
/// on an order-of-magnitude regression (for example accidental per-point
/// work). The `71 µs` figure in the docs is an estimate, not a measurement;
/// this test does not measure it.
#[test]
fn point_marker_overlay_cap_build_is_structurally_bounded() {
    let at_cap: Vec<Point3> = (0..POINT_MARKER_LIMIT as u64)
        .map(|i| p(i as f64, 0.0))
        .collect();
    // Warm up first so the timed run does not pay one-off allocation growth.
    let _ = point_marker_overlay(&at_cap, viewport(100.0), PLUS_STYLE, DocumentId(1));
    let started = std::time::Instant::now();
    let overlay = point_marker_overlay(&at_cap, viewport(100.0), PLUS_STYLE, DocumentId(1));
    let elapsed = started.elapsed();

    assert_eq!(overlay.drawn(), 1, "the whole cap is one bounded batch");
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_LIMIT * 4,
        "exactly four vertices per drawn marker, no more"
    );
    assert!(
        overlay.diagnostics.is_empty(),
        "no diagnostic at exactly the cap"
    );
    assert_eq!(overlay.completeness, Completeness::Complete);

    const SANITY_CEILING: std::time::Duration = std::time::Duration::from_millis(250);
    assert!(
        elapsed < SANITY_CEILING,
        "cap-sized build took {elapsed:?}, over the {SANITY_CEILING:?} sanity ceiling; \
         this guards against an order-of-magnitude regression, not a performance target"
    );
}

#[test]
fn point_marker_overlay_is_not_drawn_in_a_3d_view() {
    let points = [p(1.0, 2.0)];
    // `viewport_bounds == None` is the 3D case: markers are deliberately not
    // drawn, whatever the style asks for (see `tests/point_styles.rs` for the
    // `PDSIZE > 0` case).
    let overlay = point_marker_overlay(&points, None, PointDisplayStyle::default(), DocumentId(1));
    assert!(overlay.is_empty());
    assert!(overlay.diagnostics.is_empty());
    assert_eq!(overlay.completeness, Completeness::Complete);
}

#[test]
fn point_marker_overlay_emits_nothing_for_an_empty_set_or_a_degenerate_viewport() {
    assert!(point_marker_overlay(&[], viewport(100.0), PLUS_STYLE, DocumentId(1)).is_empty());
    // A zero-height viewport has no screen-relative size domain for the
    // `PDSIZE = 0` (default) size.
    assert!(
        point_marker_overlay(&[p(0.0, 0.0)], viewport(0.0), PLUS_STYLE, DocumentId(1)).is_empty()
    );
}

fn point_entity(id: u128, layer: u128, point: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(point),
        draw_order: id as i64,
    }
}

/// A drawing with a visible point on layer 0 and a point on hidden layer 1.
fn drawing_with_points() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "HIDDEN".into(),
        visible: false,
    })
    .unwrap();
    b.insert_entity(point_entity(1, 0, p(1.0, 1.0))).unwrap();
    b.insert_entity(point_entity(2, 1, p(2.0, 2.0))).unwrap();
    b.finish().unwrap()
}

#[test]
fn hidden_layer_points_are_excluded_like_every_other_entity() {
    let db = drawing_with_points();
    let visible =
        visible_point_marker_positions(&db, &LayerOverrideSet::new(), SpaceSelection::Model);
    assert_eq!(visible, vec![p(1.0, 1.0)], "hidden layer 1 is excluded");

    // A temporary override shows the hidden layer without touching the DB.
    let mut shown = LayerOverrideSet::new();
    shown.set(LayerId(1), true);
    let mut both = visible_point_marker_positions(&db, &shown, SpaceSelection::Model);
    both.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());
    assert_eq!(both, vec![p(1.0, 1.0), p(2.0, 2.0)]);

    // Hiding the visible layer while showing the hidden one leaves only the
    // hidden-layer point.
    let mut hidden = LayerOverrideSet::new();
    hidden.set(LayerId(0), false);
    hidden.set(LayerId(1), true);
    assert_eq!(
        visible_point_marker_positions(&db, &hidden, SpaceSelection::Model),
        vec![p(2.0, 2.0)]
    );
}

fn overlays_without_reference() -> OverlayInputs {
    OverlayInputs {
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    }
}

fn marker_batches(scene: &crate::render_scene::PreparedScene) -> Vec<&RenderBatch> {
    scene
        .highlight
        .added
        .iter()
        .filter(|batch| batch.draw_order == POINT_MARKER_DRAW_ORDER)
        .collect()
}

#[test]
fn the_scene_assembly_marks_imported_points_from_the_displayed_drawing() {
    let db = Arc::new(drawing_with_points());
    let layers = LayerOverrideSet::new();
    let mut overlays = overlays_without_reference();
    overlays.viewport_bounds = viewport(100.0);

    let mut controller = CadSceneController::default();
    controller
        .prepare_shared_with_overlays(
            Some(db.clone()),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();

    let scene = controller.ready.as_ref().unwrap();
    let batches = marker_batches(scene);
    assert_eq!(batches.len(), 1, "one marker batch for the visible point");
    // Only the visible-layer point is marked (the hidden-layer point is not).
    assert_eq!(batches[0].vertices.len(), 4);
    assert_eq!(batches[0].color, POINT_MARKER_COLOR);
    // The base scene still draws no zero-length line for the POINT.
    assert!(
        scene
            .base
            .resident_batches()
            .expect("resident payload")
            .into_iter()
            .all(|batch| batch.vertices.len() != 2 || batch.vertices[0] != batch.vertices[1]),
        "the base scene must not carry a zero-length POINT segment"
    );
}

/// A drawing with a top-level model POINT (entity 1) and a block definition
/// (block 7) whose sole member is a POINT at `(9, 9)` (entity 2).
fn drawing_with_a_block_resident_point() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(point_entity(1, 0, p(1.0, 1.0))).unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(7),
        entities: vec![EntityId(2)],
        dynamic_visibility: None,
    })
    .unwrap();
    let mut member = point_entity(2, 0, p(9.0, 9.0));
    member.space = SpaceId::Block(BlockId(7));
    b.insert_entity(member).unwrap();
    b.finish().unwrap()
}

/// The marker scan walks top-level model/layout entities only, so a POINT
/// nested inside a block definition is **not** marked. This is pinned as
/// **by design**, not a bug: such a point was equally invisible before this
/// change (insert expansion used the same chord fallback, degenerating it to
/// a zero-length `[p, p]`). See the `visible_point_marker_positions` doc
/// comment; expanding block members is a separate change.
#[test]
fn a_block_resident_point_is_not_marked_by_design() {
    let db = drawing_with_a_block_resident_point();
    // The block really does own a POINT member, so the test is not vacuous.
    let members = db.block_entities(BlockId(7));
    assert_eq!(members.len(), 1, "the block owns one member entity");
    assert!(matches!(members[0].geometry, SemanticGeometry::Point(_)));

    // Only the top-level model POINT is in scope.
    assert_eq!(
        visible_point_marker_positions(&db, &LayerOverrideSet::new(), SpaceSelection::Model),
        vec![p(1.0, 1.0)],
        "only the top-level model POINT is marked; the block-resident one is not"
    );

    // End-to-end through the scene assembly: one marker batch, one cross —
    // the block-resident POINT contributes nothing.
    let db = Arc::new(db);
    let layers = LayerOverrideSet::new();
    let mut overlays = overlays_without_reference();
    overlays.viewport_bounds = viewport(100.0);
    let mut controller = CadSceneController::default();
    controller
        .prepare_shared_with_overlays(
            Some(db),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let scene = controller.ready.as_ref().unwrap();
    let batches = marker_batches(scene);
    assert_eq!(
        batches.len(),
        1,
        "one marker batch for the one in-scope point"
    );
    assert_eq!(
        batches[0].vertices.len(),
        4,
        "the block-resident POINT adds no cross"
    );
}

#[test]
fn a_camera_only_change_rescales_the_markers_without_rebuilding_the_base() {
    let db = Arc::new(drawing_with_points());
    let layers = LayerOverrideSet::new();
    let mut overlays = overlays_without_reference();
    overlays.viewport_bounds = viewport(100.0);
    let mut controller = CadSceneController::default();
    controller
        .prepare_shared_with_overlays(
            Some(db.clone()),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let base = controller.ready.as_ref().unwrap().base.clone();
    let base_revision = controller.ready.as_ref().unwrap().base_revision;
    let extent_before = batch_extent(marker_batches(controller.ready.as_ref().unwrap())[0]);

    // Zoom out: the viewport is twice as tall. The base must be reused and
    // only the overlay rescaled.
    overlays.viewport_bounds = viewport(200.0);
    controller
        .prepare_shared_with_overlays(
            Some(db),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let scene = controller.ready.as_ref().unwrap();
    assert!(base.same_as(&scene.base), "base must be reused");
    assert_eq!(scene.base_revision, base_revision);
    let extent_after = batch_extent(marker_batches(scene)[0]);
    assert!(
        (extent_after / extent_before - 2.0).abs() < 1e-3,
        "a 2x taller viewport must double the marker size: {extent_after} vs {extent_before}"
    );
}

#[test]
fn overlay_fingerprint_tracks_viewport_and_point_markers() {
    let baseline = overlay_fingerprint(&OverlayInputs::default());

    let with_point = OverlayInputs {
        point_markers: vec![p(0.0, 0.0)],
        ..OverlayInputs::default()
    };
    let hashed = overlay_fingerprint(&with_point);
    assert_ne!(baseline, hashed, "a point marker is part of the overlay");

    // A changed point set invalidates the overlay.
    let more_points = OverlayInputs {
        point_markers: vec![p(0.0, 0.0), p(1.0, 0.0)],
        ..OverlayInputs::default()
    };
    assert_ne!(hashed, overlay_fingerprint(&more_points));

    // The camera/viewport bounds are part of the fingerprint.
    let with_view = OverlayInputs {
        viewport_bounds: viewport(100.0),
        ..OverlayInputs::default()
    };
    let moved_view = OverlayInputs {
        viewport_bounds: viewport(200.0),
        ..OverlayInputs::default()
    };
    assert_ne!(
        overlay_fingerprint(&with_view),
        overlay_fingerprint(&moved_view)
    );

    // Rebuilding with identical inputs is stable.
    assert_eq!(hashed, overlay_fingerprint(&with_point));
}
