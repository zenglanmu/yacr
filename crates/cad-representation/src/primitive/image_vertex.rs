#![allow(unused_imports, unused_macros)]
use super::*;

/// One vertex of a viewport-clipped image: a paper-space position plus the
/// texture coordinate that maps to it.
///
/// An unclipped [`DisplayPrimitive::Image`] maps the texture's unit square
/// through its `transform`. When a viewport clip or an `IMAGECLIP` boundary cuts
/// that square, the surviving polygon is carried in
/// [`DisplayPrimitive::Image::clip`] so the texture is interpolated correctly
/// (not stretched) and the hidden part is discarded. A concave clip boundary is
/// carried as several convex pieces, one per fragment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageVertex {
    pub position: Point3,
    /// Normalized texture coordinate for this vertex.
    pub uv: [f64; 2],
}
/// An analytic conic in world space: a full circle or an elliptical/arc sweep,
/// parameterised as `p(t) = center + major*cos(t) + minor*sin(t)`.
///
/// `major`/`minor` are conjugate semi-diameter vectors (not necessarily
/// orthogonal or equal length) — the affine image of a circle's two axes. Under
/// an affine map `p -> M*p + c` the parameterisation becomes
/// `(M*center + c) + (M*major)*cos(t) + (M*minor)*sin(t)`, so the angles `start`
/// and `sweep` are unchanged: only `center`/`major`/`minor` transform. That
/// property is what makes a conic the natural carrier for a future analytic
/// (SDF-style) draw; today it is chord-tessellated exactly like the curves it
/// replaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConicSegment {
    pub center: Point3,
    /// Semi-diameter vector along `cos(t)`.
    pub major: Point3,
    /// Conjugate semi-diameter vector along `sin(t)`.
    pub minor: Point3,
    /// Parameter angle (radians) at `t = 0`.
    pub start: f64,
    /// Signed sweep (radians); a negative sweep draws a clockwise/reflected arc.
    pub sweep: f64,
    /// `true` when the conic is a closed full circle (its `start`/`sweep` span a
    /// whole turn).
    pub full: bool,
}
impl ConicSegment {
    /// Whether the semi-diameter axes are finite and non-degenerate, i.e. the
    /// conic actually sweeps an area (not a point or a straight line). This is
    /// the axis half of the future SDF eligibility gate.
    pub fn axes_are_non_degenerate(&self) -> bool {
        let finite = |p: &Point3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
        if !finite(&self.center)
            || !finite(&self.major)
            || !finite(&self.minor)
            || !self.start.is_finite()
            || !self.sweep.is_finite()
        {
            return false;
        }
        let major_len = cad_geometry::length(self.major);
        let minor_len = cad_geometry::length(self.minor);
        // Components are finite here, so the lengths are finite: `<=` rejects a
        // zero axis without letting a NaN through.
        if major_len <= 1e-12 || minor_len <= 1e-12 {
            return false;
        }
        // The axes must span a plane: a parallel pair collapses to a segment.
        let cross_len = cad_geometry::length(cad_geometry::cross(self.major, self.minor));
        cross_len > 1e-9 * major_len * minor_len
    }

    /// Whether this conic is a **slice-1 SDF candidate**: a circle or circular
    /// arc whose two semi-diameter axes are equal-length and orthogonal, with a
    /// non-degenerate angular span.
    ///
    /// Slice 1 (see `docs/adr/0008-sdf-conic-rendering.md`) renders with an
    /// orthonormal `u`/`v̂` frame and a radial distance
    /// `length(vec2(x, y)) - r`; that is the correct signed distance only when
    /// `|major| == |minor|` and `major ⟂ minor` (a circle). An **ellipse**
    /// (`|major| != |minor|`) is slice 2 and stays chord-tessellated, because
    /// the normalized-`v` radial form would draw a circle of the major radius.
    ///
    /// A zero-length arc (`sweep == 0 && !full`) is degenerate and excluded so
    /// it takes the chord path (which reports it as `Missing`), never a
    /// fabricated SDF instance.
    pub fn is_sdf_circle_arc(&self) -> bool {
        if !self.axes_are_non_degenerate() {
            return false;
        }
        if !self.full && self.sweep == 0.0 {
            return false;
        }
        let major_len = cad_geometry::length(self.major);
        let minor_len = cad_geometry::length(self.minor);
        let scale = major_len.max(minor_len);
        if (major_len - minor_len).abs() > 1e-6 * scale {
            return false;
        }
        let u = cad_geometry::scale(self.major, 1.0 / major_len);
        let v = cad_geometry::scale(self.minor, 1.0 / minor_len);
        cad_geometry::dot(u, v).abs() <= 1e-6
    }

