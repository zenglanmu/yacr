#![allow(unused_imports, unused_macros)]
use super::*;

/// Required gap (S3): the quad margin must be floored at ~2 world pixels so a
/// small on-screen circle's ~1 px anti-aliased fringe is not clipped at the four
/// axis points, where the quad edge is nearest the ring. The ring is placed
/// **half a pixel** off the pixel grid so the outer fringe is observable; a pure
/// 2% relative margin clips it below ~25 px on-screen radius.
#[test]
pub(crate) fn sdf_arc_small_circle_fringe_survives_zoom_out() {
    let Some(gpu0) = gpu() else {
        return;
    };
    drop(gpu0);
    let wpp = 1.0;
    let base = Point3 {
        x: 1_000_000.0,
        y: -500_000.0,
        z: 0.0,
    };
    // On-screen radius (px) sweeps from comfortable to deep zoom-out. The ring
    // radius is a half-integer number of pixels so it falls between pixel centres.
    for &screen_radius in &[40.0f64, 20.0, 10.0, 5.0, 3.0] {
        let Some(gpu) = gpu() else {
            return;
        };
        let mut renderer = init(gpu);
        let radius_px = screen_radius + 0.5;
        let world_radius = radius_px * wpp;
        let conic = circle(base, world_radius);
        let cam = aligned_camera(base, wpp);
        renderer
            .upload(&scene(vec![conic_batch(vec![conic], 1)]))
            .expect("upload small circle");
        let target = RenderTarget::new(SIZE, SIZE);
        renderer.render(cam, &target).expect("render small circle");
        let image = renderer.read_target_rgba().expect("read back");

        // Outermost ink extent (max distance-to-curve in px that still carries
        // ink) along the 4 axis directions and a 45-degree reference.
        let extent = |dir: (f64, f64)| -> f64 {
            let (dx, dy) = dir;
            let (rx, ry) = (base.x + world_radius * dx, base.y + world_radius * dy);
            let (sx, sy) = pixel_at(&cam, rx, ry);
            let mut outer = 0.0f64;
            for oy in -3i64..=3 {
                for ox in -3i64..=3 {
                    let (x, y) = (sx as i64 + ox, sy as i64 + oy);
                    if x < 0 || y < 0 || x >= SIZE as i64 || y >= SIZE as i64 {
                        continue;
                    }
                    let (wx, wy) = pixel_world(&cam, x as u32, y as u32);
                    let d_px = analytic_distance(&conic, (wx, wy)) / wpp;
                    if rendered_coverage(&image, x as u32, y as u32) >= 0.25 {
                        outer = outer.max(d_px);
                    }
                }
            }
            outer
        };
        let axis = [
            extent((1.0, 0.0)),
            extent((-1.0, 0.0)),
            extent((0.0, 1.0)),
            extent((0.0, -1.0)),
        ];
        let reference = extent((
            std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
        ));
        eprintln!(
            "screen radius {screen_radius}px: axis fringe extents {axis:?}, 45deg {reference:.3}"
        );
        for (i, &a) in axis.iter().enumerate() {
            assert!(
                a >= 0.5 * reference,
                "screen radius {screen_radius}px: axis {i} fringe extent {a:.3} is clipped vs the \
                 45-degree reference {reference:.3}"
            );
        }
    }
}
/// Required gap (S4): a transparent conic batch has no supported draw path, so it
/// is **rejected at upload** rather than silently dropped. An invisible
/// (`alpha <= 0`) conic is not rejected — it is reported as invisible.
#[test]
pub(crate) fn transparent_conic_batch_is_rejected_at_upload() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let mut batch = conic_batch(
        vec![circle(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            10.0,
        )],
        1,
    );
    batch.alpha = 0.5;
    let err = renderer
        .upload(&scene(vec![batch]))
        .expect_err("a transparent conic batch must be rejected");
    assert!(
        matches!(err, cad_domain::CadError::InvalidInput(_)),
        "expected InvalidInput, got {err:?}"
    );

    // An invisible conic is accepted (it is reported, never silently drawn).
    let mut invisible = conic_batch(
        vec![circle(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            10.0,
        )],
        2,
    );
    invisible.alpha = 0.0;
    renderer
        .upload(&scene(vec![invisible]))
        .expect("an invisible conic batch must be accepted (reported, not drawn)");
    assert_eq!(renderer.arc_instance_count(), 0);
}
/// N2: a degenerate conic skipped at pack is **counted**, never silent.
#[test]
pub(crate) fn degenerate_conic_skip_is_counted() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let degenerate = RenderConic {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        major: Point3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        },
        minor: Point3 {
            x: 0.0,
            y: 10.0,
            z: 0.0,
        },
        start: 0.0,
        sweep: 0.0,
        full: false,
    };
    renderer
        .upload(&scene(vec![conic_batch(vec![degenerate], 1)]))
        .expect("upload degenerate conic batch");
    assert_eq!(
        renderer.arc_instance_count(),
        0,
        "a degenerate conic must not be instanced"
    );
    assert_eq!(
        renderer.arc_degenerate_skips(),
        1,
        "the degenerate skip must be counted"
    );
}
/// Fence (h): visual acceptance. Render a **mixed arc + line real drawing** twice
/// — once with the conics chord-expanded (`before`, the pre-SDF draw) and once as
/// SDF instances (`after`) — into a NEW output directory. The straight lines are
/// identical in both frames, so the SDF ring can be compared against them. The
/// SDF frame must be continuous (no gaps), reach full core opacity, and carry a
/// **profile ink** (integrated linear coverage) consistent with the lines; there
/// is **no** byte-identity claim with chords. This is the sanctioned
/// semantic-change evidence (`docs/adr/0008-sdf-conic-rendering.md`).
#[test]
#[ignore = "real-GPU visual acceptance; writes PNGs to YACR_SDF_ARC_OUT"]
pub(crate) fn sdf_arc_visual_acceptance_before_after() {
    let Some(gpu) = gpu() else {
        return;
    };
    eprintln!("SDF arc visual adapter: {:?}", gpu.adapter);
    let mut renderer = init(gpu);
    let base = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    // A small "part" drawing: a bolt circle, two arcs and a hub, plus straight
    // line segments (identical in both frames) so weight can be compared.
    let conics = vec![
        circle(base, 0.8),
        arc(base, 0.6, 0.0, 1.6),
        arc(base, 0.6, 2.0, -1.2),
        circle(base, 0.35),
    ];
    let lines = straight_lines(
        base,
        vec![
            [-0.95, 0.0, 0.0],
            [-0.55, 0.0, 0.0],
            [0.55, 0.0, 0.0],
            [0.95, 0.0, 0.0],
            [0.0, -0.95, 0.0],
            [0.0, -0.55, 0.0],
        ],
        9,
    );
    let world_per_px = 2.0 / 256.0; // 256 px spans 2 world units
    let cam = aligned_camera(base, world_per_px);
    let target = RenderTarget::new(256, 256);

    // after: the SDF instance draw plus the straight lines.
    renderer
        .upload(&scene(vec![conic_batch(conics.clone(), 1), lines.clone()]))
        .expect("upload SDF conics");
    renderer.render(cam, &target).expect("render SDF");
    let after = renderer.read_target_rgba().expect("read SDF frame");

    // before: the same analytic geometry chord-expanded plus the straight lines.
    renderer
        .upload(&scene(vec![chord_lines_batch(&conics, 1), lines.clone()]))
        .expect("upload chord lines");
    renderer.render(cam, &target).expect("render chords");
    let before = renderer.read_target_rgba().expect("read chord frame");

    let dir = std::env::var("YACR_SDF_ARC_OUT")
        .unwrap_or_else(|_| "/tmp/opencode/yacr-sdf-arcs-v3".to_string());
    std::fs::create_dir_all(&dir).expect("create output dir");
    std::fs::write(
        format!("{dir}/before-chord.png"),
        cad_render_wgpu::headless::encode_png(&before).expect("encode before"),
    )
    .expect("write before");
    std::fs::write(
        format!("{dir}/after-sdf.png"),
        cad_render_wgpu::headless::encode_png(&after).expect("encode after"),
    )
    .expect("write after");
    eprintln!("wrote SDF arc before/after to {dir}");

    assert!(
        before.count_differing_from(before.pixel(0, 0), 8) > 100,
        "the chord (before) frame is blank"
    );
    assert!(
        after.count_differing_from(after.pixel(0, 0), 8) > 100,
        "the SDF (after) frame is blank"
    );
    assert_ne!(
        before.pixels, after.pixels,
        "the SDF draw must differ from the chord draw (no byte-identity claim)"
    );

    // Acceptance bar (image forensics): the SDF ring is continuous (no gaps),
    // reaches full core opacity, and matches the straight-line weight.
    let r = 0.8;
    let mut ring_peak = 0.0f64;
    for k in 0..144 {
        let theta = k as f64 / 144.0 * TAU;
        let (wx, wy) = (base.x + r * theta.cos(), base.y + r * theta.sin());
        let (sx, sy) = pixel_at(&cam, wx, wy);
        let mut best = 0.0f64;
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let (x, y) = (sx as i64 + dx, sy as i64 + dy);
                if x < 0 || y < 0 || x >= 256 || y >= 256 {
                    continue;
                }
                best = best.max(rendered_coverage(&after, x as u32, y as u32));
            }
        }
        assert!(
            best >= 0.5,
            "SDF ring gap at angle {theta:.3}: no core ink within ±2 px (best {best:.3})"
        );
        ring_peak = ring_peak.max(best);
    }
    // A straight-line pixel (the horizontal run at y = 0, world x in [-0.95,-0.55])
    // is fully opaque; the SDF ring core must be comparable.
    let (lx, ly) = pixel_at(&cam, -0.75, 0.0);
    let line_peak = rendered_coverage(&after, lx, ly);
    eprintln!("(h) ring core peak={ring_peak:.3} line core={line_peak:.3}");
    assert!(
        ring_peak >= 0.9,
        "the SDF ring core {ring_peak:.3} does not reach full opacity"
    );
    assert!(
        ring_peak >= 0.8 * line_peak,
        "the SDF ring ({ring_peak:.3}) is >20% lighter than the straight lines ({line_peak:.3})"
    );

    // Profile **ink** parity (the forensics-grade claim): the ring's integrated
    // *linear* coverage per unit length must match the hard 1 px straight line's.
    // The lines cross the ring near 0/180/270 degrees, so those rays are skipped.
    let mut line_ink = 0.0f64;
    for y in ly.saturating_sub(2)..=(ly + 2).min(255) {
        line_ink += rendered_coverage(&after, lx, y);
    }
    let mut ring_ink = Vec::new();
    for k in (5..=175).chain(185..=265).chain(275..=355) {
        let theta = k as f64 * std::f64::consts::PI / 180.0;
        ring_ink.push(radial_ink(&after, &cam, (base.x, base.y), r, theta));
    }
    let ring_ink_mean = ring_ink.iter().sum::<f64>() / ring_ink.len() as f64;
    let ring_ink_min = ring_ink.iter().cloned().fold(f64::INFINITY, f64::min);
    let ring_ink_max = ring_ink.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    eprintln!(
        "(h) ring ink mean={ring_ink_mean:.3} [{ring_ink_min:.3}, {ring_ink_max:.3}] px, \
         line ink={line_ink:.3} px"
    );
    for (i, &ink) in ring_ink.iter().enumerate() {
        assert!(
            (0.85..=1.15).contains(&ink),
            "(h) SDF ring ink sample {i} is {ink:.3} px, outside the [0.85, 1.15] band"
        );
    }
    assert!(
        (ring_ink_mean - line_ink).abs() <= 0.15,
        "(h) the SDF ring ink {ring_ink_mean:.3} px and the straight-line ink {line_ink:.3} px \
         differ by more than 15%"
    );

    // Smoother: both paths now share the unified AA stroke (ADR-0009), so the
    // chord draw is no longer a hard-aliased baseline and the "SDF at least as
    // anti-aliased as the chord draw" *ordering* (distinct sRGB grey-level
    // counts) is no longer a sound smoothness metric — the two AA rasterizations
    // merely produce different grey populations (measured ~137 vs ~152; a
    // grey-level count is an sRGB-encoded heuristic, see ADR-0008 §2). Assert
    // instead that both frames carry genuine anti-aliasing (a hard/binary draw
    // has only a handful of levels) and report the counts for the record.
    let levels = |image: &RgbaImage| -> usize {
        let mut set = std::collections::BTreeSet::new();
        for p in image.pixels.as_chunks::<4>().0 {
            if p[0] > 8 && p[0] < 247 {
                set.insert(p[0]);
            }
        }
        set.len()
    };
    eprintln!(
        "AA grey levels: chord={} sdf={}",
        levels(&before),
        levels(&after)
    );
    assert!(
        levels(&before) >= 32 && levels(&after) >= 32,
        "both the chord and the SDF frame must carry anti-aliased edges \
         (chord={} sdf={})",
        levels(&before),
        levels(&after)
    );
}
