//! Persisted 2D sketch constraints (`tables/constraints.json`, minor 33; axis/coordinate
//! dimension rows take minor 34).
//!
//! One row is a relation over whole entity ids, not solver variables: the
//! solver rebuilds its point vector from the current geometry on load. This keeps
//! the table resolution-independent and makes it survive undo/redo of geometry.
//!
//! First slice: the geometric relations over LINE entities plus driving length,
//! two-line angle and CIRCLE/ARC radius/diameter. A row is strict (no unknown
//! keys, bounded table) and an absent table is an empty relation set.
//!
//! `concentric` (two CIRCLE/ARC centers share a location) and `distance` (an
//! aligned driving distance between two points) are additive `kind` values in
//! the same row shape, so they keep the existing `.ymodel` minor instead of
//! introducing a new field or table.
//!
//! `tangent` (one LINE and one CIRCLE/ARC, or one LINE and one ELLIPSE) is an
//! additive `kind` value in the same row shape, but an older reader refuses
//! the unknown token instead of dropping the relation, so a document carrying
//! one is stamped `.ymodel` minor 86. Its optional `value` is the stored side
//! (`+1.0` or `-1.0`; a `None` value is a legacy row whose side the solver
//! derives from the current geometry on every solve). Because a pre-90 reader
//! refuses a `value` on a non-dimensional row, a document carrying a valued
//! `tangent` row is stamped `.ymodel` minor 90. A `tangent` row whose curve is
//! an ELLIPSE takes `.ymodel` minor 94: pre-94 readers map `tangent` only as a
//! LINE with a CIRCLE/ARC and refuse the ELLIPSE target when they rebuild the
//! solve model. The ELLIPSE is a constant supporting curve; the tangency point
//! along the line is not stored.
//!
//! `midpoint` (one POINT and one LINE or ARC, `[point, curve]`) and `symmetric` (two
//! POINTs mirrored about one LINE, `[point1, point2, line]`, two LINEs
//! mirrored about an axis LINE, `[line1, line2, axis]`, or two CIRCLE/ARC
//! entities mirrored about an axis LINE, `[radial1, radial2, axis]`, with the
//! two radii driven equal) are additive `kind` values in the same row shape;
//! because an older reader refuses the unknown token, a document carrying
//! either is stamped `.ymodel` minor 87. A `symmetric` row over three LINEs
//! takes `.ymodel` minor 92 (pre-92 readers only map the
//! two-POINTs-and-one-LINE form), and a `symmetric` row naming a CIRCLE/ARC
//! takes `.ymodel` minor 93 (pre-93 readers have no center/radius symmetry
//! primitive). Neither row stores a value: the solver derives every anchor
//! from the current geometry. A `midpoint` row whose curve is an ARC takes
//! `.ymodel` minor 95: a pre-95 reader solves midpoint only for a LINE and
//! refuses the ARC target when it rebuilds the solve model. The POINT lands on
//! the arc's mid-sweep point (`start + sweep / 2`); the arc sweep is not
//! constrained and a CIRCLE has no midpoint.
//!
//! `fix` (one LINE, POINT, CIRCLE or ARC) is an additive `kind` value whose
//! target geometry lives in the additive `fixed` array (`[x1, y1, x2, y2]` for
//! a LINE, `[x, y]` for a POINT, `[cx, cy, r]` for a CIRCLE/ARC). Because an
//! older reader refuses both the unknown token and the unknown row key, a
//! document carrying a `fix` row is stamped `.ymodel` minor 88. `fixed` is
//! written on every `fix` row and omitted on every other kind, so an absent
//! key decodes to an empty array and existing rows keep their exact JSON.
//!
//! `pierce` (one POINT and one LINE/CIRCLE/ARC/ELLIPSE, `[point, curve]`) is an
//! additive `kind` value in the same row shape: the point lies on the line, on
//! the supporting circle, on the **arc segment** (the sweep is clamped to the
//! nearer endpoint outside the sweep) or on the **XY ellipse arc segment**
//! (the same sweep clamp, minor 97). Because an older reader refuses the
//! unknown token, a document carrying a `pierce` row is stamped `.ymodel`
//! minor 89; a `pierce` row naming an ELLIPSE takes minor 97 (a pre-97 reader
//! solved the supporting ellipse without clamping the sweep, so a point
//! outside the ellipse sweep could be stored on the full support ellipse),
//! and a `pierce` row naming an ARC takes minor 96 (a pre-96 reader solved the
//! supporting circle without clamping the sweep). The row stores no value:
//! the solver derives the curve geometry on every solve. A partial ellipse
//! (`sweep < 2π`) now clamps its sweep; a full ellipse (`|sweep| = 2π`) keeps
//! the previous supporting-ellipse result.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Most relation rows one document may carry.
pub const CONSTRAINT_CAP: usize = 256;