    /// The equivalent [`SemanticGeometry::Ellipse`] so the legacy chord
    /// tessellation can be reused unchanged.
    ///
    /// The minor axis is rebuilt from the plane normal, matching
    /// [`cad_geometry::tessellate_geometry`]'s own ellipse frame, so the chord
    /// points are the same as the pre-conic path.
    pub fn to_semantic_geometry(&self) -> SemanticGeometry {
        let major_len = cad_geometry::length(self.major);
        let minor_len = cad_geometry::length(self.minor);
        let normal = {
            let c = cad_geometry::cross(self.major, self.minor);
            let len = cad_geometry::length(c);
            if len >= 1e-24 {
                cad_geometry::scale(c, 1.0 / len)
            } else {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                }
            }
        };
        SemanticGeometry::Ellipse {
            center: self.center,
            normal,
            major_axis: self.major,
            ratio: if major_len > 0.0 {
                minor_len / major_len
            } else {
                0.0
            },
            start: self.start,
            sweep: if self.full {
                std::f64::consts::TAU
            } else {
                self.sweep
            },
        }
    }

    /// Chord-tessellate this conic with `params`, reusing the legacy curve
    /// tessellation so the current (chord) draw is unchanged.
    pub fn tessellate(&self, params: TessellationParams) -> Vec<Point3> {
        tessellate_geometry(&self.to_semantic_geometry(), params)
    }

    /// Chord-tessellate with the default tolerance, for consumers that have no
    /// tolerance policy of their own (the scene cache / vector export safety
    /// net). Normal builds never reach them: `build_expanded` already expands a
    /// conic to chords with the build's tolerance.
    pub fn chord_points(&self) -> Vec<Point3> {
        self.tessellate(TessellationParams::default())
    }
}
/// One drawable piece of an entity, in world coordinates.
pub enum DisplayPrimitive {
    Lines(Arc<[Point3]>),
    /// Independent endpoint pairs. Unlike `Lines`, adjacent pairs are not joined.
    LineSegments(Arc<[Point3]>),
    /// Unconnected world-space points. Each point is a standalone marker;
    /// consecutive points are never joined into segments.
    Points(Arc<[Point3]>),
    /// An analytic conic (circle/arc/ellipse). Named `Conic`, not `Arc`, to
    /// avoid colliding with [`std::sync::Arc`] in this enum.
    Conic(Arc<ConicSegment>),
    /// A filled triangle mesh. The scene draws its **surface boundary** as the
    /// wireframe overlay (an edge kept only when the triangles use it an odd
    /// number of times), so a tessellation diagonal shared by two triangles of
    /// one face is never drawn.
    Mesh(Arc<Mesh>),
    /// Filled mesh that deliberately omits the wireframe overlay entirely.
    ///
    /// **This variant is the text-glyph display class.** Only standard and vendor
    /// text shaping emit it (a triangulated font glyph), and the overlay —
    /// including the surface boundary a plain [`DisplayPrimitive::Mesh`] draws —
    /// is omitted because a glyph is defined by its shaped outline, so any extra
    /// wireframe would only expose its tessellation. In the render batch that
    /// becomes `RenderTopology::Mesh` with a non-empty index list, empty
    /// `edges`, and `RenderBatch::text_glyph` set, which is exactly what the
    /// renderer uses for its navigation-time text LOD
    /// (`RenderBatch::is_text_glyph`). Do not use it for general "mesh without a
    /// wireframe" work: that would silently classify the geometry as text and
    /// hide it during camera motion.
    MeshWithoutEdgeOverlay(Arc<Mesh>),
    /// A filled triangle mesh plus the **stored** display edges beside it.
    ///
    /// Only a `SemanticGeometry::Body3d` emits this: `edges` is the body display
    /// cache's own boundary/feature edge set, flattened into independent endpoint
    /// pairs (two consecutive points are one segment, the same pairing rule as
    /// [`DisplayPrimitive::LineSegments`]). It is **not** a polyline list —
    /// adjacent pairs are never joined.
    ///
    /// These stored edges are the body's wireframe source: the scene fills
    /// `RenderBatch::edges` from them instead of re-deriving an overlay from the
    /// triangle topology (internal tessellation diagonals are not real edges),
    /// and the renderer draws them. Use plain [`DisplayPrimitive::Mesh`] when a
    /// mesh has no stored edges; it draws the mesh's own surface boundary (the
    /// odd-use edges), never the tessellation.
    MeshWithStoredEdges {
        mesh: Arc<Mesh>,
        edges: Arc<[Point3]>,
        /// Whether a consumer may derive a triangle-edge overlay when `edges`
        /// is empty.
        ///
        /// `true` is the legacy/defensive behaviour (a hand-built fragment with
        /// no stored segment still gets the surface-boundary overlay). A
        /// **softened** body sets `false`: when every stored edge is softened
        /// away the body must draw its fill with no hard edges, not a
        /// tessellation-derived wireframe.
        derive_when_empty: bool,
    },
    Text {
        text: String,
        origin: Point3,
        font: ResourceKey,
        height: f64,
    },
    Image {
        resource: ResourceKey,
        transform: Transform3,
        /// `None` while the whole image is drawn through its unit-square
        /// `transform`. `Some` when the image is bounded by an entity clip
        /// and/or a viewport cut: a **convex** polygon (paper-space positions for
        /// a viewport cut, world space otherwise) with per-vertex texture
        /// coordinates, so only the visible texture region is mapped and its
        /// UVs are interpolated at the new vertices.
        ///
        /// Convexity is part of the contract because the renderer triangulates
        /// this list as a triangle fan. A concave `IMAGECLIP` boundary is
        /// therefore not carried here: the provider ear-clips it and emits one
        /// `Image` fragment per convex piece, so the fan stays exact and the
        /// union of the fragments is the clip's visible region.
        clip: Option<Arc<[ImageVertex]>>,
        /// Display-only brightness/contrast/fade/monochrome transfer, carried
        /// verbatim from the entity so the renderer can apply it without reading
        /// the database.
        adjust: ImageAdjust,
    },
    Instance {
        block: BlockId,
        transform: Transform3,
    },
    /// An erasing mask (DXF `WIPEOUT`): a **colourless** closed world-space
    /// boundary polygon whose interior (or, when `inverted`, exterior) hides
    /// everything painted beneath it.
    ///
    /// It carries no colour because "the background" belongs to the renderer
    /// (`cad-representation` stays GPU/host independent) and no depth because the
    /// mask pass paints last with `depth_compare: Always` (see
    /// `docs/adr/0022-wipeout-mask-rendering.md`). The renderer fills the region
    /// with its own clear colour, tessellating concave boundaries with the same
    /// even-odd fill solid HATCH uses.
    ///
    /// `inverted` mirrors the DXF clip mode (Inside = mask the outside). The
    /// renderer expresses the complement without a stencil: it adds a
    /// viewport-covering ring to the same even-odd fill, so points inside
    /// `boundary` are covered twice and stay visible.
    Mask {
        boundary: Arc<[Point3]>,
        inverted: bool,
        /// Whether the mask also draws its boundary frame (`WIPEOUTFRAME`
        /// 1/2). The fill always draws; this only adds the closed boundary
        /// outline. Set from [`RepresentationContext::wipeout_frames`].
        frame: bool,
    },
}
/// The named completeness reason for a WIPEOUT whose boundary cannot be filled
/// (fewer than three vertices).
pub const MASK_BOUNDARY_DEGENERATE: &str =
    "wipeout mask boundary has fewer than three vertices; the mask fill is not drawn";
