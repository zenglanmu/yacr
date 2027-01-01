//! The true semantics of an `XLINE` / `RAY` entity, kept beside its display
//! geometry.
//!
//! `cad-db` still has **no infinite-line geometry**: the entity row holds a
//! finite [`crate::SemanticGeometry::Line`] clipped to the model bounds so the
//! renderer, picker and measurement keep working. This record is the source
//! semantics the display segment is derived from:
//!
//! * `base` is the base point exactly as the source declared it (for a `RAY`
//!   it is the ray's start point);
//! * `direction` is the **unit** direction vector (`base → through` for a
//!   created line, `direction` for an imported XLINE/RAY);
//! * `ray` distinguishes a positive half-line (`true`, `AcDbRay`) from an
//!   infinite line (`false`, `AcDbXline`).
//!
//! The record is persisted in the `.ymodel` element payload as the optional
//! `construct` key (minor 132) and restored into the DXF/DWG `XLINE` / `RAY`
//! record on export. Its validity is strict: the base must be finite, the
//! direction must be finite and non-degenerate, and `ray` must agree with the
//! entity's stored `type_key` (`AcDbRay` / `AcDbXline`). A stored record is
//! never guessed from the display segment.

use crate::{CadError, CadResult, Point3, Transform3};

/// Shortest accepted direction length before normalization, matching the
/// construction-line clip and the importer's pre-existing 1e-12 guard.
pub const CONSTRUCT_DIRECTION_MIN_LENGTH: f64 = 1e-12;

/// The retained true semantics of an `XLINE` / `RAY` entity.
#[derive(Debug, Clone, PartialEq)]
pub struct ConstructLine {
    /// A point on the line; the start point for a ray.
    pub base: Point3,
    /// Unit direction vector (normalized on construction).
    pub direction: Point3,
    /// `true` for a `RAY` (`AcDbRay`), `false` for an `XLINE` (`AcDbXline`).
    pub ray: bool,
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

impl ConstructLine {
    /// Build a record from a base point and a direction, normalizing the
    /// direction to unit length.
    ///
    /// Refuses a non-finite base (`construct_line.invalid_base`), a non-finite
    /// direction or one shorter than [`CONSTRUCT_DIRECTION_MIN_LENGTH`]
    /// (`construct_line.degenerate_direction`). This is the one validation rule
    /// shared by creation, import, snapshot decode and transform.
    pub fn from_base_direction(base: Point3, direction: Point3, ray: bool) -> CadResult<Self> {
        if !finite(base) {
            return Err(CadError::InvalidInput(format!(
                "construct_line.invalid_base: the construct-line base point ({}, {}, {}) must be \
                 finite",
                base.x, base.y, base.z
            )));
        }
        if !finite(direction) {
            return Err(CadError::InvalidInput(format!(
                "construct_line.degenerate_direction: the construct-line direction ({}, {}, {}) \
                 must be finite",
                direction.x, direction.y, direction.z
            )));
        }
        let length =
            (direction.x * direction.x + direction.y * direction.y + direction.z * direction.z)
                .sqrt();
        if length <= CONSTRUCT_DIRECTION_MIN_LENGTH {
            return Err(CadError::InvalidInput(format!(
                "construct_line.degenerate_direction: the construct-line direction length \
                 {length} is below {CONSTRUCT_DIRECTION_MIN_LENGTH}"
            )));
        }
        Ok(Self {
            base,
            direction: Point3 {
                x: direction.x / length,
                y: direction.y / length,
                z: direction.z / length,
            },
            ray,
        })
    }

    /// The stored `type_key` a record with this `ray` flag belongs to.
    pub fn type_key(&self) -> &'static str {
        if self.ray {
            "AcDbRay"
        } else {
            "AcDbXline"
        }
    }

    /// Whether a stored `type_key` is one of the two construct-line classes.
    pub fn is_construct_line_type_key(type_key: &str) -> bool {
        type_key == "AcDbXline" || type_key == "AcDbRay"
    }

    /// Whether this record's `ray` flag agrees with a stored `type_key`.
    pub fn matches_type_key(&self, type_key: &str) -> bool {
        type_key == self.type_key()
    }

