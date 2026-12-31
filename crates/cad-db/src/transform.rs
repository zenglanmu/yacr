//! Baking an affine [`Transform3`] into an entity's [`SemanticGeometry`].
//!
//! This is the MOVE/transform half of the controlled write path. It exists in
//! `cad-db` rather than reusing `cad-geometry` because the architecture forbids
//! the database from depending on a higher layer (see `scripts/check-architecture.py`);
//! the small amount of linear algebra needed is therefore local.
//!
//! Scope, stated honestly:
//! - `Line`, `Polyline`, `Point`, `Mesh` accept any finite non-singular affine
//!   transform (a straight segment maps to a straight segment).
//! - `Body3d` maps its display mesh and edge polylines exactly like `Mesh`, then
//!   composes the transform onto the exact B-rep's placement only when the
//!   transform is a similarity (uniform scale, rotation/reflection,
//!   translation). Any other transform keeps the transformed display but
//!   downgrades the exact geometry to [`BodyExact::Unavailable`] with the stable
//!   reason `body.nonuniform_scale` (and demotes a `Solid` to `Unknown`), so an
//!   exact claim never outlives the geometry it described.
//! - `Circle` accepts a **similarity** (translation + rotation + uniform scale,
//!   no shear). Under a mirror the linear part flips the stored `normal`, which
//!   is the honest representation of the reflected circle.
//! - `Arc` and `Ellipse` accept a **positive-determinant similarity**. A mirror
//!   would reverse their parameter orientation, so it is **rejected explicitly**
//!   with [`CadError::Unsupported`], never silently dropped. A non-uniform scale
//!   would distort the curve and is likewise rejected. This surface stays
//!   proper-similarity only on purpose: the one command that really is a
//!   reflection (MIRROR) handles `Arc`/`Ellipse` with its own explicit arms in
//!   `cad-app` (`app_drawing::mirror_curves`), so a mirror reached through *this*
//!   function keeps refusing them.
//! - `Polyline` with non-zero bulges (arc segments) is only exact under a
//!   similarity; under shear it returns `Unsupported` (a mirror negates the
//!   signed bulges so the arc direction is preserved). Straight-segment
//!   polylines accept any affine.
//! - `Insert` composes the transform onto its stored instance transform; the
//!   referenced block geometry is not cloned or modified.
//! - `Image` transforms its placement (`origin` as a point, `u`/`v` as vectors)
//!   and keeps the pixel size, resource key, clip and visibility unchanged.
//! - `Mask` transforms every boundary point as a point and keeps `inverted`.
//! - `Text` accepts a **positive-determinant similarity** (ADR 0019 decision B):
//!   `position` moves as a point, `rotation` accumulates the in-plane rotation
//!   and `height` scales uniformly; the string, style, font and alignment are
//!   preserved. A non-uniform scale (stretched glyphs) or a mirror (reflected
//!   glyphs) cannot be represented by the flat-text domain, so both are refused
//!   explicitly with [`CadError::Unsupported`]. `cad-geometry`'s snap face
//!   applies the same guards.
//! - `MultiLeader` accepts a **translation + rotation only** (ADR 0019 C.5):
//!   its roots, lines, text and plane frame move together and the display is
//!   rebuilt. A scale (even uniform) or a mirror is refused for the whole
//!   entity, because it would change text height/arrowhead size/dogleg length
//!   while the raw `90` override mask keeps its bits.
//! - `Spline` accepts **any finite non-singular affine** transform. A NURBS curve
//!   is **affinely invariant**: mapping every control point through the transform
//!   while copying `degree`, `knots` and `weights` verbatim yields exactly the
//!   affine image of the curve. Translation, rotation, uniform **and non-uniform**
//!   scale, mirror and shear are therefore all exact — no refitting, no
//!   reparameterisation and no weight change. [`Transform3::apply_point`] is
//!   strictly affine (it reads only rows 0..2 and performs no homogeneous divide),
//!   so the whole affine group applies and no projective row can sneak in. The
//!   structural relations `crate::validate_geometry` enforces
//!   (`knots.len() == control_points.len() + degree + 1`,
//!   `weights.len() == control_points.len()`, non-decreasing knots) are preserved
//!   **by construction** because those vectors are copied, never recomputed.
//! - `Shape`, `Opaque` and `Compound` are still refused. `Shape` stores one glyph
//!   as `position` + `size` + `rotation`, so only a similarity is representable at
//!   all (a shear or a non-uniform scale has no field to live in) and its arm is
//!   not implemented; `Opaque` holds proxy bytes with no geometry to map; a
//!   `Compound` would have to map every member, and its members may include kinds
//!   whose image this build refuses. None of the three is the conservative
//!   "control hulls are not modelled" reason that used to cover splines, so none
//!   of them is widened here.
//!
//! Every accepted result is re-validated by [`crate::validate_geometry`], so a
//! singular or collapsing transform is rejected before it reaches the store.

#![allow(unused_imports, unused_macros)]
use cad_domain::*;

use crate::math::{
    add, apply_vector, arbitrary_axis, dot, ellipse_minor_dir, length, normalize, plane_angle,
    rotation_of, scale, sub, transform_is_finite,
};

#[cfg(test)]
mod dimension_transform_tests {
    use super::*;
    use cad_domain::{
        DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints,
        DimensionStyleValues, StyleId,
    };

