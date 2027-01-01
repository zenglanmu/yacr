//! `SLICE` cutting-plane options (Round 60): capture arity, option refusals,
//! the non-default intents and the canonical three-point construction.
//!
//! The default `3points` intent is pinned byte-for-byte (`DrawIntent::Slice`);
//! every supported option produces `DrawIntent::SlicePlane` and canonicalises
//! through `slice_plane_points` into the same three plane points the command
//! already consumes.

use super::*;

fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

/// The unit normal of the plane defined by the three canonical points.
fn plane_normal(points: [Point3; 3]) -> Point3 {
    let u = pt(
        points[1].x - points[0].x,
        points[1].y - points[0].y,
        points[1].z - points[0].z,
    );
    let v = pt(
        points[2].x - points[0].x,
        points[2].y - points[0].y,
        points[2].z - points[0].z,
    );
    let n = pt(
        u.y * v.z - u.z * v.y,
        u.z * v.x - u.x * v.z,
        u.x * v.y - u.y * v.x,
    );
    let length = n.x.hypot(n.y).hypot(n.z);
    assert!(length > 1e-12, "canonical points must define a plane");
    pt(n.x / length, n.y / length, n.z / length)
}

#[test]
fn slice_three_point_capture_and_intent_are_unchanged() {
    let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
    assert_eq!(tool.slice_plane(), SlicePlane::ThreePoints);
    assert_eq!(tool.remaining(), Some(3));
    let (a, b, c) = (pt(0.0, 0.0, 5.0), pt(1.0, 0.0, 5.0), pt(0.0, 1.0, 5.0));
    tool.push_point(a).unwrap();
    tool.push_point(b).unwrap();
    assert!(!tool.is_ready());
    tool.push_point(c).unwrap();
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::Slice {
            first: a,
            second: b,
            third: c,
        },
        "the default intent is the Round 58 three-point shape"
    );
    // A fourth point is refused by the unchanged exact-arity rule.
    let error = tool.push_point(pt(0.0, 0.0, 6.0)).unwrap_err();
    assert!(
        error.to_string().contains("already has its 3 points"),
        "{error}"
    );
}

#[test]
fn slice_plane_options_set_the_capture_arity_and_intent() {
    // XY/YZ/ZX/View take exactly one point.
    for plane in [
        SlicePlane::Xy,
        SlicePlane::Yz,
        SlicePlane::Zx,
        SlicePlane::View,
    ] {
        let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
        tool.set_slice_plane(plane).unwrap();
        assert_eq!(tool.slice_plane(), plane, "{plane:?}");
        assert_eq!(tool.remaining(), Some(1), "{plane:?}");
        assert!(!tool.is_ready(), "{plane:?}");
        let point = pt(0.0, 0.0, 5.0);
        tool.push_point(point).unwrap();
        assert!(tool.is_ready(), "{plane:?}");
        assert_eq!(
            tool.intent().unwrap(),
            DrawIntent::SlicePlane {
                plane,
                points: vec![point],
            },
            "{plane:?}"
        );
        let error = tool.push_point(pt(0.0, 0.0, 6.0)).unwrap_err();
        assert!(
            error.to_string().contains("already has its 1 points"),
            "{plane:?}: {error}"
        );
    }

    // Zaxis takes the base point and the point on the normal axis.
    let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
    tool.set_slice_plane(SlicePlane::ZAxis).unwrap();
    assert_eq!(tool.remaining(), Some(2));
    tool.push_point(pt(1.0, 2.0, 3.0)).unwrap();
    assert!(!tool.is_ready());
    assert_eq!(tool.remaining(), Some(1));
    tool.push_point(pt(1.0, 2.0, 8.0)).unwrap();
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::SlicePlane {
            plane: SlicePlane::ZAxis,
            points: vec![pt(1.0, 2.0, 3.0), pt(1.0, 2.0, 8.0)],
        }
    );

    // A choice before any point may be switched, and returning to `3points`
    // restores the three-point arity and the default intent.
    let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
    tool.set_slice_plane(SlicePlane::Xy).unwrap();
    tool.set_slice_plane(SlicePlane::Yz).unwrap();
    assert_eq!(tool.slice_plane(), SlicePlane::Yz);
    tool.set_slice_plane(SlicePlane::ThreePoints).unwrap();
    assert_eq!(tool.remaining(), Some(3));
    assert_eq!(tool.slice_plane(), SlicePlane::ThreePoints);
}

