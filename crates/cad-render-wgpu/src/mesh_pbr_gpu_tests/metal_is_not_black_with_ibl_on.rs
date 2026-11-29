#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn metal_is_not_black_with_ibl_on() {
    let Some(gpu) = gpu_or_skip("IBL metal") else {
        return;
    };
    let mut renderer = init(&gpu);

    renderer.set_ibl_enabled(false);
    let legacy = draw(&mut renderer, &unlit_metal(), &DecodedImageCache::new());

    renderer.set_ibl_enabled(true);
    let ibl = draw(&mut renderer, &unlit_metal(), &DecodedImageCache::new());

    // `luma` is 0..=255; the bar is a normalised luminance.
    let legacy_luma = luma(legacy) / 255.0;
    let ibl_luma = luma(ibl) / 255.0;
    assert!(
        legacy_luma < 0.01,
        "the current defect: an unlit metal has no environment to reflect, so \
         the legacy lighting is black, got {legacy:?}"
    );
    assert!(
        ibl_luma > 0.05,
        "procedural IBL must give the metal an environment reflection, \
         got {ibl:?} (normalised luma {ibl_luma:.3})"
    );
    assert!(
        ibl[3] > 0,
        "the IBL frame must still be the drawn surface, got {ibl:?}"
    );
}
#[test]
pub(crate) fn ibl_roughness_selects_the_specular_lobe() {
    let Some(gpu) = gpu_or_skip("IBL roughness") else {
        return;
    };
    let mut renderer = init(&gpu);
    renderer.set_ibl_enabled(true);

    // A **dark** metal (`f0 = base ≈ 0.15` linear) rather than a white one: the
    // HDR environment's energy pushes a white `f0` past the top of the display
    // curve, where ACES flattens both lobes into the same byte (~252 vs ~246) and
    // the contract could not see the difference. A dark `f0` sits on the rising
    // part of the curve, so the two lobes stay separable.
    let cache = texture_cache(&[(DARK_BASE_KEY, [110, 110, 110, 255])]);
    let rough_metal = |roughness: f32| {
        let mut batch = pbr_quad(
            [0.0, 0.0, -1.0],
            unit_uvs(),
            scalar(1.0, roughness, [0.0; 3]),
        );
        batch.texture = Some(ResourceKey(DARK_BASE_KEY.to_owned()));
        batch
    };
    // A `-Z` normal mirrors `+Z` into the **horizon** band (plus the sun glow),
    // while its cosine irradiance is the darker horizon/ground mix. A mirror lobe
    // keeps the bright horizon line, a rough lobe is pulled `r²` toward that
    // irradiance.
    let sharp = draw(&mut renderer, &rough_metal(0.05), &cache);
    let diffuse_like = draw(&mut renderer, &rough_metal(0.9), &cache);

    assert!(
        (luma(sharp) - luma(diffuse_like)).abs() > 20.0,
        "roughness must select the environment lobe (the two must not collapse \
         to the same reflect): sharp={sharp:?} rough={diffuse_like:?}"
    );
    assert!(
        luma(sharp) > luma(diffuse_like),
        "the mirror lobe keeps a reflected horizon line, the rough lobe converges \
         on the cosine-weighted irradiance: sharp={sharp:?} \
         rough={diffuse_like:?}"
    );
}
#[test]
pub(crate) fn ibl_occlusion_scales_the_indirect_term() {
    let Some(gpu) = gpu_or_skip("IBL occlusion") else {
        return;
    };
    let mut renderer = init(&gpu);
    renderer.set_ibl_enabled(true);

    let mut occluded_material = scalar(1.0, 0.35, [0.0; 3]);
    occluded_material.occlusion_strength = 1.0;
    occluded_material.occlusion = Some(ResourceKey(OCCLUSION_KEY.to_owned()));
    // Open: `ao = 1`, so the environment term is unscaled.
    let mut open = occluded_material.clone();
    open.occlusion_strength = 0.0;
    open.occlusion = None;

    let open_pixel = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, -1.0], unit_uvs(), open),
        &DecodedImageCache::new(),
    );
    let occluded_pixel = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, -1.0], unit_uvs(), occluded_material),
        // `r = 0` with `strength = 1` gives `ao = 0`.
        &texture_cache(&[(OCCLUSION_KEY, [0, 0, 0, 255])]),
    );

    assert!(
        luma(open_pixel) - luma(occluded_pixel) > 40.0,
        "occlusion must scale the indirect terms: open={open_pixel:?} \
         occluded={occluded_pixel:?}"
    );
}
#[test]
pub(crate) fn ibl_off_matches_the_legacy_lighting() {
    let Some(gpu) = gpu_or_skip("IBL off legacy parity") else {
        return;
    };
    let mut renderer = init(&gpu);
    // The default is off, but state it explicitly: this test is the fence.
    renderer.set_ibl_enabled(false);

    // A dielectric facing away from the key light: the diffuse and GGX lobes are
    // zero, so the legacy ADR-0039 result is exactly the ambient floor
    // `base_colour * (1 - metallic) * AMBIENT * occlusion = 0.25` for a white
    // scalar albedo. That is a closed-form value, not a recorded one.
    let batch = pbr_quad([0.0, 0.0, -1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3]));
    let first = draw(&mut renderer, &batch, &DecodedImageCache::new());
    let second = draw(&mut renderer, &batch, &DecodedImageCache::new());
    assert_eq!(
        first, second,
        "the IBL-off frame must be deterministic (self-consistency)"
    );

    let expected = srgb_byte(AMBIENT);
    for (channel, value) in ["r", "g", "b"].iter().zip(&first[..3]) {
        assert!(
            (f32::from(*value) - expected).abs() <= 4.0,
            "the legacy ambient floor must be unchanged by ADR-0044: \
             channel {channel} = {value}, expected {expected:.1} \
             (AMBIENT = {AMBIENT} linear), frame {first:?}"
        );
    }
    assert_eq!(
        first[3], 255,
        "the drawn surface stays opaque, got {first:?}"
    );

    // ... and the flag is live: the same surface with IBL on is not this value.
    renderer.set_ibl_enabled(true);
    let ibl = draw(&mut renderer, &batch, &DecodedImageCache::new());
    assert!(
        (luma(ibl) - luma(first)).abs() > 5.0,
        "enabling IBL must change the shaded result: legacy={first:?} ibl={ibl:?}"
    );
}

