//! Support classification, proxy policy and document identity.

#![allow(unused_imports, unused_macros)]
use super::*;

/// SHA-256 content identity of the imported bytes.
///
/// Implemented once in `cad-connector-core` so every importer reports the same
/// identity for the same bytes; re-exported crate-internally to keep the
/// existing `compute_identity(..)` call sites unchanged.
pub(crate) use cad_connector_core::compute_identity;

#[cfg(test)]
mod body_support_tests {
    use super::*;
    use cad_domain::brep::{BrepData, BrepFace, BrepShell, BrepSurface};

    /// A minimal, genuinely non-empty B-rep: one planar shell with one face.
    fn planar_brep() -> BrepData {
        BrepData {
            shells: vec![BrepShell {
                id: 0,
                faces: vec![BrepFace {
                    id: 0,
                    surface: BrepSurface::Plane {
                        origin: Point3::default(),
                        normal: Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                        u_dir: Point3 {
                            x: 1.0,
                            y: 0.0,
                            z: 0.0,
                        },
                    },
                    reversed: false,
                    loops: Vec::new(),
                    tolerance: None,
                    domain: None,
                }],
            }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        }
    }

    fn body(exact: BodyExact, edges: Vec<Vec<Point3>>) -> SemanticGeometry {
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Sheet,
            exact,
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges,
                tolerance: None,
                precision: Precision::Unknown,
                completeness: Completeness::Partial(vec!["display only".into()]),
            },
        }))
    }

    fn segment() -> Vec<Vec<Point3>> {
        vec![vec![
            Point3::default(),
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        ]]
    }

    #[test]
    fn exact_body_with_a_display_is_drawable() {
        let geometry = body(BodyExact::Exact(Box::new(planar_brep())), segment());
        assert_eq!(
            display_support(&geometry),
            (SupportStatus::Verified, SupportStatus::Verified)
        );
    }

    /// A body with a tessellated display but no retained exact geometry is an
    /// approximation: it must not report `Verified/Verified`.
    #[test]
    fn tessellated_only_body_is_not_reported_verified() {
        let geometry = body(
            BodyExact::Unavailable {
                reason: "no exact geometry".into(),
            },
            segment(),
        );
        assert_eq!(
            display_support(&geometry),
            (SupportStatus::Partial, SupportStatus::Partial)
        );
    }

    #[test]
    fn body_without_any_display_is_unsupported() {
        let geometry = body(
            BodyExact::Unavailable {
                reason: "no exact geometry".into(),
            },
            Vec::new(),
        );
        assert_eq!(
            display_support(&geometry),
            (SupportStatus::Unsupported, SupportStatus::Unsupported)
        );
    }
}

#[cfg(test)]
mod dimension_support_tests {
    use super::*;
    use cad_domain::{
        DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints,
        DimensionStyleValues,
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
                    x: -1.0,
                    y: 0.0,
                    z: 0.0,
                },
                second: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                dimension_line: Point3 {
                    x: -1.0,
                    y: -2.0,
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

    /// ADR 0017 F.3 (wildcard regression): a dimension with a Text child must be
    /// `Unverified`, not the false `Verified` the wildcard arm would give it.
    #[test]
    fn dimension_with_text_child_is_unverified() {
        let dimension =
            DimensionGeometry::synthesized(definition(), "Standard".into(), style(), None)
                .expect("synthesized");
        let (render, pick) = display_support(&SemanticGeometry::Dimension(Box::new(dimension)));
        assert_eq!(render, SupportStatus::Unverified);
        assert_eq!(pick, SupportStatus::Unverified);
    }
}

#[cfg(test)]
mod hatch_support_tests {
    use super::*;

    fn rect_path() -> acadrust::entities::BoundaryPath {
        let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let mut path = acadrust::entities::BoundaryPath::new();
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            path.add_edge(BoundaryEdge::Line(acadrust::entities::LineEdge {
                start: acadrust::types::Vector2::new(a.0, a.1),
                end: acadrust::types::Vector2::new(b.0, b.1),
            }));
        }
        path
    }

    fn solid_hatch() -> SemanticGeometry {
        let mut hatch = acadrust::entities::Hatch::new();
        hatch.is_solid = true;
        hatch.paths = vec![rect_path()];
        ImporterBuilder::hatch_geometry(&hatch).0
    }

    fn boundary_only_pattern() -> SemanticGeometry {
        // A user-defined pattern with zero spacing cannot be synthesized, so the
        // display is boundary-only; reporting it `Verified` would over-claim.
        let mut hatch = acadrust::entities::Hatch::new();
        hatch.is_solid = false;
        hatch.pattern_type = acadrust::entities::HatchPatternType::UserDefined;
        hatch.pattern.name = "USER".into();
        hatch.pattern_scale = 0.0;
        hatch.paths = vec![rect_path()];
        ImporterBuilder::hatch_geometry(&hatch).0
    }

    #[test]
    fn complete_hatch_display_is_verified() {
        assert_eq!(
            display_support(&solid_hatch()),
            (SupportStatus::Verified, SupportStatus::Verified)
        );
    }

    #[test]
    fn boundary_only_hatch_is_not_reported_verified() {
        let (render, pick) = display_support(&boundary_only_pattern());
        assert_eq!(render, SupportStatus::Partial);
        assert_eq!(pick, SupportStatus::Partial);
    }
}
mod acis_approximation_reason;
mod weaker;
pub(crate) use acis_approximation_reason::{
    acis_approximation_reason, acis_body_class, acis_body_kind, acis_refusal_reasons,
    aggregate_completeness, body_display_support, display_support, hatch_display_is_complete,
    proxy_geometry_allowed, proxy_geometry_compound, ACIS_SOURCE_NOT_RETAINED_REASON,
    XLINE_DEFAULT_BOX_REASON, XLINE_SEGMENT_REASON,
};
pub(crate) use weaker::{
    entity_class_name, is_paper_space_name, is_space_block_name, looks_like_dwg, weaker, HandleExt,
};
