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
        }
    }

    fn arity(self) -> usize {
        match self {
            Self::Coincident
            | Self::Parallel
            | Self::Perpendicular
            | Self::Equal
            | Self::Angular => 2,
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
            | Self::CoordinateYPoint => 1,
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
            if row.entities.len() > 1 && row.entities[0] == row.entities[1] {
                return Err(format!(
                    "constraint.duplicate_entity: row {index} names the same entity twice"
                ));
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
