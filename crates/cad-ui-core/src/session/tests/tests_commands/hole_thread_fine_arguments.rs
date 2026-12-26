//! Typed-argument contracts for the standard metric fine `HOLE ... THREAD`
//! designations (`M6x0.75`..`M20x1.5` plus the r134 `M3x0.35`, `M4x0.5`,
//! `M5x0.5`, `M14x1.5`, `M18x1.5`; all three forms, case-insensitive
//! canonicalisation).

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleInput};

use crate::session::commands::parse_hole_argument;

fn base() -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 7.0,
        depth: Some(5.0),
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    }
}

#[test]
fn hole_thread_fine_m8x1_parses_on_all_three_forms_with_canonical_case() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        depth: Some(12.0),
        thread_nominal: Some(8.0),
        thread_standard: Some("M8x1".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 7 12 THREAD M8x1"),
        Ok(explicit.clone())
    );

    let explicit_lowercase = HoleInput {
        depth: None,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 7 THROUGH THREAD m8x1"),
        Ok(explicit_lowercase),
        "a lowercase fine name is canonicalised to M8x1"
    );

    let explicit_uppercase_x = HoleInput {
        depth: Some(12.0),
        counterbore: Some(HoleCounterbore {
            diameter: 12.0,
            depth: 2.0,
        }),
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 7 12 CBORE 12 2 THREAD M8X1"),
        Ok(explicit_uppercase_x),
        "an uppercase X separator is canonicalised to the lowercase x"
    );

    let point = HoleInput {
        depth: Some(12.0),
        center_from_point: true,
        thread_nominal: Some(8.0),
        thread_standard: Some("M8x1".into()),
        ..base()
    };
    assert_eq!(parse_hole_argument("POINT 7 12 THREAD m8x1"), Ok(point));

    let face = HoleInput {
        depth: None,
        center_from_face: true,
        thread_nominal: Some(8.0),
        thread_standard: Some("M8x1".into()),
        ..base()
    };
    assert_eq!(parse_hole_argument("FACE 7 THROUGH THREAD M8X1"), Ok(face));
}

#[test]
fn hole_thread_fine_parses_all_six_designations() {
    for (token, name, nominal) in [
        ("M6x0.75", "M6x0.75", 6.0),
        ("m6X0.75", "M6x0.75", 6.0),
        ("M8x1", "M8x1", 8.0),
        ("M10x1.25", "M10x1.25", 10.0),
        ("M12x1.25", "M12x1.25", 12.0),
        ("m16X1.5", "M16x1.5", 16.0),
        ("M20x1.5", "M20x1.5", 20.0),
    ] {
        let parsed = parse_hole_argument(&format!("1 2 5 12 CBORE 30 2 THREAD {token}"))
            .unwrap_or_else(|error| panic!("{token}: {error}"));
        assert_eq!(parsed.thread_standard.as_deref(), Some(name), "{token}");
        assert_eq!(parsed.thread_nominal, Some(nominal), "{token}");
        assert_eq!(
            parsed.counterbore,
            Some(HoleCounterbore {
                diameter: 30.0,
                depth: 2.0,
            })
        );
    }
}

#[test]
fn hole_thread_fine_refuses_unknown_designations_as_hole_thread() {
    for argument in [
        "1 2 7 12 THREAD M8x1.5",
        "1 2 7 12 THREAD M7x1",
        "1 2 7 12 THREAD M8x",
        "1 2 7 12 THREAD m8x1.5",
        "1 2 7 12 THREAD M6x0.5",
        "POINT 7 12 THREAD M8x1.5",
        "FACE 7 THROUGH THREAD M7x1",
        "1 2 7 12 CBORE 12 2 THREAD M8x",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 7 12 THREAD M8x1.5").expect_err("M8x1.5");
    assert!(
        error.contains(
            "M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, \
             M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20 or M20x1.5"
        ),
        "{error}"
    );
    assert!(error.contains("got M8x1.5"), "{error}");
}

#[test]
fn hole_thread_extra_fine_parses_all_five_designations_on_all_three_forms() {
    for (name, nominal) in [
        ("M3x0.35", 3.0),
        ("M4x0.5", 4.0),
        ("M5x0.5", 5.0),
        ("M14x1.5", 14.0),
        ("M18x1.5", 18.0),
    ] {
        let lowercase = name.to_lowercase();
        let uppercase_x = name.replace('x', "X");
        for token in [name, lowercase.as_str(), uppercase_x.as_str()] {
            let explicit = parse_hole_argument(&format!("1 2 4 12 THREAD {token}"))
                .unwrap_or_else(|error| panic!("{token}: {error}"));
            assert_eq!(explicit.thread_standard.as_deref(), Some(name), "{token}");
            assert_eq!(explicit.thread_nominal, Some(nominal), "{token}");
            assert_eq!(
                explicit.counterbore, None,
                "{token}: the explicit form keeps no counterbore"
            );
            assert!(
                !explicit.center_from_point && !explicit.center_from_face,
                "{token}"
            );

            let point = parse_hole_argument(&format!("POINT 4 12 THREAD {token}"))
                .unwrap_or_else(|error| panic!("POINT {token}: {error}"));
            assert_eq!(point.thread_standard.as_deref(), Some(name), "{token}");
            assert_eq!(point.thread_nominal, Some(nominal), "{token}");
            assert!(point.center_from_point, "{token}: point form");
            assert!(!point.center_from_face, "{token}: point form");

            let face = parse_hole_argument(&format!("FACE 4 THROUGH THREAD {token}"))
                .unwrap_or_else(|error| panic!("FACE {token}: {error}"));
            assert_eq!(face.thread_standard.as_deref(), Some(name), "{token}");
            assert_eq!(face.thread_nominal, Some(nominal), "{token}");
            assert!(face.center_from_face, "{token}: face form");
            assert!(!face.center_from_point, "{token}: face form");
            assert_eq!(face.depth, None, "{token}: THROUGH stays through");
        }
    }
}

#[test]
fn hole_thread_fine_leaves_the_coarse_and_numeric_paths_unchanged() {
    let coarse = parse_hole_argument("1 2 5 12 THREAD M6").expect("coarse M6");
    assert_eq!(coarse.thread_nominal, Some(6.0));
    assert_eq!(coarse.thread_standard.as_deref(), Some("M6"));

    let coarse_lowercase = parse_hole_argument("FACE 5 THROUGH THREAD m20").expect("m20");
    assert_eq!(coarse_lowercase.thread_nominal, Some(20.0));
    assert_eq!(coarse_lowercase.thread_standard.as_deref(), Some("M20"));

    let numeric = parse_hole_argument("1 2 5 12 THREAD 8").expect("numeric THREAD 8");
    assert_eq!(numeric.thread_nominal, Some(8.0));
    assert_eq!(numeric.thread_standard, None);
}
