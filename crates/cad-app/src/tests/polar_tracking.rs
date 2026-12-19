//! Polar-tracking session tokens at the session boundary.
//!
//! The tracked geometry is pinned by `crate::polar`'s own unit tests and the
//! capture/preview application by `host::tests::polar`; this file pins the six
//! token setters/parsers, the `ORTHO` exclusion and the `SETVAR` read path, so a
//! write can never store a value the domain refuses.

use super::*;
use crate::polar;

#[test]
fn the_polar_tokens_start_at_their_documented_initial_values() {
    let session = SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(session.autosnap(), polar::DEFAULT_AUTOSNAP);
    assert!(
        session.polar_tracking_enabled(),
        "AUTOSNAP 63 includes bit 8"
    );
    assert!(session.object_snap_tracking_enabled());
    assert_eq!(session.polar_increment(), 90.0);
    assert!(session.polar_additional().is_empty());
    assert_eq!(session.polar_mode(), polar::DEFAULT_POLARMODE);
    assert_eq!(session.polar_distance(), 0.0);
    assert_eq!(session.snap_type(), polar::SNAP_TYPE_GRID);
    assert!(!session.polar_use_additional_angles());
    assert!(!session.polar_relative_measurement());
    assert_eq!(session.polar_additional_text(), "");
}

#[test]
fn the_increment_domain_is_open_between_zero_and_three_sixty() {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    for valid in [5.0, 22.5, 45.0, 90.0, 359.5] {
        session.set_polar_increment(valid).unwrap();
        assert_eq!(session.polar_increment(), valid);
    }
    for invalid in [0.0, -45.0, 360.0, 720.0, f64::NAN, f64::INFINITY] {
        assert!(
            session.set_polar_increment(invalid).is_err(),
            "{invalid:?} is refused"
        );
        // The stored value is untouched by a refusal.
        assert_eq!(session.polar_increment(), 359.5);
    }
}

#[test]
fn the_increment_parser_accepts_plain_decimals_only() {
    assert_eq!(SessionState::parse_polar_increment("45"), Some(45.0));
    assert_eq!(SessionState::parse_polar_increment(" 22.5 "), Some(22.5));
    for refused in ["", "0", "360", "-45", "45.", ".5", "4e1", "abc", "45 45"] {
        assert_eq!(
            SessionState::parse_polar_increment(refused),
            None,
            "{refused:?} is refused"
        );
    }
}

#[test]
fn additional_angles_are_capped_validated_and_round_trip_as_a_list() {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(
        SessionState::parse_polar_additional("45;135"),
        Some(vec![45.0, 135.0])
    );
    assert_eq!(SessionState::parse_polar_additional(""), Some(Vec::new()));
    for refused in ["45;", ";45", "45;;135", "-1", "360", "4e1", "x"] {
        assert_eq!(
            SessionState::parse_polar_additional(refused),
            None,
            "{refused:?} is refused"
        );
    }
    let too_many: Vec<f64> = (0..11).map(|index| f64::from(index)).collect();
    assert_eq!(
        SessionState::parse_polar_additional(&too_many_text(&too_many)),
        None
    );

    session.set_polar_additional(vec![45.0, 22.5]).unwrap();
    assert_eq!(session.polar_additional(), &[45.0, 22.5]);
    assert_eq!(session.polar_additional_text(), "45;22.5");
    // Out-of-domain entries and an over-long list are refused, never truncated.
    assert!(session.set_polar_additional(vec![360.0]).is_err());
    assert!(session.set_polar_additional(too_many).is_err());
    assert_eq!(session.polar_additional(), &[45.0, 22.5]);
}

fn too_many_text(angles: &[f64]) -> String {
    angles
        .iter()
        .map(|angle| format!("{angle}"))
        .collect::<Vec<_>>()
        .join(";")
}

#[test]
fn the_bitcodes_accept_only_their_documented_masks() {
    assert_eq!(SessionState::parse_autosnap("63"), Some(63));
    assert_eq!(SessionState::parse_autosnap("0"), Some(0));
    for refused in ["64", "-1", "1.5", "1e2", "", "on"] {
        assert_eq!(SessionState::parse_autosnap(refused), None, "{refused:?}");
    }
    assert_eq!(SessionState::parse_polar_mode("15"), Some(15));
    for refused in ["16", "-1", "2.5", "", "all"] {
        assert_eq!(SessionState::parse_polar_mode(refused), None, "{refused:?}");
    }
    assert_eq!(SessionState::parse_snap_type("0"), Some(0));
    assert_eq!(SessionState::parse_snap_type("1"), Some(1));
    for refused in ["2", "-1", "1.0", ""] {
        assert_eq!(SessionState::parse_snap_type(refused), None, "{refused:?}");
    }

    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    assert!(session.set_autosnap(64).is_err());
    assert!(session.set_polar_mode(16).is_err());
    assert!(session.set_snap_type(2).is_err());
    assert!(session.set_polar_distance(-1.0).is_err());
    assert!(session.set_polar_distance(f64::NAN).is_err());
    // `0` is a valid `POLARDIST` (it means "use SNAPUNIT").
    session.set_polar_distance(0.0).unwrap();
    session.set_snap_type(1).unwrap();
    assert_eq!(session.snap_type(), 1);
}