impl DisplayPrimitive {
    /// Apply `transform` to a primitive's world-space geometry.
    pub fn transformed(&self, transform: &Transform3) -> DisplayPrimitive {
        match self {
            DisplayPrimitive::Lines(points) => DisplayPrimitive::Lines(Arc::from(
                points
                    .iter()
                    .map(|p| transform.apply_point(*p))
                    .collect::<Vec<Point3>>()
                    .into_boxed_slice(),
            )),
            DisplayPrimitive::LineSegments(points) => DisplayPrimitive::LineSegments(Arc::from(
                points
                    .iter()
                    .map(|p| transform.apply_point(*p))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )),
            DisplayPrimitive::Points(points) => DisplayPrimitive::Points(Arc::from(
                points
                    .iter()
                    .map(|p| transform.apply_point(*p))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )),
            // An affine map sends `center + major*cos t + minor*sin t` to
            // `(M*center + c) + (M*major)*cos t + (M*minor)*sin t`: the angles
            // pass through unchanged, only the center and semi-diameters move.
            DisplayPrimitive::Conic(conic) => DisplayPrimitive::Conic(Arc::new(ConicSegment {
                center: transform.apply_point(conic.center),
                major: transform.apply_vector(conic.major),
                minor: transform.apply_vector(conic.minor),
                start: conic.start,
                sweep: conic.sweep,
                full: conic.full,
            })),
            DisplayPrimitive::Mesh(mesh) => {
                DisplayPrimitive::Mesh(Arc::new(transform_mesh(mesh, transform)))
            }
            DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
                DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(transform_mesh(mesh, transform)))
            }
            // Both halves are world-space geometry: the mesh is transformed as
            // usual and every stored edge endpoint moves through the same map.
            DisplayPrimitive::MeshWithStoredEdges {
                mesh,
                edges,
                derive_when_empty,
            } => DisplayPrimitive::MeshWithStoredEdges {
                mesh: Arc::new(transform_mesh(mesh, transform)),
                edges: Arc::from(
                    edges
                        .iter()
                        .map(|point| transform.apply_point(*point))
                        .collect::<Vec<Point3>>()
                        .into_boxed_slice(),
                ),
                derive_when_empty: *derive_when_empty,
            },
            DisplayPrimitive::Text {
                text,
                origin,
                font,
                height,
            } => DisplayPrimitive::Text {
                text: text.clone(),
                origin: transform.apply_point(*origin),
                font: font.clone(),
                height: (height * transform_scale(transform)).abs(),
            },
            DisplayPrimitive::Image {
                resource,
                transform: local,
                clip,
                adjust,
            } => DisplayPrimitive::Image {
                resource: resource.clone(),
                transform: transform.matrix_mul(local),
                clip: clip.as_ref().map(|vertices| {
                    Arc::from(
                        vertices
                            .iter()
                            .map(|vertex| ImageVertex {
                                position: transform.apply_point(vertex.position),
                                uv: vertex.uv,
                            })
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    )
                }),
                // The adjustment is display-only and view-independent.
                adjust: *adjust,
            },
            DisplayPrimitive::Instance {
                block,
                transform: local,
            } => DisplayPrimitive::Instance {
                block: *block,
                transform: transform.matrix_mul(local),
            },
            // A mask boundary is a world-space polygon: the affine map is applied
            // per vertex. The fill is derived from these vertices by the
            // renderer, so no other state changes (`inverted` is view-independent).
            DisplayPrimitive::Mask {
                boundary,
                inverted,
                frame,
            } => DisplayPrimitive::Mask {
                boundary: Arc::from(
                    boundary
                        .iter()
                        .map(|p| transform.apply_point(*p))
                        .collect::<Vec<Point3>>()
                        .into_boxed_slice(),
                ),
                inverted: *inverted,
                frame: *frame,
            },
        }
    }
}
