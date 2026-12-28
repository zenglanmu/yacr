//! Typed-argument contracts for the BSPT (ISO 7-1 / BS 21) taper pipe `HOLE
//! ... THREAD` designations (`R1/8`, `R1/4`, `R3/8`, `R1/2`, `R3/4`, `R1`,
//! `R1-1/4`, `R1-1/2`, `R2`, r267): all three forms, case-insensitive `R`/`r`
//! canonicalisation, only the canonical slash/hyphen spelling accepted, the
//! `G` (BSPP) and `R` (BSPT) tables kept separate, and unknown pipe spellings
//! refused as `hole.thread` without entering the custom `M`/`Tr` parsers. The
//! host owns the tap-drill check and the cosmetic circle.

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
fn bspt_threads_parse_on_all_three_forms_with_canonical_case() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 18.5,
        depth: Some(12.0),
        thread_nominal: Some(20.955),
        thread_standard: Some("R1/2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.5 12 THREAD R1/2"),
        Ok(explicit.clone())
    );

    let explicit_lowercase = HoleInput {
        depth: None,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.5 THROUGH THREAD r1/2"),
        Ok(explicit_lowercase),
        "a lowercase taper pipe name is canonicalised to R1/2"
    );

    let with_cbore = HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: 24.0,
            depth: 2.0,
        }),
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.5 12 CBORE 24 2 THREAD R1/2"),
        Ok(with_cbore)
    );

    let point = HoleInput {
        x: 0.0,
        y: 0.0,
        center_from_point: true,
        ..explicit.clone()
    };
    assert_eq!(parse_hole_argument("POINT 18.5 12 THREAD R1/2"), Ok(point));

    let face = HoleInput {
        x: 0.0,
        y: 0.0,
        depth: None,
        center_from_face: true,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("FACE 18.5 THROUGH THREAD R1/2"),
        Ok(face)
    );
}

#[test]
fn all_nine_bspt_pipe_names_parse_with_their_nominal_and_form_flags() {
    for (name, nominal) in [
        ("R1/8", 9.728),
        ("R1/4", 13.157),
        ("R3/8", 16.662),
        ("R1/2", 20.955),
        ("R3/4", 26.441),
        ("R1", 33.249),
        ("R1-1/4", 41.91),
        ("R1-1/2", 47.803),
        ("R2", 59.614),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 18.5 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(explicit.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(explicit.thread_nominal, Some(nominal), "{name}");
        assert_eq!(
            explicit.counterbore, None,
            "{name}: explicit keeps no counterbore"
        );
        assert!(
            !explicit.center_from_point && !explicit.center_from_face,
            "{name}: explicit form"
        );

        let point = parse_hole_argument(&format!("POINT 18.5 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 18.5 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }

    // A taper pipe name works with a CSINK pair and keeps the canonical name.
    let with_csink =
        parse_hole_argument("1 2 18.5 12 CSINK 24 90 THREAD r1/2").expect("pipe name with CSINK");
    assert_eq!(with_csink.thread_standard.as_deref(), Some("R1/2"));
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
fn bspt_name_case_variants_are_accepted_and_canonicalised() {
    for (payload, canonical, nominal) in [
        ("r1/8", "R1/8", 9.728),
        (" r1/4 ", "R1/4", 13.157),
        ("R3/8", "R3/8", 16.662),
        ("r1/2", "R1/2", 20.955),
        ("r3/4", "R3/4", 26.441),
        ("r1", "R1", 33.249),
        ("r1-1/4", "R1-1/4", 41.91),
        (" R1-1/2 ", "R1-1/2", 47.803),
        ("r2", "R2", 59.614),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 18.5 12 THREAD {payload}"))
            .unwrap_or_else(|error| panic!("{payload}: {error}"));
        assert_eq!(
            explicit.thread_standard.as_deref(),
            Some(canonical),
            "{payload}"
        );
        assert_eq!(explicit.thread_nominal, Some(nominal), "{payload}");

        let point = parse_hole_argument(&format!("POINT 18.5 12 THREAD {payload}"))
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
fn bspt_threads_never_enter_the_custom_parsers_and_stay_separate_from_bspp() {
    // A valid taper pipe designation resolves via the standard table, not as a
    // numeric/custom thread (`thread_standard` is populated, not None).
    let parsed = parse_hole_argument("1 2 18.5 12 THREAD R1/2").expect("THREAD R1/2");
    assert_eq!(parsed.thread_standard.as_deref(), Some("R1/2"));
    assert_eq!(parsed.thread_nominal, Some(20.955));

    // BSPP G and BSPT R share the nominal but are distinct standard names: the
    // same spelling never crosses tables (`G1/2` stays `G1/2`, `R1/2` stays
    // `R1/2`).
    let bspp = parse_hole_argument("1 2 19 12 THREAD G1/2").expect("THREAD G1/2");
    assert_eq!(bspp.thread_standard.as_deref(), Some("G1/2"));
    assert_eq!(bspp.thread_nominal, Some(20.955));
    let bspt = parse_hole_argument("1 2 18.5 12 THREAD R1/2").expect("THREAD R1/2");
    assert_eq!(bspt.thread_standard.as_deref(), Some("R1/2"));
    assert_eq!(bspt.thread_nominal, Some(20.955));

    // Custom M/Tr remain unaffected and are still accepted alongside R names.
    let custom = parse_hole_argument("1 2 18.5 12 THREAD M20x1.5").expect("THREAD M20x1.5");
    assert_eq!(custom.thread_standard.as_deref(), Some("M20x1.5"));
    assert_eq!(custom.thread_nominal, Some(20.0));
    let trapezoidal = parse_hole_argument("1 2 18.5 12 THREAD Tr20x2").expect("THREAD Tr20x2");
    assert_eq!(trapezoidal.thread_standard.as_deref(), Some("Tr20x2"));
    assert_eq!(trapezoidal.thread_nominal, Some(20.0));
}

#[test]
fn unknown_and_non_canonical_bspt_names_are_hole_thread_refusals() {
    for refused in [
        "R1/16", "R1/2x", "R", "R1.1/4", "R1/2-14", "r1/16", "Rx1", "R1/2x1", "R21/2",
        "R-1/2",
    ] {
        let error = parse_hole_argument(&format!("1 2 18.5 12 THREAD {refused}"))
            .expect_err("an unlisted taper pipe designation");
        assert!(error.starts_with("hole.thread:"), "{refused}: {error}");
        assert!(
            error.contains("BSPT taper pipe thread"),
            "{refused}: {error}"
        );
        assert!(error.contains("R1/8"), "{refused}: {error}");
        assert!(error.contains("R1-1/2"), "{refused}: {error}");
        assert!(error.contains("R2"), "{refused}: {error}");

        let point = parse_hole_argument(&format!("POINT 18.5 12 THREAD {refused}"))
            .expect_err("POINT unlisted taper pipe designation");
        assert!(
            point.starts_with("hole.thread:"),
            "POINT {refused}: {point}"
        );
    }
}