/// The stable relation vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Equal,
    Length,
    /// The driving angle between two LINEs, in degrees in `(0, 180)`.
    Angular,
    /// A driving circle/arc radius.
    Radius,
    /// A driving circle/arc diameter.
    Diameter,
    /// The horizontal span of one LINE (`|dx|` of its endpoints).
    HorizontalDistance,
    /// The vertical span of one LINE (`|dy|` of its endpoints).
    VerticalDistance,
    /// The X coordinate of one LINE's start point.
    CoordinateX,
    /// The Y coordinate of one LINE's start point.
    CoordinateY,
    /// The X coordinate of one LINE's end point.
    CoordinateXEnd,
    /// The Y coordinate of one LINE's end point.
    CoordinateYEnd,
    /// The X coordinate of one POINT entity.
    CoordinateXPoint,
    /// The Y coordinate of one POINT entity.
    CoordinateYPoint,
    /// Two CIRCLE/ARC centers coincide.
    Concentric,
    /// The aligned distance between two points: the nearest endpoints of two
    /// LINEs, or two POINT entities. The value is the driving length.
    Distance,
    /// A LINE is tangent to a CIRCLE/ARC or an ELLIPSE. The row names the line
    /// and the curve (line-first in the application writer); `value` stores the
    /// side (`+1.0` or `-1.0`), or is `None` for a legacy row whose side the
    /// solver derives from the current geometry. Generator/validator do not
    /// inspect entity geometry, so the `.ymodel` tier (86/90 vs 94) is decided
    /// by the snapshot predicate.
    Tangent,
    /// A POINT entity lies at the midpoint of one LINE or at the mid-sweep
    /// point of one ARC. The row names `[point, curve]`; no value is stored.
    /// Generator/validator do not inspect entity geometry, so the `.ymodel`
    /// tier (87 for a LINE, 95 for an ARC) is decided by the snapshot predicate.
    Midpoint,
    /// Two POINT entities are mirror images about one LINE (the symmetry
    /// axis), two LINE entities are mirror images about one axis LINE, or two
    /// CIRCLE/ARC entities have mirror-image centers about one axis LINE and
    /// equal radii. The row names `[point1, point2, line]`, `[line1, line2,
    /// axis]` or `[radial1, radial2, axis]`; no value is stored.
    /// Generator/validator do not inspect entity geometry, so the `.ymodel`
    /// tier (87 vs 92 vs 93) is decided by the snapshot predicate.
    Symmetric,
    /// One LINE/POINT/CIRCLE/ARC is locked at the geometry in its `fixed`
    /// array.
    Fix,
    /// One POINT entity lies on one LINE/CIRCLE/ARC/ELLIPSE (`[point, curve]`).
    /// A LINE uses the infinite line through its endpoints; a CIRCLE uses its
    /// supporting circle; an ARC uses its arc segment (the sweep is clamped:
    /// outside the signed sweep the POINT lands on the nearer arc endpoint;
    /// minor 96, while a pre-96 reader solved the supporting circle); an
    /// ELLIPSE uses its XY ellipse arc segment (the stored start/sweep are
    /// clamped: outside the signed sweep the POINT lands on the nearer ellipse
    /// arc endpoint; minor 97, while a pre-97 reader solved the supporting
    /// ellipse; a tilted ellipse is refused by the application). No value is
    /// stored. Generator/validator do not inspect entity geometry, so the
    /// `.ymodel` tier (89 for LINE/CIRCLE, 96 for ARC, 97 for ELLIPSE) is
    /// decided by the snapshot predicate.
    Pierce,
}

