//! Dimension create commands (ADR 0017 decision C, P5c/P5d).
//!
//! * **P5c**: DIMLINEAR / DIMALIGNED — three free points (two extension-line
//!   origins, then the dimension-line location).
//! * **P5d**: DIMRADIUS / DIMDIAMETER — an entity pick of an arc/circle (their
//!   **only** documented entry point) followed by the dimension-line location;
//!   and DIMCENTER — an entity pick of an arc/circle producing **plain geometry**
//!   (the non-associative centre mark/centrelines), **not** a `DIMENSION` entity.
//!
//! Every command builds a [`DimensionGeometry`] through the **shared** synthesis
//! ([`DimensionGeometry::synthesized`], ADR 0017 A.4 invariant 1) from the
//! resolved **current** style (`Standard`, ADR 0017 B.3) and inserts through the
//! single create funnel ([`Application::commit_new_entity`] /
//! [`Application::commit_new_entities`]) on the active layer in **one** transaction
//! / **one** undo step (ADR 0017 decision C). R58 bounded associations: the
//! entity-picked radial pair and the selected-ARC/CIRCLE DIMARC/DIMJOGGED forms
//! record the source CIRCLE/ARC (centre/radius + leader direction, arc angles or
//! jog chord direction) and the shared draw path rebuilds the dimension in the
//! same transaction when the source is edited; no `ACAD_DIMASSOC` is written and
//! DXF/DWG export drops the record. Typed/explicit point forms remain
//! non-associative (ADR 0017 decision D.1). R59: `DIMASSOC = 2` (default) is
//! what lets an entity-picked creation record that association; `0`/`1` create
//! the same dimension non-associatively (with a named note, and `0`'s explode
//! behaviour is not implemented), while an explicit `DIMREASSOCIATE` still
//! attaches a record at every value.
//!
//! The linear/aligned commands capture three free points; the radial pair and
//! DIMCENTER start with an **entity pick** (the TRIM/EXTEND capture shape, via
//! `DrawToolKind::picked_step_count`), because Autodesk documents "Select arc or
//! circle" as their only entry point — a fillet (which commits an `Arc`) counts.
//!
//! Every refusal is explicit and changes nothing (no transaction is opened, no
//! history is recorded). DIMCEN = 0 for DIMCENTER is the one "nothing to do" case:
//! it produces no entity and reports it with a diagnostic rather than a silent
//! empty success.

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(radius: f64, normal: Point3) -> CircleFrame {
        CircleFrame {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            radius,
            normal,
        }
    }

    fn up() -> Point3 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    }

    /// The degenerate-radius refusal cannot be reached through a validated
    /// database (its `validate` refuses a non-positive/non-finite radius), so it is
    /// pinned on the pure frame check the command path uses — the same predicate,
    /// by name.
    #[test]
    fn degenerate_radius_and_off_plane_normal_are_refused_by_name() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let error = check_circle_frame(&frame(bad, up()), "DIMRADIUS").unwrap_err();
            assert!(
                format!("{error:?}").contains("positive finite radius"),
                "radius {bad} must be refused by name: {error:?}"
            );
        }
        let error = check_circle_frame(
            &frame(
                5.0,
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            "DIMCENTER",
        )
        .unwrap_err();
        assert!(format!("{error:?}").contains("XY plane"), "{error:?}");
        // A +Z or -Z normal is accepted: the entity is planar-parallel to XY.
        assert!(check_circle_frame(&frame(5.0, up()), "DIMCENTER").is_ok());
        assert!(check_circle_frame(
            &frame(
                5.0,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0
                }
            ),
            "DIMCENTER"
        )
        .is_ok());
    }

    #[test]
    fn radial_definition_places_the_point_on_the_circle_in_the_picked_direction() {
        let definition = radial_definition(
            RadialKind::Diameter,
            &frame(4.0, up()),
            Point3 {
                x: 0.0,
                y: 9.0,
                z: 0.0,
            },
            "DIMDIAMETER",
        )
        .unwrap();
        match definition.points {
            DimensionPoints::Radial {
                center,
                point_on_arc,
                leader_length,
            } => {
                assert_eq!(
                    center,
                    Point3 {
                        x: 0.0,
                        y: -4.0,
                        z: 0.0
                    }
                );
                assert_eq!(
                    point_on_arc,
                    Point3 {
                        x: 0.0,
                        y: 4.0,
                        z: 0.0
                    }
                );
                assert_eq!(leader_length, 0.0);
            }
            other => panic!("expected Radial points, got {other:?}"),
        }
        // A location at the centre has no direction.
        let error = radial_definition(
            RadialKind::Radius,
            &frame(4.0, up()),
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            "DIMRADIUS",
        )
        .unwrap_err();
        assert!(
            format!("{error:?}").contains("differ from the arc/circle centre"),
            "{error:?}"
        );
    }
}

/// Append the named note when a creation path would have recorded its bounded
/// CIRCLE/ARC source association but `DIMASSOC` is not `2`.
///
/// `DIMASSOC = 0`/`1` both create the dimension as a single non-associative
/// entity; `0`'s official "explode into separate entities" behaviour is not
/// implemented, so the note says so by name instead of silently pretending.
pub(crate) fn note_dim_assoc_creation_skipped(
    session: &SessionState,
    outcome: &mut CommandOutcome,
) {
    let object = outcome.objects.first().copied();
    match session.dim_assoc() {
        2 => {}
        0 => outcome.diagnostics.push(Diagnostic {
            object,
            code: "dimassoc.unsupported".into(),
            message: "DIMASSOC is 0: the dimension was created as a single non-associative \
                      entity; exploding a dimension into separate entities is not implemented \
                      in this build, so nothing was decomposed"
                .into(),
        }),
        1 => outcome.diagnostics.push(Diagnostic {
            object,
            code: "dimassoc.non_associative".into(),
            message: "DIMASSOC is 1: this build models only the entity-level source \
                      association offered at DIMASSOC=2; the dimension was created \
                      non-associative (point-level association is not modelled)"
                .into(),
        }),
        _ => {}
    }
}

mod arc_jog;
mod dim_radius;
mod linear_kind;
pub(crate) use dim_radius::center_mark_geometry;
pub(crate) use linear_kind::{
    check_circle_frame, midpoint, radial_definition, resolve_arc_or_circle, CircleFrame,
    LinearKind, RadialKind, MIN_DIMENSION_EXTENT,
};
