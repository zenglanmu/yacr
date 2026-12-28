//! Persisted assembly mates (`tables/mates.json`, format minor 37).
//!
//! One row names **whole component entities** (the `INSERT` block references),
//! the mate kind and, for a distance mate, its value. The solved placement is
//! ordinary `INSERT` transform data; this table only records the relationship,
//! so a later move can re-apply it. Absent table = no mates.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Most mate rows one document may carry.
pub const MATE_CAP: usize = 256;

/// The stable mate vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MateKind {
    /// Two component insertion points occupy the same location. For two
    /// `brep:face:` sub-elements it aligns two planar faces (opposed normals by
    /// default, same when flipped) or makes two linear references — two
    /// cylindrical/conical face axes, two linear mesh edges, or an axis and an
    /// edge in either order — collinear: the second supporting line's
    /// direction is aligned with the first (reversed when the row is flipped)
    /// and its anchor moves onto the first line, while sliding along the line
    /// stays free. Carries no scalar.
    Coincident,
    /// The insertion points (or, for two `brep:face:` sub-elements, the two
    /// planar face anchors along the first face normal) keep a fixed
    /// non-negative distance. Whole components keep the current direction (the
    /// first component's local X when they coincide); two planar B-rep faces
    /// align normals opposite and keep the current side of the first face
    /// normal; two cylindrical/conical face axes keep the current side of the
    /// common perpendicular (for parallel axes, the perpendicular separation
    /// direction) and are translated only, so the axis directions stay put;
    /// two linear mesh edges use the same shortest supporting-line distance as
    /// two axes (segment endpoints do not bound it) and are also translated
    /// only; a cylindrical/conical face axis and a linear mesh edge use that
    /// same shortest supporting-line distance and are translated only; a
    /// planar face and a spherical face's centre keep the signed
    /// centre-to-plane distance at the value (translated only, no rotation);
    /// a planar face and a cylindrical/conical face axis or a linear mesh edge
    /// keep the line anchor's signed distance to the plane at the value when
    /// the line is parallel to the plane (translated only, no rotation; a line
    /// not parallel to the plane is refused);
    /// two spherical face centres translate the second centre along the
    /// current centre line until the centre distance is the value (translated
    /// only, no rotation; coincident centres separate along `+X`); a
    /// cylindrical/conical face axis or a linear mesh edge and a spherical
    /// face centre keep the perpendicular point-to-supporting-line distance at
    /// the value (translated only, no rotation; a centre on the line uses a
    /// deterministic perpendicular, and a flipped row targets the other side
    /// of the line once); two lines that share a line have no unique
    /// separation direction.
    /// A flipped row (set by `MATEFLIP`) moves to the opposite side at the
    /// same separation; a zero separation has no side, and two spherical
    /// centres have no other side (the flip is refused).
    Distance,
    /// The second component's local X axis matches the first's; for two
    /// `brep:face:` sub-elements it aligns two planar face normals, and any two
    /// linear references (two mesh edges, two cylindrical/conical face axes, or
    /// an axis and a mesh edge in either order) become parallel (same
    /// direction, or reversed when the row is flipped) by rotating the second
    /// component about the second reference anchor only (no translation: the
    /// lines may stay offset and the axial slide stays free).
    Parallel,
    /// The second component's local X axis sits at a fixed angle from the first's.
    /// For a face/edge mate it is the angle between the two normals/directions.
    /// Two linear references (two cylindrical/conical face axes, two mesh
    /// edges, or an axis and a mesh edge in either order) become a pair at the
    /// requested angle (the direction at that angle from the first in the
    /// plane spanned by both, on the side the second reference is currently
    /// on) by rotating the second component about its anchor only (no
    /// translation: the lines may stay offset and need not intersect). The
    /// value lies in `[0, 180]`. A flipped row (set by `MATEFLIP`) mirrors the
    /// target to the same angle on the other side of the first reference; 0°
    /// and 180° have no other side.
    Angle,
    /// The second component's local X axis sits at 90° from the first's; for a
    /// face/edge mate it is the 90° normal/direction relation. Carries no scalar
    /// and accepts the same reference shapes as [`MateKind::Angle`]: two linear
    /// references (axes, mesh edges, or an axis and a mesh edge in either
    /// order) become perpendicular (the direction at 90° from the first that
    /// is closest to the second's current direction, or the deterministic
    /// perpendicular when they are collinear) by rotating the second component
    /// about its anchor only (no translation: the lines may stay offset and
    /// need not intersect). A flipped row takes the 90° solution on the other
    /// side, or the negated target direction (still perpendicular).
    Perpendicular,
    /// Records the relation without moving either component. Whole components
    /// only: a face/edge lock is refused by name (`assembly.mate.lock_reference`).
    Lock,
    /// Holds the second component's local X axis at the relative angle it had
    /// when the mate was created (stored in `value`, signed degrees around
    /// world Z in `(-180, 180]`). Whole components only: a face/edge
    /// lock-rotation is refused by name (`assembly.mate.lockrotation_origin_only`).
    LockRotation,
    /// Aligns the axes of two cylindrical or conical B-rep faces, or puts a
    /// spherical face's centre on the other sphere's centre or the other
    /// face's axis: the second axis is made collinear with the first (direction
    /// same, or reversed when the row is flipped) while sliding along the axis
    /// stays free, and a spherical centre is moved by a pure translation that
    /// ignores `flipped` (`MATEFLIP` refuses a row naming a sphere). Carries no
    /// scalar and needs two `brep:face:` sub-elements; component-origin, planar,
    /// edge or other non-axis/sphere references are refused by name
    /// (`assembly.mate.concentric_reference`).
    Concentric,
    /// Makes a cylindrical, conical or spherical B-rep face tangent to a
    /// planar face (either order), a conical face tangent to a spherical face
    /// (either order), one cylindrical face externally tangent to
    /// another, one spherical face externally tangent to another, or a
    /// spherical face externally tangent to a cylindrical face (either order):
    /// a conical face (half angle theta in (0, 90 degrees], apex A) is tangent
    /// to a plane along one ruling when the plane passes through A and
    /// `dot(normal, axis) = side * sin(theta)`; the current side selects one of
    /// the two mirror families and `flipped` selects the other, rotating the
    /// moved cone about its apex or the moved plane about its anchor and then
    /// translating the apex onto the plane or the plane through the apex. A
    /// sphere of radius `r_s` centred at `C` is tangent to the cone's lateral
    /// surface when `f = rho_c cos(theta) - u_c sin(theta)` (signed distance
    /// from the surface, positive outside) equals `side * r_s`; `side` follows
    /// the sign of the current `f` and `flipped` selects the outside/inside
    /// family, translating the sphere by `(side r_s - f) g` or the cone by
    /// `(f - side r_s) g` with the unit gradient
    /// `g = cos(theta) e - sin(theta) d`, and the tangency point
    /// `T = C - side r_s g` must lie on the positive nappe (final
    /// `dot(T - A, d) >= 0`). The
    /// cylinder axis is rotated parallel to the plane or the other axis and
    /// moved until
    /// the axis sits one radius from the plane (or the axes sit `r1 + r2` apart)
    /// on the side it was on, while sliding in the plane and along the axis
    /// stays free; a sphere has no direction, so its centre is translated (or
    /// the plane or cylinder axis is translated) until the signed
    /// centre-to-plane distance is the sphere radius or the sphere-centre-to-
    /// axis distance is `r_sphere + r_cylinder`, without rotating either
    /// component; two spheres keep their centre-to-centre line and translate
    /// until the centre distance is `r1 + r2`, without rotating either
    /// component. A flipped plane/cylinder, plane/cone, plane/sphere,
    /// cone/cone, cylinder-first cone/cylinder or cone/sphere row solves the
    /// `flipped` family, and a flipped pair of cylinders becomes
    /// internally tangent (axis distance `|r1 - r2|`) while a flipped pair of
    /// spheres becomes internally tangent (centre distance `|r1 - r2|`); equal
    /// radii have no internal tangency and `MATEFLIP` refuses them. A
    /// sphere/cylinder pair has no other side: `MATEFLIP` refuses it, and the
    /// steady-state solver keeps the current side. Carries
    /// no scalar and
    /// needs two cylindrical face references, a cylindrical face reference and
    /// a planar face reference, a conical face reference and a planar face
    /// reference, a conical face reference and a cylindrical face reference, a
    /// conical face reference and a spherical face reference, two conical face
    /// references, a spherical face reference and a planar face reference, a
    /// spherical face reference and a cylindrical face reference, or two
    /// spherical face references (a cone with an unknown/degenerate half
    /// angle, a tangency point below the apex, component-origin and edge
    /// references are refused) by name
    /// (`assembly.mate.tangent_reference`).
    Tangent,
    /// Mirrors two references across a third planar B-rep face: either two
    /// planar B-rep faces (the moved second face's plane is rotated and
    /// translated onto the mirror of the first face), two linear references
    /// (a mesh edge or a cylindrical/conical face axis, in any combination; the
    /// moved second line is rotated to the nearest parallel to the mirror of
    /// the first line and translated perpendicular onto it, free along the
    /// line) or two spherical B-rep face centres (the moved second centre is
    /// translated onto the mirror of the first centre, without rotating its
    /// component). Carries no scalar and needs three sub-elements (two
    /// references plus the planar symmetry `brep:face:`), whose owner bodies
    /// are the row's three component ids; a non-planar, mixed
    /// face/linear/centre, whole-component or missing reference is refused by
    /// name (`assembly.mate.symmetric_reference`). `MATEFLIP` refuses it.
    Symmetric,
}

