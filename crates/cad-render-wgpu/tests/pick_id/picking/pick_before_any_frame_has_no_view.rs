#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pick_before_any_frame_has_no_view() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    // No colour frame has been rendered, so there is no projection to pick with.
    assert!(renderer.pick_at(1, 1).expect("pick").is_none());
}
#[test]
pub(crate) fn a_line_pixel_resolves_to_its_entity() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![line_band(6.0, 3, 0xABC)]))
        .expect("upload");
    let pixels = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &pixels, 96, 96, 0, 96)
        .expect("the band must rasterize a pickable pixel");

    let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
    assert_eq!(hit.entity_key, renderer.pick_key_for_batch(0).unwrap());
    assert_eq!(
        hit.source.expect("exact").entity,
        EntityId(0xABC),
        "the id pass must resolve the line pixel to its own entity"
    );
    assert!(!hit.key_collision);
    // A line has no sub-element concept; the id pass never claims one.
    assert!(hit.sub_element.is_none());
}
#[test]
pub(crate) fn a_merged_glyph_mesh_pixel_resolves_to_its_entity() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    // No edges => the glyph class, which is flat-merged by default.
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x111, false)]))
        .expect("upload");
    assert_eq!(renderer.mesh_chunk_count(), 1, "the glyph quad is merged");

    let pixels = render(&mut renderer, &target);
    let (x, y) = world_to_pixel(&camera_2d(), 96, 96, [0.0, 0.0]);
    assert!(
        pixels[(y as usize * 96 + x as usize) * 4 + 1] > 0,
        "quad drawn"
    );

    let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
    assert_eq!(
        hit.source.expect("exact").entity,
        EntityId(0x111),
        "a merged-mesh fragment must carry its own batch's pick key"
    );
}
#[test]
pub(crate) fn a_mesh_with_an_edge_overlay_resolves_to_the_same_entity_on_both_paths() {
    let Some(available) = gpu() else {
        return;
    };
    drop(available);
    let target = RenderTarget::new(96, 96);
    let batches = vec![quad(0.0, 0.0, 8.0, 0x222, true)];
    let (x, y) = world_to_pixel(&camera_2d(), 96, 96, [0.0, 0.0]);

    // Converted (merged mesh + instanced overlay) and legacy (per-batch) must
    // both resolve the same pixel to the same entity.
    for merging in [true, false] {
        let Some(gpu) = gpu() else {
            return;
        };
        let mut renderer = init(gpu, None);
        renderer.set_mesh_merging(merging);
        renderer.set_line_instancing(merging);
        renderer.upload(&scene(batches.clone())).expect("upload");
        let pixels = render(&mut renderer, &target);
        assert!(
            pixels[(y as usize * 96 + x as usize) * 4 + 1] > 0,
            "merging={merging}: the quad must rasterize at its centre"
        );
        let hit = renderer.pick_at(x, y).expect("pick");
        let hit = hit.unwrap_or_else(|| {
            panic!(
                "merging={merging}: no id-pass hit at ({x}, {y}); chunks={} streams={}",
                renderer.mesh_chunk_count(),
                renderer.instance_stream_count()
            )
        });
        assert_eq!(
            hit.source.expect("exact").entity,
            EntityId(0x222),
            "merging={merging} must resolve the overlay mesh to its entity"
        );
    }
}
#[test]
pub(crate) fn separated_entities_pick_to_their_own_pixels() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(128, 128);
    renderer
        .upload(&scene(vec![
            quad(-16.0, 0.0, 6.0, 0x10, false),
            quad(16.0, 0.0, 6.0, 0x20, false),
        ]))
        .expect("upload");
    let _ = render(&mut renderer, &target);

    for (world_x, expected) in [(-16.0, 0x10u128), (16.0, 0x20)] {
        let (x, y) = world_to_pixel(&camera_2d(), 128, 128, [world_x, 0.0]);
        let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
        assert_eq!(
            hit.source.expect("exact").entity,
            EntityId(expected),
            "pixel at world x={world_x} must resolve to its own quad"
        );
    }
}
#[test]
pub(crate) fn a_background_pixel_picks_nothing() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(64, 64);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 3.0, 7, false)]))
        .expect("upload");
    let _ = render(&mut renderer, &target);
    // A corner far from the small quad is the cleared id target.
    assert!(renderer.pick_at(1, 1).expect("pick").is_none());
    // Out-of-range pixels are not hits either.
    assert!(renderer.pick_at(9999, 9999).expect("pick").is_none());
}
#[test]
pub(crate) fn a_multi_source_batch_reports_every_candidate_and_never_the_first() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    // Two entities concatenated into one batch, exactly what the scene builder
    // does for adjacent line fragments.
    let mut batch = line_band(6.0, 3, 0);
    batch.sources = vec![source(0x1000), source(0x2000)];
    renderer.upload(&scene(vec![batch])).expect("upload");
    let pixels = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &pixels, 96, 96, 0, 96).expect("drawn");

    let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
    assert!(
        hit.source.is_none(),
        "a multi-source fragment must not be attributed to one entity"
    );
    assert_eq!(hit.candidates.len(), 2);
    assert_eq!(hit.candidates[0].entity, EntityId(0x1000));
    assert_eq!(hit.candidates[1].entity, EntityId(0x2000));
    assert!(hit.is_ambiguous());
    assert_eq!(hit.reason, Some("pick-multi-source-batch"));
}
#[test]
pub(crate) fn a_u128_truncation_collision_is_reported_and_still_resolves_exactly() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(128, 128);
    // Two distinct entities whose low 32 bits agree.
    let low = 0x0000_4242u128;
    let high = (1u128 << 96) | low;
    renderer
        .upload(&scene(vec![
            quad(-16.0, 0.0, 6.0, low, false),
            quad(16.0, 0.0, 6.0, high, false),
        ]))
        .expect("upload");
    let _ = render(&mut renderer, &target);

    let collisions = renderer.pick_collisions();
    assert_eq!(collisions.len(), 1, "the truncation must be detected");
    assert_eq!(collisions[0].truncated_key, 0x4242);
    assert_eq!(collisions[0].identities.len(), 2);

    // Resolution is still exact (the key is a renderer key), and the hazard is
    // surfaced on the hit instead of causing a silent mis-pick.
    for (world_x, expected) in [(-16.0, low), (16.0, high)] {
        let (x, y) = world_to_pixel(&camera_2d(), 128, 128, [world_x, 0.0]);
        let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
        assert_eq!(hit.source.expect("exact").entity, EntityId(expected));
        assert!(
            hit.key_collision,
            "the collision must be visible on the hit"
        );
    }
}
#[test]
pub(crate) fn the_id_pass_does_not_disturb_the_color_frame() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![
            quad(-12.0, 0.0, 5.0, 0xAA, false),
            line_band(6.0, 3, 0xBB),
        ]))
        .expect("upload");

    let frame_only = render(&mut renderer, &target);
    // Pick several pixels: each one runs a whole id pass.
    for (x, y) in [(48u32, 48u32), (20, 48), (70, 20), (1, 1)] {
        let _ = renderer.pick_at(x, y).expect("pick");
    }
    // The color target must be untouched by the picks...
    let after_picks = renderer.read_target_rgba().expect("read").pixels;
    assert_eq!(
        after_picks, frame_only,
        "an id pass must not modify the colour target"
    );
    // ...and a frame rendered after a pick must be byte-identical to one rendered
    // without any pick at all.
    let frame_again = render(&mut renderer, &target);
    assert_eq!(
        frame_again, frame_only,
        "a pick must not perturb the following colour frame"
    );
}
#[test]
pub(crate) fn flags_are_off_by_default_and_a_flag_update_leaves_pixels_unchanged() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x55, false)]))
        .expect("upload");
    assert!(
        !renderer.selection_flags_enabled(),
        "the flags tint is off by default so highlight overlays keep working"
    );
    let before = render(&mut renderer, &target);

    let key = renderer.pick_key_for_batch(0).expect("key");
    renderer
        .set_pick_key_flags(key, FLAG_SELECTED)
        .expect("set flags");
    assert_eq!(renderer.pick_key_flags(key), FLAG_SELECTED);

    let after = render(&mut renderer, &target);
    assert_eq!(
        after, before,
        "with the toggle off, a flag update must not change a single pixel"
    );
}
#[test]
pub(crate) fn enabling_the_toggle_applies_the_selected_tint() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x66, false)]))
        .expect("upload");
    let plain = render(&mut renderer, &target);
    let key = renderer.pick_key_for_batch(0).expect("key");
    renderer
        .set_pick_key_flags(key, FLAG_SELECTED)
        .expect("set flags");
    renderer.set_selection_flags_enabled(true);
    let tinted = render(&mut renderer, &target);
    assert_ne!(
        tinted, plain,
        "with the toggle on, a selected batch must be tinted"
    );

    // HIDDEN must actually hide the batch again.
    renderer
        .set_pick_key_flags(key, FLAG_HIDDEN)
        .expect("set flags");
    let hidden = render(&mut renderer, &target);
    let (x, y) = world_to_pixel(&camera_2d(), 96, 96, [0.0, 0.0]);
    let i = (y as usize * 96 + x as usize) * 4;
    assert!(
        hidden[i] <= 8 && hidden[i + 1] <= 8 && hidden[i + 2] <= 8,
        "a HIDDEN batch must be discarded, got {:?}",
        &hidden[i..i + 4]
    );
}
#[test]
pub(crate) fn a_flag_update_uploads_only_the_flags_table() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![
            quad(-12.0, 0.0, 5.0, 1, false),
            line_band(6.0, 3, 2),
        ]))
        .expect("upload");
    let _ = render(&mut renderer, &target);

    let streams_before = renderer.instance_stream_uploads();
    let chunks_before = renderer.mesh_chunk_uploads();
    let bytes_before = renderer.flags_upload_bytes();

    for (index, key) in [(0usize, 1u32), (1, 2)] {
        assert_eq!(renderer.pick_key_for_batch(index), Some(key));
        renderer
            .set_pick_key_flags(key, FLAG_SELECTED)
            .expect("set flags");
    }
    assert!(
        renderer.flags_upload_bytes() > bytes_before,
        "a flags update must upload the flags table"
    );
    assert_eq!(
        renderer.instance_stream_uploads(),
        streams_before,
        "a flags update must not re-upload the static instance streams"
    );
    assert_eq!(
        renderer.mesh_chunk_uploads(),
        chunks_before,
        "a flags update must not re-upload the static merged chunks"
    );
}
#[test]
pub(crate) fn a_flag_update_outside_the_key_space_is_rejected() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    assert!(renderer.set_pick_key_flags(0, FLAG_SELECTED).is_err());
    assert!(renderer
        .set_pick_key_flags(u32::MAX, FLAG_SELECTED)
        .is_err());
}
#[test]
pub(crate) fn r32uint_is_the_default_id_target_when_the_adapter_reports_it_renderable() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu, None);
    let format = renderer.id_target_format().expect("device initialized");
    let expected = Renderer::id_format_for_features(renderer.device_features());
    assert_eq!(
        format, expected,
        "the reported format must match the adapter probe"
    );
    // Whichever tier the adapter lands on, a pick must work through it.
    let target = RenderTarget::new(64, 64);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 6.0, 9, false)]))
        .expect("upload");
    let _ = render(&mut renderer, &target);
    let (x, y) = world_to_pixel(&camera_2d(), 64, 64, [0.0, 0.0]);
    let hit = renderer.pick_at(x, y).expect("pick").expect("a hit");
    assert_eq!(hit.source.expect("exact").entity, EntityId(9));
}
