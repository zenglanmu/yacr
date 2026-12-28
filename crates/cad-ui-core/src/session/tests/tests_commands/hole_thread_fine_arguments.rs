//! Typed-argument contracts for the standard metric fine `HOLE ... THREAD`
//! designations (`M6x0.75`..`M20x1.5` plus the r134 `M3x0.35`, `M4x0.5`,
//! `M5x0.5`, `M14x1.5`, `M18x1.5`; all three forms, case-insensitive
//! canonicalisation) and the r163 unified inch UNC/UNF names
//! (`1/4-20`..`5/8-11`, extended by r184 to `1-1/4-12`; the name carries the
//! nominal diameter, the host owns the tap-drill check), the r184 metric
//! names `M24`, `M24x2`, `M30`, `M30x2`, `M36`, `M36x3`, the r201 numbered
//! unified inch sizes `#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32`, the
//! r266 BSPP `G1/8`..`G2`, r267 BSPT `R1/8`..`R2` and r268 NPT
//! `NPT1/8`..`NPT2` pipe names.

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
        "1 2 7 12 THREAD M8x",
        "1 2 7 12 THREAD M7x8",
        "1 2 7 12 THREAD M7x0",
        "1 2 7 12 THREAD M-7x1",
        "POINT 7 12 THREAD M7x",
        "FACE 7 THROUGH THREAD M7x8",
        "1 2 7 12 CBORE 12 2 THREAD M8x",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 7 12 THREAD M8x").expect_err("M8x");
    assert!(
        error.contains(
            "M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, \
             M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, \
             M24, M24x2, M30, M30x2, M36, M36x3, a unified inch UNC/UNF thread \
             #4-40, #6-32, #8-32, #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, \
             5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, \
             3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel \
             pipe thread G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, G1-1/2, G2, a BSPT \
             taper pipe thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an \
             NPT taper pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, \
             NPT1-1/4, NPT1-1/2, NPT2"
        ),
        "{error}"
    );
    assert!(error.contains("M<major>x<pitch>"), "{error}");
    assert!(error.contains("got M8x"), "{error}");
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

