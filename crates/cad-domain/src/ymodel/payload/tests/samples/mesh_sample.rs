#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn mesh_sample() -> Mesh {
    Mesh {
        vertices: vec![origin(), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        triangles: vec![[0, 1, 2]],
        normals: vec![z_axis(); 3],
        face_sources: vec![
            None,
            Some(SubElementId {
                source_key: "face:1".to_string(),
                topology_revision: Revision(7),
            }),
            Some(SubElementId {
                source_key: "face:2".to_string(),
                topology_revision: Revision(9),
            }),
        ],
        colors: vec![[1, 2, 3], [4, 5, 6], [7, 8, 9]],
        // One UV per vertex plus a canonical texture key (ADR-0038 sample).
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        texture: Some(super::super::TEXTURE_KEY.to_string()),
        // A full PBR material (ADR-0039 sample): every scalar and every texture
        // slot is non-default so the codec is exercised field by field.
        pbr: Some(MeshPbr {
            metallic: 0.75,
            roughness: 0.25,
            emissive: [0.0, 0.125, 0.5],
            occlusion_strength: 0.5,
            metallic_roughness_texture: Some(PBR_TEXTURE_KEY.to_string()),
            normal_texture: Some(PBR_NORMAL_KEY.to_string()),
            emissive_texture: Some(PBR_EMISSIVE_KEY.to_string()),
            occlusion_texture: Some(PBR_OCCLUSION_KEY.to_string()),
        }),
    }
}
/// Additional canonical texture keys the PBR sample references (ADR-0039 D1).
pub(crate) const PBR_TEXTURE_KEY: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f0.png";
pub(crate) const PBR_NORMAL_KEY: &str = "1f2e3d4c5b6a79880917263544352617.png";
pub(crate) const PBR_EMISSIVE_KEY: &str = "2f3e4d5c6b7a89890716253443526170.jpg";
pub(crate) const PBR_OCCLUSION_KEY: &str = "3f4e5d6c7b8a9999081726354453627f.png";
pub(crate) fn brep_sample() -> BrepData {
    let loop_ = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: origin(),
                end: p(1.0, 0.0, 0.0),
            },
            BrepCurve::Circle {
                center: origin(),
                normal: z_axis(),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 2.0,
            },
            BrepCurve::Arc {
                center: origin(),
                normal: z_axis(),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 3.0,
                start: p(3.0, 0.0, 0.0),
                end: p(0.0, 3.0, 0.0),
            },
            BrepCurve::Unsupported {
                type_key: "acis:bs3_curve".to_string(),
            },
        ],
    };
    let surface_of = |surface| BrepFace {
        id: 1,
        surface,
        reversed: true,
        loops: vec![BrepLoop {
            edges: loop_.edges.clone(),
        }],
        domain: Some([[0.0, 1.0], [-1.0, 1.0]]),
        tolerance: Some(1e-6),
    };
    BrepData {
        shells: vec![BrepShell {
            id: 4,
            faces: vec![
                surface_of(BrepSurface::Plane {
                    origin: origin(),
                    normal: z_axis(),
                    u_dir: p(1.0, 0.0, 0.0),
                }),
                surface_of(BrepSurface::Sphere {
                    center: origin(),
                    radius: 5.0,
                    u_dir: p(1.0, 0.0, 0.0),
                    pole: z_axis(),
                }),
                surface_of(BrepSurface::Torus {
                    center: origin(),
                    normal: z_axis(),
                    major_radius: 5.0,
                    minor_radius: 1.0,
                    u_dir: p(1.0, 0.0, 0.0),
                }),
                surface_of(BrepSurface::Cylinder {
                    origin: origin(),
                    axis: z_axis(),
                    ref_dir: p(1.0, 0.0, 0.0),
                    radius: 2.0,
                }),
                surface_of(BrepSurface::Cone {
                    origin: origin(),
                    axis: z_axis(),
                    ref_dir: p(1.0, 0.0, 0.0),
                    radius: 2.0,
                    sin_half_angle: 0.5,
                    cos_half_angle: 0.866_025_403_784_438_6,
                }),
                surface_of(BrepSurface::Nurbs {
                    u_knots: vec![0.0, 0.0, 1.0, 1.0],
                    v_knots: vec![0.0, 1.0],
                    points: vec![
                        vec![[1.0, 0.0, 0.0, 1.0], [1.0, 1.0, 0.0, 1.0]],
                        vec![[0.0, 0.0, 1.0, 2.0], [0.0, 1.0, 1.0, 2.0]],
                    ],
                }),
                surface_of(BrepSurface::Unsupported {
                    type_key: "acis:spline_surface".to_string(),
                }),
            ],
        }],
        placement: Some(BrepPlacement {
            matrix: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            translation: p(10.0, 20.0, 30.0),
            scale: 2.0,
        }),
        tolerance: Some(0.001),
        kernel_record: None,
    }
}
pub(crate) fn body_sample() -> Body3d {
    Body3d::from_persisted(
        BodyKind::Solid,
        BodyExact::Exact(Box::new(brep_sample())),
        BodyDisplay {
            mesh: mesh_sample(),
            edges: vec![vec![origin(), p(1.0, 1.0, 1.0)]],
            tolerance: Some(0.5),
            precision: Precision::Approximate {
                error_bound: Some(0.125),
            },
            completeness: Completeness::Partial(vec!["face 2 is unsupported".to_string()]),
        },
    )
}
pub(crate) fn text_sample() -> SemanticGeometry {
    SemanticGeometry::Text {
        text: "π ±0.05".to_string(),
        position: p(1.0, 2.0, 3.0),
        style: StyleId(2),
        height: 2.5,
        rotation: 0.25,
        font: Some("arial.ttf".to_string()),
        h_align: TextAlignH::Right,
        v_align: TextAlignV::Middle,
        wrap_width: Some(40.0),
        width_factor: 0.8,
        line_spacing: TextLineSpacing {
            factor: 2.0,
            style: TextLineSpacingStyle::Exactly,
        },
        mirrored: false,
    }
}
/// An `ATTDEF` sample (ADR-0055): a non-default flag mix, a non-default text
/// placement and an oblique angle, so the codec is exercised field by field.
pub(crate) fn attribute_definition_sample() -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(crate::AttributeDefinition {
        tag: "PART_NUMBER".to_string(),
        prompt: "Enter part number".to_string(),
        default_value: "N/A".to_string(),
        flags: crate::AttributeFlags {
            invisible: true,
            constant: false,
            verify: true,
            preset: true,
            locked_position: true,
            annotative: false,
            multiple_lines: true,
        },
        order: 3,
        text: crate::AttributeText {
            position: p(4.0, 5.0, 0.0),
            height: 2.5,
            rotation: 0.5,
            style: StyleId(2),
            width_factor: 0.75,
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Top,
            wrap_width: Some(30.0),
            line_spacing: TextLineSpacing {
                factor: 1.5,
                style: TextLineSpacingStyle::Exactly,
            },
            font: Some("arial.ttf".to_string()),
            oblique: 0.25,
            backwards: true,
            upside_down: true,
        },
        single_line_value: None,
        source_handle: Some("2A".to_string()),
    }))
}
/// An `INSERT` that carries one concrete value (the minor-14 shape).
pub(crate) fn insert_with_attributes_sample() -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(3),
        transform: Transform3::identity(),
        attributes: vec![crate::AttributeValue {
            tag: "PART_NUMBER".to_string(),
            value: "A-100".to_string(),
            flags: crate::AttributeFlags::default(),
            text: crate::AttributeText {
                position: p(1.0, 1.0, 0.0),
                height: 2.5,
                rotation: 0.0,
                style: StyleId(0),
                width_factor: 1.0,
                h_align: TextAlignH::Left,
                v_align: TextAlignV::Baseline,
                wrap_width: None,
                line_spacing: TextLineSpacing::default(),
                font: None,
                oblique: 0.0,
                backwards: true,
                upside_down: false,
            },
            layer: crate::LayerId(1),
            appearance: crate::AttributeAppearance {
                transparency: crate::EntityTransparency::Explicit(0.5),
                color: crate::EntityColor::Explicit([10, 20, 30]),
                lineweight: crate::EntityLineWeight::Explicit(0.25),
                linetype: crate::EntityLineType::Explicit {
                    name: "DASHED".to_string(),
                    pattern: crate::LinetypePattern::from_elements([0.5, -0.25]),
                    scale: 2.0,
                },
                linetype_scale: 2.0,
            },
            single_line_value: None,
            source_handle: Some("2B".to_string()),
        }],
    }
}
pub(crate) fn image_sample() -> SemanticGeometry {
    SemanticGeometry::Image {
        origin: p(1.0, 1.0, 0.0),
        u: p(0.5, 0.0, 0.0),
        v: p(0.0, 0.5, 0.0),
        pixels: [1024.0, 768.0],
        file: Some("logo.png".to_string()),
        clip: Some(ImageClip {
            vertices: vec![[0.0, 0.0], [1.0, 1.0]],
            inside: false,
        }),
        visible: false,
        adjust: ImageAdjust {
            brightness: 70,
            contrast: 30,
            fade: 25,
            monochrome: true,
        },
    }
}

