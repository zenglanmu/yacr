//! Typed-argument contracts for the NPT (ASME B1.20.1) taper pipe `HOLE
//! ... THREAD` designations (`NPT1/8`, `NPT1/4`, `NPT3/8`, `NPT1/2`, `NPT3/4`,
//! `NPT1`, `NPT1-1/4`, `NPT1-1/2`, `NPT2`, r268): all three forms,
//! case-insensitive `NPT`/`npt` canonicalisation, only the canonical
//! slash/hyphen spelling accepted, the `G` (BSPP), `R` (BSPT) and `NPT` tables
//! kept separate, and unknown pipe spellings refused as `hole.thread` without
//! entering the custom `M`/`Tr` parsers. The host owns the tap-drill check and
//! the cosmetic circle.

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
fn npt_threads_parse_on_all_three_forms_with_canonical_case() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 18.259,
        depth: Some(12.0),
        thread_nominal: Some(21.336),
        thread_standard: Some("NPT1/2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.259 12 THREAD NPT1/2"),
        Ok(explicit.clone())
    );

    let explicit_lowercase = HoleInput {
        depth: None,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.259 THROUGH THREAD npt1/2"),
        Ok(explicit_lowercase),
        "a lowercase NPT name is canonicalised to NPT1/2"
    );
    assert_eq!(
        parse_hole_argument("1 2 18.259 12 THREAD npT1/2"),
        Ok(explicit.clone()),
        "a mixed-case NPT prefix is canonicalised to NPT1/2"
    );

    let with_cbore = HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: 24.0,
            depth: 2.0,
        }),
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("1 2 18.259 12 CBORE 24 2 THREAD NPT1/2"),
        Ok(with_cbore)
    );

    let point = HoleInput {
        x: 0.0,
        y: 0.0,
        center_from_point: true,
        ..explicit.clone()
    };
    assert_eq!(
        parse_hole_argument("POINT 18.259 12 THREAD NPT1/2"),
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
        parse_hole_argument("FACE 18.259 THROUGH THREAD NPT1/2"),
        Ok(face)
    );
}

