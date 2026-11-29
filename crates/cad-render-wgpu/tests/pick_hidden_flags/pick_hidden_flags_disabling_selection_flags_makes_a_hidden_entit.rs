#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn disabling_selection_flags_makes_a_hidden_entity_pickable_again() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x66)]))
        .expect("upload");
    let key = renderer.pick_key_for_batch(0).expect("batch key");
    let plain = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &plain, 96, 96).expect("pickable pixel");

    // Flag the entity while the toggle is off: the flags path is inert, exactly
    // like the colour shader's `flags_ctl.enabled == 0` short-circuit.
    renderer
        .set_pick_key_flags(key, FLAG_HIDDEN)
        .expect("flag while disabled");
    let disabled = render(&mut renderer, &target);
    assert_eq!(
        disabled, plain,
        "with the toggle off a flag update must not change a single pixel"
    );
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0x66),
        "with the toggle off the entity must stay pickable"
    );

    // Turning the toggle on applies the same bits immediately (no commit).
    renderer.set_selection_flags_enabled(true);
    assert_eq!(
        entity_at(&mut renderer, x, y),
        None,
        "enabling the toggle must apply the already-set HIDDEN bit"
    );
    renderer.set_selection_flags_enabled(false);
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0x66),
        "turning the toggle back off must make it pickable again"
    );
}

// ---------------------------------------------------------------------------
// 4. A hidden image is not pickable
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hidden_image_is_not_pickable() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    let mut cache = DecodedImageCache::new();
    cache
        .insert(
            ResourceKey("red".into()),
            solid_image(2, 2, [255, 0, 0, 255]),
            &ResourceLimits::default(),
        )
        .expect("insert image");
    renderer
        .upload_images(&[image_batch_at("red", 0x77, [0.0, 0.0])], &cache)
        .expect("upload image");

    let key = renderer.pick_key_for_image(0).expect("image key");
    let plain = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &plain, 96, 96).expect("pickable pixel");
    assert_eq!(entity_at(&mut renderer, x, y), Some(0x77));

    renderer.set_selection_flags_enabled(true);
    renderer
        .set_pick_key_flags(key, FLAG_HIDDEN)
        .expect("hide the image");
    let hidden = render(&mut renderer, &target);
    assert!(
        !inked(&hidden, 96, x, y),
        "a hidden image must be discarded by the colour pass"
    );
    assert_eq!(
        entity_at(&mut renderer, x, y),
        None,
        "a hidden image must not be pickable"
    );

    renderer.set_pick_key_flags(key, 0).expect("unhide");
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0x77),
        "unhiding the image must restore picking"
    );
    assert_eq!(renderer.pick_key_for_image(0), Some(key));
}

// ---------------------------------------------------------------------------
// 5. A flag update is reflected immediately, with no stale id pixels
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn flag_updates_are_reflected_without_a_commit_and_without_re_uploads() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x88)]))
        .expect("upload");
    let key = renderer.pick_key_for_batch(0).expect("batch key");
    let plain = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &plain, 96, 96).expect("pickable pixel");

    let uploads = renderer.instance_stream_uploads();
    let table_len = renderer.pick_table_len();
    renderer.set_selection_flags_enabled(true);

    renderer.set_pick_key_flags(key, FLAG_HIDDEN).expect("hide");
    // No commit anywhere: the id pass re-reads the flags mirror every pick, so the
    // very next pick (and a repeated one) must already see the new bit.
    assert_eq!(entity_at(&mut renderer, x, y), None);
    assert_eq!(
        entity_at(&mut renderer, x, y),
        None,
        "a repeated pick must not resurrect a stale id pixel"
    );

    renderer.set_pick_key_flags(key, 0).expect("unhide");
    assert_eq!(entity_at(&mut renderer, x, y), Some(0x88));

    assert_eq!(
        renderer.instance_stream_uploads(),
        uploads,
        "flag updates must never re-upload geometry"
    );
    assert_eq!(renderer.pick_table_len(), table_len);
    assert_eq!(renderer.pick_key_for_batch(0), Some(key));
}

// ---------------------------------------------------------------------------
// 6. Only HIDDEN suppresses: SELECTED/HOVERED stay pickable
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn selected_and_hovered_entities_stay_pickable() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x99)]))
        .expect("upload");
    let key = renderer.pick_key_for_batch(0).expect("batch key");
    let plain = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &plain, 96, 96).expect("pickable pixel");
    renderer.set_selection_flags_enabled(true);

    for bits in [FLAG_SELECTED, FLAG_HOVERED, FLAG_SELECTED | FLAG_HOVERED] {
        renderer.set_pick_key_flags(key, bits).expect("tint");
        assert_eq!(
            entity_at(&mut renderer, x, y),
            Some(0x99),
            "a {bits:#x}-flagged entity must stay pickable"
        );
    }
    // HIDDEN wins even when it shares the key with a tint bit.
    renderer
        .set_pick_key_flags(key, FLAG_HIDDEN | FLAG_SELECTED)
        .expect("hide");
    assert_eq!(entity_at(&mut renderer, x, y), None);
}