#[test]
fn slice_plane_option_refusals_are_named_and_leave_the_capture_untouched() {
    // Object/Surface are accepted: the capture switches to one entity pick.
    for plane in [SlicePlane::Object, SlicePlane::Surface] {
        let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
        tool.set_slice_plane(plane).unwrap();
        assert_eq!(tool.slice_plane(), plane, "{plane:?}");
        assert_eq!(tool.remaining(), Some(1), "{plane:?}");
        assert!(tool.accepts_entity_pick(), "{plane:?}");
        assert!(tool.requires_entity_pick(), "{plane:?}");
    }

    // A point already captured: the option must be chosen before it.
    let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
    tool.push_point(pt(0.0, 0.0, 5.0)).unwrap();
    let error = tool.set_slice_plane(SlicePlane::Xy).unwrap_err();
    assert!(error.to_string().contains("slice.option"), "{error}");
    assert_eq!(tool.slice_plane(), SlicePlane::ThreePoints);
    assert_eq!(tool.points().len(), 1);

    // The option belongs to SLICE only.
    for kind in [
        DrawToolKind::Line,
        DrawToolKind::Circle,
        DrawToolKind::Hatch,
    ] {
        let mut other = DrawTool::new(kind, 0);
        let error = other.set_slice_plane(SlicePlane::Xy).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("slice.option: cutting-plane options belong to the SLICE"),
            "{kind:?}: {error}"
        );
        assert_eq!(other.slice_plane(), SlicePlane::ThreePoints, "{kind:?}");
    }
}

#[test]
fn slice_plane_points_build_the_axis_aligned_zaxis_and_view_planes() {
    let origin = pt(2.0, 3.0, 5.0);
    // XY → +Z, YZ → +X, ZX → +Y; the plane passes through the captured point.
    for (plane, normal) in [
        (SlicePlane::Xy, pt(0.0, 0.0, 1.0)),
        (SlicePlane::Yz, pt(1.0, 0.0, 0.0)),
        (SlicePlane::Zx, pt(0.0, 1.0, 0.0)),
    ] {
        let points = slice_plane_points(plane, &[origin], None).unwrap();
        assert!(close(points[0], origin), "{plane:?}");
        assert!(close(plane_normal(points), normal), "{plane:?}");
    }

    // Zaxis: the plane passes through the base with the normal along the point
    // difference (direction preserved, not canonicalised to a sign).
    let points = slice_plane_points(
        SlicePlane::ZAxis,
        &[pt(1.0, 2.0, 3.0), pt(1.0, 2.0, 8.0)],
        None,
    )
    .unwrap();
    assert!(close(points[0], pt(1.0, 2.0, 3.0)));
    assert!(close(plane_normal(points), pt(0.0, 0.0, 1.0)));
    let diagonal = slice_plane_points(
        SlicePlane::ZAxis,
        &[pt(0.0, 0.0, 0.0), pt(-1.0, -1.0, -1.0)],
        None,
    )
    .unwrap();
    let normal = plane_normal(diagonal);
    let root = 1.0 / 3.0_f64.sqrt();
    assert!(close(normal, pt(-root, -root, -root)), "{normal:?}");
    // Every canonical plane point stays on the plane through the base.
    assert!(close(diagonal[0], pt(0.0, 0.0, 0.0)));

    // View: the normal is the resolved current view direction.
    let view = slice_plane_points(SlicePlane::View, &[origin], Some(pt(0.0, 1.0, 0.0))).unwrap();
    assert!(close(view[0], origin));
    assert!(close(plane_normal(view), pt(0.0, 1.0, 0.0)));

    // ThreePoints returns the captured points unchanged after validating them.
    let (a, b, c) = (pt(0.0, 0.0, 5.0), pt(1.0, 0.0, 5.0), pt(0.0, 1.0, 5.0));
    assert_eq!(
        slice_plane_points(SlicePlane::ThreePoints, &[a, b, c], None).unwrap(),
        [a, b, c]
    );
}

