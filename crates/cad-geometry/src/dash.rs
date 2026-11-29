//! Linetype dash subdivision (spec §3.2 / §7.1).
//!
//! A linetype is an ordered list of elements measured along the line: a
//! **positive** length is a dash, a **negative** length is a gap, and **zero**
//! is a dot. This module turns one open polyline into the dash sub-polylines
//! that a renderer actually draws, working in *arc length* so straight
//! segments and tessellated curves behave identically.
//!
//! The function is deliberately total: a degenerate or non-finite pattern (or a
//! zero-length polyline) never panics and never returns a partially mangled
//! result. Instead it reports a [`DashOutcome`] so a caller can fall back to
//! the continuous line with an explicit `Partial` reason rather than silently
//! drawing nothing.

#![allow(unused_imports, unused_macros)]
use cad_domain::Point3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_dashes_match_run_segments_across_corners_and_duplicate_vertices() {
        let points = vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 7.0,
                z: 0.0,
            },
        ];
        for pattern in [
            vec![2.0, -1.0],
            vec![-1.0, 2.0],
            vec![0.0, -1.0],
            vec![2.0, 0.0, -1.0],
        ] {
            let DashOutcome::Dashed(runs) = dash_polyline(&points, &pattern, 1.0) else {
                panic!("valid pattern rejected")
            };
            // Zero-length dot residues have no line rasterization footprint.
            let expected: Vec<Point3> = runs
                .iter()
                .flat_map(|run| {
                    run.windows(2)
                        .filter(|pair| !same_point(&pair[0], &pair[1]))
                        .flatten()
                        .copied()
                })
                .collect();
            assert_eq!(
                dash_polyline_segments(&points, &pattern, 1.0).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn packed_subdivision_reports_invalid_input_and_work_exhaustion() {
        assert_eq!(
            dash_polyline_segments(&line(10.0), &[f64::NAN], 1.0),
            Err(DashIssue::DegenerateCycle)
        );
        assert_eq!(
            dash_polyline_segments(&line(10.0), &[1.0, -1.0], 0.0),
            Err(DashIssue::InvalidScale)
        );
        assert_eq!(
            dash_polyline_segments(&line(10.0), &[0.000001, -0.000001], 1.0),
            Err(DashIssue::ExpansionLimit)
        );
    }

    fn line(len: f64) -> Vec<Point3> {
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: len,
                y: 0.0,
                z: 0.0,
            },
        ]
    }

    fn lengths(outcome: &DashOutcome) -> Vec<f64> {
        match outcome {
            DashOutcome::Dashed(runs) => runs
                .iter()
                .map(|run| {
                    let mut l = 0.0;
                    l += polyline_length(run);
                    l
                })
                .collect(),
            DashOutcome::Continuous(_) => Vec::new(),
        }
    }

    #[test]
    fn simple_dash_space_splits_a_straight_line() {
        // 10-unit line, dash 2 / gap 1 (cycle 3): dashes at 0-2, 3-5, 6-8, 9-10.
        let outcome = dash_polyline(&line(10.0), &[2.0, -1.0], 1.0);
        let lens = lengths(&outcome);
        assert_eq!(lens.len(), 4, "got {lens:?}");
        assert!((lens[0] - 2.0).abs() < 1e-9);
        assert!((lens[1] - 2.0).abs() < 1e-9);
        assert!((lens[2] - 2.0).abs() < 1e-9);
        assert!((lens[3] - 1.0).abs() < 1e-9, "last dash is clipped");
    }

    #[test]
    fn packed_dashes_preserve_visible_segments_and_corners() {
        let points = vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 4.0,
                z: 0.0,
            },
        ];
        for pattern in [vec![2.0, -1.0], vec![-1.0, 2.0], vec![0.0, -1.0, 2.0]] {
            let DashOutcome::Dashed(runs) = dash_polyline(&points, &pattern, 1.0) else {
                panic!("valid pattern");
            };
            let expected: Vec<_> = runs
                .iter()
                .flat_map(|run| {
                    run.windows(2)
                        .filter(|pair| !same_point(&pair[0], &pair[1]))
                        .flatten()
                        .copied()
                })
                .collect();
            assert_eq!(
                dash_polyline_segments(&points, &pattern, 1.0).unwrap(),
                expected
            );
        }
        let packed = dash_polyline_segments(&points, &[1.0, 1.0], 1.0).unwrap();
        assert_eq!(packed, vec![points[0], points[1], points[1], points[2]]);
    }

    #[test]
    fn packed_dashes_reject_invalid_and_over_budget_expansion() {
        assert_eq!(
            dash_polyline_segments(&line(10.0), &[1.0, f64::NAN], 1.0),
            Err(DashIssue::DegenerateCycle)
        );
        assert_eq!(
            dash_polyline_segments(&line(10.0), &[1.0, -1.0], 0.0),
            Err(DashIssue::InvalidScale)
        );
        assert_eq!(
            dash_polyline_segments(&line(2_000_003.0), &[1.0, -1.0], 1.0),
            Err(DashIssue::ExpansionLimit)
        );
    }

    #[test]
    fn gap_count_matches_expectation() {
        // 7-unit line, dash 1 / gap 1 (cycle 2): dashes at [0,1],[2,3],[4,5],[6,7].
        let outcome = dash_polyline(&line(7.0), &[1.0, -1.0], 1.0);
        let lens = lengths(&outcome);
        assert_eq!(lens.len(), 4, "got {lens:?}");
        for l in lens {
            assert!((l - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn scale_multiplies_the_pattern() {
        // Same 10-unit line, but scale 2 -> dash 4 / gap 2.
        let outcome = dash_polyline(&line(10.0), &[2.0, -1.0], 2.0);
        let lens = lengths(&outcome);
        assert_eq!(lens.len(), 2, "got {lens:?}");
        assert!((lens[0] - 4.0).abs() < 1e-9);
        assert!((lens[1] - 4.0).abs() < 1e-9);
    }

    #[test]
    fn leading_gap_is_skipped_so_the_line_starts_with_a_dash() {
        // Pattern [gap 1, dash 2] over 5 units -> dash markers at 0-2.
        let outcome = dash_polyline(&line(5.0), &[-1.0, 2.0], 1.0);
        let lens = lengths(&outcome);
        // Dash [0,2]; then gap [2,3]; dash [3,5] clipped.
        assert_eq!(lens.len(), 2, "got {lens:?}");
        assert!((lens[0] - 2.0).abs() < 1e-9);
        assert!((lens[1] - 2.0).abs() < 1e-9, "got {lens:?}");
    }

    #[test]
    fn dot_pattern_terminates_and_yields_no_line_runs() {
        // A pattern of a dot and a gap is a real dotted linetype; it must not
        // hang and must not fabricate a dash.
        let outcome = dash_polyline(&line(5.0), &[0.0, -1.0], 1.0);
        match outcome {
            DashOutcome::Dashed(runs) => {
                // Every run collapsed to a dot and was removed.
                assert!(runs.is_empty(), "dots are not line runs: {runs:?}");
            }
            other => panic!("expected Dashed, got {other:?}"),
        }
    }

    #[test]
    fn dot_space_leaves_isolated_dashes() {
        // dash 1 / gap 1 / dot / gap 1 -> cycle 3.
        let outcome = dash_polyline(&line(9.0), &[1.0, -1.0, 0.0, -1.0], 1.0);
        let lens = lengths(&outcome);
        assert_eq!(lens.len(), 3, "got {lens:?}");
        for l in lens {
            assert!((l - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn curve_is_dashed_by_arc_length() {
        // Quarter circle radius 4: arc length ~ 6.283. With dash/gap 1/1 we
        // expect about 3-4 dash runs and each of length 1.
        let r = 4.0f64;
        let mut points = Vec::new();
        for i in 0..=64 {
            let t = std::f64::consts::FRAC_PI_2 * i as f64 / 64.0;
            points.push(Point3 {
                x: r * t.cos(),
                y: r * t.sin(),
                z: 0.0,
            });
        }
        let arc = polyline_length(&points);
        let outcome = dash_polyline(&points, &[1.0, -1.0], 1.0);
        let lens = lengths(&outcome);
        assert!(lens.len() >= 3, "got {lens:?}");
        // All but the last dash are ~1 unit of arc; the last is clipped by the
        // end of the curve.
        for l in &lens[..lens.len() - 1] {
            assert!((l - 1.0).abs() < 0.05, "dash length {l} off arc length");
        }
        let dashed_total: f64 = lens.iter().sum();
        assert!(dashed_total <= arc + 1e-6);
    }

    #[test]
    fn zero_pattern_falls_back_to_continuous() {
        assert_eq!(
            dash_polyline(&line(5.0), &[0.0, 0.0], 1.0),
            DashOutcome::Continuous(DashIssue::DegenerateCycle)
        );
        assert_eq!(
            dash_polyline(&line(5.0), &[], 1.0),
            DashOutcome::Continuous(DashIssue::EmptyPattern)
        );
    }

    #[test]
    fn all_gap_pattern_falls_back_to_continuous() {
        assert_eq!(
            dash_polyline(&line(5.0), &[-1.0, -2.0], 1.0),
            DashOutcome::Continuous(DashIssue::AllGap)
        );
    }

    #[test]
    fn invalid_scale_falls_back_to_continuous() {
        assert_eq!(
            dash_polyline(&line(5.0), &[1.0, -1.0], 0.0),
            DashOutcome::Continuous(DashIssue::InvalidScale)
        );
        assert_eq!(
            dash_polyline(&line(5.0), &[1.0, -1.0], f64::NAN),
            DashOutcome::Continuous(DashIssue::InvalidScale)
        );
        assert_eq!(
            dash_polyline(&line(5.0), &[1.0, -1.0], -1.0),
            DashOutcome::Continuous(DashIssue::InvalidScale)
        );
    }

    #[test]
    fn degenerate_line_falls_back_to_continuous() {
        assert_eq!(
            dash_polyline(&line(0.0), &[1.0, -1.0], 1.0),
            DashOutcome::Continuous(DashIssue::DegenerateCycle)
        );
    }

    #[test]
    fn non_finite_pattern_falls_back_to_continuous() {
        assert_eq!(
            dash_polyline(&line(5.0), &[f64::NAN, -1.0], 1.0),
            DashOutcome::Continuous(DashIssue::DegenerateCycle)
        );
        assert_eq!(
            dash_polyline(&line(5.0), &[f64::INFINITY], 1.0),
            DashOutcome::Continuous(DashIssue::DegenerateCycle)
        );
    }

    #[test]
    fn dash_follows_polyline_vertices() {
        // An L-shaped polyline of total length 4; dash 3 / gap 1 should produce
        // one run that turns the corner and one short run at the end.
        let points = vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 2.0,
                y: 2.0,
                z: 0.0,
            },
        ];
        let outcome = dash_polyline(&points, &[3.0, -1.0], 1.0);
        match outcome {
            DashOutcome::Dashed(runs) => {
                assert_eq!(runs.len(), 1, "one clipped dash fits in 4 units");
                assert_eq!(runs[0].len(), 3, "corner vertex is preserved");
                assert_eq!(runs[0][1].x, 2.0);
                assert_eq!(runs[0][1].y, 0.0);
            }
            other => panic!("expected Dashed, got {other:?}"),
        }
    }
}
mod dash_issue;
pub(crate) use dash_issue::{append_run, dedup_run, point_at, same_point, vertices_in_span};
pub use dash_issue::{
    dash_polyline, dash_polyline_segments, polyline_length, DashIssue, DashOutcome,
};