impl MateKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::Coincident => "coincident",
            Self::Distance => "distance",
            Self::Parallel => "parallel",
            Self::Angle => "angle",
            Self::Perpendicular => "perpendicular",
            Self::Lock => "lock",
            Self::LockRotation => "lock_rotation",
            Self::Concentric => "concentric",
            Self::Tangent => "tangent",
            Self::Symmetric => "symmetric",
        }
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// One persisted mate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MateRow {
    pub kind: MateKind,
    pub components: Vec<u128>,
    /// The positive separation for [`MateKind::Distance`], the angle in degrees
    /// for [`MateKind::Angle`], or the stored signed relative angle for
    /// [`MateKind::LockRotation`]; absent for the other kinds, which carry no
    /// scalar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    /// Optional sub-element keys (`brep:face:<shell>/<face>` or
    /// `mesh:edge:<bits>`, persisted as `mesh:edge-vertices:<a>:<b>`) for a
    /// face/edge mate (a cylindrical or conical face is accepted by concentric,
    /// parallel, perpendicular, angle, distance and tangent mates; a linear
    /// mesh edge by coincident, parallel, perpendicular, angle and distance
    /// mates; a spherical face by concentric, tangent, distance against a
    /// planar face or against another spherical face). Absent/empty =
    /// component-origin
    /// mate; otherwise two non-empty keys, or three for [`MateKind::Symmetric`]
    /// (two planar faces, two linear edge/axis references or two spherical
    /// face centres plus the planar symmetry face, whose owner is the third
    /// component).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_elements: Vec<Option<String>>,
    /// Whether a flippable mate (origin `parallel`, face/edge `coincident` or
    /// `parallel`, axis `concentric`, plane/cylinder, plane/sphere,
    /// cylinder/cylinder or sphere/sphere `tangent`, origin, face/edge or
    /// axis-pair `angle`/`perpendicular`, origin, face/face, axis/axis,
    /// edge/edge or axis/edge `distance`, planar-face/parallel-axis or
    /// parallel-edge
    /// `distance` or planar-face/sphere-centre `distance`; two spherical
    /// centres have no other side) is
    /// aligned in its reversed orientation. For an
    /// angle/perpendicular/distance row the flag records the one-shot
    /// `MATEFLIP` side move and the steady-state solver keeps the stored side.
    /// Absent = `false` so a pre-77 row keeps its old meaning.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flipped: bool,
}

