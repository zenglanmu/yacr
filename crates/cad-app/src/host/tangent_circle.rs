
/// The centre of a radius-`radius` circle tangent to two LINEs.
///
/// Each line is offset by `±radius` along its unit normal; every pairing of the
/// two offsets intersects at a candidate centre, and the candidate nearest the
/// two user picks wins. A zero/invalid radius, a degenerate direction, parallel
/// lines or a non-finite candidate is refused by name. The tangent point on each
/// line is implicit: the returned centre is exactly `radius` from both infinite
/// lines, which is the definition of tangency.
fn tangent_circle_center(
    first: (cad_domain::Point3, cad_domain::Point3),
    second: (cad_domain::Point3, cad_domain::Point3),
    first_pick: cad_domain::Point3,
    second_pick: cad_domain::Point3,
    radius: f64,
) -> CadResult<cad_domain::Point3> {
    if !radius.is_finite() || radius <= 0.0 {
        return Err(CadError::InvalidInput(
            "circle.ttr.radius: TTR needs a positive typed radius".into(),
        ));
    }
    let unit = |line: (cad_domain::Point3, cad_domain::Point3)| -> CadResult<(f64, f64, f64, f64, f64, f64)> {
        let (a, b) = line;
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= f64::EPSILON {
            return Err(CadError::InvalidInput(
                "circle.ttr.degenerate: a tangent LINE has no direction".into(),
            ));
        }
        let ux = dx / length;
        let uy = dy / length;
        Ok((a.x, a.y, ux, uy, -uy, ux))
    };
    let (ax, ay, aux, auy, anx, any) = unit(first)?;
    let (bx, by, bux, buy, bnx, bny) = unit(second)?;
    let cross = aux * buy - auy * bux;
    if cross.abs() <= 1e-12 {
        return Err(CadError::InvalidInput(
            "circle.ttr.parallel: parallel tangent lines have no finite TTR circle".into(),
        ));
    }
    let mut best: Option<(f64, cad_domain::Point3)> = None;
    for first_sign in [-1.0_f64, 1.0] {
        for second_sign in [-1.0_f64, 1.0] {
            let p1 = cad_domain::Point3 {
                x: ax + anx * radius * first_sign,
                y: ay + any * radius * first_sign,
                z: 0.0,
            };
            let p2 = cad_domain::Point3 {
                x: bx + bnx * radius * second_sign,
                y: by + bny * radius * second_sign,
                z: 0.0,
            };
            let cx = p2.x - p1.x;
            let cy = p2.y - p1.y;
            let t = (cx * buy - cy * bux) / cross;
            let center = cad_domain::Point3 {
                x: p1.x + aux * t,
                y: p1.y + auy * t,
                z: 0.0,
            };
            if !center.x.is_finite() || !center.y.is_finite() {
                continue;
            }
            let score = (center.x - first_pick.x).hypot(center.y - first_pick.y)
                + (center.x - second_pick.x).hypot(center.y - second_pick.y);
            if best.is_none_or(|(best_score, _)| score < best_score) {
                best = Some((score, center));
            }
        }
    }
    best.map(|(_, center)| center).ok_or_else(|| {
        CadError::InvalidInput("circle.ttr.no_solution: no tangent circle of this radius".into())
    })
}

#[cfg(test)]
mod ttr_tests {
    use super::*;
    use cad_domain::Point3;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn a_tangent_circle_is_radius_distant_from_both_lines() {
        // The X and Y axes; the picked points choose the +X/+Y quadrant.
        let center = tangent_circle_center(
            (p(0.0, -10.0), p(0.0, 10.0)),
            (p(-10.0, 0.0), p(10.0, 0.0)),
            p(0.0, 4.0),
            p(4.0, 0.0),
            2.0,
        )
        .unwrap();
        assert!((center.x.abs() - 2.0).abs() < 1e-9, "{center:?}");
        assert!((center.y.abs() - 2.0).abs() < 1e-9, "{center:?}");
    }

    #[test]
    fn parallel_lines_and_a_zero_radius_are_named_refusals() {
        let parallel = tangent_circle_center(
            (p(0.0, 0.0), p(10.0, 0.0)),
            (p(0.0, 5.0), p(10.0, 5.0)),
            p(1.0, 0.0),
            p(1.0, 5.0),
            2.0,
        );
        assert!(
            matches!(parallel, Err(CadError::InvalidInput(message)) if message.contains("circle.ttr.parallel"))
        );
        let zero = tangent_circle_center(
            (p(0.0, 0.0), p(10.0, 0.0)),
            (p(0.0, 5.0), p(10.0, 5.0)),
            p(1.0, 0.0),
            p(1.0, 5.0),
            0.0,
        );
        assert!(
            matches!(zero, Err(CadError::InvalidInput(message)) if message.contains("circle.ttr.radius"))
        );
    }
}
