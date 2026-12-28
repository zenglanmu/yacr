//! Straight-slot recognition for `CENTERMARK SLOT CENTER|ENDS`.
//!
//! The `SLOT` command stores one straight obround as four real entities: two
//! parallel LINEs and two equal-radius semicircular ARCs (one at each centreline
//! endpoint, in the XY plane). `CENTERMARK SLOT` consumes exactly that set in
//! any selection order, validates the four entities as one straight slot and
//! then emits the same static crossing LINEs the historical per-ARC path
//! writes. Every mismatch is the stable `centermark.slot_selection` refusal
//! before a transaction opens; the historical non-SLOT path is untouched.

use super::*;

pub(crate) const SLOT_TOLERANCE: f64 = 1e-9;

/// The validated straight slot: the two end-arc centres (sorted by position so
/// the output order is deterministic), the slot centre and the shared radius.
pub(crate) struct SlotShape {
    pub(crate) centers: [Point3; 2],
    pub(crate) center: Point3,
    pub(crate) radius: f64,
    pub(crate) radii: [f64; 2],
    pub(crate) arc_ids: [u128; 2],
}

fn slot_refusal(detail: impl std::fmt::Display) -> CadError {
    invalid(
        "centermark",
        "slot_selection",
        format!(
            "{detail}; CENTERMARK SLOT needs exactly two parallel LINEs and two \
             equal-radius semicircular ARCs forming one straight slot"
        ),
    )
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= SLOT_TOLERANCE
        && (a.y - b.y).abs() <= SLOT_TOLERANCE
        && (a.z - b.z).abs() <= SLOT_TOLERANCE
}

/// Recognize one straight slot from the selected `(entity id, geometry)` rows.
pub(crate) fn slot_shape(items: &[(u128, SemanticGeometry)]) -> CadResult<SlotShape> {
    if items.len() != 4 {
        return Err(slot_refusal(format!(
            "the slot selection has {} entities",
            items.len()
        )));
    }
    let mut lines: Vec<(u128, Point3, Point3)> = Vec::new();
    let mut arcs: Vec<(u128, Point3, f64)> = Vec::new();
    for (id, geometry) in items {
        match geometry {
            SemanticGeometry::Line { start, end } => lines.push((*id, *start, *end)),
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if !finite(*center) || !finite(*normal) {
                    return Err(slot_refusal(format!(
                        "ARC {id} has a non-finite centre or normal"
                    )));
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(slot_refusal(format!(
                        "ARC {id} has the non-positive radius {radius}"
                    )));
                }
                let normal_length = normal.x.hypot(normal.y).hypot(normal.z);
                if !normal_length.is_finite() || normal_length <= SLOT_TOLERANCE {
                    return Err(slot_refusal(format!("ARC {id} has a degenerate normal")));
                }
                if (1.0 - (normal.z / normal_length).abs()).abs() > SLOT_TOLERANCE {
                    return Err(slot_refusal(format!(
                        "ARC {id} is not in the XY plane (its normal is not ±Z)"
                    )));
                }
                if !start.is_finite() || !sweep.is_finite() {
                    return Err(slot_refusal(format!("ARC {id} has a non-finite angle")));
                }
                if (sweep.abs() - std::f64::consts::PI).abs() > SLOT_TOLERANCE {
                    return Err(slot_refusal(format!(
                        "ARC {id} is not a semicircle (|sweep| must be π, got {sweep})"
                    )));
                }
                arcs.push((*id, *center, *radius));
            }
            other => {
                return Err(slot_refusal(format!(
                    "entity {id} is {}; the slot selection must be two LINEs and two ARCs",
                    class_name(other)
                )))
            }
        }
    }
    if lines.len() != 2 || arcs.len() != 2 {
        return Err(slot_refusal(format!(
            "the slot selection has {} LINEs and {} ARCs; it needs exactly two of each",
            lines.len(),
            arcs.len()
        )));
    }
    arcs.sort_by(|a, b| {
        a.1.x
            .total_cmp(&b.1.x)
            .then_with(|| a.1.y.total_cmp(&b.1.y))
            .then_with(|| a.1.z.total_cmp(&b.1.z))
    });
    let (id1, c1, r1) = arcs[0];
    let (id2, c2, r2) = arcs[1];
    if (r1 - r2).abs() > SLOT_TOLERANCE {
        return Err(slot_refusal(format!(
            "the two ARC radii differ ({r1} and {r2})"
        )));
    }
    if (c1.z - c2.z).abs() > SLOT_TOLERANCE {
        return Err(slot_refusal(
            "the two ARC centres are not in the same XY plane",
        ));
    }
    let dx = c2.x - c1.x;
    let dy = c2.y - c1.y;
    let center_distance = dx.hypot(dy);
    if !center_distance.is_finite() || center_distance <= SLOT_TOLERANCE {
        return Err(slot_refusal("the two ARC centres coincide"));
    }
    let (ux, uy) = (dx / center_distance, dy / center_distance);
    let (nx, ny) = (-uy, ux);
    let radius = r1;
    let corner = |center: Point3, sign: f64| Point3 {
        x: center.x + sign * nx * radius,
        y: center.y + sign * ny * radius,
        z: center.z,
    };
    let plus = [corner(c1, 1.0), corner(c2, 1.0)];
    let minus = [corner(c1, -1.0), corner(c2, -1.0)];
    let mut sides: Vec<i8> = Vec::with_capacity(2);
    for (id, start, end) in &lines {
        if !finite(*start) || !finite(*end) {
            return Err(slot_refusal(format!(
                "LINE {id} has a non-finite endpoint"
            )));
        }
        let (lx, ly, lz) = (end.x - start.x, end.y - start.y, end.z - start.z);
        let length = lx.hypot(ly).hypot(lz);
        if !length.is_finite() || length <= SLOT_TOLERANCE {
            return Err(slot_refusal(format!("LINE {id} has zero length")));
        }
        let (lux, luy, luz) = (lx / length, ly / length, lz / length);
        if luz.abs() > SLOT_TOLERANCE || (lux * uy - luy * ux).abs() > SLOT_TOLERANCE {
            return Err(slot_refusal(format!(
                "LINE {id} is not parallel to the two ARC centres"
            )));
        }
        if (length - center_distance).abs() > SLOT_TOLERANCE {
            return Err(slot_refusal(format!(
                "LINE {id} length {length} does not match the slot centre distance \
                 {center_distance}"
            )));
        }
        let plus_match = (close(*start, plus[0]) && close(*end, plus[1]))
            || (close(*start, plus[1]) && close(*end, plus[0]));
        let minus_match = (close(*start, minus[0]) && close(*end, minus[1]))
            || (close(*start, minus[1]) && close(*end, minus[0]));
        let side = match (plus_match, minus_match) {
            (true, false) => 1,
            (false, true) => -1,
            _ => {
                return Err(slot_refusal(format!(
                    "LINE {id} does not connect the two ARC ends at one offset of the slot"
                )))
            }
        };
        sides.push(side);
    }
    if sides[0] == sides[1] {
        return Err(slot_refusal(
            "the two LINEs are not the two opposite sides of one slot",
        ));
    }
    Ok(SlotShape {
        centers: [c1, c2],
        center: Point3 {
            x: (c1.x + c2.x) * 0.5,
            y: (c1.y + c2.y) * 0.5,
            z: c1.z,
        },
        radius,
        radii: [r1, r2],
        arc_ids: [id1, id2],
    })
}