impl ConstraintKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::Coincident => "coincident",
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
            Self::Parallel => "parallel",
            Self::Perpendicular => "perpendicular",
            Self::Equal => "equal",
            Self::Length => "length",
            Self::Angular => "angular",
            Self::Radius => "radius",
            Self::Diameter => "diameter",
            Self::HorizontalDistance => "horizontal_distance",
            Self::VerticalDistance => "vertical_distance",
            Self::CoordinateX => "coordinate_x",
            Self::CoordinateY => "coordinate_y",
            Self::CoordinateXEnd => "coordinate_x_end",
            Self::CoordinateYEnd => "coordinate_y_end",
            Self::CoordinateXPoint => "coordinate_x_point",
            Self::CoordinateYPoint => "coordinate_y_point",
            Self::Concentric => "concentric",
            Self::Distance => "distance",
            Self::Tangent => "tangent",
            Self::Midpoint => "midpoint",
            Self::Symmetric => "symmetric",
            Self::Fix => "fix",
            Self::Pierce => "pierce",
        }
    }

    fn arity(self) -> usize {
        match self {
            Self::Coincident
            | Self::Parallel
            | Self::Perpendicular
            | Self::Equal
            | Self::Angular
            | Self::Concentric
            | Self::Distance
            | Self::Tangent
            | Self::Midpoint
            | Self::Pierce => 2,
            Self::Symmetric => 3,
            Self::Horizontal
            | Self::Vertical
            | Self::Length
            | Self::Radius
            | Self::Diameter
            | Self::HorizontalDistance
            | Self::VerticalDistance
            | Self::CoordinateX
            | Self::CoordinateY
            | Self::CoordinateXEnd
            | Self::CoordinateYEnd
            | Self::CoordinateXPoint
            | Self::CoordinateYPoint
            | Self::Fix => 1,
        }
    }
}

/// One persisted relation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstraintRow {
    pub kind: ConstraintKind,
    pub entities: Vec<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// The locked target geometry of a `fix` row; empty for every other kind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixed: Vec<f64>,
}

/// The whole table, in creation order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConstraintTable {
    rows: Vec<ConstraintRow>,
}