#[test]
fn hole_thread_inch_parses_all_eighteen_designations_on_all_three_forms() {
    for (name, nominal) in [
        ("1/4-20", 6.35),
        ("1/4-28", 6.35),
        ("5/16-18", 7.9375),
        ("5/16-24", 7.9375),
        ("3/8-16", 9.525),
        ("3/8-24", 9.525),
        ("7/16-14", 11.1125),
        ("1/2-13", 12.7),
        ("1/2-20", 12.7),
        ("5/8-11", 15.875),
        ("3/4-10", 19.05),
        ("3/4-16", 19.05),
        ("7/8-9", 22.225),
        ("7/8-14", 22.225),
        ("1-8", 25.4),
        ("1-12", 25.4),
        ("1-1/4-7", 31.75),
        ("1-1/4-12", 31.75),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 5 12 THREAD {name}"))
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

        let point = parse_hole_argument(&format!("POINT 5 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 5 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }
}

#[test]
fn hole_thread_inch_combines_with_cbore_and_csink_and_keeps_numeric_threads() {
    let explicit =
        parse_hole_argument("1 2 5.1054 12 CBORE 8 2 THREAD 1/4-20").expect("inch with CBORE");
    assert_eq!(explicit.thread_standard.as_deref(), Some("1/4-20"));
    assert_eq!(explicit.thread_nominal, Some(6.35));
    assert_eq!(
        explicit.counterbore,
        Some(HoleCounterbore {
            diameter: 8.0,
            depth: 2.0,
        })
    );

    let point =
        parse_hole_argument("POINT 5 12 CSINK 8 90 THREAD 1/4-28").expect("inch with CSINK");
    assert_eq!(point.thread_standard.as_deref(), Some("1/4-28"));
    assert_eq!(point.thread_nominal, Some(6.35));
    assert!(point.center_from_point);
    assert_eq!(
        point.countersink,
        Some(HoleCountersink {
            diameter: 8.0,
            angle: 90.0,
        })
    );

    let face =
        parse_hole_argument("FACE 5 THROUGH CBORE 9 2 THREAD 5/8-11").expect("face inch name");
    assert_eq!(face.thread_standard.as_deref(), Some("5/8-11"));
    assert_eq!(face.thread_nominal, Some(15.875));
    assert!(face.center_from_face);

    // A numeric THREAD <nominal> still has no standard name, and a metric name
    // on the same three forms is unchanged.
    let numeric = parse_hole_argument("1 2 5 12 THREAD 6").expect("numeric THREAD 6");
    assert_eq!(numeric.thread_standard, None);
    assert_eq!(numeric.thread_nominal, Some(6.0));
    let metric = parse_hole_argument("POINT 5 12 THREAD M6").expect("metric M6");
    assert_eq!(metric.thread_standard.as_deref(), Some("M6"));
    assert_eq!(metric.thread_nominal, Some(6.0));
}

#[test]
fn hole_thread_inch_refuses_unknown_designations_as_hole_thread() {
    for argument in [
        "1 2 5 12 THREAD 1/4-32",
        "1 2 5 12 THREAD 1/4-20UNC",
        "1 2 5 12 THREAD #12-24",
        "1 2 5 12 THREAD #4-40x",
        "1 2 5 12 THREAD 1/4",
        "1 2 5 12 THREAD 1/4x20",
        "1 2 5 12 THREAD 1/2-12",
        "1 2 5 12 THREAD 5/8-10",
        "1 2 5 12 THREAD 3/16-20",
        "POINT 5 12 THREAD 1/4-32",
        "FACE 5 THROUGH THREAD 5/8-10",
        "1 2 5 12 CBORE 9 2 THREAD 1/4-32",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 5 12 THREAD 1/4-32").expect_err("1/4-32");
    assert!(
        error.contains(
            "M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, \
             M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, \
             M24, M24x2, M30, M30x2, M36, M36x3, a unified inch UNC/UNF thread \
             #4-40, #6-32, #8-32, #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, \
             5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, \
             3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel \
             pipe thread G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, G1-1/2, G2, a BSPT \
             taper pipe thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an \
             NPT taper pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, \
             NPT1-1/4, NPT1-1/2, NPT2"
        ),
        "{error}"
    );
    assert!(error.contains("got 1/4-32"), "{error}");
}

#[test]
fn hole_thread_metric_extended_parses_all_six_designations_on_all_three_forms() {
    for (name, nominal) in [
        ("M24", 24.0),
        ("M24x2", 24.0),
        ("M30", 30.0),
        ("M30x2", 30.0),
        ("M36", 36.0),
        ("M36x3", 36.0),
    ] {
        let lowercase = name.to_lowercase();
        let uppercase_x = name.replace('x', "X");
        for token in [name, lowercase.as_str(), uppercase_x.as_str()] {
            let explicit = parse_hole_argument(&format!("1 2 20 12 THREAD {token}"))
                .unwrap_or_else(|error| panic!("{token}: {error}"));
            assert_eq!(explicit.thread_standard.as_deref(), Some(name), "{token}");
            assert_eq!(explicit.thread_nominal, Some(nominal), "{token}");
            assert_eq!(explicit.counterbore, None, "{token}");
            assert!(
                !explicit.center_from_point && !explicit.center_from_face,
                "{token}"
            );

            let point = parse_hole_argument(&format!("POINT 20 12 THREAD {token}"))
                .unwrap_or_else(|error| panic!("POINT {token}: {error}"));
            assert_eq!(point.thread_standard.as_deref(), Some(name), "{token}");
            assert_eq!(point.thread_nominal, Some(nominal), "{token}");
            assert!(point.center_from_point, "{token}: point form");
            assert!(!point.center_from_face, "{token}: point form");

            let face = parse_hole_argument(&format!("FACE 20 THROUGH THREAD {token}"))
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
fn hole_thread_accepts_all_seventy_six_standard_names_with_their_nominal() {
    let metric: [(&str, f64); 26] = [
        ("M3", 3.0),
        ("M3x0.35", 3.0),
        ("M4", 4.0),
        ("M4x0.5", 4.0),
        ("M5", 5.0),
        ("M5x0.5", 5.0),
        ("M6", 6.0),
        ("M6x0.75", 6.0),
        ("M8", 8.0),
        ("M8x1", 8.0),
        ("M10", 10.0),
        ("M10x1.25", 10.0),
        ("M12", 12.0),
        ("M12x1.25", 12.0),
        ("M14x1.5", 14.0),
        ("M16", 16.0),
        ("M16x1.5", 16.0),
        ("M18x1.5", 18.0),
        ("M20", 20.0),
        ("M20x1.5", 20.0),
        ("M24", 24.0),
        ("M24x2", 24.0),
        ("M30", 30.0),
        ("M30x2", 30.0),
        ("M36", 36.0),
        ("M36x3", 36.0),
    ];
    let inch: [(&str, f64); 23] = [
        ("#4-40", 2.8448),
        ("#6-32", 3.5052),
        ("#8-32", 4.1656),
        ("#10-24", 4.826),
        ("#10-32", 4.826),
        ("1/4-20", 6.35),
        ("1/4-28", 6.35),
        ("5/16-18", 7.9375),
        ("5/16-24", 7.9375),
        ("3/8-16", 9.525),
        ("3/8-24", 9.525),
        ("7/16-14", 11.1125),
        ("1/2-13", 12.7),
        ("1/2-20", 12.7),
        ("5/8-11", 15.875),
        ("3/4-10", 19.05),
        ("3/4-16", 19.05),
        ("7/8-9", 22.225),
        ("7/8-14", 22.225),
        ("1-8", 25.4),
        ("1-12", 25.4),
        ("1-1/4-7", 31.75),
        ("1-1/4-12", 31.75),
    ];
    let pipe: [(&str, f64); 9] = [
        ("G1/8", 9.728),
        ("G1/4", 13.157),
        ("G3/8", 16.662),
        ("G1/2", 20.955),
        ("G3/4", 26.441),
        ("G1", 33.249),
        ("G1-1/4", 41.91),
        ("G1-1/2", 47.803),
        ("G2", 59.614),
    ];
    let bspt: [(&str, f64); 9] = [
        ("R1/8", 9.728),
        ("R1/4", 13.157),
        ("R3/8", 16.662),
        ("R1/2", 20.955),
        ("R3/4", 26.441),
        ("R1", 33.249),
        ("R1-1/4", 41.91),
        ("R1-1/2", 47.803),
        ("R2", 59.614),
    ];
    let npt: [(&str, f64); 9] = [
        ("NPT1/8", 10.287),
        ("NPT1/4", 13.716),
        ("NPT3/8", 17.145),
        ("NPT1/2", 21.336),
        ("NPT3/4", 26.670),
        ("NPT1", 33.401),
        ("NPT1-1/4", 42.164),
        ("NPT1-1/2", 48.260),
        ("NPT2", 60.325),
    ];
    assert_eq!(metric.len(), 26);
    assert_eq!(inch.len(), 23);
    assert_eq!(pipe.len(), 9);
    assert_eq!(bspt.len(), 9);
    assert_eq!(npt.len(), 9);
    assert_eq!(
        metric.len() + inch.len() + pipe.len() + bspt.len() + npt.len(),
        76
    );
    for (name, nominal) in metric
        .into_iter()
        .chain(inch)
        .chain(pipe)
        .chain(bspt)
        .chain(npt)
    {
        let parsed = parse_hole_argument(&format!("1 2 20 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(parsed.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(parsed.thread_nominal, Some(nominal), "{name}");
    }
    // The largest r184 names are the table maxima (`M36x3`, `1-1/4-12`).
    let largest_metric = parse_hole_argument("1 2 33 12 THREAD M36x3").expect("THREAD M36x3");
    assert_eq!(largest_metric.thread_standard.as_deref(), Some("M36x3"));
    assert_eq!(largest_metric.thread_nominal, Some(36.0));
    let largest_inch =
        parse_hole_argument("1 2 29.765625 12 THREAD 1-1/4-12").expect("THREAD 1-1/4-12");
    assert_eq!(largest_inch.thread_standard.as_deref(), Some("1-1/4-12"));
    assert_eq!(largest_inch.thread_nominal, Some(31.75));
    let largest_pipe = parse_hole_argument("1 2 56 12 THREAD G2").expect("THREAD G2");
    assert_eq!(largest_pipe.thread_standard.as_deref(), Some("G2"));
    assert_eq!(largest_pipe.thread_nominal, Some(59.614));
    let largest_bspt = parse_hole_argument("1 2 56.5 12 THREAD R2").expect("THREAD R2");
    assert_eq!(largest_bspt.thread_standard.as_deref(), Some("R2"));
    assert_eq!(largest_bspt.thread_nominal, Some(59.614));
    let largest_npt = parse_hole_argument("1 2 56.356 12 THREAD NPT2").expect("THREAD NPT2");
    assert_eq!(largest_npt.thread_standard.as_deref(), Some("NPT2"));
    assert_eq!(largest_npt.thread_nominal, Some(60.325));
}

#[test]
fn hole_thread_sharp_parses_all_five_numbered_sizes_on_all_three_forms() {
    for (name, nominal) in [
        ("#4-40", 2.8448),
        ("#6-32", 3.5052),
        ("#8-32", 4.1656),
        ("#10-24", 4.826),
        ("#10-32", 4.826),
    ] {
        let explicit = parse_hole_argument(&format!("1 2 2.2606 12 THREAD {name}"))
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

        let point = parse_hole_argument(&format!("POINT 2.2606 12 THREAD {name}"))
            .unwrap_or_else(|error| panic!("POINT {name}: {error}"));
        assert_eq!(point.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(point.thread_nominal, Some(nominal), "{name}");
        assert!(point.center_from_point, "{name}: point form");
        assert!(!point.center_from_face, "{name}: point form");

        let face = parse_hole_argument(&format!("FACE 2.2606 THROUGH THREAD {name}"))
            .unwrap_or_else(|error| panic!("FACE {name}: {error}"));
        assert_eq!(face.thread_standard.as_deref(), Some(name), "{name}");
        assert_eq!(face.thread_nominal, Some(nominal), "{name}");
        assert!(face.center_from_face, "{name}: face form");
        assert!(!face.center_from_point, "{name}: face form");
        assert_eq!(face.depth, None, "{name}: THROUGH stays through");
    }

    // A sharp tuple works with a CBORE pair and keeps the canonical name.
    let with_cbore = parse_hole_argument("1 2 3.7973 12 CBORE 8 2 THREAD #10-24")
        .expect("sharp name with CBORE");
    assert_eq!(with_cbore.thread_standard.as_deref(), Some("#10-24"));
    assert_eq!(with_cbore.thread_nominal, Some(4.826));
    assert_eq!(
        with_cbore.counterbore,
        Some(HoleCounterbore {
            diameter: 8.0,
            depth: 2.0,
        })
    );
}