    fn style() -> DimensionStyleValues {
        DimensionStyleValues {
            text_format: Default::default(),
            arrow_size: 2.5,
            ext_offset: 0.625,
            ext_beyond: 1.25,
            text_height: 2.5,
            text_gap: 0.625,
            center_mark: 0.0,
            dim_line_increment: 3.75,
            text_vertical: 1,
            text_vertical_position: 0.0,
            suppress_ext1: false,
            suppress_ext2: false,
            suppress_dim1: false,
            suppress_dim2: false,
            linear_factor: 1.0,
            decimals: 4,
            rounding: 0.0,
            postfix: String::new(),
            zero_suppression: 0,
            linear_unit_format: 2,
            decimal_separator: 46,
            text_style_name: "Standard".into(),
            text_style: StyleId(0),
            text_font: None,
        }
    }

    fn definition() -> DimensionDefinition {
        DimensionDefinition {
            kind: DimensionKind::Aligned,
            points: DimensionPoints::Linear {
                first: Point3 {
                    x: -21.0,
                    y: 0.0,
                    z: 0.0,
                },
                second: Point3 {
                    x: 21.0,
                    y: 0.0,
                    z: 0.0,
                },
                dimension_line: Point3 {
                    x: -21.0,
                    y: -30.0,
                    z: 0.0,
                },
            },
            text_middle: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            text_rotation: 0.0,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        }
    }

    fn dimension() -> SemanticGeometry {
        let geometry =
            DimensionGeometry::synthesized(definition(), "Standard".into(), style(), None)
                .expect("synthesized");
        SemanticGeometry::Dimension(Box::new(geometry))
    }

    /// ADR 0017 A.4 invariant 2 / A.5: a MOVE keeps definition and display in
    /// sync (this is the transform arm that used to refuse a compound).
    #[test]
    fn dimension_translates_definition_and_display_together() {
        let moved = transform_geometry(
            &dimension(),
            &Transform3::translation(Point3 {
                x: 100.0,
                y: -5.0,
                z: 0.0,
            }),
        )
        .expect("dimension transforms");
        let SemanticGeometry::Dimension(moved) = moved else {
            panic!("expected a dimension");
        };
        // Measurement is translation-invariant.
        assert!((moved.measurement() - 42.0).abs() < 1e-9);
        match moved.definition().points {
            DimensionPoints::Linear { first, .. } => {
                assert!((first.x - 79.0).abs() < 1e-9);
                assert!((first.y + 5.0).abs() < 1e-9);
            }
            ref other => panic!("expected linear points, got {other:?}"),
        }
    }

    /// ADR 0017 A.5: a mirror or non-uniform scale refuses the whole entity
    /// rather than producing distorted geometry.
    #[test]
    fn dimension_refuses_mirror_and_non_uniform_scale() {
        let mirror = Transform3::scale(-1.0);
        assert!(matches!(
            transform_geometry(&dimension(), &mirror),
            Err(CadError::Unsupported(_))
        ));
        let mut matrix = Transform3::identity().matrix;
        matrix[0][0] = 2.0;
        matrix[1][1] = 3.0;
        assert!(matches!(
            transform_geometry(&dimension(), &Transform3 { matrix }),
            Err(CadError::Unsupported(_))
        ));
    }
}

#[cfg(test)]
mod hatch_transform_tests {
    use super::*;
    use cad_domain::{
        HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane,
        HatchStyle,
    };

    fn square(size: f64) -> HatchLoop {
        HatchLoop::new(
            vec![[0.0, 0.0], [size, 0.0], [size, size], [0.0, size]],
            Vec::new(),
            HatchLoopFlags::default(),
        )
    }

    fn hatch() -> SemanticGeometry {
        let geometry = HatchGeometry::new(
            vec![square(10.0)],
            HatchPlane::default(),
            HatchStyle::Normal,
            HatchFill::Solid,
            Vec::new(),
            None,
            HatchPatternType::UserDefined,
        )
        .expect("valid hatch");
        SemanticGeometry::Hatch(Box::new(geometry))
    }

    /// ADR 0018 E: a MOVE transforms the loops/plane and rebuilds the display.
    #[test]
    fn hatch_translates_loops_plane_and_display() {
        let moved = transform_geometry(
            &hatch(),
            &Transform3::translation(Point3 {
                x: 10.0,
                y: -2.0,
                z: 1.5,
            }),
        )
        .expect("hatch transforms");
        let SemanticGeometry::Hatch(moved) = moved else {
            panic!("expected a hatch");
        };
        assert!((moved.plane().elevation - 1.5).abs() < 1e-9);
        let SemanticGeometry::Polyline { points, .. } = &moved.display()[0] else {
            panic!("expected a boundary polyline");
        };
        assert!((points[0].x - 10.0).abs() < 1e-9, "{:?}", points[0]);
        assert!((points[0].y + 2.0).abs() < 1e-9, "{:?}", points[0]);
        assert!((points[0].z - 1.5).abs() < 1e-9, "{:?}", points[0]);
    }

    /// ADR 0018 E: a non-uniform scale refuses the whole entity.
    #[test]
    fn hatch_refuses_a_non_uniform_transform() {
        let mut matrix = Transform3::identity().matrix;
        matrix[0][0] = 2.0;
        matrix[1][1] = 0.5;
        assert!(matches!(
            transform_geometry(&hatch(), &Transform3 { matrix }),
            Err(CadError::Unsupported(_))
        ));
    }
}
mod require_orientation_preserving;
mod similarity_tolerance;
pub(crate) use require_orientation_preserving::{
    arc_point, finite_point, mapped_normal, require_orientation_preserving, transform_brep,
    transform_mesh, uniform_scale,
};
pub use similarity_tolerance::transform_geometry;
pub(crate) use similarity_tolerance::{
    require_similarity, NONUNIFORM_BODY_REASON, SIMILARITY_TOLERANCE,
};