// ---------------------------------------------------------------------------
// 7. Entity-level hidden must keep sub-element overlay keys picking
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hidden_entity_keeps_its_sub_element_overlay_pickable() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    // The whole-entity batch sits left, its face overlay right, so one pixel each.
    // Mesh merging is off so each batch is its own draw with its own key in both
    // passes (a merged chunk may coalesce contiguous runs into a single colour
    // draw, which would make the frame assertion about the chunk, not this batch).
    renderer.set_mesh_merging(false);
    renderer
        .upload(&scene(vec![
            quad(-20.0, 0.0, 6.0, 0xE1),
            quad_with_sub_element(20.0, 0.0, 6.0, 0xE1),
        ]))
        .expect("upload");
    let base_key = renderer.pick_key_for_batch(0).expect("base key");
    let face_key = renderer.pick_key_for_batch(1).expect("face key");

    let plain = render(&mut renderer, &target);
    let (bx, by) = first_pickable_pixel_where(&mut renderer, &plain, 96, 96, |x, _| x < 48)
        .expect("the whole-entity quad must cover its own pickable pixels");
    let (fx, fy) = first_pickable_pixel_where(&mut renderer, &plain, 96, 96, |x, _| x > 48)
        .expect("the face overlay must cover its own pickable pixels");
    assert_eq!(entity_at(&mut renderer, bx, by), Some(0xE1));
    assert_eq!(entity_at(&mut renderer, fx, fy), Some(0xE1));

    renderer.set_selection_flags_enabled(true);
    renderer
        .set_entity_flags(&[(source(0xE1), FLAG_HIDDEN)])
        .expect("hide the entity");
    assert_eq!(
        renderer.pick_key_flags(base_key),
        FLAG_HIDDEN,
        "the whole-entity batch must carry the entity flag"
    );
    assert_eq!(
        renderer.pick_key_flags(face_key),
        0,
        "an entity-level flag must not reach the sub-element overlay key"
    );

    let hidden = render(&mut renderer, &target);
    assert!(
        !inked(&hidden, 96, bx, by),
        "the hidden whole-entity draw must be discarded"
    );
    assert!(
        inked(&hidden, 96, fx, fy),
        "the sub-element overlay must still be drawn"
    );
    assert_eq!(
        entity_at(&mut renderer, bx, by),
        None,
        "the hidden whole-entity batch must not be pickable"
    );
    let overlay_hit = renderer
        .pick_at(fx, fy)
        .expect("pick")
        .expect("the sub-element overlay must keep picking under a hidden entity");
    assert_eq!(overlay_hit.entity_key, face_key);
    assert!(
        overlay_hit
            .source
            .is_some_and(|source| source.sub_element.is_some()),
        "the overlay must still resolve as the sub-element source"
    );
}

// ---------------------------------------------------------------------------
// 8. The same suppression under an active pulled-prefix reuse
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hidden_entity_suppression_keeps_pulled_prefix_reuse_untouched() {
    let Some(gpu) = gpu() else {
        return;
    };
    let Some(mut renderer) = init_accelerated(gpu) else {
        return;
    };
    let target = RenderTarget::new(96, 96);
    let base_band = line_band(-10.0, 3, 0xC1, 0);
    let suffix_band = line_band(10.0, 3, 0xC2, 0);

    // Base, then one suffix commit (the full warm-up that establishes the
    // retained prefix).
    let staged = renderer
        .prepare_upload_batches(std::slice::from_ref(&base_band))
        .expect("stage base");
    renderer.commit_upload(staged, 0).expect("commit base");
    let staged = renderer
        .prepare_upload_batches(std::slice::from_ref(&suffix_band))
        .expect("stage suffix");
    renderer.commit_upload(staged, 1).expect("commit suffix");
    let reuses = renderer.pulled_prefix_reuses();
    let rebuilds = renderer.pulled_prefix_rebuilds();
    assert_eq!(reuses, 0, "the warm-up must not count as a reuse");
    assert!(rebuilds >= 1);

    let base_key = renderer.pick_key_for_batch(0).expect("base key");
    let suffix_key = renderer.pick_key_for_batch(1).expect("suffix key");
    let plain = render(&mut renderer, &target);
    // The bands sit at world y = -10 and +10; the screen y axis is flipped, so scan
    // each half of the target rather than assuming an exact rasterization row.
    let (bx, by) = first_pickable_pixel_where(&mut renderer, &plain, 96, 96, |_, y| y > 48)
        .expect("the base band must cover pickable pixels");
    let (sx, sy) = first_pickable_pixel_where(&mut renderer, &plain, 96, 96, |_, y| y < 48)
        .expect("the suffix band must cover pickable pixels");
    assert_eq!(entity_at(&mut renderer, bx, by), Some(0xC1));
    assert_eq!(entity_at(&mut renderer, sx, sy), Some(0xC2));

    // Hide the suffix entity, then the base entity: both stop picking, the other
    // keeps picking meanwhile, and nothing in the flags path touches the pulled
    // prefix machinery.
    renderer.set_selection_flags_enabled(true);
    renderer
        .set_pick_key_flags(suffix_key, FLAG_HIDDEN)
        .expect("hide suffix");
    assert_eq!(entity_at(&mut renderer, sx, sy), None);
    assert_eq!(entity_at(&mut renderer, bx, by), Some(0xC1));
    renderer
        .set_pick_key_flags(base_key, FLAG_HIDDEN)
        .expect("hide base");
    assert_eq!(entity_at(&mut renderer, bx, by), None);
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        reuses,
        "a flag update must not count as a reuse"
    );
    assert_eq!(
        renderer.pulled_prefix_rebuilds(),
        rebuilds,
        "a flag update must not rebuild the pulled prefix"
    );

    // A real suffix commit still reuses the retained base (the flags path did not
    // disturb the checkpoint machinery).
    let staged = renderer
        .prepare_upload_batches(&[line_band(14.0, 3, 0xC3, 0)])
        .expect("stage second suffix");
    renderer
        .commit_upload(staged, 1)
        .expect("commit second suffix");
    assert_eq!(
        renderer.pulled_prefix_reuses(),
        reuses + 1,
        "the next suffix commit must still reuse the retained base"
    );
}