/// A point cloud with a resolved resource and a non-finite-free affine transform.
pub(crate) fn pointcloud_sample() -> SemanticGeometry {
    SemanticGeometry::PointCloud {
        resource: Some("9f3a1c0d5e7b2468ace013579bdf2468.las".to_string()),
        transform: Transform3 {
            matrix: [
                [2.0, 0.0, 0.0, 10.0],
                [0.0, 0.5, 0.0, -3.0],
                [0.0, 0.0, 1.0, 4.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        },
        bounds_min: p(-1.0, -2.0, -3.0),
        bounds_max: p(4.0, 5.0, 6.0),
        point_count: 123_456,
        visible: false,
    }
}

// ---------------------------------------------------------------------------
// Samples for the four families with derived display caches.
// ---------------------------------------------------------------------------
pub(crate) fn display_child() -> Vec<SemanticGeometry> {
    vec![
        SemanticGeometry::Line {
            start: origin(),
            end: p(1.0, 0.0, 0.0),
        },
        SemanticGeometry::Point(p(2.0, 0.0, 0.0)),
    ]
}
pub(crate) fn dimension_style_sample() -> DimensionStyleValues {
    DimensionStyleValues {
        text_format: Default::default(),
        arrow_size: 2.5,
        ext_offset: 0.625,
        ext_beyond: 1.25,
        text_height: 2.5,
        text_gap: 0.625,
        center_mark: -2.5,
        dim_line_increment: 3.75,
        text_vertical: 1,
        text_vertical_position: 0.5,
        suppress_ext1: true,
        suppress_ext2: false,
        suppress_dim1: false,
        suppress_dim2: true,
        linear_factor: 2.0,
        decimals: 4,
        rounding: 0.05,
        postfix: "<> mm".to_string(),
        zero_suppression: 12,
        linear_unit_format: 2,
        decimal_separator: 46,
        text_style_name: "Standard".to_string(),
        text_style: StyleId(3),
        text_font: Some("romans.shx".to_string()),
    }
}
pub(crate) fn dimension_sample() -> DimensionGeometry {
    DimensionGeometry::from_persisted(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.5 },
            points: DimensionPoints::Linear {
                first: origin(),
                second: p(10.0, 0.0, 0.0),
                dimension_line: p(5.0, 3.0, 0.0),
            },
            text_middle: p(5.0, 4.0, 0.0),
            text_rotation: 0.1,
            normal: z_axis(),
        },
        "Standard".to_string(),
        dimension_style_sample(),
        2.0,
        Some("<> ±0.1".to_string()),
        display_child(),
        TextAlignH::Center,
        DisplaySource::Picture,
        None,
        None,
        Vec::new(),
    )
}
pub(crate) fn boundary_edges() -> Vec<BoundaryEdge> {
    vec![
        BoundaryEdge::Line {
            start: [0.0, 0.0],
            end: [1.0, 0.0],
        },
        BoundaryEdge::CircularArc {
            center: [0.0, 0.0],
            radius: 1.0,
            start_angle: 0.0,
            end_angle: 1.5,
            ccw: true,
        },
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [2.0, 0.0],
            ratio: 0.5,
            start_angle: 0.0,
            end_angle: 1.0,
            ccw: false,
        },
        BoundaryEdge::Spline {
            degree: 3,
            rational: true,
            periodic: false,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control_points: vec![[0.0, 0.0, 1.0], [1.0, 1.0, 1.0]],
            fit_points: vec![[0.0, 0.0], [1.0, 1.0]],
            start_tangent: [1.0, 0.0],
            end_tangent: [0.0, 1.0],
        },
    ]
}
pub(crate) fn hatch_loop_sample() -> HatchLoop {
    HatchLoop {
        points: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]],
        bulges: vec![0.0, 0.25, 0.0, 0.0],
        flags: HatchLoopFlags(HatchLoopFlags::EXTERNAL),
        source_edges: Some(boundary_edges()),
    }
}
pub(crate) fn hatch_sample() -> HatchGeometry {
    HatchGeometry::from_persisted(
        vec![hatch_loop_sample()],
        HatchPlane::new(z_axis(), 2.5),
        HatchStyle::Outer,
        HatchFill::Gradient(HatchGradient::SingleColor {
            name: "LINEAR".to_string(),
            reserved: 1,
            angle_raw: 0.75,
            shift: 0.25,
            tint: -0.5,
            stops: vec![crate::hatch::GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            }],
        }),
        vec![[0.5, 0.5], [1.5, 1.5]],
        Some(0.001),
        HatchPatternType::Custom,
        [0.125, 0.25],
        None,
        display_child(),
    )
}
pub(crate) fn mleader_style_sample() -> MLeaderStyleValues {
    MLeaderStyleValues {
        path_type: MLeaderPathType::Spline,
        enable_landing: true,
        enable_dogleg: true,
        landing_distance: 5.0,
        landing_gap: 0.5,
        arrowhead_size: 2.5,
        text_height: 3.0,
        text_style: StyleId(4),
        text_style_name: "Annotative".to_string(),
        text_font: Some("arial.ttf".to_string()),
        scale_factor: 1.5,
        text_angle_type: MLeaderTextAngle::Optimized,
    }
}
