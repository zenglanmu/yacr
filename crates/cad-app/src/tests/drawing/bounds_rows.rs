
pub(crate) fn bounds_of_rows(rows: &[DbEntity]) -> (Point3, Point3) {
    crate::app_drawing_view::bounds_of(rows).expect("pair bounds")
}

pub(crate) fn box_only_fixture() -> Vec<DbEntity> {
    vec![
        entity(10, "AcDbEntity", SemanticGeometry::Mesh(box_mesh()), 1),
        entity(
            20,
            "AcDbEntity",
            SemanticGeometry::Point(point3(50.0, 50.0, 0.0)),
            2,
        ),
    ]
}

pub(crate) fn box_points() -> Vec<Point3> {
    let mut points = Vec::new();
    for z in [0.0, 10.0] {
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)] {
            points.push(point3(x, y, z));
        }
    }
    points
}

pub(crate) fn fixture_points() -> Vec<Point3> {
    let mut points = box_points();
    points.push(point3(20.0, 0.0, 0.0));
    points.push(point3(30.0, 0.0, 10.0));
    points
}

pub(crate) fn projected_bounds(points: &[Point3], direction: &str) -> (Point3, Point3) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in points {
        let (x, y) = projected(direction, *point);
        min.0 = min.0.min(x);
        min.1 = min.1.min(y);
        max.0 = max.0.max(x);
        max.1 = max.1.max(y);
    }
    (point3(min.0, min.1, 0.0), point3(max.0, max.1, 0.0))
}

pub(crate) fn fixture_center(direction: &str) -> (f64, f64) {
    let (min, max) = projected_bounds(&fixture_points(), direction);
    ((min.x + max.x) * 0.5, (min.y + max.y) * 0.5)
}

pub(crate) fn rotation_transform(degrees: f64, center: (f64, f64)) -> cad_domain::Transform3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut matrix = cad_domain::Transform3::identity().matrix;
    matrix[0][0] = cos;
    matrix[0][1] = -sin;
    matrix[0][3] = center.0 - cos * center.0 + sin * center.1;
    matrix[1][0] = sin;
    matrix[1][1] = cos;
    matrix[1][3] = center.1 - sin * center.0 - cos * center.1;
    cad_domain::Transform3 { matrix }
}

pub(crate) fn rotate_about(point: (f64, f64), degrees: f64, center: (f64, f64)) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    (
        center.0 + cos * dx - sin * dy,
        center.1 + sin * dx + cos * dy,
    )
}

pub(crate) fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
}

pub(crate) fn assert_zero_write(
    app: &Application,
    revision_before: Revision,
    viewports: usize,
    layers: usize,
) {
    assert_eq!(
        drawing(app).revision(),
        revision_before,
        "refusal writes nothing"
    );
    assert_eq!(
        first_layout(app).viewports.len(),
        viewports,
        "viewport count"
    );
    assert_eq!(drawing(app).layers().count(), layers, "layer count");
}

pub(crate) fn assert_record(
    app: &Application,
    document: DocumentId,
    layout: LayoutId,
    layer: LayerId,
    want: (f64, (f64, f64)),
) {
    let got = app
        .drawing_view_rotations
        .get(&(document, layout, layer))
        .copied()
        .unwrap_or_else(|| panic!("missing rotation record for layer {}", layer.0));
    assert!(
        close(got.0, want.0) && close(got.1 .0, want.1 .0) && close(got.1 .1, want.1 .1),
        "rotation record got {got:?}, want {want:?}"
    );
}

pub(crate) fn line_direction(entity: &DbEntity) -> (f64, f64) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("expected LINE, got {:?}", entity.geometry);
    };
    (end.x - start.x, end.y - start.y)
}

pub(crate) fn parallel_pair(visible: &[DbEntity], hidden: &[DbEntity]) -> (u128, u128) {
    for visible_row in visible {
        let dv = line_direction(visible_row);
        let nv = dv.0.hypot(dv.1);
        if nv <= 1.0e-12 {
            continue;
        }
        for hidden_row in hidden {
            let dh = line_direction(hidden_row);
            let nh = dh.0.hypot(dh.1);
            if nh <= 1.0e-12 {
                continue;
            }
            if (dv.0 * dh.1 - dv.1 * dh.0).abs() <= 1.0e-9 * nv * nh {
                // CENTERLINE also needs an overlapping paper-space projection
                // along the shared direction, otherwise it refuses with
                // `centerline.no_overlap`; pick a pair that actually overlaps.
                let unit = (dv.0 / nv, dv.1 / nv);
                let span = |row: &DbEntity| -> Option<(f64, f64)> {
                    match &row.geometry {
                        SemanticGeometry::Line { start, end } => {
                            let t0 = start.x * unit.0 + start.y * unit.1;
                            let t1 = end.x * unit.0 + end.y * unit.1;
                            Some((t0.min(t1), t0.max(t1)))
                        }
                        _ => None,
                    }
                };
                if let (Some((v0, v1)), Some((h0, h1))) = (span(visible_row), span(hidden_row)) {
                    if v0.max(h0) + 1.0e-9 < v1.min(h1) {
                        return (visible_row.id.0, hidden_row.id.0);
                    }
                }
            }
        }
    }
    panic!("fixture needs one parallel visible/hidden copy line pair");
}