/// The whole table, in creation order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MateTable {
    rows: Vec<MateRow>,
}

impl MateTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_rows(rows: Vec<MateRow>) -> Result<Self, String> {
        let table = Self { rows };
        table.validate()?;
        Ok(table)
    }

    pub fn rows(&self) -> &[MateRow] {
        &self.rows
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.rows.len() > MATE_CAP {
            return Err(format!(
                "assembly.mate.cap: {} rows exceed the {MATE_CAP} budget",
                self.rows.len()
            ));
        }
        for (index, row) in self.rows.iter().enumerate() {
            let arity = if row.kind == MateKind::Symmetric {
                3
            } else {
                2
            };
            if row.components.len() != arity {
                return Err(format!(
                    "assembly.mate.arity: row {index} needs {arity} component ids, got {}",
                    row.components.len()
                ));
            }
            if row.components.contains(&0) {
                return Err(format!(
                    "assembly.mate.entity: row {index} names component id 0"
                ));
            }
            if row.components[0] == row.components[1] {
                return Err(format!(
                    "assembly.mate.duplicate_entity: row {index} names the same component twice"
                ));
            }
            if row.kind == MateKind::Symmetric && row.components[2] == row.components[1] {
                return Err(format!(
                    "assembly.mate.symmetric_reference: row {index} names the moved second component as the symmetry plane owner"
                ));
            }
            let keys = if row.kind == MateKind::Symmetric {
                3
            } else {
                2
            };
            if !row.sub_elements.is_empty()
                && (row.sub_elements.len() != keys
                    || row.sub_elements.iter().any(|key| {
                        key.as_deref()
                            .is_none_or(|key| key.trim().is_empty() || key.len() > 256)
                    }))
            {
                return Err(format!(
                    "assembly.mate.sub_element: row {index} needs {keys} non-empty sub-element keys"
                ));
            }
            if row.kind == MateKind::Lock && !row.sub_elements.is_empty() {
                return Err(format!(
                    "assembly.mate.lock_reference: row {index} is a lock mate with a face/edge reference"
                ));
            }
            if row.kind == MateKind::LockRotation && !row.sub_elements.is_empty() {
                return Err(format!(
                    "assembly.mate.lockrotation_origin_only: row {index} is a lock-rotation mate with a face/edge reference"
                ));
            }
            match (row.kind, row.value) {
                (MateKind::Distance, Some(value)) if value.is_finite() && value >= 0.0 => {}
                (MateKind::Distance, Some(_)) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} needs a finite, non-negative distance"
                    ));
                }
                (MateKind::Distance, None) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} is a distance mate without a value"
                    ));
                }
                (MateKind::Angle, Some(value))
                    if value.is_finite() && (0.0..=180.0).contains(&value) => {}
                (MateKind::Angle, Some(_)) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} needs a finite angle in [0, 180] degrees"
                    ));
                }
                (MateKind::Angle, None) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} is an angle mate without a value"
                    ));
                }
                (MateKind::LockRotation, Some(value))
                    if value.is_finite() && value > -180.0 && value <= 180.0 => {}
                (MateKind::LockRotation, Some(_)) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} needs a finite signed angle in (-180, 180] degrees"
                    ));
                }
                (MateKind::LockRotation, None) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} is a lock-rotation mate without a value"
                    ));
                }
                (_, Some(_)) => {
                    return Err(format!(
                        "assembly.mate.value: row {index} is not a distance mate but carries a value"
                    ));
                }
                (_, None) => {}
            }
        }
        Ok(())
    }

    pub fn to_json(&self) -> Vec<Value> {
        self.rows
            .iter()
            .filter_map(|row| serde_json::to_value(row).ok())
            .collect()
    }

    pub fn from_json(rows: &[Value]) -> Result<Self, String> {
        if rows.len() > MATE_CAP {
            return Err(format!(
                "assembly.mate.cap: {} rows exceed the {MATE_CAP} budget",
                rows.len()
            ));
        }
        let mut decoded = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let parsed: MateRow = serde_json::from_value(row.clone())
                .map_err(|error| format!("assembly.mate.row: row {index}: {error}"))?;
            decoded.push(parsed);
        }
        Self::from_rows(decoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: MateKind, value: Option<f64>) -> MateRow {
        MateRow {
            kind,
            components: vec![1, 2],
            value,
            sub_elements: Vec::new(),
            flipped: false,
        }
    }

    #[test]
    fn the_kind_tokens_are_the_persisted_spelling() {
        assert_eq!(MateKind::Coincident.token(), "coincident");
        assert_eq!(MateKind::Distance.token(), "distance");
        assert_eq!(MateKind::Parallel.token(), "parallel");
        assert_eq!(MateKind::Angle.token(), "angle");
        assert_eq!(MateKind::Perpendicular.token(), "perpendicular");
        assert_eq!(MateKind::Lock.token(), "lock");
        assert_eq!(MateKind::LockRotation.token(), "lock_rotation");
        assert_eq!(MateKind::Concentric.token(), "concentric");
        assert_eq!(MateKind::Tangent.token(), "tangent");
        assert_eq!(MateKind::Symmetric.token(), "symmetric");
    }

    #[test]
    fn an_angle_row_needs_a_finite_value_in_degrees() {
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(0.0))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(45.0))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Angle, Some(180.0))]).is_ok());
        for value in [
            None,
            Some(-1.0),
            Some(180.5),
            Some(f64::NAN),
            Some(f64::INFINITY),
        ] {
            let error =
                MateTable::from_rows(vec![row(MateKind::Angle, value)]).expect_err("invalid angle");
            assert!(error.contains("assembly.mate.value"), "{error}");
        }
    }

    #[test]
    fn a_distance_row_needs_a_finite_non_negative_value() {
        assert!(MateTable::from_rows(vec![row(MateKind::Distance, Some(12.5))]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Distance, Some(0.0))]).is_ok());
        for value in [None, Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
            let error = MateTable::from_rows(vec![row(MateKind::Distance, value)])
                .expect_err("invalid distance");
            assert!(error.contains("assembly.mate.value"), "{error}");
        }
    }

    #[test]
    fn orientation_mates_carry_no_scalar() {
        assert!(MateTable::from_rows(vec![row(MateKind::Coincident, None)]).is_ok());
        assert!(MateTable::from_rows(vec![row(MateKind::Parallel, None)]).is_ok());
        let error = MateTable::from_rows(vec![row(MateKind::Parallel, Some(3.0))])
            .expect_err("parallel cannot carry a value");
        assert!(error.contains("assembly.mate.value"), "{error}");
    }

    #[test]
    fn perpendicular_and_lock_are_orientation_mates_without_a_scalar() {
        for kind in [MateKind::Perpendicular, MateKind::Lock] {
            assert!(
                MateTable::from_rows(vec![row(kind, None)]).is_ok(),
                "{kind:?}"
            );
            let error = MateTable::from_rows(vec![row(kind, Some(90.0))])
                .expect_err("an orientation mate cannot carry a value");
            assert!(error.contains("assembly.mate.value"), "{kind:?}: {error}");
        }
        for (kind, token) in [
            (MateKind::Perpendicular, "perpendicular"),
            (MateKind::Lock, "lock"),
        ] {
            let json = serde_json::to_value(row(kind, None)).expect("row json");
            assert_eq!(json["kind"], token);
        }
    }

    #[test]
    fn a_lock_row_refuses_face_and_edge_references_by_name() {
        let mut lock = row(MateKind::Lock, None);
        lock.sub_elements = vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        let error =
            MateTable::from_rows(vec![lock]).expect_err("a lock mate is whole-component only");
        assert!(error.contains("assembly.mate.lock_reference"), "{error}");

        let mut perpendicular = row(MateKind::Perpendicular, None);
        perpendicular.sub_elements =
            vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        assert!(MateTable::from_rows(vec![perpendicular]).is_ok());
    }

    #[test]
    fn a_sub_element_row_needs_two_non_empty_keys() {
        let mut face = row(MateKind::Coincident, None);
        face.sub_elements = vec![Some("brep:face:0/2".into()), Some("brep:face:0/0".into())];
        assert!(MateTable::from_rows(vec![face]).is_ok());
        for bad in [
            vec![Some("brep:face:0/2".into())],
            vec![Some("a".into()), None],
            vec![Some("a".into()), Some("".into())],
            vec![None, None],
        ] {
            let mut row = row(MateKind::Coincident, None);
            row.sub_elements = bad;
            assert!(MateTable::from_rows(vec![row]).is_err());
        }
    }

    #[test]
    fn json_omits_the_absent_scalar_and_decodes_both_forms() {
        let table = MateTable::from_rows(vec![
            row(MateKind::Distance, Some(7.0)),
            row(MateKind::Parallel, None),
        ])
        .expect("table");
        let json = table.to_json();
        assert_eq!(json[0]["value"], serde_json::json!(7.0));
        assert!(json[1].get("value").is_none(), "{}", json[1]);
        assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        let legacy = serde_json::json!({ "kind": "parallel", "components": [3, 4] });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy row");
        assert_eq!(decoded.rows()[0].kind, MateKind::Parallel);
        assert!(!decoded.rows()[0].flipped);
    }

    #[test]
    fn flipped_defaults_false_and_round_trips_when_true() {
        let legacy = serde_json::json!({
            "kind": "parallel",
            "components": [3, 4],
        });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy row");
        assert!(!decoded.rows()[0].flipped);
        assert!(
            serde_json::to_value(&decoded.rows()[0])
                .expect("row json")
                .get("flipped")
                .is_none(),
            "a false flag is omitted"
        );

        let flipped = MateTable::from_rows(vec![MateRow {
            kind: MateKind::Parallel,
            components: vec![3, 4],
            value: None,
            sub_elements: Vec::new(),
            flipped: true,
        }])
        .expect("flipped row");
        let json = flipped.to_json();
        assert_eq!(json[0]["flipped"], serde_json::json!(true));
        assert_eq!(MateTable::from_json(&json).expect("decode"), flipped);
    }

    #[test]
    fn lock_rotation_token_and_kind_round_trip() {
        let row = MateRow {
            kind: MateKind::LockRotation,
            components: vec![5, 6],
            value: Some(-90.0),
            sub_elements: Vec::new(),
            flipped: false,
        };
        let table = MateTable::from_rows(vec![row]).expect("lock rotation row");
        let json = table.to_json();
        assert_eq!(json[0]["kind"], "lock_rotation");
        assert_eq!(json[0]["value"], serde_json::json!(-90.0));
        assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        assert_eq!(json[0]["kind"], MateKind::LockRotation.token());

        let mut sub = MateRow {
            kind: MateKind::LockRotation,
            components: vec![5, 6],
            value: Some(0.0),
            sub_elements: vec![Some("brep:face:0/1".into()), Some("brep:face:0/0".into())],
            flipped: false,
        };
        let error = MateTable::from_rows(vec![sub.clone()]).expect_err("origin only");
        assert!(
            error.contains("assembly.mate.lockrotation_origin_only"),
            "{error}"
        );
        sub.value = Some(180.5);
        sub.sub_elements = Vec::new();
        let error = MateTable::from_rows(vec![sub]).expect_err("angle range");
        assert!(error.contains("assembly.mate.value"), "{error}");
    }

    #[test]
    fn concentric_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let row = MateRow {
                kind: MateKind::Concentric,
                components: vec![7, 8],
                value: None,
                sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/1".into())],
                flipped,
            };
            let table = MateTable::from_rows(vec![row]).expect("concentric row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "concentric");
            assert_eq!(json[0]["kind"], MateKind::Concentric.token());
            assert!(
                json[0].get("value").is_none(),
                "a concentric mate carries no scalar"
            );
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn concentric_rejects_a_scalar_and_an_old_row_keeps_its_defaults() {
        let error = MateTable::from_rows(vec![row(MateKind::Concentric, Some(1.0))])
            .expect_err("concentric takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");
        assert!(MateTable::from_rows(vec![row(MateKind::Concentric, None)]).is_ok());

        let legacy = serde_json::json!({
            "kind": "concentric",
            "components": [3, 4],
        });
        let decoded = MateTable::from_json(&[legacy]).expect("legacy concentric row");
        assert_eq!(decoded.rows()[0].kind, MateKind::Concentric);
        assert_eq!(decoded.rows()[0].value, None);
        assert!(!decoded.rows()[0].flipped);
    }

    #[test]
    fn tangent_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let row = MateRow {
                kind: MateKind::Tangent,
                components: vec![9, 10],
                value: None,
                sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/1".into())],
                flipped,
            };
            let table = MateTable::from_rows(vec![row]).expect("tangent row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "tangent");
            assert_eq!(json[0]["kind"], MateKind::Tangent.token());
            assert!(
                json[0].get("value").is_none(),
                "a tangent mate carries no scalar"
            );
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn tangent_rejects_a_scalar() {
        let error = MateTable::from_rows(vec![row(MateKind::Tangent, Some(1.0))])
            .expect_err("tangent takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");
        assert!(MateTable::from_rows(vec![row(MateKind::Tangent, None)]).is_ok());
    }

    fn symmetric_row(flipped: bool) -> MateRow {
        MateRow {
            kind: MateKind::Symmetric,
            components: vec![11, 12, 13],
            value: None,
            sub_elements: vec![
                Some("brep:face:0/0".into()),
                Some("brep:face:0/1".into()),
                Some("brep:face:0/2".into()),
            ],
            flipped,
        }
    }

    #[test]
    fn symmetric_token_and_row_round_trip_with_and_without_flip() {
        for flipped in [false, true] {
            let table = MateTable::from_rows(vec![symmetric_row(flipped)]).expect("symmetric row");
            let json = table.to_json();
            assert_eq!(json[0]["kind"], "symmetric");
            assert_eq!(json[0]["kind"], MateKind::Symmetric.token());
            assert!(
                json[0].get("value").is_none(),
                "a symmetric mate carries no scalar"
            );
            assert_eq!(
                json[0]["sub_elements"],
                serde_json::json!(["brep:face:0/0", "brep:face:0/1", "brep:face:0/2"])
            );
            assert_eq!(json[0]["components"], serde_json::json!([11, 12, 13]));
            if flipped {
                assert_eq!(json[0]["flipped"], serde_json::json!(true));
            } else {
                assert!(json[0].get("flipped").is_none(), "false flags are omitted");
            }
            assert_eq!(MateTable::from_json(&json).expect("decode"), table);
        }
    }

    #[test]
    fn symmetric_rejects_a_scalar_and_wrong_reference_counts() {
        let mut valued = symmetric_row(false);
        valued.value = Some(1.0);
        let error = MateTable::from_rows(vec![valued]).expect_err("symmetric takes no value");
        assert!(error.contains("assembly.mate.value"), "{error}");

        let mut three = symmetric_row(false);
        three.sub_elements.truncate(2);
        let error = MateTable::from_rows(vec![three]).expect_err("two keys");
        assert!(error.contains("assembly.mate.sub_element"), "{error}");

        let mut two_components = symmetric_row(false);
        two_components.components.truncate(2);
        let error = MateTable::from_rows(vec![two_components]).expect_err("two components");
        assert!(error.contains("assembly.mate.arity"), "{error}");

        let mut plane_on_second = symmetric_row(false);
        plane_on_second.components[2] = plane_on_second.components[1];
        let error =
            MateTable::from_rows(vec![plane_on_second]).expect_err("plane on the moved side");
        assert!(
            error.contains("assembly.mate.symmetric_reference"),
            "{error}"
        );
    }
}
