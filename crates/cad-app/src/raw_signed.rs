
// --- exact boundary moments -------------------------------------------------

/// Raw (stored-orientation) signed area of the segments.
fn raw_signed_area(segments: &[Segment]) -> f64 {
    let mut area = 0.0;
    for segment in segments {
        match segment {
            Segment::Line { a, b } => {
                area += 0.5 * (a[0] * b[1] - b[0] * a[1]);
            }
            Segment::Arc {
                center,
                a,
                b,
                start,
                sweep,
            } => {
                let a1 = center[0] * b[1] - center[1] * b[0];
                let a2 = -center[0] * a[1] + center[1] * a[0];
                let d = a[0] * b[1] - a[1] * b[0];
                let theta_b = start + sweep;
                area += 0.5
                    * (a1 * (theta_b.sin() - start.sin()) - a2 * (theta_b.cos() - start.cos())
                        + d * sweep);
            }
        }
    }
    area
}

/// Raw boundary integrals for line/arc segments in their stored orientation.
fn raw_moments(segments: &[Segment]) -> Option<PlanarMoments> {
    let mut x_dy = 0.0;
    let mut y_dx = 0.0;
    let mut x2_dy = 0.0;
    let mut y2_dx = 0.0;
    let mut x3_dy = 0.0;
    let mut y3_dx = 0.0;
    let mut x2y_dy = 0.0;
    for segment in segments {
        match segment {
            Segment::Line { a, b } => {
                let x0 = a[0];
                let y0 = a[1];
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                x_dy += dy * (x0 + dx * 0.5);
                x2_dy += dy * (x0 * x0 + x0 * dx + dx * dx / 3.0);
                x3_dy +=
                    dy * (x0 * x0 * x0 + 1.5 * x0 * x0 * dx + x0 * dx * dx + dx * dx * dx / 4.0);
                y_dx += dx * (y0 + dy * 0.5);
                y2_dx += dx * (y0 * y0 + y0 * dy + dy * dy / 3.0);
                y3_dx +=
                    dx * (y0 * y0 * y0 + 1.5 * y0 * y0 * dy + y0 * dy * dy + dy * dy * dy / 4.0);
                x2y_dy += dy
                    * (x0 * x0 * y0
                        + (x0 * x0 * dy + 2.0 * x0 * dx * y0) / 2.0
                        + (2.0 * x0 * dx * dy + dx * dx * y0) / 3.0
                        + dx * dx * dy / 4.0);
            }
            Segment::Arc {
                center,
                a,
                b,
                start,
                sweep,
            } => {
                let x = poly_linear(center[0], a[0], b[0]);
                let y = poly_linear(center[1], a[1], b[1]);
                let dx = poly_linear(0.0, b[0], -a[0]);
                let dy = poly_linear(0.0, b[1], -a[1]);
                let x2 = poly_mul(&x, &x);
                let y2 = poly_mul(&y, &y);
                let x3 = poly_mul(&x2, &x);
                let y3 = poly_mul(&y2, &y);
                let theta_a = *start;
                let theta_b = start + sweep;
                x_dy += integrate_poly(&poly_mul(&x, &dy), theta_a, theta_b);
                y_dx += integrate_poly(&poly_mul(&y, &dx), theta_a, theta_b);
                x2_dy += integrate_poly(&poly_mul(&x2, &dy), theta_a, theta_b);
                y2_dx += integrate_poly(&poly_mul(&y2, &dx), theta_a, theta_b);
                x3_dy += integrate_poly(&poly_mul(&x3, &dy), theta_a, theta_b);
                y3_dx += integrate_poly(&poly_mul(&y3, &dx), theta_a, theta_b);
                x2y_dy += integrate_poly(&poly_mul(&poly_mul(&x2, &y), &dy), theta_a, theta_b);
            }
        }
    }
    Some(PlanarMoments {
        area: 0.5 * (x_dy - y_dx),
        first_x: 0.5 * x2_dy,
        first_y: -0.5 * y2_dx,
        second_x: x3_dy / 3.0,
        second_y: -y3_dx / 3.0,
        second_xy: 0.5 * x2y_dy,
    })
}

// --- trigonometric polynomial integration ----------------------------------

type Poly = Vec<(u8, u8, f64)>;

fn poly_linear(c: f64, a: f64, b: f64) -> Poly {
    vec![(0, 0, c), (1, 0, a), (0, 1, b)]
}

fn poly_mul(left: &Poly, right: &Poly) -> Poly {
    let mut terms: Vec<(u8, u8, f64)> = Vec::new();
    for &(i, j, ci) in left {
        for &(k, l, ck) in right {
            let (ii, jj) = (i + k, j + l);
            if let Some(entry) = terms.iter_mut().find(|(ei, ej, _)| *ei == ii && *ej == jj) {
                entry.2 += ci * ck;
            } else {
                terms.push((ii, jj, ci * ck));
            }
        }
    }
    terms
}

fn integrate_poly(poly: &Poly, a: f64, b: f64) -> f64 {
    poly.iter()
        .map(|&(i, j, c)| c * (trig_antiderivative(i, j, b) - trig_antiderivative(i, j, a)))
        .sum()
}

fn trig_antiderivative(i: u8, j: u8, t: f64) -> f64 {
    match (i, j) {
        (0, 0) => t,
        (1, 0) => t.sin(),
        (0, 1) => -t.cos(),
        (2, 0) => t * 0.5 + (2.0 * t).sin() * 0.25,
        (1, 1) => t.sin().powi(2) * 0.5,
        (0, 2) => t * 0.5 - (2.0 * t).sin() * 0.25,
        (3, 0) => t.sin() - t.sin().powi(3) / 3.0,
        (2, 1) => -t.cos().powi(3) / 3.0,
        (1, 2) => t.sin().powi(3) / 3.0,
        (0, 3) => -t.cos() + t.cos().powi(3) / 3.0,
        (4, 0) => 3.0 * t / 8.0 + (2.0 * t).sin() / 4.0 + (4.0 * t).sin() / 32.0,
        (3, 1) => -t.cos().powi(4) / 4.0,
        (2, 2) => t / 8.0 - (4.0 * t).sin() / 32.0,
        (1, 3) => t.sin().powi(4) / 4.0,
        (0, 4) => 3.0 * t / 8.0 - (2.0 * t).sin() / 4.0 + (4.0 * t).sin() / 32.0,
        _ => 0.0,
    }
}

fn angle_inside(angle: f64, start: f64, sweep: f64) -> bool {
    if sweep == 0.0 {
        return false;
    }
    let mut delta = (angle - start) % std::f64::consts::TAU;
    if sweep >= 0.0 {
        if delta < 0.0 {
            delta += std::f64::consts::TAU;
        }
        delta <= sweep + 1e-12
    } else {
        delta = (start - angle) % std::f64::consts::TAU;
        if delta < 0.0 {
            delta += std::f64::consts::TAU;
        }
        delta <= -sweep + 1e-12
    }
}

fn dot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn perp(direction: [f64; 2]) -> [f64; 2] {
    [-direction[1], direction[0]]
}