#[test]
fn slice_plane_points_refuse_degenerate_planes_and_unsupported_options() {
    // Non-finite plane points.
    let error = slice_plane_points(SlicePlane::Xy, &[pt(f64::NAN, 0.0, 0.0)], None).unwrap_err();
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );

    // Zaxis with a coincident axis point has no normal.
    let error = slice_plane_points(
        SlicePlane::ZAxis,
        &[pt(1.0, 2.0, 3.0), pt(1.0, 2.0, 3.0)],
        None,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );

    // View without a resolved view direction, or with a degenerate one.
    let error = slice_plane_points(SlicePlane::View, &[pt(0.0, 0.0, 0.0)], None).unwrap_err();
    assert!(
        error.to_string().contains("slice.view_unavailable"),
        "{error}"
    );
    let error = slice_plane_points(
        SlicePlane::View,
        &[pt(0.0, 0.0, 0.0)],
        Some(pt(0.0, 0.0, 0.0)),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("slice.view_unavailable"),
        "{error}"
    );

    // Collinear three-point plane.
    let error = slice_plane_points(
        SlicePlane::ThreePoints,
        &[pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0), pt(2.0, 0.0, 0.0)],
        None,
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );

    // Wrong point count for the selected option.
    let error = slice_plane_points(
        SlicePlane::Xy,
        &[pt(0.0, 0.0, 0.0), pt(0.0, 0.0, 1.0)],
        None,
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("slice.plane: the xy cutting plane needs 1 point(s), got 2"),
        "{error}"
    );

    // The picked-plane options take no points: the point canonicaliser refuses
    // them by `slice.plane`; they go through `slice_plane_pick_points` instead.
    for plane in [SlicePlane::Object, SlicePlane::Surface] {
        let error = slice_plane_points(plane, &[], None).unwrap_err();
        assert!(
            error.to_string().contains("slice.plane: the "),
            "{plane:?}: {error}"
        );
        assert!(
            error.to_string().contains("picked planar object"),
            "{plane:?}: {error}"
        );
    }
}

#[test]
fn slice_plane_keys_round_trip_and_spell_the_official_option_names() {
    for plane in SlicePlane::ALL {
        assert_eq!(SlicePlane::from_key(plane.key()), Some(plane), "{plane:?}");
        assert_eq!(
            SlicePlane::from_key(&plane.key().to_uppercase()),
            Some(plane)
        );
    }
    assert_eq!(SlicePlane::from_key("3"), Some(SlicePlane::ThreePoints));
    assert_eq!(SlicePlane::from_key("Z"), Some(SlicePlane::ZAxis));
    assert_eq!(SlicePlane::from_key("V"), Some(SlicePlane::View));
    assert_eq!(SlicePlane::from_key("O"), Some(SlicePlane::Object));
    assert_eq!(SlicePlane::from_key("S"), Some(SlicePlane::Surface));
    assert_eq!(SlicePlane::from_key("frobnicate"), None);
    assert_eq!(SlicePlane::from_key(""), None);
    assert_eq!(SlicePlane::ThreePoints.point_count(), 3);
    assert_eq!(SlicePlane::ZAxis.point_count(), 2);
    assert_eq!(SlicePlane::Xy.point_count(), 1);
    assert!(!SlicePlane::Xy.is_default());
    assert!(SlicePlane::ThreePoints.is_default());
    assert!(SlicePlane::Object.takes_pick());
    assert!(SlicePlane::Surface.takes_pick());
    assert!(!SlicePlane::View.takes_pick());
    assert!(!SlicePlane::ThreePoints.takes_pick());
    assert_eq!(SlicePlane::Object.point_count(), 0);
    assert_eq!(SlicePlane::Surface.point_count(), 0);
}