#[test]
fn polar_tracking_and_ortho_are_mutually_exclusive_in_both_directions() {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    session.set_ortho_enabled(true);
    assert!(session.ortho_enabled());
    assert!(!session.polar_tracking_enabled());

    session.set_polar_tracking_enabled(true);
    assert!(session.polar_tracking_enabled());
    assert!(!session.ortho_enabled(), "polar tracking cleared ORTHO");

    // Toggling polar off does not restore ORTHO (it was never a stack).
    assert!(!session.toggle_polar_tracking());
    assert!(!session.ortho_enabled());
    assert!(!session.polar_tracking_enabled());

    session.set_ortho_enabled(true);
    assert!(session.ortho_enabled());
    assert!(!session.polar_tracking_enabled());

    // The `AUTOSNAP` write applies the same exclusion.
    session
        .set_autosnap(polar::AUTOSNAP_POLAR_TRACKING)
        .unwrap();
    assert!(session.polar_tracking_enabled());
    assert!(!session.ortho_enabled());
    // ...and a mask without bit 8 leaves ORTHO where the caller put it
    // (23 = 16 + 4 + 2 + 1: every modelled bit except polar tracking).
    session.set_ortho_enabled(true);
    session.set_autosnap(23).unwrap();
    assert!(session.ortho_enabled(), "bit 8 was already clear");
}

#[test]
fn polar_snap_needs_both_the_style_and_the_grid_snap_switch() {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(session.polar_snap_spacing(), None, "SNAPTYPE 0");
    session.set_snap_type(polar::SNAP_TYPE_POLAR).unwrap();
    assert_eq!(session.polar_snap_spacing(), None, "grid snap is off");
    session.set_snap_grid_enabled(true);
    // `POLARDIST 0` follows `SNAPUNIT`.
    assert_eq!(session.polar_snap_spacing(), Some(session.snap_spacing()));
    session.set_polar_distance(2.5).unwrap();
    assert_eq!(session.polar_snap_spacing(), Some(2.5));
    // A zero spacing can never reach the quantiser.
    session.set_snap_spacing(10.0).unwrap();
    session.set_polar_distance(0.0).unwrap();
    assert_eq!(session.polar_snap_spacing(), Some(10.0));
}

#[test]
fn the_base_angle_is_absolute_unless_the_last_segment_is_asked_for() {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(session.polar_base_angle(), 0.0);
    session
        .set_polar_mode(polar::POLARMODE_RELATIVE_TO_LAST_SEGMENT)
        .unwrap();
    // No capture: there is no last segment, so relative measurement has no
    // reference and reports the absolute base instead of a guessed angle.
    assert_eq!(session.polar_base_angle(), 0.0);

    session.begin_draw(DrawToolKind::Line).unwrap();
    session
        .capture_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    session
        .capture_point(Point3 {
            x: 10.0,
            y: 10.0,
            z: 0.0,
        })
        .unwrap();
    assert!((session.polar_base_angle() - 45.0).abs() < 1e-9);

    // Absolute measurement ignores the captured segment.
    session.set_polar_mode(0).unwrap();
    assert_eq!(session.polar_base_angle(), 0.0);
}

#[test]
fn setvar_reports_every_polar_token_with_its_kind() {
    let (app, session) = application_with_document();
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let value = |name: &str| {
        modelled_system_variable(&drawing, &session, name)
            .unwrap_or_else(|| panic!("{name} is modelled"))
    };
    assert_eq!(
        value("AUTOSNAP"),
        ModelledValue::Value("63".into(), "integer")
    );
    assert_eq!(value("POLARANG"), ModelledValue::Value("90".into(), "real"));
    assert_eq!(
        value("POLARADDANG"),
        ModelledValue::Value(String::new(), "string")
    );
    assert_eq!(
        value("POLARMODE"),
        ModelledValue::Value("0".into(), "integer")
    );
    assert_eq!(value("POLARDIST"), ModelledValue::Value("0".into(), "real"));
    assert_eq!(
        value("SNAPTYPE"),
        ModelledValue::Value("0".into(), "integer")
    );
    // Every one of them is enumerated in the closed set the reports read.
    for name in [
        "AUTOSNAP",
        "POLARANG",
        "POLARADDANG",
        "POLARMODE",
        "POLARDIST",
        "SNAPTYPE",
    ] {
        assert!(
            MODELLED_SYSTEM_VARIABLES.contains(&name),
            "{name} is in the closed set"
        );
    }
}
