//! DIMBASELINE / DIMCONTINUE create commands (ADR 0017 decision C, P5f — the
//! 2026-10-21 un-gating).
//!
//! Both commands take **one explicit base pick** plus N picked points, so neither
//! carries any cross-command state: the base is a pick inside this invocation
//! (`DrawToolKind::picked_step_count() == 1`), and a base that was deleted,
//! replaced or lives in another document is refused by name at apply time. The
//! created entities store **no** base identity and **no** row index, so undo,
//! erase and document switching cannot leave a dangling reference (the ADR's
//! reason for un-gating P5f).
//!
//! * **DIMBASELINE** stacks rows off the base: row `i` (`i = 1..=N` in pick
//!   order) keeps the base's own `first` origin, takes `second = P_i` and the
//!   base's group-50 rotation, and places its dimension line at
//!   `base.location + n̂ · (i · DIMDLI)`. `n̂` is the normal **away from that row's
//!   measured geometry**: `±rot90(direction)` with the sign that makes
//!   `dot(base.location − midpoint(first, second), n̂) > 0`. A zero dot product
//!   means the base's dimension line lies on the measured points, so the side is
//!   **undecidable** and the command refuses instead of guessing.
//! * **DIMCONTINUE** chains segments: segment 1 is `base.second → P_1`, segment
//!   `i > 1` is `P_{i−1} → P_i`, and every segment sits on `base.location` (no
//!   stacking). The pick order is the chain direction; a segment whose
//!   projection along the base's direction is `<= 0` folds back and is refused.
//!
//! Every row goes through the **existing** synthesis
//! ([`DimensionGeometry::synthesized`]), which recomputes the measurement, the
//! formatted text and the display — no new entity field and no second geometry
//! path. The whole batch lands in **one transaction / one undo step** on the
//! active layer through the shared insert funnel, and every refusal is named and
//! opens no transaction.
//!
//! Declared v1 scope (ADR 0017 decision C): only a **linear** base is supported
//! (an aligned/angular/radial/ordinate base is a named `Unsupported`),
//! `DIMCONTINUEMODE` is not written (acadrust cannot express it), there is no
//! associativity and no text override, there is no repeat-until-Esc loop and no
//! per-point undo (the capture is all-or-nothing).

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ChainBase {
        // A horizontal base dimension (rotation 0) whose dimension line sits
        // 10 units **below** the measured segment y = 0.
        ChainBase {
            first: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            second: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
            location: Point3 {
                x: 5.0,
                y: -10.0,
                z: 0.0,
            },
            rotation: 0.0,
        }
    }

    fn at(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn baseline_rows_stack_away_from_the_measured_geometry() {
        let definitions = baseline_definitions(
            &base(),
            &[at(10.0, 0.0), at(20.0, 0.0)],
            3.75,
            "DIMBASELINE",
        )
        .unwrap();
        assert_eq!(definitions.len(), 2);
        // The base line is below the geometry, so "away" is -Y: rows step down.
        for (index, definition) in definitions.iter().enumerate() {
            let row = index + 1;
            match &definition.points {
                DimensionPoints::Linear {
                    first,
                    second,
                    dimension_line,
                } => {
                    assert_eq!(*first, base().first);
                    assert_eq!(*second, at(10.0 * row as f64, 0.0));
                    assert_eq!(dimension_line.y, -10.0 - 3.75 * row as f64);
                    assert_eq!(dimension_line.x, 5.0);
                }
                other => panic!("expected Linear points, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_base_on_the_other_side_flips_the_stacking_normal() {
        let mut flipped = base();
        flipped.location = at(5.0, 10.0);
        let definitions =
            baseline_definitions(&flipped, &[at(10.0, 0.0)], 3.75, "DIMBASELINE").unwrap();
        match &definitions[0].points {
            DimensionPoints::Linear { dimension_line, .. } => {
                assert_eq!(dimension_line.y, 10.0 + 3.75);
            }
            other => panic!("expected Linear points, got {other:?}"),
        }
    }

    #[test]
    fn undecidable_baseline_normal_and_degenerate_rows_are_refused_by_name() {
        // The base dimension line lies exactly on the measured segment: no side.
        let mut on_the_geometry = base();
        on_the_geometry.location = at(5.0, 0.0);
        let error = baseline_definitions(&on_the_geometry, &[at(10.0, 0.0)], 3.75, "DIMBASELINE")
            .unwrap_err();
        assert!(format!("{error:?}").contains("cannot decide"), "{error:?}");
        // A point at the base's first origin measures zero.
        let error =
            baseline_definitions(&base(), &[at(0.0, 0.0)], 3.75, "DIMBASELINE").unwrap_err();
        assert!(format!("{error:?}").contains("degenerate"), "{error:?}");
        // A zero row spacing would stack every row on the same line.
        let error =
            baseline_definitions(&base(), &[at(10.0, 0.0)], 0.0, "DIMBASELINE").unwrap_err();
        assert!(
            format!("{error:?}").contains("DIMDLI row spacing"),
            "{error:?}"
        );
    }

    #[test]
    fn continue_segments_chain_from_the_base_second_origin() {
        let definitions = continue_definitions(
            &base(),
            &[at(20.0, 0.0), at(35.0, 0.0), at(40.0, 0.0)],
            "DIMCONTINUE",
        )
        .unwrap();
        let pairs: Vec<(Point3, Point3)> = definitions
            .iter()
            .map(|definition| match &definition.points {
                DimensionPoints::Linear {
                    first,
                    second,
                    dimension_line,
                } => {
                    assert_eq!(*dimension_line, base().location, "no stacking");
                    (*first, *second)
                }
                other => panic!("expected Linear points, got {other:?}"),
            })
            .collect();
        assert_eq!(
            pairs,
            vec![
                (at(10.0, 0.0), at(20.0, 0.0)),
                (at(20.0, 0.0), at(35.0, 0.0)),
                (at(35.0, 0.0), at(40.0, 0.0)),
            ]
        );
        // A segment that does not advance (or goes backwards) folds back.
        for bad in [at(10.0, 0.0), at(5.0, 0.0)] {
            let error = continue_definitions(&base(), &[bad], "DIMCONTINUE").unwrap_err();
            assert!(format!("{error:?}").contains("advance"), "{error:?}");
        }
    }

    #[test]
    fn off_plane_picks_are_refused_by_name() {
        let mut off_plane = at(10.0, 0.0);
        off_plane.z = 5.0;
        let error = check_chain_plane(&base(), &[off_plane], "DIMCONTINUE").unwrap_err();
        assert!(format!("{error:?}").contains("+Z plane"), "{error:?}");
        assert!(check_chain_plane(&base(), &[at(10.0, 0.0)], "DIMCONTINUE").is_ok());
    }
}
mod min_chain_extent;
mod scale_point;
pub(crate) use min_chain_extent::{
    add, baseline_definitions, check_chain_plane, continue_definitions, describe_kind,
    describe_points, direction_of, ensure_chain_base, origin, resolve_chain_base, sub, z_up,
    ChainBase, ChainKind, MIN_CHAIN_EXTENT,
};
pub(crate) use scale_point::{dot, midpoint, scale_point};
