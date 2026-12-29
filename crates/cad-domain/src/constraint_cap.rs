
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
