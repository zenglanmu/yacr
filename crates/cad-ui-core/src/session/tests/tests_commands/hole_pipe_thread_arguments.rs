//! Typed-argument contracts for the BSPP (ISO 228) parallel pipe `HOLE ...
//! THREAD` designations (`G1/8`, `G1/4`, `G3/8`, `G1/2`, `G3/4`, `G1`,
//! `G1-1/4`, `G1-1/2`, `G2`, r266): all three forms, case-insensitive `G`/`g`
//! canonicalisation, only the canonical slash/hyphen spelling accepted, and
//! unknown pipe spellings refused as `hole.thread` without entering the custom
//! `M`/`Tr` parsers. The host owns the tap-drill check and the cosmetic circle.

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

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
fn pipe_threads_parse_on_all_three_forms_with_canonical_case() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        depth: Some(12.0),
        thread_nominal: Some(20.955),
        thread_standard: Some("G1/2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 19 12 THREAD G1/2"),
        Ok(explicit.clone())
    );

    let explicit_lowercase = HoleInput {
        depth: None,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 19 THROUGH THREAD g1/2"),
        Ok(explicit_lowercase),
        "a lowercase pipe name is canonicalised to G1/2"
    );

    let with_cbore = HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: 24.0,
            depth: 2.0,
        }),
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 19 12 CBORE 24 2 THREAD G1/2"),
        Ok(with_cbore)
    );

    let point = HoleInput {
        x: 0.0,
        y: 0.0,
        center_from_point: true,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("POINT 19 12 THREAD G1/2"),
        Ok(point)
    );

    let face = HoleInput {
        x: 0.0,
        y: 0.0,
        depth: None,
        center_from_face: true,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("FACE 19 THROUGH THREAD G1/2"),
        Ok(face)
    );
}

#[test]
fn all_nine_bspp_pipe_names_parse_with_their_nominal_and_form_flags() {
    for (name, nominal) in [
        ("G1/8", 9.728),
        ("G1/4", 13.157),
        ("G3/8", 16.662),
        ("G1/2", 20.955),
        ("G3/4", 26.441),
        ("G1", 33.249),
        ("G1-1/4", 41.91),
        ("G1-1/2", 47.803),
        ("G2", 59.614),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 19 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(explicit.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(explicit.thread_nominal, Some(nominal), "{name}");
        assert_eq!(explicit.counterbore, None, "{name}: explicit keeps no counterbore");
        assert!(
            !explicit.center_from_point && !explicit.center_from_face,
            "{name}: explicit form"
        );

        let point = parse_hole_argument(&format!("POINT 19 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 19 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }

    // A pipe name works with a CSINK pair and keeps the canonical name.
    let with_csink = parse_hole_argument("1 2 19 12 CSINK 24 90 THREAD g1/2")
        .expect("pipe name with CSINK");
    assert_eq!(with_csink.thread_standard.as_deref(), Some("G1/2"));
    assert_eq!(with_csink.thread_nominal, Some(20.955));
    assert_eq!(
        with_csink.countersink,
        Some(HoleCountersink {
            diameter: 24.0,
            angle: 90.0,
        })
    );
}

#[test]
fn pipe_name_case_variants_are_accepted_and_canonicalised() {
    for (payload, canonical, nominal) in [
        ("g1/8", "G1/8", 9.728),
        (" g1/4 ", "G1/4", 13.157),
        ("G3/8", "G3/8", 16.662),
        ("g1/2", "G1/2", 20.955),
        ("g3/4", "G3/4", 26.441),
        ("g1", "G1", 33.249),
        ("g1-1/4", "G1-1/4", 41.91),
        (" G1-1/2 ", "G1-1/2", 47.803),
        ("g2", "G2", 59.614),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 19 12 THREAD {payload}"))
            .unwrap_or_else(|error| panic!("{payload}: {error}"));
        assert_eq!(
            explicit.thread_standard.as_deref(),
            Some(canonical),
            "{payload}"
        );
        assert_eq!(explicit.thread_nominal, Some(nominal), "{payload}");

        let point = parse_hole_argument(&format!("POINT 19 12 THREAD {payload}"))
            .unwrap_or_else(|error| panic!("POINT {payload}: {error}"));
        assert_eq!(
            point.thread_standard.as_deref(),
            Some(canonical),
            "{payload}"
        );
        assert_eq!(point.thread_nominal, Some(nominal), "{payload}");
    }
}

#[test]
fn pipe_threads_never_enter_the_custom_metric_or_trapezoidal_parsers() {
    // A valid pipe designation resolves via the standard table, not as a
    // numeric/custom thread (`thread_standard` is populated, not None).
    let parsed = parse_hole_argument("1 2 19 12 THREAD G1/2").expect("THREAD G1/2");
    assert_eq!(parsed.thread_standard.as_deref(), Some("G1/2"));
    assert_eq!(parsed.thread_nominal, Some(20.955));

    // Custom M/Tr remain unaffected and are still accepted alongside G names.
    let custom = parse_hole_argument("1 2 19 12 THREAD M20x1.5").expect("THREAD M20x1.5");
    assert_eq!(custom.thread_standard.as_deref(), Some("M20x1.5"));
    assert_eq!(custom.thread_nominal, Some(20.0));
    let trapezoidal = parse_hole_argument("1 2 19 12 THREAD Tr20x2").expect("THREAD Tr20x2");
    assert_eq!(trapezoidal.thread_standard.as_deref(), Some("Tr20x2"));
    assert_eq!(trapezoidal.thread_nominal, Some(20.0));
}

#[test]
fn unknown_and_non_canonical_pipe_names_are_hole_thread_refusals() {
    for refused in [
        "G1/16",
        "G1/2x",
        "G",
        "G1.1/4",
        "G1/2-14",
        "g1/16",
        "Gx1",
        "G1/2x1",
        "G21/2",
    ] {
        let error = parse_hole_argument(&format!("1 2 19 12 THREAD {refused}"))
            .expect_err("an unlisted pipe designation");
        assert!(error.starts_with("hole.thread:"), "{refused}: {error}");
        assert!(
            error.contains("BSPP parallel pipe thread"),
            "{refused}: {error}"
        );
        assert!(error.contains("G1/8"), "{refused}: {error}");
        assert!(error.contains("G1-1/2"), "{refused}: {error}");
        assert!(error.contains("G2"), "{refused}: {error}");

        let point = parse_hole_argument(&format!("POINT 19 12 THREAD {refused}"))
            .expect_err("POINT unlisted pipe designation");
        assert!(point.starts_with("hole.thread:"), "POINT {refused}: {point}");
    }
}
