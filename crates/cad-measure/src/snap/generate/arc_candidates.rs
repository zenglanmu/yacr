#[allow(clippy::too_many_arguments)]
pub(crate) fn arc_candidates(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    if !radius.is_finite() || radius.abs() < EPS || !sweep.is_finite() || sweep.abs() < EPS {
        return;
    }
    let radius = radius.abs();
    let sweep = normalize_sweep(sweep);
    if !start.is_finite() {
        return;
    }
    let (ax, ay, _) = arbitrary_axis(normal);
    let point_at = |t: f64| {
        add(
            center,
            add(scale(ax, t.cos() * radius), scale(ay, t.sin() * radius)),
        )
    };
    let full = sweep.abs() >= TAU - 1e-9;
    let in_sweep = move |theta: f64| {
        full || {
            let t = (theta - start) / sweep;
            (0.0..=1.0).contains(&t)
        }
    };
    push_point(out, SnapKind::Center, center, format!("{prefix}center"));
    push_point(
        out,
        SnapKind::Endpoint,
        point_at(start),
        format!("{prefix}vertex:0"),
    );
    push_point(
        out,
        SnapKind::Endpoint,
        point_at(start + sweep),
        format!("{prefix}vertex:1"),
    );
    push_point(
        out,
        SnapKind::Midpoint,
        point_at(start + sweep * 0.5),
        format!("{prefix}arc"),
    );
    for k in 0..4 {
        let q = k as f64 * FRAC_PI_2;
        if in_sweep(q) {
            push_point(
                out,
                SnapKind::Quadrant,
                point_at(q),
                format!("{prefix}quadrant:{k}"),
            );
        }
    }
    if let Some(p) = probe {
        let d = sub(p, center);
        let angle = dot(d, ay).atan2(dot(d, ax));
        for candidate in [angle, angle + std::f64::consts::PI] {
            if in_sweep(candidate) {
                push_point(
                    out,
                    SnapKind::Perpendicular,
                    point_at(candidate),
                    format!("{prefix}arc"),
                );
                break;
            }
        }
    }
}