    /// Apply an affine transform to the record: the base point follows the
    /// full transform, the direction follows the linear part and is
    /// re-normalized. A ray keeps its start point and positive half; an XLINE
    /// stays an infinite line. A transform that collapses the direction (a
    /// singular mapping) is refused rather than written as a degenerate line.
    pub fn transformed(&self, transform: &Transform3) -> CadResult<Self> {
        let base = transform.apply_point(self.base);
        let direction = transform.apply_vector(self.direction);
        Self::from_base_direction(base, direction, self.ray)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldAxis;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    #[test]
    fn construction_normalizes_the_direction_and_keeps_the_base() {
        let line =
            ConstructLine::from_base_direction(point(1.0, 2.0, 3.0), point(0.0, 3.0, 4.0), true)
                .expect("valid");
        assert_eq!(line.base, point(1.0, 2.0, 3.0));
        assert!(line.ray);
        assert!((line.direction.x).abs() < 1e-15);
        assert!((line.direction.y - 0.6).abs() < 1e-15);
        assert!((line.direction.z - 0.8).abs() < 1e-15);
        assert_eq!(line.type_key(), "AcDbRay");
        assert!(line.matches_type_key("AcDbRay"));
        assert!(!line.matches_type_key("AcDbXline"));
    }

    #[test]
    fn non_finite_and_degenerate_records_are_refused() {
        let base = point(0.0, 0.0, 0.0);
        for (bad_base, bad_direction, ray, expected) in [
            (
                point(f64::NAN, 0.0, 0.0),
                point(1.0, 0.0, 0.0),
                false,
                "construct_line.invalid_base",
            ),
            (
                base,
                point(0.0, 0.0, 0.0),
                false,
                "construct_line.degenerate_direction",
            ),
            (
                base,
                point(1.0e-13, 0.0, 0.0),
                true,
                "construct_line.degenerate_direction",
            ),
            (
                base,
                point(f64::INFINITY, 0.0, 0.0),
                true,
                "construct_line.degenerate_direction",
            ),
        ] {
            let error = ConstructLine::from_base_direction(bad_base, bad_direction, ray)
                .expect_err("must refuse");
            let CadError::InvalidInput(message) = error else {
                panic!("expected InvalidInput, got {error:?}");
            };
            assert!(message.contains(expected), "{message}");
        }
    }

    #[test]
    fn a_translation_moves_the_base_and_leaves_the_direction() {
        let line =
            ConstructLine::from_base_direction(point(1.0, 2.0, 0.0), point(1.0, 0.0, 0.0), false)
                .unwrap();
        let moved = line
            .transformed(&Transform3::translation(point(5.0, -1.0, 2.0)))
            .unwrap();
        assert_eq!(moved.base, point(6.0, 1.0, 2.0));
        assert_eq!(moved.direction, point(1.0, 0.0, 0.0));
        assert!(!moved.ray);
    }

    #[test]
    fn a_rotation_and_a_mirror_turn_the_direction_and_a_ray_keeps_its_start() {
        let ray =
            ConstructLine::from_base_direction(point(1.0, 0.0, 0.0), point(1.0, 0.0, 0.0), true)
                .unwrap();
        let rotated = ray
            .transformed(&Transform3::rotation_axis(
                WorldAxis::Z,
                std::f64::consts::FRAC_PI_2,
                point(0.0, 0.0, 0.0),
            ))
            .unwrap();
        assert!((rotated.base.x).abs() < 1e-12);
        assert!((rotated.base.y - 1.0).abs() < 1e-12);
        assert!((rotated.direction.x).abs() < 1e-12);
        assert!((rotated.direction.y - 1.0).abs() < 1e-12);
        assert!(rotated.ray, "a ray stays a ray");

        let mirrored = ray
            .transformed(&Transform3::reflection_axis(WorldAxis::X))
            .unwrap();
        assert_eq!(mirrored.base, point(-1.0, 0.0, 0.0));
        assert_eq!(mirrored.direction, point(-1.0, 0.0, 0.0));
        assert!(mirrored.ray);
    }

    #[test]
    fn a_singular_transform_is_refused_not_stored_as_a_zero_direction() {
        let line =
            ConstructLine::from_base_direction(point(1.0, 2.0, 0.0), point(1.0, 0.0, 0.0), false)
                .unwrap();
        let error = line
            .transformed(&Transform3::scale(0.0))
            .expect_err("a zero scale collapses the direction");
        assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    }
}