/// The criss-cross LINE pair at one slot centre (the historical single-ARC
/// mark geometry), with the arm resolved from the shared slot radius.
fn crossing(center: Point3, arm: f64) -> [SemanticGeometry; 2] {
    [
        SemanticGeometry::Line {
            start: Point3 {
                x: center.x - arm,
                y: center.y,
                z: center.z,
            },
            end: Point3 {
                x: center.x + arm,
                y: center.y,
                z: center.z,
            },
        },
        SemanticGeometry::Line {
            start: Point3 {
                x: center.x,
                y: center.y - arm,
                z: center.z,
            },
            end: Point3 {
                x: center.x,
                y: center.y + arm,
                z: center.z,
            },
        },
    ]
}

/// Build the slot-mode geometry: `ENDS` writes one crossing at each end-arc
/// centre (four LINEs, in sorted arc order), `CENTER` writes one crossing at the
/// slot midpoint (two LINEs).
pub(crate) fn slot_mark_geometries(
    shape: &SlotShape,
    mode: crate::SlotCenterMode,
    arm: Option<crate::CenterArm>,
) -> CadResult<Vec<SemanticGeometry>> {
    let (centers, ids, radii): (Vec<Point3>, Vec<u128>, Vec<f64>) = match mode {
        crate::SlotCenterMode::Ends => (
            vec![shape.centers[0], shape.centers[1]],
            vec![shape.arc_ids[0], shape.arc_ids[1]],
            vec![shape.radii[0], shape.radii[1]],
        ),
        crate::SlotCenterMode::Center => (
            vec![shape.center],
            vec![shape.arc_ids[0]],
            vec![shape.radius],
        ),
    };
    let mut geometries = Vec::with_capacity(centers.len() * 2);
    for ((center, entity_id), source_radius) in centers.into_iter().zip(ids).zip(radii) {
        let arm = match arm {
            None => source_radius * 0.10,
            Some(crate::CenterArm::Absolute(value)) => value,
            Some(crate::CenterArm::Factor(factor)) => source_radius * factor,
        };
        if !arm.is_finite() || arm <= 0.0 {
            return Err(invalid(
                "centermark",
                "invalid_arm",
                format!(
                    "entity {entity_id} would get the degenerate centre-mark arm {arm}; \
                     CENTERMARK needs a positive finite arm"
                ),
            ));
        }
        geometries.extend(crossing(center, arm));
    }
    Ok(geometries)
}
