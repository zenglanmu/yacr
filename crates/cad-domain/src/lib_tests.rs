#[cfg(test)]
mod tests {
    use crate::*;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn sample_image() -> SemanticGeometry {
        SemanticGeometry::Image {
            origin: point(1.0, 2.0, 0.0),
            u: point(0.5, 0.0, 0.0),
            v: point(0.0, 0.25, 0.0),
            pixels: [640.0, 480.0],
            file: Some("logo.png".to_string()),
            clip: Some(ImageClip {
                vertices: vec![[0.0, 0.0], [640.0, 0.0], [640.0, 480.0]],
                inside: true,
            }),
            visible: true,
            adjust: ImageAdjust::default(),
        }
    }

    fn sample_mask() -> SemanticGeometry {
        SemanticGeometry::Mask {
            boundary: vec![
                point(0.0, 0.0, 0.0),
                point(10.0, 0.0, 0.0),
                point(10.0, 10.0, 0.0),
                point(0.0, 10.0, 0.0),
            ],
            inverted: false,
        }
    }

    #[test]
    fn image_variant_constructs_and_compares() {
        let image = sample_image();
        assert_eq!(image.clone(), image);
        match &image {
            SemanticGeometry::Image {
                origin,
                pixels,
                file,
                clip,
                visible,
                ..
            } => {
                assert_eq!(*origin, point(1.0, 2.0, 0.0));
                assert_eq!(*pixels, [640.0, 480.0]);
                assert_eq!(file.as_deref(), Some("logo.png"));
                assert!(clip.as_ref().expect("clip").inside);
                assert!(*visible);
            }
            other => panic!("expected Image, got {other:?}"),
        }
    }

    #[test]
    fn image_clip_constructs_and_compares() {
        let clip = ImageClip {
            vertices: vec![[1.0, 2.0], [3.0, 4.0]],
            inside: false,
        };
        assert_eq!(clip.clone(), clip);
        assert_eq!(
            clip,
            ImageClip {
                vertices: vec![[1.0, 2.0], [3.0, 4.0]],
                inside: false,
            }
        );
        assert_ne!(
            clip,
            ImageClip {
                vertices: vec![[1.0, 2.0], [3.0, 4.0]],
                inside: true,
            }
        );
    }

    #[test]
    fn mask_variant_constructs_and_compares() {
        let mask = sample_mask();
        assert_eq!(mask.clone(), mask);
        match &mask {
            SemanticGeometry::Mask { boundary, inverted } => {
                assert_eq!(boundary.len(), 4);
                assert!(!*inverted);
            }
            other => panic!("expected Mask, got {other:?}"),
        }
    }

    #[test]
    fn apply_vector_is_the_linear_part_of_apply_point() {
        // A uniform scale composed with a translation: the linear part is the
        // scale, so the point/vector difference is exactly the translation.
        let t = Transform3::translation(point(3.0, -4.0, 5.0)).matrix_mul(&Transform3::scale(2.0));
        let v = point(1.5, -2.0, 0.25);
        let p = t.apply_point(v);
        let linear = t.apply_vector(v);
        assert_eq!(linear, point(3.0, -4.0, 0.5));
        assert_eq!(p.x - linear.x, 3.0);
        assert_eq!(p.y - linear.y, -4.0);
        assert_eq!(p.z - linear.z, 5.0);
        // A pure translation leaves every vector unchanged.
        let tr = Transform3::translation(point(9.0, 8.0, 7.0));
        assert_eq!(tr.apply_vector(v), v);
        assert_eq!(tr.apply_point(v), point(10.5, 6.0, 7.25));
    }

    #[test]
    fn reflection_axis_negates_one_world_component() {
        let p = point(1.5, -2.0, 3.25);
        assert_eq!(
            Transform3::reflection_axis(WorldAxis::X).apply_point(p),
            point(-1.5, -2.0, 3.25)
        );
        assert_eq!(
            Transform3::reflection_axis(WorldAxis::Y).apply_point(p),
            point(1.5, 2.0, 3.25)
        );
        assert_eq!(
            Transform3::reflection_axis(WorldAxis::Z).apply_point(p),
            point(1.5, -2.0, -3.25)
        );
        assert_eq!(
            Transform3::reflection_axis(WorldAxis::X).determinant(),
            -1.0
        );
    }

    #[test]
    fn rotation_axis_is_identity_at_zero_and_maps_x_to_y_about_z() {
        let base = point(2.0, -3.0, 4.0);
        let identity = Transform3::rotation_axis(WorldAxis::Z, 0.0, base);
        assert_eq!(
            identity.apply_point(point(7.0, 8.0, 9.0)),
            point(7.0, 8.0, 9.0)
        );
        let quarter = Transform3::rotation_axis(
            WorldAxis::Z,
            std::f64::consts::FRAC_PI_2,
            point(0.0, 0.0, 0.0),
        );
        let mapped = quarter.apply_point(point(1.0, 0.0, 0.0));
        assert!((mapped.x).abs() < 1e-12, "{mapped:?}");
        assert!((mapped.y - 1.0).abs() < 1e-12, "{mapped:?}");
        assert!((mapped.z).abs() < 1e-12, "{mapped:?}");
        // The base point is fixed by construction.
        assert_eq!(quarter.determinant(), 1.0);
        let about_base = Transform3::rotation_axis(WorldAxis::Z, std::f64::consts::FRAC_PI_2, base);
        let fixed = about_base.apply_point(base);
        assert!((fixed.x - base.x).abs() < 1e-12, "{fixed:?}");
        assert!((fixed.y - base.y).abs() < 1e-12, "{fixed:?}");
        assert!((fixed.z - base.z).abs() < 1e-12, "{fixed:?}");
    }

