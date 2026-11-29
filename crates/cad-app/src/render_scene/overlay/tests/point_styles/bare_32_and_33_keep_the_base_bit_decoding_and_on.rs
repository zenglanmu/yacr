#![allow(unused_imports, unused_macros)]
use super::*;

/// The surrounding shapes leave the base-bit decoding exactly as it was: bare
/// `32` decodes as base `0` (the dot approximation, hence its diagnostic) and
/// bare `33` as base `1` (no base glyph, ring only). AutoCAD's own rendering of a
/// bare `32` is **not verified**, so no per-shape exception is invented; there is
/// one decoding rule.
#[test]
pub(crate) fn bare_32_and_33_keep_the_base_bit_decoding_and_only_add_the_ring() {
    assert_eq!(32 & 0x1F, 0, "the surround bit leaves the base bits alone");
    assert_eq!(33 & 0x1F, 1);

    // 32 = circle + base 0, i.e. the honest plus approximation inside the ring.
    let dot_ring = overlay_at(style(32, 0.0));
    let all = offsets(&dot_ring);
    assert_eq!(all.len(), 4 + RING_SEGMENTS * 2);
    assert_offsets(
        &all[..4],
        &[(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5)],
    );
    assert_closed_ring(&all[4..], 2.5);
    assert_eq!(
        codes(&dot_ring),
        vec!["overlay.point-mode-dot"],
        "base 0 stays an honest approximation and gets no shape diagnostic"
    );
    assert_partial(&dot_ring);

    // 33 = circle + base 1: no base glyph at all, the ring only.
    let ring_only = overlay_at(style(33, 0.0));
    let all = offsets(&ring_only);
    assert_eq!(
        all.len(),
        RING_SEGMENTS * 2,
        "base 1 draws no glyph; the ring is the whole marker"
    );
    assert_closed_ring(&all, 2.5);
    assert!(
        ring_only.diagnostics.is_empty(),
        "base 1 + circle is fully implemented: {:?}",
        ring_only.diagnostics
    );
    assert_eq!(ring_only.completeness, Completeness::Complete);
}
/// An unimplemented base mode (5..=31) still reports
/// `overlay.point-mode-unsupported`, and a requested surround is drawn without
/// inventing the missing base glyph.
#[test]
pub(crate) fn an_unsupported_base_mode_with_a_surround_draws_the_ring_and_no_base_glyph() {
    for base in 5..=31 {
        let overlay = overlay_at(style(32 | base, 0.0));
        let all = offsets(&overlay);
        assert_eq!(
            all.len(),
            RING_SEGMENTS * 2,
            "base {base}: the requested ring only, no invented glyph"
        );
        assert_closed_ring(&all, 2.5);
        assert_eq!(
            codes(&overlay),
            vec!["overlay.point-mode-unsupported"],
            "base {base} must be refused by name"
        );
        assert!(
            overlay.diagnostics[0]
                .message
                .contains(&format!("base mode {base}")),
            "{}",
            overlay.diagnostics[0].message
        );
        assert_partial(&overlay);
    }
}
/// The 4000 cap counts **markers**, not the vertices the surrounds add, and the
/// worst case stays inside the documented structural vertex bound.
#[test]
pub(crate) fn the_cap_counts_markers_not_surround_vertices() {
    // `96 | 4`: tick (1 segment) + square (4) + ring (16) = 21 segments = 42
    // vertices per marker. Fixed, never zoom-derived.
    const VERTICES_PER_TICK_SURROUND_MARKER: usize = 42;
    let worst = style(96 | 4, 0.0);
    let at_cap: Vec<Point3> = (0..POINT_MARKER_LIMIT as u64)
        .map(|i| p(i as f64, 0.0))
        .collect();
    let overlay = point_marker_overlay(&at_cap, viewport(), worst, DocumentId(1));
    assert_eq!(overlay.drawn(), 1, "still one bounded batch");
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_LIMIT * VERTICES_PER_TICK_SURROUND_MARKER
    );
    assert!(
        overlay.diagnostics.is_empty(),
        "no diagnostic at exactly the cap"
    );
    assert_eq!(overlay.completeness, Completeness::Complete);

    let over_cap: Vec<Point3> = (0..(POINT_MARKER_LIMIT as u64 + 1))
        .map(|i| p(i as f64, 0.0))
        .collect();
    let overlay = point_marker_overlay(&over_cap, viewport(), worst, DocumentId(1));
    assert_eq!(overlay.drawn(), 1);
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_LIMIT * VERTICES_PER_TICK_SURROUND_MARKER,
        "the first {POINT_MARKER_LIMIT} markers are drawn, even though one more \
         marker's vertices would fit in any vertex-based cap"
    );
    assert_eq!(
        codes(&overlay),
        vec!["overlay.point-marker-limit"],
        "exactly one diagnostic, never one per point"
    );
    assert!(overlay.diagnostics[0].message.contains("4001"));
    assert!(overlay.diagnostics[0].message.contains("4000"));
    assert_partial(&overlay);

    // The widest marker this path can emit (cross + square + ring = 22 segments):
    // the exact capped vertex count is the documented structural bound.
    let widest = style(96 | 3, 0.0);
    let overlay = point_marker_overlay(&over_cap, viewport(), widest, DocumentId(1));
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_LIMIT * POINT_MARKER_MAX_SEGMENTS_PER_MARKER * 2
    );
    assert_eq!(
        overlay.batches[0].vertices.len(),
        POINT_MARKER_MAX_VERTICES,
        "the cap bound is exact for the widest marker, not an estimate"
    );
}
/// Anything that is not expressible at all is refused by name: whatever part is
/// expressible is drawn, and no shape is substituted for the rest.
#[test]
pub(crate) fn unexpressible_modes_are_refused_by_name_instead_of_substituted() {
    // A base mode this project does not implement (5..=31): no marker at all.
    let unimplemented_base = overlay_at(style(6, 0.0));
    assert!(
        unimplemented_base.batches.is_empty(),
        "no glyph is invented for base mode 6"
    );
    assert_eq!(
        codes(&unimplemented_base),
        vec!["overlay.point-mode-unsupported"]
    );
    assert!(unimplemented_base.diagnostics[0].message.contains('6'));
    assert_partial(&unimplemented_base);

    // Unknown bits above 32/64: the expressible base glyph still draws.
    let unknown_bit = overlay_at(style(4 | 128, 0.0));
    assert_offsets(&offsets(&unknown_bit), &[(0.0, -2.5), (0.0, 2.5)]);
    assert_eq!(codes(&unknown_bit), vec!["overlay.point-mode-unsupported"]);
    assert!(unknown_bit.diagnostics[0].message.contains("128"));

    // An unknown bit neither hides nor invents the implemented geometry: the
    // valid bits (tick 4, circle 32, square 64) still draw, the 128 bit is named.
    let unknown_with_surrounds = overlay_at(style(96 | 4 | 128, 0.0));
    let all = offsets(&unknown_with_surrounds);
    assert_eq!(
        all.len(),
        2 + POINT_SURROUND_SQUARE_SEGMENTS * 2 + RING_SEGMENTS * 2
    );
    assert_eq!(
        codes(&unknown_with_surrounds),
        vec!["overlay.point-mode-unsupported"]
    );
    assert!(unknown_with_surrounds.diagnostics[0]
        .message
        .contains("128"));
    assert_partial(&unknown_with_surrounds);

    // A negative mode is not a point display mode at all.
    let negative = overlay_at(style(-3, 0.0));
    assert!(negative.batches.is_empty());
    assert_eq!(codes(&negative), vec!["overlay.point-mode-unsupported"]);
    assert_partial(&negative);
}
/// The 3D restriction is deliberate and independent of the style: even a
/// `$PDSIZE > 0` that would need no viewport height draws nothing in a 3D view.
#[test]
pub(crate) fn a_3d_view_stays_markerless_even_with_an_absolute_pdsize() {
    for style in [style(2, 10.0), style(0, 0.0), style(3, -20.0)] {
        let overlay = point_marker_overlay(&[p(1.0, 2.0)], None, style, DocumentId(1));
        assert!(
            overlay.is_empty(),
            "3D point markers are NOT IMPLEMENTED whatever the style ({style:?})"
        );
        assert!(
            overlay.diagnostics.is_empty(),
            "nothing is dropped in 3D because nothing was going to be drawn"
        );
        assert_eq!(overlay.completeness, Completeness::Complete);
    }
}
pub(crate) fn point_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(p(10.0, 20.0)),
        draw_order: id as i64,
    }
}
pub(crate) fn drawing_with_point(mode: i16, size: f64) -> Arc<cad_db::DrawingDatabase> {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(point_entity(1)).unwrap();
    builder.set_point_display_mode(mode);
    builder.set_point_display_size(size);
    Arc::new(builder.finish().unwrap())
}
/// The style travels from the database through the scene assembly into the
/// marker geometry, so an imported `$PDMODE`/`$PDSIZE` reaches the screen.
#[test]
pub(crate) fn the_scene_assembly_draws_the_drawings_point_style() {
    let db = drawing_with_point(3, -10.0);
    let layers = LayerOverrideSet::new();
    let mut overlays = OverlayInputs {
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        viewport_bounds: viewport(),
        ..OverlayInputs::default()
    };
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
    let batches: Vec<&RenderBatch> = scene
        .highlight
        .added
        .iter()
        .filter(|batch| batch.draw_order == POINT_MARKER_DRAW_ORDER)
        .collect();
    assert_eq!(batches.len(), 1);
    // Mode 3 (diagonal cross) at 10% of a 100-high viewport: half-extent 10.
    assert_offsets(
        &offsets_of_batch(batches[0], 10.0, 20.0),
        &[(-10.0, -10.0), (10.0, 10.0), (-10.0, 10.0), (10.0, -10.0)],
    );
    assert!(
        scene.highlight_diagnostics.is_empty(),
        "mode 3 at a 10% size is fully implemented: {:?}",
        scene.highlight_diagnostics
    );

    // A host that feeds its own style is overridden by the drawing's style: the
    // drawing is the single authority, exactly like the marker positions.
    overlays.point_display_style = style(4, 0.0);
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
    let batch = scene
        .highlight
        .added
        .iter()
        .find(|batch| batch.draw_order == POINT_MARKER_DRAW_ORDER)
        .expect("marker batch");
    assert_eq!(
        batch.vertices.len(),
        4,
        "the drawing's cross still wins over the host-supplied tick"
    );
}
#[test]
pub(crate) fn the_point_style_participates_in_the_overlay_fingerprint() {
    let base = OverlayInputs {
        point_markers: vec![p(1.0, 2.0)],
        ..OverlayInputs::default()
    };
    let hashed = overlay_fingerprint(&base);
    assert_eq!(
        base.point_display_style,
        PointDisplayStyle::default(),
        "a host that never sets it gets the DWG defaults"
    );

    for changed in [
        PointDisplayStyle { mode: 3, size: 0.0 },
        PointDisplayStyle { mode: 0, size: 5.0 },
        PointDisplayStyle {
            mode: 0,
            size: -5.0,
        },
    ] {
        assert_ne!(
            hashed,
            overlay_fingerprint(&OverlayInputs {
                point_display_style: changed,
                ..base.clone()
            }),
            "a differently styled drawing must not reuse the cached marker glyph ({changed:?})"
        );
    }

    // Bitwise identity keeps a corrupt non-finite size a stable key instead of
    // making every preparation look like a change.
    let nan_style = PointDisplayStyle {
        mode: 0,
        size: f64::NAN,
    };
    assert_eq!(nan_style, nan_style);
    assert_eq!(
        overlay_fingerprint(&OverlayInputs {
            point_display_style: nan_style,
            ..base.clone()
        }),
        overlay_fingerprint(&OverlayInputs {
            point_display_style: nan_style,
            ..base
        })
    );
}
