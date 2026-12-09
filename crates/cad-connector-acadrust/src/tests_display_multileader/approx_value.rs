#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn approx_value(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
pub(crate) fn approx_point(a: Point3, b: Point3) -> bool {
    approx_value(a.x, b.x) && approx_value(a.y, b.y) && approx_value(a.z, b.z)
}
pub(crate) fn migrated(geometry: &SemanticGeometry) -> &cad_domain::MultiLeaderGeometry {
    match geometry {
        SemanticGeometry::MultiLeader(multileader) => multileader,
        other => panic!("expected a MultiLeader variant, got {other:?}"),
    }
}
pub(crate) fn points(values: &[(f64, f64, f64)]) -> Vec<Point3> {
    values
        .iter()
        .map(|(x, y, z)| Point3 {
            x: *x,
            y: *y,
            z: *z,
        })
        .collect()
}
/// The migrated spline multileader's display is numerically identical to the
/// pre-P7b `Compound` output captured before the migration.
#[test]
pub(crate) fn migrated_spline_multileader_display_matches_the_pre_p7b_compound() {
    let (doc, ml) = mleader_with_style();
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, completeness) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry);
    let display = multileader.display();
    assert_eq!(display.len(), 3, "{display:?}");

    match &display[0] {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            assert_eq!(*degree, 3);
            assert!(knots.is_empty());
            assert!(weights.is_empty());
            assert_eq!(
                control_points,
                &points(&[
                    (0.0, 0.0, 0.0),
                    (1.0, 1.0, 0.0),
                    (3.0, 1.5, 0.0),
                    (5.0, 1.0, 0.0),
                ])
            );
        }
        other => panic!("expected the leader spline, got {other:?}"),
    }

    match &display[1] {
        SemanticGeometry::Mesh(mesh) => {
            assert_eq!(mesh.triangles, vec![[0, 1, 2]]);
            assert!(approx_point(
                mesh.vertices[0],
                points(&[(0.0, 0.0, 0.0)])[0]
            ));
            assert!(approx_point(
                mesh.vertices[1],
                Point3 {
                    x: 0.412_478_955_692_152_7,
                    y: 0.294_627_825_494_394_76,
                    z: 0.0,
                }
            ));
            assert!(approx_point(
                mesh.vertices[2],
                Point3 {
                    x: 0.294_627_825_494_394_76,
                    y: 0.412_478_955_692_152_7,
                    z: 0.0,
                }
            ));
        }
        other => panic!("expected the arrowhead mesh, got {other:?}"),
    }

    match &display[2] {
        SemanticGeometry::Line { start, end } => {
            assert!(approx_point(*start, points(&[(5.0, 1.0, 0.0)])[0]));
            assert!(approx_point(
                *end,
                Point3 {
                    x: 5.339_549_875_050_866,
                    y: 0.915_112_531_237_283_4,
                    z: 0.0,
                }
            ));
        }
        other => panic!("expected the dogleg line, got {other:?}"),
    }

    // The migrated variant is never `Complete`: colour/overrides are resolved but
    // not applied.
    match completeness {
        Completeness::Partial(reasons) => {
            assert!(reasons.iter().any(|r| r.contains("colour")), "{reasons:?}");
        }
        other => panic!("expected Partial, got {other:?}"),
    }
}
/// The straight-path migration produces the same polyline the pre-P7b importer
/// produced, including the style/tail resolution.
#[test]
pub(crate) fn migrated_straight_multileader_display_matches_the_pre_p7b_polyline() {
    let (doc, mut ml) = mleader_with_style();
    ml.property_override_flags = acadrust::entities::MultiLeaderPropertyOverrideFlags::PATH_TYPE
        | acadrust::entities::MultiLeaderPropertyOverrideFlags::LANDING_GAP;
    ml.path_type = acadrust::entities::MultiLeaderPathType::StraightLineSegments;
    ml.context.landing_gap = 0.35;
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry);

    match &multileader.display()[0] {
        SemanticGeometry::Polyline {
            points: leader,
            bulges,
            closed,
            ..
        } => {
            assert_eq!(
                leader,
                &points(&[
                    (0.0, 0.0, 0.0),
                    (1.0, 1.0, 0.0),
                    (3.0, 1.5, 0.0),
                    (5.0, 1.0, 0.0),
                ])
            );
            assert!(bulges.is_empty());
            assert!(!closed);
        }
        other => panic!("expected the leader polyline, got {other:?}"),
    }
    // landing 0.4 - gap 0.35 = 0.05, along the same direction as before.
    match &multileader.display()[2] {
        SemanticGeometry::Line { start, end } => {
            assert!(approx_point(*start, points(&[(5.0, 1.0, 0.0)])[0]));
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            assert!(approx_value((dx * dx + dy * dy).sqrt(), 0.05));
            assert!(approx_value(dy / dx, -0.25));
        }
        other => panic!("expected the dogleg line, got {other:?}"),
    }
}
/// The annotation text keeps the resolved string/location/rotation/height/width
/// and the raw attachment codes, and its display `Text` carries the mapped
/// alignment.
#[test]
pub(crate) fn migrated_text_preserves_its_fields_and_attachment_mapping() {
    let (doc, mut ml) = mleader_with_style();
    ml.context.has_text_contents = true;
    ml.context.text_string = "Note".into();
    ml.context.text_location = acadrust::types::Vector3::new(10.0, 2.0, 3.0);
    ml.context.text_height = 0.25;
    ml.context.text_width = 4.0;
    ml.context.text_rotation = 0.3;
    ml.text_attachment_point = acadrust::entities::TextAttachmentPointType::TopRight;
    ml.text_left_attachment = acadrust::entities::TextAttachmentType::BottomOfBottomLine;
    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry);

    let text = multileader.text();
    assert_eq!(text.string, "Note");
    assert!(approx_point(
        text.location,
        Point3 {
            x: 10.0,
            y: 2.0,
            z: 3.0
        }
    ));
    assert!(approx_value(text.rotation, 0.3));
    assert!(approx_value(text.height, 0.25));
    assert!(approx_value(text.width, 4.0));
    assert_eq!(text.attachment_point, 3);
    assert_eq!(text.left_attachment, 4);
    assert_eq!(text.h_align(), TextAlignH::Right);
    assert_eq!(text.v_align(), TextAlignV::Bottom);

    match find_text(&geometry).expect("text child") {
        SemanticGeometry::Text {
            height,
            rotation,
            position,
            h_align,
            v_align,
            ..
        } => {
            assert!(approx_value(*height, 0.25));
            assert!(approx_value(*rotation, 0.3));
            assert!(approx_point(
                *position,
                Point3 {
                    x: 10.0,
                    y: 2.0,
                    z: 3.0
                }
            ));
            assert_eq!(*h_align, TextAlignH::Right);
            assert_eq!(*v_align, TextAlignV::Bottom);
        }
        other => panic!("expected text, got {other:?}"),
    }
}
/// The raw `90` mask, per-root/per-line indices, per-line overrides, arrowhead
/// fields and the plane frame survive the migration verbatim.
#[test]
pub(crate) fn migration_preserves_mask_indices_line_overrides_and_plane() {
    let (doc, mut ml) = mleader_with_style();
    let mask = acadrust::entities::MultiLeaderPropertyOverrideFlags::PATH_TYPE
        | acadrust::entities::MultiLeaderPropertyOverrideFlags::LANDING_GAP
        | acadrust::entities::MultiLeaderPropertyOverrideFlags::TEXT_HEIGHT;
    ml.property_override_flags = mask;
    ml.context.landing_gap = 0.02;
    ml.context.text_height = 0.5;
    ml.context.base_point = acadrust::types::Vector3::new(1.0, 2.0, 3.0);
    ml.context.base_direction = acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    ml.context.base_vertical = acadrust::types::Vector3::new(-1.0, 0.0, 0.0);
    ml.context.normal_reversed = true;
    let root = &mut ml.context.leader_roots[0];
    root.leader_index = 11;
    root.connection_point = acadrust::types::Vector3::new(8.0, 3.0, 0.0);
    root.direction = acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    root.landing_distance = 0.9;
    let line = &mut root.lines[0];
    line.index = 7;
    line.override_flags = acadrust::entities::LeaderLinePropertyOverrideFlags::PATH_TYPE
        | acadrust::entities::LeaderLinePropertyOverrideFlags::ARROWHEAD_SIZE;
    line.path_type = acadrust::entities::MultiLeaderPathType::Invisible;
    line.arrowhead_size = 0.75;
    line.arrowhead_handle = Some(acadrust::types::Handle::new(42));

    let req = request();
    let builder = ImporterBuilder::new(&req, &doc, ReadStats::default(), compute_identity(&[]));
    let (geometry, _) = builder.multileader_semantics(&ml);
    let multileader = migrated(&geometry);

    assert_eq!(multileader.override_mask(), mask.bits());
    let root = &multileader.roots()[0];
    assert_eq!(root.leader_index, 11);
    assert!(approx_point(
        root.landing_point,
        Point3 {
            x: 8.0,
            y: 3.0,
            z: 0.0
        }
    ));
    assert!(approx_point(
        root.dogleg_vector,
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    ));
    assert!(approx_value(root.dogleg_length, 0.9));

    let line = &multileader.lines()[0];
    assert_eq!(line.root_index, 0);
    assert_eq!(line.index, 7);
    assert_eq!(
        line.override_flags,
        (acadrust::entities::LeaderLinePropertyOverrideFlags::PATH_TYPE
            | acadrust::entities::LeaderLinePropertyOverrideFlags::ARROWHEAD_SIZE)
            .bits()
    );
    assert_eq!(line.path_type, MLeaderPathType::Invisible);
    assert!(approx_value(line.arrowhead_size, 0.75));
    assert_eq!(line.arrowhead_handle, Some(42));

    let plane = multileader.plane();
    assert!(approx_point(
        plane.origin,
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    ));
    assert!(approx_point(
        plane.u,
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0
        }
    ));
    assert!(approx_point(
        plane.v,
        Point3 {
            x: -1.0,
            y: 0.0,
            z: 0.0
        }
    ));
    assert!(plane.normal_reversed);

    // The per-line Invisible override wins over the style's Spline: no path and
    // no arrowhead are drawn for this line.
    assert!(!has_polyline(&geometry));
    assert!(!has_spline(&geometry));
    assert_eq!(count_meshes(&geometry), 0);
}