impl ConstraintTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<ConstraintRow>) -> Result<Self, String> {
        let table = Self { rows };
        table.validate()?;
        Ok(table)
    }

    pub fn rows(&self) -> &[ConstraintRow] {
        &self.rows
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Validate every row and the table budget.
    pub fn validate(&self) -> Result<(), String> {
        if self.rows.len() > CONSTRAINT_CAP {
            return Err(format!(
                "constraint.cap: {} rows exceed the {CONSTRAINT_CAP} budget",
                self.rows.len()
            ));
        }
        for (index, row) in self.rows.iter().enumerate() {
            if row.entities.len() != row.kind.arity() {
                return Err(format!(
                    "constraint.arity: row {index} ({}) needs {} entity id(s), got {}",
                    row.kind.token(),
                    row.kind.arity(),
                    row.entities.len()
                ));
            }
            if row.entities.contains(&0) {
                return Err(format!("constraint.entity: row {index} names entity id 0"));
            }
            for (position, first) in row.entities.iter().enumerate() {
                for second in &row.entities[position + 1..] {
                    if first == second {
                        return Err(format!(
                            "constraint.duplicate_entity: row {index} names the same entity twice"
                        ));
                    }
                }
            }
            match row.kind {
                ConstraintKind::Fix => {
                    if !matches!(row.fixed.len(), 2..=4)
                        || row.fixed.iter().any(|value| !value.is_finite())
                    {
                        return Err(format!(
                            "constraint.fixed: FIX row {index} needs 2 (POINT), 3 (CIRCLE/ARC) \
                             or 4 (LINE) finite values, got {}",
                            row.fixed.len()
                        ));
                    }
                }
                _ => {
                    if !row.fixed.is_empty() {
                        return Err(format!(
                            "constraint.fixed: row {index} ({}) is not a FIX row and may not \
                             carry fixed values",
                            row.kind.token()
                        ));
                    }
                }
            }
            match (row.kind, row.value) {
                (ConstraintKind::Length, Some(value)) if value.is_finite() && value > 0.0 => {}
                (ConstraintKind::Length, _) => {
                    return Err(format!(
                        "constraint.value: LENGTH row {index} needs a finite positive value"
                    ))
                }
                (ConstraintKind::Angular, Some(value))
                    if value.is_finite() && value > 0.0 && value < 180.0 => {}
                (ConstraintKind::Angular, _) => {
                    return Err(format!(
                        "constraint.value: ANGULAR row {index} needs a finite value in (0, 180) degrees"
                    ))
                }
                (ConstraintKind::Radius, Some(value)) if value.is_finite() && value > 0.0 => {}
                (ConstraintKind::Radius, _) => {
                    return Err(format!(
                        "constraint.value: RADIUS row {index} needs a finite positive value"
                    ))
                }
                (ConstraintKind::Diameter, Some(value)) if value.is_finite() && value > 0.0 => {}
                (ConstraintKind::Diameter, _) => {
                    return Err(format!(
                        "constraint.value: DIAMETER row {index} needs a finite positive value"
                    ))
                }
                (ConstraintKind::Distance, Some(value)) if value.is_finite() && value > 0.0 => {}
                (ConstraintKind::Distance, _) => {
                    return Err(format!(
                        "constraint.value: DISTANCE row {index} needs a finite positive value"
                    ))
                }
                (ConstraintKind::HorizontalDistance, Some(value))
                | (ConstraintKind::VerticalDistance, Some(value))
                    if value.is_finite() && value > 0.0 => {}
                (ConstraintKind::HorizontalDistance, _)
                | (ConstraintKind::VerticalDistance, _) => {
                    return Err(format!(
                        "constraint.value: HORIZONTAL/VERTICAL DISTANCE row {index} needs a finite positive value"
                    ))
                }
                (ConstraintKind::CoordinateX, Some(value))
                | (ConstraintKind::CoordinateY, Some(value))
                | (ConstraintKind::CoordinateXEnd, Some(value))
                | (ConstraintKind::CoordinateYEnd, Some(value))
                | (ConstraintKind::CoordinateXPoint, Some(value))
                | (ConstraintKind::CoordinateYPoint, Some(value))
                    if value.is_finite() => {}
                (ConstraintKind::CoordinateX, _)
                | (ConstraintKind::CoordinateY, _)
                | (ConstraintKind::CoordinateXEnd, _)
                | (ConstraintKind::CoordinateYEnd, _)
                | (ConstraintKind::CoordinateXPoint, _)
                | (ConstraintKind::CoordinateYPoint, _) => {
                    return Err(format!(
                        "constraint.value: COORDINATE row {index} needs a finite value"
                    ))
                }
                // TANGENT reuses `value` for the side: `+1.0` or `-1.0` when
                // stored, absent for a legacy row (the solver derives the
                // current side). Every other non-dimensional kind still
                // rejects any value below.
                (ConstraintKind::Tangent, Some(value))
                    if value.is_finite() && (value == 1.0 || value == -1.0) => {}
                (ConstraintKind::Tangent, Some(value)) => {
                    return Err(format!(
                        "constraint.value: TANGENT row {index} stores the side as +1 or -1, got {value}"
                    ))
                }
                (_, Some(_)) => {
                    return Err(format!(
                        "constraint.value: row {index} ({}) is not dimensional",
                        row.kind.token()
                    ))
                }
                (_, None) => {}
            }
        }
        Ok(())
    }

    /// The JSON rows the snapshot writes.
    pub fn to_json(&self) -> Vec<Value> {
        self.rows
            .iter()
            .filter_map(|row| serde_json::to_value(row).ok())
            .collect()
    }

    /// Decode the snapshot rows; strict, never a partial table.
    pub fn from_json(rows: &[Value]) -> Result<Self, String> {
        if rows.len() > CONSTRAINT_CAP {
            return Err(format!(
                "constraint.cap: {} rows exceed the {CONSTRAINT_CAP} budget",
                rows.len()
            ));
        }
        let mut decoded = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let parsed: ConstraintRow = serde_json::from_value(row.clone())
                .map_err(|error| format!("constraint.row: row {index}: {error}"))?;
            decoded.push(parsed);
        }
        Self::from_rows(decoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concentric_and_distance_rows_round_trip_through_json() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Concentric,
                entities: vec![11, 12],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Distance,
                entities: vec![21, 22],
                value: Some(7.5),
                fixed: vec![],
            },
        ])
        .expect("the new kinds validate");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "concentric");
        assert_eq!(json[1]["kind"], "distance");
        assert_eq!(json[1]["value"], 7.5);

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Concentric);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Distance);
    }

    #[test]
    fn concentric_rejects_a_value_and_distance_requires_a_positive_one() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Concentric,
            entities: vec![1, 2],
            value: Some(1.0),
            fixed: vec![],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        for value in [None, Some(0.0), Some(-3.0), Some(f64::NAN)] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Distance,
                entities: vec![1, 2],
                value,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.value:")),
                "{value:?}: {table:?}"
            );
        }
    }

    #[test]
    fn the_new_kinds_keep_two_entity_arity() {
        for kind in [ConstraintKind::Concentric, ConstraintKind::Distance] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities: vec![1],
                value: (kind == ConstraintKind::Distance).then_some(1.0),
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{kind:?}: {table:?}"
            );
        }
    }

    #[test]
    fn tangent_row_round_trips_through_json_without_a_value() {
        let table = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Tangent,
            entities: vec![31, 32],
            value: None,
            fixed: vec![],
        }])
        .expect("a tangent row needs no driving value");
        assert_eq!(table.rows()[0].kind.token(), "tangent");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "tangent");
        assert_eq!(json[0]["entities"], serde_json::json!([31, 32]));
        assert!(
            json[0].get("value").is_none(),
            "a legacy row stores no side: {json:?}"
        );

        let decoded = ConstraintTable::from_json(&json).expect("the tangent row decodes");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Tangent);
    }

    #[test]
    fn tangent_stores_either_side_and_round_trips_through_json() {
        for side in [1.0, -1.0] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Tangent,
                entities: vec![31, 32],
                value: Some(side),
                fixed: vec![],
            }])
            .expect("a tangent row stores +1 or -1 as its side");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "tangent");
            assert_eq!(json[0]["value"], serde_json::json!(side));
            let decoded = ConstraintTable::from_json(&json).expect("the side row decodes");
            assert_eq!(decoded, table);
            assert_eq!(decoded.rows()[0].value, Some(side));
        }
    }

    #[test]
    fn tangent_rejects_a_side_other_than_plus_or_minus_one() {
        for value in [0.0, 2.0, -2.0, 0.5, f64::NAN, f64::INFINITY] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Tangent,
                entities: vec![1, 2],
                value: Some(value),
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.value:")),
                "{value:?}: {table:?}"
            );
        }
    }

    #[test]
    fn tangent_needs_two_entities() {
        let short = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Tangent,
            entities: vec![1],
            value: None,
            fixed: vec![],
        }]);
        assert!(
            matches!(&short, Err(error) if error.starts_with("constraint.arity:")),
            "{short:?}"
        );
    }

    #[test]
    fn midpoint_and_symmetric_rows_round_trip_through_json_without_a_value() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Midpoint,
                entities: vec![41, 42],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Symmetric,
                entities: vec![51, 52, 53],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("midpoint and symmetric rows need no driving value");
        assert_eq!(table.rows()[0].kind.token(), "midpoint");
        assert_eq!(table.rows()[1].kind.token(), "symmetric");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "midpoint");
        assert_eq!(json[0]["entities"], serde_json::json!([41, 42]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert_eq!(json[1]["kind"], "symmetric");
        assert_eq!(json[1]["entities"], serde_json::json!([51, 52, 53]));
        assert!(json[1].get("value").is_none(), "{json:?}");

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Midpoint);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Symmetric);
    }

    #[test]
    fn midpoint_needs_two_entities_and_symmetric_needs_three_distinct_ones() {
        for (kind, entities) in [
            (ConstraintKind::Midpoint, vec![1]),
            (ConstraintKind::Midpoint, vec![1, 2, 3]),
            (ConstraintKind::Symmetric, vec![1, 2]),
            (ConstraintKind::Symmetric, vec![1, 2, 3, 4]),
        ] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{kind:?}: {table:?}"
            );
        }

        // A symmetric row may not name the same entity twice anywhere in its
        // three slots (two points and the axis are three distinct rows).
        for entities in [vec![1, 1, 2], vec![1, 2, 1], vec![2, 1, 1]] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Symmetric,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.duplicate_entity:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn midpoint_and_symmetric_reject_a_value() {
        for (kind, entities) in [
            (ConstraintKind::Midpoint, vec![1, 2]),
            (ConstraintKind::Symmetric, vec![1, 2, 3]),
        ] {
            let valued = ConstraintTable::from_rows(vec![ConstraintRow {
                kind,
                entities,
                value: Some(1.0),
                fixed: vec![],
            }]);
            assert!(
                matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
                "{kind:?}: {valued:?}"
            );
        }
    }

    #[test]
    fn fix_row_round_trips_through_json_with_its_fixed_targets() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Fix,
                entities: vec![7],
                value: None,
                fixed: vec![1.0, 2.0, 3.0, 4.0],
            },
            ConstraintRow {
                kind: ConstraintKind::Horizontal,
                entities: vec![8],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("the fix row validates");
        assert_eq!(table.rows()[0].kind.token(), "fix");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "fix");
        assert_eq!(json[0]["entities"], serde_json::json!([7]));
        assert_eq!(json[0]["fixed"], serde_json::json!([1.0, 2.0, 3.0, 4.0]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert!(
            json[1].get("fixed").is_none(),
            "a non-fix row omits the fixed array: {json:?}"
        );

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Fix);
        assert_eq!(decoded.rows()[0].fixed, vec![1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn a_fix_row_without_fixed_values_is_refused_by_validation() {
        let missing = serde_json::json!({ "kind": "fix", "entities": [7] });
        let error = ConstraintTable::from_json(&[missing]).expect_err("no fixed target");
        assert!(error.starts_with("constraint.fixed:"), "{error}");
    }

    #[test]
    fn fix_rejects_a_value_and_non_fix_kinds_reject_fixed_values() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![1],
            value: Some(1.0),
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        let stray = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Horizontal,
            entities: vec![1],
            value: None,
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
            "{stray:?}"
        );
    }

    #[test]
    fn fix_rejects_bad_fixed_lengths_and_non_finite_values() {
        for fixed in [
            vec![],
            vec![1.0],
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![f64::NAN, 2.0],
            vec![1.0, f64::INFINITY, 3.0],
        ] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Fix,
                entities: vec![1],
                value: None,
                fixed,
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.fixed:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn fix_keeps_one_entity_and_rejects_zero_or_duplicate_ids() {
        // The arity check runs before the duplicate check, so a repeated id is
        // refused as a wrong entity count for this one-entity relation.
        for entities in [vec![], vec![1, 2], vec![1, 1]] {
            let table = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Fix,
                entities,
                value: None,
                fixed: vec![1.0, 2.0],
            }]);
            assert!(
                matches!(&table, Err(error) if error.starts_with("constraint.arity:")),
                "{table:?}"
            );
        }
    }

    #[test]
    fn pierce_row_round_trips_through_json_without_a_value_or_fixed_array() {
        let table = ConstraintTable::from_rows(vec![
            ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities: vec![61, 62],
                value: None,
                fixed: vec![],
            },
            ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities: vec![71, 72],
                value: None,
                fixed: vec![],
            },
        ])
        .expect("a pierce row needs no driving value");
        assert_eq!(table.rows()[0].kind.token(), "pierce");

        let json = table.to_json();
        assert_eq!(json[0]["kind"], "pierce");
        assert_eq!(json[0]["entities"], serde_json::json!([61, 62]));
        assert!(json[0].get("value").is_none(), "{json:?}");
        assert!(
            json[0].get("fixed").is_none(),
            "a pierce row carries no fixed target array: {json:?}"
        );
        assert_eq!(json[1]["kind"], "pierce");
        assert_eq!(json[1]["entities"], serde_json::json!([71, 72]));

        let decoded = ConstraintTable::from_json(&json).expect("the rows decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.rows()[0].kind, ConstraintKind::Pierce);
        assert_eq!(decoded.rows()[1].kind, ConstraintKind::Pierce);
    }

    #[test]
    fn pierce_rejects_a_value_and_needs_two_entities() {
        let valued = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 2],
            value: Some(1.0),
            fixed: vec![],
        }]);
        assert!(
            matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
            "{valued:?}"
        );

        for entities in [vec![], vec![1], vec![1, 2, 3]] {
            let short = ConstraintTable::from_rows(vec![ConstraintRow {
                kind: ConstraintKind::Pierce,
                entities,
                value: None,
                fixed: vec![],
            }]);
            assert!(
                matches!(&short, Err(error) if error.starts_with("constraint.arity:")),
                "{short:?}"
            );
        }
    }

    #[test]
    fn pierce_rejects_fixed_values_and_duplicate_entities() {
        let stray = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 2],
            value: None,
            fixed: vec![1.0, 2.0],
        }]);
        assert!(
            matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
            "{stray:?}"
        );

        let duplicate = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Pierce,
            entities: vec![1, 1],
            value: None,
            fixed: vec![],
        }]);
        assert!(
            matches!(&duplicate, Err(error) if error.starts_with("constraint.duplicate_entity:")),
            "{duplicate:?}"
        );
    }
}
