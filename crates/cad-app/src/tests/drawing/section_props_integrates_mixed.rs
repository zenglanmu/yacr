
#[test]
fn section_props_integrates_a_mixed_circular_elliptical_hatch_exactly() {
    let hatch = mixed_arc_hatch();
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=54.977871",
        "centroid=(-0.000000, -1.273240)",
        "Ix=172.018121",
        "Iy=343.611696",
        "Sx=46.157547",
        "Sy=68.722339",
        "Zx=82.721720",
        "Zy=116.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a mixed circular/elliptical hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

fn closed_cubic_spline(id: u128) -> (DbEntity, DbEntity) {
    let mut control_points = Vec::new();
    for index in 0..8 {
        let angle = std::f64::consts::TAU * index as f64 / 8.0;
        control_points.push(p3(5.0 * angle.cos(), 5.0 * angle.sin(), 0.0));
    }
    control_points.push(control_points[0]);
    let knots = clamped_uniform_knots(control_points.len(), 3);
    let weights = vec![1.0; control_points.len()];
    let spline = ent(
        id,
        SemanticGeometry::Spline {
            degree: 3,
            knots: knots.clone(),
            control_points: control_points.clone(),
            weights: weights.clone(),
            closed: true,
        },
        id as i64,
    );
    let curve = NurbsCurve::new(3, control_points, knots, weights).expect("spline");
    let (start, end) = curve.domain();
    let points: Vec<Point3> = (0..4096)
        .map(|index| {
            let t = start + (end - start) * index as f64 / 4096.0;
            curve.evaluate(t)
        })
        .collect();
    let sampled = ent(
        id + 1,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; 4096],
            closed: true,
            width: 0.0,
        },
        (id + 1) as i64,
    );
    (spline, sampled)
}

fn summary_value(summary: &Diagnostic, key: &str) -> f64 {
    let needle = format!("{key}=");
    let start = summary
        .message
        .find(&needle)
        .unwrap_or_else(|| panic!("missing {key}\n{}", summary.message))
        + needle.len();
    let rest = &summary.message[start..];
    let end = rest.find([' ', '\n']).unwrap_or(rest.len());
    rest[..end].parse().expect("numeric summary value")
}

#[test]
fn section_props_integrates_a_closed_spline_exactly() {
    let (spline_entity, sampled_entity) = closed_cubic_spline(10);
    let (mut spline_app, mut spline_session) = app_with(vec![spline_entity]);
    select(&mut spline_session, 10);
    let spline_outcome =
        run(&mut spline_app, &mut spline_session, CommandPayload::None).expect("SECTIONPROPS");
    let spline_summary = summary(&spline_outcome);
    assert!(
        !spline_summary.message.contains("approximate"),
        "the closed spline S/Z is exact: {}",
        spline_summary.message
    );
    let exact = spline_outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );

    let (mut sampled_app, mut sampled_session) = app_with(vec![sampled_entity]);
    select(&mut sampled_session, 11);
    let sampled_outcome =
        run(&mut sampled_app, &mut sampled_session, CommandPayload::None).expect("SECTIONPROPS");
    let sampled_summary = summary(&sampled_outcome);
    for key in ["area", "Ix", "Iy", "Sx", "Sy", "Zx", "Zy"] {
        let exact_value = summary_value(spline_summary, key);
        let sampled_value = summary_value(sampled_summary, key);
        let scale = exact_value.abs().max(1.0);
        assert!(
            (exact_value - sampled_value).abs() / scale < 2e-3,
            "{key}: exact {exact_value} vs 4096-gon {sampled_value}"
        );
    }
}

fn rational_circle_spline(id: u128) -> DbEntity {
    let r = 5.0;
    let control_points = vec![
        p3(r, 0.0, 0.0),
        p3(r, r, 0.0),
        p3(0.0, r, 0.0),
        p3(-r, r, 0.0),
        p3(-r, 0.0, 0.0),
        p3(-r, -r, 0.0),
        p3(0.0, -r, 0.0),
        p3(r, -r, 0.0),
        p3(r, 0.0, 0.0),
    ];
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let weights = vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0];
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
            control_points,
            weights,
            closed: true,
        },
        id as i64,
    )
}

#[test]
fn section_props_integrates_a_rational_circle_spline_exactly() {
    let (mut app, mut session) = app_with(vec![rational_circle_spline(10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Ix=490.873852",
        "Iy=490.873852",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a rational circle spline is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );
}

fn rational_cubic_circle_spline(id: u128) -> DbEntity {
    let r = 5.0;
    let q = std::f64::consts::FRAC_1_SQRT_2;
    // Quadratic quarter circle, then exact rational degree elevation to cubic.
    let h0 = [r, 0.0, 1.0];
    let h1 = [q * r, q * r, q];
    let h2 = [0.0, r, 1.0];
    let e0 = h0;
    let e1 = [
        (h0[0] + 2.0 * h1[0]) / 3.0,
        (h0[1] + 2.0 * h1[1]) / 3.0,
        (h0[2] + 2.0 * h1[2]) / 3.0,
    ];
    let e2 = [
        (2.0 * h1[0] + h2[0]) / 3.0,
        (2.0 * h1[1] + h2[1]) / 3.0,
        (2.0 * h1[2] + h2[2]) / 3.0,
    ];
    let e3 = h2;
    let quarter = [e0, e1, e2, e3].map(|h| [h[0] / h[2], h[1] / h[2]]);
    let quarter_weights = [e0[2], e1[2], e2[2], e3[2]];
    let mut control_points = Vec::new();
    let mut weights = Vec::new();
    for segment in 0..4 {
        let angle = std::f64::consts::FRAC_PI_2 * segment as f64;
        let (sin, cos) = angle.sin_cos();
        for index in 0..4 {
            if segment > 0 && index == 0 {
                continue;
            }
            let [x, y] = quarter[index];
            control_points.push(p3(cos * x - sin * y, sin * x + cos * y, 0.0));
            weights.push(quarter_weights[index]);
        }
    }
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![
                0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0,
            ],
            control_points,
            weights,
            closed: true,
        },
        id as i64,
    )
}

#[test]
fn section_props_integrates_a_rational_cubic_circle_spline_exactly() {
    let (mut app, mut session) = app_with(vec![rational_cubic_circle_spline(10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Ix=490.873852",
        "Iy=490.873852",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a rational cubic circle spline is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );
}