    #[test]
    fn apply_vector_composes_through_nested_transforms() {
        // Non-uniform scale (2, 0.5) as the inner (block) transform, a rotation
        // about Z plus a translation as the outer (insert) transform.
        let inner = Transform3::from_basis(
            point(2.0, 0.0, 0.0),
            point(0.0, 0.5, 0.0),
            point(1.0, 1.0, 0.0),
        );
        let (s, c) = (
            std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
        );
        let rotation =
            Transform3::from_basis(point(c, s, 0.0), point(-s, c, 0.0), point(10.0, -3.0, 2.0));
        let composed = rotation.matrix_mul(&inner);
        let v = point(1.0, -2.0, 0.75);
        let nested = rotation.apply_vector(inner.apply_vector(v));
        let direct = composed.apply_vector(v);
        assert!(
            (direct.x - nested.x).abs() < 1e-9,
            "{direct:?} vs {nested:?}"
        );
        assert!(
            (direct.y - nested.y).abs() < 1e-9,
            "{direct:?} vs {nested:?}"
        );
        assert!(
            (direct.z - nested.z).abs() < 1e-9,
            "{direct:?} vs {nested:?}"
        );
        // The composed translation is still excluded from a vector.
        let via_point = composed.apply_point(v);
        assert!((via_point.x - direct.x - composed.matrix[0][3]).abs() < 1e-9);
        assert!((via_point.y - direct.y - composed.matrix[1][3]).abs() < 1e-9);
        assert!((via_point.z - direct.z - composed.matrix[2][3]).abs() < 1e-9);
    }
    #[test]
    fn image_adjust_default_is_the_neutral_transfer() {
        let adjust = ImageAdjust::default();
        assert_eq!(
            adjust,
            ImageAdjust {
                brightness: 50,
                contrast: 50,
                fade: 0,
                monochrome: false,
            }
        );
        assert_eq!(adjust, ImageAdjust::default(), "Copy/Eq plain data");
        // The neutral transfer is what an untouched imported image carries.
        match sample_image() {
            SemanticGeometry::Image { adjust, .. } => {
                assert_eq!(adjust, ImageAdjust::default());
            }
            other => panic!("expected Image, got {other:?}"),
        }
    }

    #[test]
    fn transform3_inverse_round_trips_an_affine_map() {
        let transform =
            Transform3::translation(point(5.0, -2.0, 3.0)).matrix_mul(&Transform3::scale(2.0));
        let inverse = transform.inverse().expect("a non-singular affine map");
        let p = point(1.5, 7.0, -4.0);
        let round_trip = inverse.apply_point(transform.apply_point(p));
        assert!((round_trip.x - p.x).abs() < 1e-12);
        assert!((round_trip.y - p.y).abs() < 1e-12);
        assert!((round_trip.z - p.z).abs() < 1e-12);

        assert_eq!(
            Transform3::identity().inverse(),
            Some(Transform3::identity())
        );
        assert!(
            Transform3::scale(0.0).inverse().is_none(),
            "a singular map has no inverse"
        );
        let mut non_affine = Transform3::identity().matrix;
        non_affine[3][0] = 1.0;
        assert!(
            Transform3 { matrix: non_affine }.inverse().is_none(),
            "only affine transforms are invertible here"
        );
    }

    #[test]
    fn block_clip_distinguishes_rectangles_and_switches() {
        let mut clip = BlockClip::new(vec![[0.0, 0.0], [1.0, 2.0]], true, true);
        assert!(clip.is_rect());
        assert!(clip.is_active());
        clip.visible = false;
        assert!(!clip.is_active(), "XCLIP OFF stores but does not cut");
        clip.visible = true;
        clip.vertices.push([0.5, 3.0]);
        assert!(!clip.is_rect(), "three points are a polygon");
    }

    #[test]
    fn body_exposes_its_exact_brep_only_when_available() {
        let display = BodyDisplay {
            mesh: Mesh::default(),
            edges: vec![vec![point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0)]],
            tolerance: None,
            precision: Precision::Unknown,
            completeness: Completeness::Missing(vec!["exact".into()]),
        };
        let mut body = Body3d {
            kind: BodyKind::Wire,
            exact: BodyExact::Unavailable {
                reason: "synthetic".into(),
            },
            display: display.clone(),
        };
        assert!(!body.is_exact());
        assert!(body.exact_brep().is_none());

        body.exact = BodyExact::Exact(Box::default());
        assert!(body.is_exact());
        assert_eq!(body.exact_brep().map(BrepData::face_count), Some(0));
        // The neutral B-rep data is reachable at the documented crate paths.
        assert!(brep::BrepData::default().is_empty());
        // The variant is a first-class member of the semantic enum.
        let geometry = SemanticGeometry::Body3d(Box::new(body));
        assert!(matches!(
            &geometry,
            SemanticGeometry::Body3d(body) if body.is_exact()
        ));
    }
}
