#![allow(unused_imports, unused_macros)]
use super::*;

/// Required gap (the fence that would have caught B1): cross-class intensity
/// consistency. A same-colour **circle** (SDF), an **ellipse** (chord-expanded
/// `Lines`) and **straight line segments** (also `Lines`) share one frame; every
/// class must reach comparable core intensity (>= 0.9, no class > 20% lighter).
/// A half-intensity or dashed SDF class fails here.
#[test]
pub(crate) fn sdf_arc_cross_class_intensity_is_consistent() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let wpp = 0.5;
    // Camera centre chosen so every integer multiple of `wpp` lands on a pixel
    // centre (`pixel_world == (px - 127) * wpp`), so each class's stroke runs
    // through pixel centres and its peak is the design peak.
    let cam = camera(
        Point3 {
            x: 0.5 * wpp,
            y: 0.5 * wpp,
            z: 0.0,
        },
        wpp,
    );

    // Class A: SDF circle at world x = -24 (px 79), radius 7 (14 px).
    let circle_conic = circle(
        Point3 {
            x: -24.0,
            y: 0.0,
            z: 0.0,
        },
        7.0,
    );
    // Class B: ellipse chord-expanded to `Lines`, centre at the origin (px
    // 127,127), major 10 (20 px) along x, minor 6 along y. The rightmost vertex
    // is on a pixel centre and the tangent there is vertical, so the chord
    // column is full-intensity.
    let ellipse = RenderConic {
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
            y: 6.0,
            z: 0.0,
        },
        start: 0.0,
        sweep: TAU,
        full: true,
    };
    // Class C: straight segments about world x = 24 (px 175): a horizontal run
    // along the pixel row y = 0 and a vertical run along the column x = 24.
    let lines = straight_lines(
        Point3 {
            x: 24.0,
            y: 0.0,
            z: 0.0,
        },
        vec![
            [18.0, 0.0, 0.0],
            [30.0, 0.0, 0.0],
            [24.0, -6.0, 0.0],
            [24.0, 6.0, 0.0],
        ],
        3,
    );

    renderer
        .upload(&scene(vec![
            conic_batch(vec![circle_conic], 1),
            chord_lines_batch(&[ellipse], 2),
            lines,
        ]))
        .expect("upload mixed-class scene");
    let target = RenderTarget::new(SIZE, SIZE);
    renderer.render(cam, &target).expect("render mixed classes");
    let image = renderer.read_target_rgba().expect("read back");

    // Disjoint pixel bands: A (circle) world x < -12 -> px < 103; B (ellipse)
    // |world x| <= 12 -> px 103..=151; C (lines) world x > 12 -> px > 151.
    let peak_sdf = band_peak(&image, 0, 102);
    let peak_ellipse = band_peak(&image, 103, 151);
    let peak_lines = band_peak(&image, 152, SIZE - 1);
    eprintln!(
        "cross-class core peaks: sdf={peak_sdf:.3} ellipse={peak_ellipse:.3} lines={peak_lines:.3}"
    );
    for (name, peak) in [
        ("sdf circle", peak_sdf),
        ("ellipse chord", peak_ellipse),
        ("straight lines", peak_lines),
    ] {
        assert!(
            peak >= 0.9,
            "{name}: core intensity {peak:.3} is below the design peak 0.9"
        );
    }
    let lightest = peak_sdf.min(peak_ellipse).min(peak_lines);
    let heaviest = peak_sdf.max(peak_ellipse).max(peak_lines);
    assert!(
        lightest >= 0.8 * heaviest,
        "a class is >20% lighter than another (sdf={peak_sdf:.3} ellipse={peak_ellipse:.3} \
         lines={peak_lines:.3})"
    );

    // No gaps: sample the SDF circle's whole circumference; each sample must find
    // core ink within a ±2 px neighbourhood (the B1 forensics found an 11 px hole
    // = 15-16% of the circle near-black).
    let r = 7.0;
    let c = circle_conic.center;
    for k in 0..96 {
        let theta = k as f64 / 96.0 * TAU;
        let (wx, wy) = (c.x + r * theta.cos(), c.y + r * theta.sin());
        let (sx, sy) = pixel_at(&cam, wx, wy);
        let mut best = 0.0f64;
        for dy in -2i64..=2 {
            for dx in -2i64..=2 {
                let (x, y) = (sx as i64 + dx, sy as i64 + dy);
                if x < 0 || y < 0 || x >= SIZE as i64 || y >= SIZE as i64 {
                    continue;
                }
                best = best.max(rendered_coverage(&image, x as u32, y as u32));
            }
        }
        assert!(
            best >= 0.5,
            "SDF circle gap at angle {theta:.3}: no core ink within ±2 px (best {best:.3})"
        );
    }
}
/// Forensics-grade fence (a′): **profile ink-width parity**. A same-frame SDF
/// arc and a hard-aliased 1 px straight line must carry the same ink.
///
/// The image forensics measured the arc's stroke as 1.40-1.46 px vs the line's
/// 1.00 px (a √2 ratio). That was an artifact of integrating the **sRGB-encoded**
/// channel: a soft triangle stroke integrates to ~1.4 in sRGB while a hard 1 px
/// line stays 1.0, even though both carry exactly one pixel of **linear** light.
/// This fence integrates the linear coverage (`coverage_at`) across the stroke at
/// 48 angles and asserts ink ∈ [0.85, 1.15] px, matching the line within 15%.
/// A genuine width-scale regression (e.g. `w = √2 · world_per_px`, or a
/// non-orthonormal frame) fails here; the sRGB artifact does not.
#[test]
pub(crate) fn sdf_arc_ink_width_matches_straight_lines() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let wpp = 0.5;
    let cam = aligned_camera(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        wpp,
    );
    // SDF circle: 8 world units = 16 px on-screen radius, centred on a pixel
    // centre so the axis points are phase-aligned.
    let circle_conic = circle(
        Point3 {
            x: -20.0,
            y: 0.0,
            z: 0.0,
        },
        8.0,
    );
    // A hard-aliased 1 px vertical straight line, far from the ring.
    let lines = straight_lines(
        Point3 {
            x: 20.0,
            y: 0.0,
            z: 0.0,
        },
        vec![[20.0, -6.0, 0.0], [20.0, 6.0, 0.0]],
        5,
    );
    renderer
        .upload(&scene(vec![conic_batch(vec![circle_conic], 1), lines]))
        .expect("upload arc + line");
    let target = RenderTarget::new(SIZE, SIZE);
    renderer.render(cam, &target).expect("render arc + line");
    let image = renderer.read_target_rgba().expect("read back");

    // Reference: the straight line's ink per unit length.
    let (line_px, _) = pixel_at(&cam, 20.0, 0.0);
    let mut line_ink = 0.0;
    let mut rows = 0usize;
    for y in 120..=136u32 {
        let lo = line_px.saturating_sub(4);
        let hi = (line_px + 4).min(SIZE - 1);
        let mut sum = 0.0;
        for x in lo..=hi {
            sum += rendered_coverage(&image, x, y);
        }
        line_ink += sum;
        rows += 1;
    }
    let line_ink = line_ink / rows as f64;
    assert!(
        (0.9..=1.1).contains(&line_ink),
        "the hard 1 px straight line's ink {line_ink:.3} px is not 1.0"
    );

    let mut arc_ink = Vec::new();
    for k in 0..48 {
        let theta = k as f64 / 48.0 * TAU;
        arc_ink.push(radial_ink(&image, &cam, (-20.0, 0.0), 8.0, theta));
    }
    let mean = arc_ink.iter().sum::<f64>() / arc_ink.len() as f64;
    let min = arc_ink.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = arc_ink.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    eprintln!("ink width (px): sdf arc mean={mean:.3} [{min:.3}, {max:.3}] line={line_ink:.3}");
    for (k, &ink) in arc_ink.iter().enumerate() {
        assert!(
            (0.85..=1.15).contains(&ink),
            "SDF arc ink at angle {k} is {ink:.3} px, outside the [0.85, 1.15] band (the triangle \
             filter must carry exactly one pixel of linear coverage)"
        );
    }
    assert!(
        (mean - line_ink).abs() <= 0.15,
        "SDF arc ink {mean:.3} px vs straight-line ink {line_ink:.3} px differ by more than 15%"
    );
}
/// Forensics-grade fence (b′): **per-phase peak bounds**. The triangle filter's
/// peak is phase-dependent (0.5 when the curve runs exactly between two pixel
/// rows/columns, 1.0 when it passes through a pixel centre); it must never drop
/// below the geometric bound nor exceed full intensity. This is sampled across
/// 360 phases rather than asserted at one favourable pixel — the previous
/// `peak >= 0.9`-at-one-angle style claim is exactly what let a half-intensity
/// hairline hide.
#[test]
pub(crate) fn sdf_arc_peak_is_phase_dependent_within_the_aa_envelope() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let wpp = 0.5;
    let cam = aligned_camera(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        wpp,
    );
    let r = 8.0;
    let conic = circle(
        Point3 {
            x: -20.0,
            y: 0.0,
            z: 0.0,
        },
        r,
    );
    renderer
        .upload(&scene(vec![conic_batch(vec![conic], 1)]))
        .expect("upload circle");
    let target = RenderTarget::new(SIZE, SIZE);
    renderer.render(cam, &target).expect("render circle");
    let image = renderer.read_target_rgba().expect("read back");

    let mut peaks = Vec::new();
    for k in 0..360 {
        let theta = k as f64 / 360.0 * TAU;
        let (wx, wy) = (-20.0 + r * theta.cos(), r * theta.sin());
        let (sx, sy) = pixel_at(&cam, wx, wy);
        let mut best = 0.0f64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (x, y) = (sx as i64 + dx, sy as i64 + dy);
                if x < 0 || y < 0 || x >= SIZE as i64 || y >= SIZE as i64 {
                    continue;
                }
                best = best.max(rendered_coverage(&image, x as u32, y as u32));
            }
        }
        peaks.push(best);
    }
    let min = peaks.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = peaks.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean = peaks.iter().sum::<f64>() / peaks.len() as f64;
    eprintln!("per-phase peak (linear coverage): mean={mean:.3} [{min:.3}, {max:.3}]");
    // The perpendicular distance from the curve to the nearest pixel centre is
    // at most 0.5 px (choose the pixel with the nearest axis offset), so the
    // triangle filter never peaks below 0.5; the 0.45 bar allows the 8-bit
    // readback + decode slack.
    assert!(
        min >= 0.45,
        "the triangle filter's phase-minimum peak {min:.3} is below 0.45 (a half-intensity or \
         dashed hairline)"
    );
    assert!(
        max <= 1.0 + 1e-3,
        "the triangle filter's peak {max:.3} exceeds full intensity"
    );
    assert!(
        max >= 0.9,
        "no sampled phase reaches core intensity (max {max:.3}); a phase-aligned angle must"
    );
    assert!(
        min < 0.9,
        "the peak is not phase-dependent (min {min:.3}); the AA profile collapsed to a hard edge"
    );
}
/// Forensics-grade fence (c′): **continuity**. The integrated ink around the ring
/// must never dip below 50% of its median — a hole (the B1 axis-point dashes) or
/// a half-intensity stretch fails here even if a single favourable angle still
/// reaches full coverage.
#[test]
pub(crate) fn sdf_arc_ink_is_continuous_around_the_ring() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let wpp = 0.5;
    let cam = aligned_camera(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        wpp,
    );
    let r = 8.0;
    let conic = circle(
        Point3 {
            x: -20.0,
            y: 0.0,
            z: 0.0,
        },
        r,
    );
    renderer
        .upload(&scene(vec![conic_batch(vec![conic], 1)]))
        .expect("upload circle");
    let target = RenderTarget::new(SIZE, SIZE);
    renderer.render(cam, &target).expect("render circle");
    let image = renderer.read_target_rgba().expect("read back");

    let mut ink = Vec::new();
    for k in 0..360 {
        let theta = k as f64 / 360.0 * TAU;
        ink.push(radial_ink(&image, &cam, (-20.0, 0.0), r, theta));
    }
    let mut sorted = ink.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = sorted[sorted.len() / 2];
    let min = ink.iter().cloned().fold(f64::INFINITY, f64::min);
    eprintln!("ring ink continuity: median={median:.3} min={min:.3}");
    assert!(
        median > 0.5,
        "the ring's median ink {median:.3} px is too low"
    );
    for (k, &value) in ink.iter().enumerate() {
        assert!(
            value >= 0.5 * median,
            "ring ink at angle {k} is {value:.3} px, below 50% of the median {median:.3} px \
             (a gap or a half-intensity stretch)"
        );
    }
}