#[test]
fn all_nine_npt_pipe_names_parse_with_their_nominal_and_form_flags() {
    for (name, nominal) in [
        ("NPT1/8", 10.287),
        ("NPT1/4", 13.716),
        ("NPT3/8", 17.145),
        ("NPT1/2", 21.336),
        ("NPT3/4", 26.670),
        ("NPT1", 33.401),
        ("NPT1-1/4", 42.164),
        ("NPT1-1/2", 48.260),
        ("NPT2", 60.325),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 18.259 12 THREAD {name}"))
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

        let point = parse_hole_argument(&format!("POINT 18.259 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 18.259 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }

    // An NPT name works with a CSINK pair and keeps the canonical name.
    let with_csink = parse_hole_argument("1 2 18.259 12 CSINK 24 90 THREAD npT1/2")
        .expect("NPT name with CSINK");
    assert_eq!(with_csink.thread_standard.as_deref(), Some("NPT1/2"));
    assert_eq!(with_csink.thread_nominal, Some(21.336));
    assert_eq!(
        with_csink.countersink,
        Some(HoleCountersink {
            diameter: 24.0,
            angle: 90.0,
        })
    );
}

#[test]
fn npt_name_case_variants_are_accepted_and_canonicalised() {
    for (payload, canonical, nominal) in [
        ("npt1/8", "NPT1/8", 10.287),
        (" npt1/4 ", "NPT1/4", 13.716),
        ("NPT3/8", "NPT3/8", 17.145),
        ("npT1/2", "NPT1/2", 21.336),
        ("nPt3/4", "NPT3/4", 26.670),
        ("npt1", "NPT1", 33.401),
        ("npt1-1/4", "NPT1-1/4", 42.164),
        (" NPT1-1/2 ", "NPT1-1/2", 48.260),
        ("npt2", "NPT2", 60.325),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 18.259 12 THREAD {payload}"))
            .unwrap_or_else(|error| panic!("{payload}: {error}"));
        assert_eq!(
            explicit.thread_standard.as_deref(),
            Some(canonical),
            "{payload}"
        );
        assert_eq!(explicit.thread_nominal, Some(nominal), "{payload}");

        let point = parse_hole_argument(&format!("POINT 18.259 12 THREAD {payload}"))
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
fn npt_threads_never_enter_the_custom_parsers_and_stay_separate_from_bspp_and_bspt() {
    // A valid NPT designation resolves via the standard table, not as a
    // numeric/custom thread (`thread_standard` is populated, not None).
    let parsed = parse_hole_argument("1 2 18.259 12 THREAD NPT1/2").expect("THREAD NPT1/2");
    assert_eq!(parsed.thread_standard.as_deref(), Some("NPT1/2"));
    assert_eq!(parsed.thread_nominal, Some(21.336));

    // G (BSPP), R (BSPT) and NPT are distinct standard names with their own
    // nominal values: the same spelling never crosses tables (`G1/2` stays
    // `G1/2`, `R1/2` stays `R1/2`, `NPT1/2` stays `NPT1/2`).
    let bspp = parse_hole_argument("1 2 19 12 THREAD G1/2").expect("THREAD G1/2");
    assert_eq!(bspp.thread_standard.as_deref(), Some("G1/2"));
    assert_eq!(bspp.thread_nominal, Some(20.955));
    let bspt = parse_hole_argument("1 2 18.5 12 THREAD R1/2").expect("THREAD R1/2");
    assert_eq!(bspt.thread_standard.as_deref(), Some("R1/2"));
    assert_eq!(bspt.thread_nominal, Some(20.955));
    let npt = parse_hole_argument("1 2 18.259 12 THREAD NPT1/2").expect("THREAD NPT1/2");
    assert_eq!(npt.thread_standard.as_deref(), Some("NPT1/2"));
    assert_eq!(npt.thread_nominal, Some(21.336));

    // Custom M/Tr remain unaffected and are still accepted alongside NPT names.
    let custom = parse_hole_argument("1 2 18.259 12 THREAD M20x1.5").expect("THREAD M20x1.5");
    assert_eq!(custom.thread_standard.as_deref(), Some("M20x1.5"));
    assert_eq!(custom.thread_nominal, Some(20.0));
    let trapezoidal = parse_hole_argument("1 2 18.259 12 THREAD Tr20x2").expect("THREAD Tr20x2");
    assert_eq!(trapezoidal.thread_standard.as_deref(), Some("Tr20x2"));
    assert_eq!(trapezoidal.thread_nominal, Some(20.0));
}

#[test]
fn unknown_and_non_canonical_npt_names_are_hole_thread_refusals() {
    for refused in [
        "NPT1/16",
        "NPT1/2x",
        "NPT",
        "NPT1.1/4",
        "NPT1.1/2",
        "NPT1/2-14",
        "npt1/16",
        "NPTx1",
        "NPT1/2x1",
        "NPT-1/2",
    ] {
        let error = parse_hole_argument(&format!("1 2 18.259 12 THREAD {refused}"))
            .expect_err("an unlisted NPT designation");
        assert!(error.starts_with("hole.thread:"), "{refused}: {error}");
        assert!(
            error.contains("NPT taper pipe thread"),
            "{refused}: {error}"
        );
        assert!(error.contains("NPT1/8"), "{refused}: {error}");
        assert!(error.contains("NPT1-1/2"), "{refused}: {error}");
        assert!(error.contains("NPT2"), "{refused}: {error}");

        let point = parse_hole_argument(&format!("POINT 18.259 12 THREAD {refused}"))
            .expect_err("POINT unlisted NPT designation");
        assert!(
            point.starts_with("hole.thread:"),
            "POINT {refused}: {point}"
        );
    }
}