// --- IBL-only display transform (ADR-0044 §6) -------------------------------
/// An **emissive-only** surface: a `-Z` vertex normal makes `n_dot_l = 0`, so
/// both direct lobes vanish, and `ao = 0` (`strength = 1` plus a black occlusion
/// texel) removes every indirect term. `lit` is then exactly the emissive level,
/// which turns "did the display curve run?" into a closed-form byte comparison
/// instead of a picture judgement.
///
/// The emissive texture is bound but contributes the identity (white), so
/// `emissive = camera.pbr_emissive = level` in scene-linear units.
pub(crate) fn emissive_only(level: f32) -> RenderBatch {
    let mut material = scalar(0.0, 0.5, [level; 3]);
    material.emissive_texture = Some(ResourceKey(EMISSIVE_KEY.to_owned()));
    material.occlusion_strength = 1.0;
    material.occlusion = Some(ResourceKey(OCCLUSION_KEY.to_owned()));
    pbr_quad([0.0, 0.0, -1.0], unit_uvs(), material)
}
pub(crate) fn emissive_cache() -> DecodedImageCache {
    texture_cache(&[
        // White emission: the identity on the emissive factor.
        (EMISSIVE_KEY, [255, 255, 255, 255]),
        // `ao = 1 + 1 * (0 - 1) = 0`: the environment contributes nothing.
        (OCCLUSION_KEY, [0, 0, 0, 255]),
    ])
}
/// ADR-0044 §6: the filmic curve belongs to the **IBL path only**.
///
/// The environment is HDR, so the IBL branch applies
/// `tonemap_aces(rgb * IBL_EXPOSURE)` before the sRGB write. The legacy (IBL off)
/// branch must stay byte-identical to ADR-0039 D6 (raw linear → sRGB), and the
/// curve must be monotonic and bounded on the IBL side. The fixture is
/// emissive-only, so the input is exact.
#[test]
pub(crate) fn tonemapping_is_ibl_only() {
    let Some(gpu) = gpu_or_skip("IBL-only tonemapping") else {
        return;
    };
    let mut renderer = init(&gpu);
    let cache = emissive_cache();

    // --- IBL off: the legacy convention, byte for byte (and no curve).
    renderer.set_ibl_enabled(false);
    let legacy_mid = draw(&mut renderer, &emissive_only(0.25), &cache);
    let legacy_expected = srgb_byte(0.25);
    for (channel, value) in ["r", "g", "b"].iter().zip(&legacy_mid[..3]) {
        assert!(
            (f32::from(*value) - legacy_expected).abs() <= 1.0,
            "IBL off must keep the raw linear→sRGB convention (ADR-0039 D6): \
             channel {channel} = {value}, expected {legacy_expected:.1} for a \
             0.25 scene-linear emissive, frame {legacy_mid:?}"
        );
    }
    // A saturated scene-linear input *through* the curve is a different byte
    // (~220 at `IBL_EXPOSURE = 0.72`) from the raw ceiling 255: if the curve
    // leaked into the legacy branch (or stopped running on the IBL one), the
    // saturated values would coincide. Low exposures make the curve near-linear
    // around 0.25, so the discriminator is the input at the top of its domain.
    let curved = ibl_byte(1.0);
    assert!(
        (255.0 - curved).abs() > 20.0,
        "the IBL display curve must bend a saturated input off the raw ceiling: \
         1.0 would clip to 255, the curve gives {curved:.1}"
    );

    // --- IBL on: the curve runs, stays monotonic, and saturates at 1.0.
    //
    // The upload gate refuses an emissive factor outside `[0, 1]` (defensive
    // last line, `pbr_is_uploadable`), so "above 1" scene-linear has to come from
    // the curve's own domain: a 1.0 input is exactly where the raw convention
    // clips and the filmic curve must not.
    renderer.set_ibl_enabled(true);
    let mid_low = draw(&mut renderer, &emissive_only(0.10), &cache);
    let mid_high = draw(&mut renderer, &emissive_only(0.25), &cache);
    let bright = draw(&mut renderer, &emissive_only(1.0), &cache);

    // Monotonic: `x1 < x2 ⇒ out(x1) <= out(x2)`.
    assert!(
        luma(mid_low) <= luma(mid_high),
        "a brighter scene-linear input must never come out darker: \
         x=0.10 {mid_low:?} vs x=0.25 {mid_high:?}"
    );
    assert!(
        luma(mid_low) < luma(mid_high),
        "the curve must be strictly increasing where it is not clamped: \
         x=0.10 {mid_low:?} vs x=0.25 {mid_high:?} (mid-tones collapsed)"
    );
    assert!(
        luma(mid_high) <= luma(bright),
        "the shoulder must not invert: x=0.25 {mid_high:?} vs x=1.0 {bright:?}"
    );
    // The readback is 8-bit, so the *encoded* bound is structural; the bound that
    // matters is the curve's. A scene-linear 1.0 goes through the shoulder (≈0.93)
    // instead of clipping onto the ceiling: that is what the raw convention would
    // do, and it is how this contract tells "curve" from "no curve" near the top.
    assert!(
        luma(bright) < 255.0 && luma(bright) > luma(mid_high) + 10.0,
        "a 1.0 scene-linear input must ride the shoulder below the ceiling: \
         {bright:?} (mid {mid_high:?})"
    );
    // The bound itself is the curve's clamp, stated analytically on the same
    // formula the shader runs: no input can leave `[0, 1]`.
    assert_eq!(aces(1.0e9), 1.0, "the ACES fit must clamp at 1.0");
    assert_eq!(ibl_byte(1.0e9), 255.0);
    assert!(ibl_byte(1.0) < 255.0, "1.0 must not clip onto the ceiling");
    // A mid input must stay off the ceiling: the curve is not a step.
    assert!(
        luma(mid_high) < 250.0,
        "a mid scene-linear input must stay below the ceiling: {mid_high:?}"
    );
    // And the curve is actually applied to the IBL path. At `IBL_EXPOSURE = 0.72`
    // the mid-tones are near-linear on purpose (the textures are now bright
    // enough to need the lower exposure), so the measurable effect is the
    // shoulder: a saturated 1.0 rides below the legacy ceiling instead of
    // clipping, while still being strictly above the mid input.
    assert!(
        luma(bright) < 240.0 && luma(bright) > luma(mid_high) + 10.0,
        "the IBL path must bend a saturated input through the filmic shoulder \
         (legacy ceiling 255; mid {mid_high:?} vs bright {bright:?})"
    );
    assert_eq!(
        mid_high[3], 255,
        "the display curve must leave alpha untouched, got {mid_high:?}"
    );
    eprintln!(
        "[mesh-pbr-gpu] tonemap: legacy 0.25 -> {legacy_mid:?}; IBL 0.10 / 0.25 / \
         1.0 -> {mid_low:?} / {mid_high:?} / {bright:?}"
    );
}
/// Commit `batch` **once** so the following renders exercise the retained
/// progressive plan. [`draw`] re-commits per call, which drops that plan (a base
/// change clears `progressive_frame`), so it can never prove a live toggle.
pub(crate) fn upload_only(renderer: &mut Renderer, batch: &RenderBatch) {
    renderer
        .prepare_upload_batches(std::slice::from_ref(batch))
        .and_then(|staged| renderer.commit_upload(staged, 0))
        .expect("commit the PBR scene");
}
pub(crate) fn render_frame(renderer: &mut Renderer) -> [u8; 4] {
    renderer
        .render_3d(camera(), &RenderTarget::new(SIZE, SIZE))
        .expect("render");
    centre_pixel(renderer)
}
/// ADR-0044: the IBL switch is per-frame uniform data, so toggling it must
/// re-shade the **next** presented frame on one renderer with one resident scene.
///
/// The production session enables progressive rendering, and a completed page
/// walk keeps `progressive_frame` at `cursor == ordered.len()`. A frame key that
/// ignores the IBL flag would therefore accept no page and keep the previous
/// shading: the toggle would be invisible. This is the regression fence (the
/// fixture is an unlit metal, black under the legacy lighting).
#[test]
pub(crate) fn ibl_toggle_reshades_the_next_frame_after_the_progressive_walk_completed() {
    let Some(gpu) = gpu_or_skip("IBL live toggle") else {
        return;
    };
    let mut renderer = init(&gpu);
    // The production configuration (`cad-engine`'s `attach_with_gpu_time`).
    renderer.set_progressive_rendering(true);
    upload_only(&mut renderer, &unlit_metal());

    renderer.set_ibl_enabled(false);
    let legacy = render_frame(&mut renderer);
    // An idle frame must not change the presented pixels (the walk has no page
    // left to draw), so this is the settled legacy image the toggle must replace.
    let idle = render_frame(&mut renderer);
    assert_eq!(
        legacy, idle,
        "an idle frame with no new view input keeps the presented pixels"
    );
    assert!(
        !renderer.frame_pending(),
        "the single-page walk must be complete before the toggle"
    );

    renderer.set_ibl_enabled(true);
    let ibl = render_frame(&mut renderer);
    assert!(
        luma(ibl) > luma(legacy) + 5.0,
        "toggling IBL on must re-shade the next frame (legacy={legacy:?} \
         ibl={ibl:?}); an unchanged frame means the walk was never restarted"
    );
    assert!(
        ibl[3] > 0,
        "the toggled frame must still show the drawn surface, got {ibl:?}"
    );
}
/// ADR-0044 + ADR-0028: the engine passes `pause_after_page = true` for a frame
/// that lands during a camera gesture, which reuses the retained base page. A
/// toggle that arrives while such a pause is armed must still be visible: the
/// retained page holds the **old** shading, so the walk has to redraw page 1
/// with the new uniform (geometry and camera are unchanged, so the colour target
/// is still valid).
#[test]
pub(crate) fn ibl_toggle_reshades_a_frame_that_reuses_the_retained_page() {
    let Some(gpu) = gpu_or_skip("IBL retained-page toggle") else {
        return;
    };
    let mut renderer = init(&gpu);
    renderer.set_progressive_rendering(true);
    upload_only(&mut renderer, &unlit_metal());

    renderer.set_ibl_enabled(false);
    let legacy = render_frame(&mut renderer);

    renderer.set_ibl_enabled(true);
    renderer
        .render_3d_navigation(camera(), &RenderTarget::new(SIZE, SIZE), true)
        .expect("paused frame");
    let ibl = centre_pixel(&renderer);
    assert!(
        luma(ibl) > luma(legacy) + 5.0,
        "a paused frame must not keep the pre-toggle retained page \
         (legacy={legacy:?} ibl={ibl:?})"
    );
}
