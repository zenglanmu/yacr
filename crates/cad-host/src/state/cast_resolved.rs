
#[cfg(test)]
mod shadow_input_tests {
    use super::*;

    fn shadows(cast: bool, enabled: bool) -> cad_domain::display::ShadowSettings {
        cad_domain::display::ShadowSettings {
            cast,
            enabled,
            ..Default::default()
        }
    }

    #[test]
    fn cast_is_resolved_from_the_display_record_only_in_3d() {
        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, shadows(true, false));
        assert!(cast, "a 3D cast request must produce cast shadows");
        assert!(
            sun.is_some(),
            "cast shadows reuse the document sun direction"
        );

        let (sun, cast) = resolve_shadow_inputs(cad_app::ProjectionKind::TwoD, shadows(true, true));
        assert!(!cast, "a 2D view must never plan the shadow pass");
        assert!(sun.is_some(), "2D keeps the ordinary shading sun");

        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::TwoD, shadows(false, false));
        assert!(!cast);
        assert!(
            sun.is_none(),
            "shading off and no cast keeps the camera key light"
        );
    }

    #[test]
    fn the_shading_toggle_alone_never_requests_cast_shadows() {
        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, shadows(false, true));
        assert!(!cast, "cast shadows need the cast flag, not just shading");
        assert!(sun.is_some());
    }

    #[test]
    fn a_cast_request_keeps_the_sun_direction_when_shading_is_off() {
        let settings = shadows(true, false);
        let (sun, cast) = resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings);
        assert!(cast);
        let expected = settings.shadow_direction();
        let sun = sun.expect("cast shadows need a direction");
        for axis in 0..3 {
            assert!((sun[axis] - expected[axis]).abs() < 1e-12);
        }
    }

    #[test]
    fn identical_display_records_resolve_identically() {
        let settings = shadows(true, false);
        assert_eq!(
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings),
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings)
        );
    }
}
