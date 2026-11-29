#![allow(unused_imports, unused_macros)]
use super::*;

/// Fence (h2): visual acceptance for the line unification. A mixed scene (an SDF
/// circle, straight lines and polyline joints) is rendered **twice with the
/// identical geometry** into a NEW output directory: `before` with the line ramp
/// overridden to a sub-pixel width (the pre-unification hard-aliased 1 px look)
/// and `after` with the unified AA strokes. The two captures differ **only** in
/// the line stroke rendering mode, so the fence asserts their core-ink masks
/// cover the same geometry (equal connected components, a bounded symmetric
/// difference, and per-piece analytic coverage in both frames) and reports the
/// per-class linear ink. There is **no** byte-identity claim.
///
/// The scene is defined in screen-pixel coordinates so every stroke runs through
/// pixel centres. That is required by the harness: the hard look is emulated with
/// a sub-pixel line ramp whose `coverage <= 0` discard removes a stroke whose
/// perpendicular phase falls between pixel rows — an off-phase scene drops whole
/// segments from the `before` capture (the v4 evidence defect: two horizontal
/// segments absent from `before`).
#[test]
#[ignore = "real-GPU visual acceptance; writes PNGs to YACR_SDF_ARC_OUT"]
pub(crate) fn unified_line_visual_acceptance_before_after() {
    let Some(gpu) = gpu() else {
        return;
    };
    eprintln!("line unification visual adapter: {:?}", gpu.adapter);
    let mut renderer = init(gpu);
    let wpp = 2.0 / 256.0; // 256 px spans 2 world units
    let cam = aligned_camera(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        wpp,
    );
    let target = RenderTarget::new(256, 256);

    // Screen-pixel -> world. Every argument is an integer pixel coordinate, so
    // the result is an exact multiple of `wpp` on both axes and therefore lands
    // on a pixel centre under `aligned_camera` (whose pixel centre `(px, py)`
    // maps to `((px - 127) * wpp, (128 - py) * wpp)`). Defining the scene in
    // screen pixels keeps every stroke phase-aligned to a pixel centre.
    let at = |sx: f64, sy: f64| [(sx - 127.0) * wpp, (127.0 - sy) * wpp, 0.0];

    let conics = vec![circle(
        Point3 {
            x: -0.5,
            y: 0.0,
            z: 0.0,
        },
        0.25,
    )];
    // Straight lines and a polyline with an angled joint on the right half; a
    // 45-degree diagonal (phase-aligned through pixel centres) gives the AA draw
    // intermediate grey levels the hard draw cannot.
    let lines = straight_lines(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        vec![
            at(139.0, 207.0),
            at(239.0, 207.0),
            at(139.0, 127.0),
            at(191.0, 127.0),
            at(191.0, 127.0),
            at(191.0, 47.0),
            at(191.0, 47.0),
            at(239.0, 47.0),
            at(139.0, 110.0),
            at(171.0, 78.0),
        ],
        9,
    );

    // Upload the scene ONCE: the two captures must differ only in the line
    // stroke rendering mode, which is a per-frame uniform value (the ramp
    // override), not a scene change. Re-uploading the same delta would append
    // duplicate batches — `Renderer::upload` stages an incremental delta and
    // never replaces the resident scene — which double-blends the circle and is
    // the other half of the v4 "different scene" defect.
    renderer.set_line_ramp_override(None);
    renderer
        .upload(&scene(vec![conic_batch(conics.clone(), 1), lines.clone()]))
        .expect("upload scene");
    renderer.render(cam, &target).expect("render unified");
    let after = renderer.read_target_rgba().expect("read unified frame");
    let bottom_mid = at(189.0, 207.0);
    let after_ink = perpendicular_ink(&after, &cam, (bottom_mid[0], bottom_mid[1]), (0.0, 1.0));

    // before: the same resident geometry with a sub-pixel line ramp (hard look).
    renderer.set_line_ramp_override(Some(1e-3));
    renderer.render(cam, &target).expect("render hard");
    let before = renderer.read_target_rgba().expect("read hard frame");
    renderer.set_line_ramp_override(None);

    let dir = std::env::var("YACR_SDF_ARC_OUT")
        .unwrap_or_else(|_| "/tmp/opencode/yacr-sdf-arcs-v5".to_string());
    std::fs::create_dir_all(&dir).expect("create output dir");
    std::fs::write(
        format!("{dir}/before-hard-lines.png"),
        cad_render_wgpu::headless::encode_png(&before).expect("encode before"),
    )
    .expect("write before");
    std::fs::write(
        format!("{dir}/after-unified-aa.png"),
        cad_render_wgpu::headless::encode_png(&after).expect("encode after"),
    )
    .expect("write after");
    eprintln!("wrote line-unification before/after to {dir} (after line ink {after_ink:.3} px)");

    assert!(
        before.count_differing_from(before.pixel(0, 0), 8) > 100,
        "the hard-line (before) frame is blank"
    );
    assert!(
        after.count_differing_from(after.pixel(0, 0), 8) > 100,
        "the unified (after) frame is blank"
    );
    assert!(
        (0.85..=1.15).contains(&after_ink),
        "the unified line ink {after_ink:.3} px is outside [0.85, 1.15]"
    );

    // Both captures must draw the SAME geometry, differing only in stroke
    // rendering mode, so their core-ink masks must cover the same strokes: equal
    // connected components and a bounded symmetric difference. (v4 dropped two
    // whole horizontal segments from `before`; this fails here.)
    let mask_before = core_mask(&before);
    let mask_after = core_mask(&after);
    let comps_before = mask_components(&mask_before);
    let comps_after = mask_components(&mask_after);
    let xor = mask_before
        .iter()
        .zip(&mask_after)
        .filter(|(a, b)| a != b)
        .count();
    let union = mask_before
        .iter()
        .zip(&mask_after)
        .filter(|(a, b)| **a || **b)
        .count();
    eprintln!(
        "core ink masks: before components={comps_before} after={comps_after} xor={xor} \
         union={union}"
    );
    assert!(
        union > 300,
        "the core ink masks are too small to be meaningful ({union} px)"
    );
    assert_eq!(
        comps_before, comps_after,
        "the before/after core masks have different connected-component counts ({comps_before} vs \
         {comps_after}); the captures are not the same scene"
    );
    assert!(
        xor * 5 <= union,
        "the before/after core masks differ on {xor} of {union} px; the captures must cover the \
         same geometry"
    );

    // Direct per-piece coverage: every analytic piece of the scene must carry
    // core ink in BOTH frames. This is the assertion that would have caught the
    // v4 defect (the two off-phase horizontal segments vanished from `before`).
    let mut probes: Vec<(f64, f64)> = Vec::new();
    for k in 0..8 {
        let theta = k as f64 / 8.0 * TAU;
        probes.push((-0.5 + 0.25 * theta.cos(), 0.25 * theta.sin()));
    }
    for (sx, sy) in [
        (139.0, 207.0),
        (189.0, 207.0),
        (239.0, 207.0),
        (139.0, 127.0),
        (165.0, 127.0),
        (191.0, 87.0),
        (191.0, 47.0),
        (215.0, 47.0),
        (239.0, 47.0),
        (139.0, 110.0),
        (155.0, 94.0),
        (171.0, 78.0),
    ] {
        let p = at(sx, sy);
        probes.push((p[0], p[1]));
    }
    let core_at = |image: &RgbaImage, wx: f64, wy: f64| -> f64 {
        let (sx, sy) = pixel_at(&cam, wx, wy);
        let mut best = 0.0f64;
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let (x, y) = (sx as i64 + dx, sy as i64 + dy);
                if x < 0 || y < 0 || x >= 256 || y >= 256 {
                    continue;
                }
                best = best.max(rendered_coverage(image, x as u32, y as u32));
            }
        }
        best
    };
    for (wx, wy) in probes {
        let b = core_at(&before, wx, wy);
        let a = core_at(&after, wx, wy);
        assert!(
            b >= 0.5,
            "the hard (before) frame is missing geometry near world ({wx:.4},{wy:.4}) \
             (core ink {b:.3})"
        );
        assert!(
            a >= 0.5,
            "the unified (after) frame is missing geometry near world ({wx:.4},{wy:.4}) \
             (core ink {a:.3})"
        );
    }

    // The unified AA line is smoother than the hard one: in the line region
    // (x >= 100, clear of the circle) the sub-pixel hard ramp is binary (no
    // intermediate pixels) while the AA strokes carry partial-coverage edge
    // pixels (the 45-degree diagonal, in particular). Measured there so the
    // circle's own AA greys cannot mask the difference; a whole-frame distinct
    // sRGB grey-level count is not a sound smoothness metric (ADR-0008 §2).
    let partial_in_lines = |image: &RgbaImage| -> usize {
        let mut n = 0usize;
        for y in 0..SIZE {
            for x in 100..SIZE {
                let c = rendered_coverage(image, x, y);
                if c > 0.02 && c < 0.98 {
                    n += 1;
                }
            }
        }
        n
    };
    let partial_hard = partial_in_lines(&before);
    let partial_aa = partial_in_lines(&after);
    eprintln!("line-region partial-coverage pixels: hard={partial_hard} unified={partial_aa}");
    assert!(
        partial_aa >= 16 && partial_aa > partial_hard,
        "the unified AA line must carry partial-coverage edge pixels the hard ramp cannot \
         (hard={partial_hard} unified={partial_aa})"
    );
}