#[test]
fn slice_pick_options_take_one_entity_pick_and_produce_the_pick_intent() {
    for plane in [SlicePlane::Object, SlicePlane::Surface] {
        let mut tool = DrawTool::new(DrawToolKind::Slice, 1);
        tool.set_slice_plane(plane).unwrap();
        assert_eq!(tool.remaining(), Some(1), "{plane:?}");
        assert!(!tool.is_ready(), "{plane:?}");
        assert!(tool.accepts_entity_pick(), "{plane:?}");
        assert!(tool.requires_entity_pick(), "{plane:?}");
        // A free point cannot stand in for the picked object/face.
        let error = tool.push_point(pt(0.0, 0.0, 1.0)).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("captures entity picks, not free points"),
            "{plane:?}: {error}"
        );
        assert!(!tool.is_ready(), "{plane:?}");
        // Without the pick the capture is not confirmable by name.
        let error = tool.intent().unwrap_err();
        assert!(
            error
                .to_string()
                .contains("needs 1 resolved entity pick(s)"),
            "{plane:?}: {error}"
        );
        // One pick defines the plane input; its click point counts as the one
        // capture step and the intent carries the resolved reference.
        let reference = pick(7);
        tool.push_pick(pt(0.0, 0.0, 1.0), reference.clone())
            .unwrap_or_else(|error| panic!("{plane:?}: {error}"));
        assert!(tool.is_ready(), "{plane:?}");
        assert_eq!(tool.remaining(), Some(0), "{plane:?}");
        assert_eq!(tool.picks(), std::slice::from_ref(&reference), "{plane:?}");
        assert_eq!(
            tool.intent().unwrap(),
            DrawIntent::SlicePick {
                plane,
                pick: reference
            },
            "{plane:?}"
        );
        // A further click is refused rather than reinterpreting the capture.
        let error = tool.push_point(pt(1.0, 1.0, 1.0)).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("is ready; press Enter to confirm"),
            "{plane:?}: {error}"
        );
        // The option cannot be changed after the pick.
        let error = tool.set_slice_plane(SlicePlane::ThreePoints).unwrap_err();
        assert!(
            error.to_string().contains("slice.option"),
            "{plane:?}: {error}"
        );
        assert_eq!(tool.slice_plane(), plane, "{plane:?}");
    }
}

#[test]
fn slice_pick_points_canonicalise_the_resolved_plane_into_three_points() {
    let origin = pt(2.0, 3.0, 1.0);
    // +Z, -Z, +X and an oblique normal all produce a plane through `origin`
    // whose point normal is the resolved unit normal (direction preserved).
    for (plane, normal) in [
        (SlicePlane::Surface, pt(0.0, 0.0, 1.0)),
        (SlicePlane::Surface, pt(0.0, 0.0, -1.0)),
        (SlicePlane::Object, pt(1.0, 0.0, 0.0)),
        (SlicePlane::Object, pt(1.0, 1.0, 1.0)),
    ] {
        let points = slice_plane_pick_points(plane, origin, normal).unwrap();
        assert!(close(points[0], origin), "{plane:?} {normal:?}");
        let length = normal.x.hypot(normal.y).hypot(normal.z);
        let unit = pt(normal.x / length, normal.y / length, normal.z / length);
        assert!(close(plane_normal(points), unit), "{plane:?} {normal:?}");
        // Both in-plane points stay at unit distance from the origin.
        for point in [points[1], points[2]] {
            let delta = pt(point.x - origin.x, point.y - origin.y, point.z - origin.z);
            let distance = delta.x.hypot(delta.y).hypot(delta.z);
            assert!((distance - 1.0).abs() < 1e-9, "{plane:?}: {distance}");
        }
    }

    // +Z is exactly the XY option's canonical plane through the same origin.
    let xy = slice_plane_points(SlicePlane::Xy, &[origin], None).unwrap();
    let surface = slice_plane_pick_points(SlicePlane::Surface, origin, pt(0.0, 0.0, 1.0)).unwrap();
    assert_eq!(surface, xy, "+Z pick equals the XY canonical points");
    let object = slice_plane_pick_points(SlicePlane::Object, origin, pt(0.0, 0.0, 1.0)).unwrap();
    assert_eq!(object, xy, "+Z object pick equals the XY canonical points");

    // Point-defined options are refused by this picked-plane canon.
    for plane in [SlicePlane::ThreePoints, SlicePlane::Xy, SlicePlane::ZAxis] {
        let error = slice_plane_pick_points(plane, origin, pt(0.0, 0.0, 1.0)).unwrap_err();
        assert!(
            error.to_string().contains("slice.plane"),
            "{plane:?}: {error}"
        );
    }
    // Degenerate origin/normal are named.
    let error = slice_plane_pick_points(
        SlicePlane::Surface,
        pt(f64::NAN, 0.0, 0.0),
        pt(0.0, 0.0, 1.0),
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );
    let error = slice_plane_pick_points(SlicePlane::Object, origin, pt(0.0, 0.0, 0.0)).unwrap_err();
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );
}
