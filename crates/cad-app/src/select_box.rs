//! Read-only window/crossing selection over the existing model-space pick
//! catalogue (ADR 0014 B).
//!
//! The command is deliberately shaped like [`crate::select_all`]: it preflights
//! the same visible entity tree, reuses the same conservative AABB broad phase
//! (`drawing_pick_items` + `cad_spatial::pick_world_bounds`) and rewrites only
//! the session selection — never the database, the revision or the history.
//!
//! **Precision is stated per path, never guessed.**
//!
//! * WINDOW (`crossing == false`) accepts an item only when its **conservative**
//!   world AABB is fully inside the rectangle. That is sound (the geometry is
//!   necessarily inside too), but it can *under-select*: a conservative box may
//!   enclose more than the geometry (for example a spline's control hull), so a
//!   shape lying wholly inside the rectangle but with a box poking out is
//!   missed. This is the documented precision limit of ADR 0014 B.7, not a
//!   silent exact result.
//! * CROSSING (`crossing == true`) first rejects items whose AABB misses the
//!   rectangle. Straight segments and straight polylines are then tested with an
//!   exact rectangle clip; arcs, circles and ellipses are chord-tessellated and
//!   marked **approximate**. Meshes, text, shapes, images, masks and compound
//!   children with no exact path fall back to the AABB test and are reported as
//!   such. Splines and bulge polylines have no public tessellation helper
//!   reachable from this crate without adding a Cargo dependency, so they are
//!   AABB-only here (reported, never presented as exact).
//!
//! Paper space and 3D are explicit refusals — this command only maps canvas
//! logical coordinates through the orthographic work plane.

#![allow(unused_imports, unused_macros)]
use std::borrow::Cow;

use cad_db::{transform_geometry, DbEntity, DrawingDatabase};
use cad_domain::{
    BlockId, CadError, CadResult, Diagnostic, Point3, SemanticGeometry, SpaceId, Transform3,
};
use cad_representation::{clip_polyline_to_rect, ConicSegment};
use cad_spatial::pick_world_bounds;

use crate::picking::{drawing_pick_items_with_vendor, ref_visibility};
use crate::{
    api::apply_selection, Application, Command, CommandOutcome, CommandPayload, SessionState,
    ToolState,
};

#[cfg(test)]
mod dimension_classify_tests {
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
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                second: Point3 {
                    x: 10.0,
                    y: 0.0,
                    z: 0.0,
                },
                dimension_line: Point3 {
                    x: 0.0,
                    y: -5.0,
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

    /// ADR 0017 F.3 (wildcard regression): `select_box` classifies a dimension
    /// exactly like the equivalent `Compound` of its display children.
    #[test]
    fn dimension_classifies_like_equivalent_compound() {
        let members = vec![
            SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 10.0,
                    y: 0.0,
                    z: 0.0,
                },
            },
            SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: -5.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 10.0,
                    y: -5.0,
                    z: 0.0,
                },
            },
        ];
        let dimension = DimensionGeometry::from_picture(
            definition(),
            "Standard".into(),
            style(),
            None,
            members.clone(),
        )
        .expect("from_picture");
        let rects = [
            Rect::from_corners(
                Point3 {
                    x: -1.0,
                    y: -1.0,
                    z: 0.0,
                },
                Point3 {
                    x: 5.0,
                    y: 1.0,
                    z: 0.0,
                },
            ),
            Rect::from_corners(
                Point3 {
                    x: 2.0,
                    y: -6.0,
                    z: 0.0,
                },
                Point3 {
                    x: 12.0,
                    y: -4.0,
                    z: 0.0,
                },
            ),
            Rect::from_corners(
                Point3 {
                    x: 20.0,
                    y: 20.0,
                    z: 0.0,
                },
                Point3 {
                    x: 30.0,
                    y: 30.0,
                    z: 0.0,
                },
            ),
        ];
        for (index, rect) in rects.into_iter().enumerate() {
            let dimension_path = classify_world(
                &SemanticGeometry::Dimension(Box::new(dimension.clone())),
                rect,
            );
            let compound_path = classify_world(&SemanticGeometry::Compound(members.clone()), rect);
            assert_eq!(dimension_path, compound_path, "rect index {index}");
        }
    }
}
mod conic_points;
mod match_path;
pub(crate) use conic_points::{
    conic_points, cross, length, normalize, plane_axes, scale, validate_branch_with_vendor,
};
pub(crate) use match_path::{
    approximate_curve_path, box_selection_outcome, classify_world, crossing_path,
    geometry_hits_rect, segment_hits, MatchPath, Rect,
};
