#![allow(unused_imports, unused_macros)]
use super::*;

/// A polyline through already-world-space points.
pub(crate) fn polyline_semantics(points: Vec<Point3>, closed: bool) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points,
        bulges: Vec::new(),
        closed,
        width: 0.0,
    }
}
/// Build a triangle mesh, dropping degenerate/out-of-range faces.
pub(crate) fn triangle_mesh(vertices: Vec<Point3>, faces: &[Vec<usize>]) -> SemanticGeometry {
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    for face in faces {
        let mut fan = face
            .iter()
            .copied()
            .filter(|index| *index < vertices.len())
            .collect::<Vec<_>>();
        fan.dedup();
        if fan.len() < 3 {
            continue;
        }
        for i in 1..fan.len() - 1 {
            triangles.push([fan[0] as u32, fan[i] as u32, fan[i + 1] as u32]);
        }
    }
    SemanticGeometry::Mesh(Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    })
}
pub(crate) fn polyface_index(raw: i16, len: usize) -> Option<usize> {
    if raw == 0 {
        return None;
    }
    // Polyface indices are 1-based; a negative value marks an invisible edge.
    let index = (raw.unsigned_abs() as usize).checked_sub(1)?;
    (index < len).then_some(index)
}
/// The named reasons a POLYFACE MESH is only `Partial`.
///
/// The display keeps only the vertex positions and the face topology. Face
/// colour, the polyline flags / surface smoothing / extrusion, and the
/// per-vertex curve-fitting data have no home in [`SemanticGeometry::Mesh`];
/// worse, [`polyface_index`] takes `unsigned_abs`, so the negative-index
/// "invisible edge" flag is erased and an edge the drawing marks hidden is
/// still drawn. The dispatch site reports each reason once per import.
pub(crate) const POLYFACE_MESH_UNMODELLED: [&str; 4] = [
    "polyface mesh: face-edge visibility (a negative face index marks an invisible \
     edge) is not honoured, so hidden edges are drawn",
    "polyface mesh: per-face colour is not applied",
    "polyface mesh: flags, smooth_surface, normal, elevation and thickness are not applied",
    "polyface mesh: per-vertex bulge, start/end width and id are ignored",
];
pub(crate) fn polyface_mesh_semantics(m: &acadrust::entities::PolyfaceMesh) -> SemanticGeometry {
    let vertices: Vec<Point3> = m.vertices.iter().map(|v| p3(v.location)).collect();
    let len = vertices.len();
    let faces: Vec<Vec<usize>> = m
        .faces
        .iter()
        .map(|face| {
            [face.index1, face.index2, face.index3, face.index4]
                .into_iter()
                .filter_map(|raw| polyface_index(raw, len))
                .collect()
        })
        .collect();
    triangle_mesh(vertices, &faces)
}
/// The named reasons a POLYGON MESH is only `Partial`.
///
/// The M x N grid is triangulated from the stored vertices, so a mesh closed in
/// M or N is left open, and the surface-smoothing definition (which would
/// displace the grid) is not evaluated. Elevation/normal are dropped too. The
/// dispatch site reports each reason once per import.
pub(crate) const POLYGON_MESH_UNMODELLED: [&str; 3] = [
    "polygon mesh: CLOSED_M/CLOSED_N are ignored, so a mesh closed in M or N is not \
     stitched closed",
    "polygon mesh: smooth_type and m_smooth_density/n_smooth_density are ignored, so a \
     smoothed mesh is drawn as the flat M x N grid",
    "polygon mesh: elevation and normal are not applied",
];
pub(crate) fn polygon_mesh_semantics(
    m: &acadrust::entities::PolygonMeshEntity,
) -> SemanticGeometry {
    let vertices: Vec<Point3> = m.vertices.iter().map(|v| p3(v.location)).collect();
    let columns = m.m_vertex_count.max(0) as usize;
    let rows = m.n_vertex_count.max(0) as usize;
    let mut faces: Vec<Vec<usize>> = Vec::new();
    if columns >= 2 && rows >= 2 && vertices.len() >= columns * rows {
        for row in 0..rows - 1 {
            for column in 0..columns - 1 {
                let a = row * columns + column;
                let b = a + 1;
                let c = a + columns + 1;
                let d = a + columns;
                faces.push(vec![a, b, c, d]);
            }
        }
    }
    triangle_mesh(vertices, &faces)
}
/// The named reasons a SUBD MESH is only `Partial`.
///
/// The base control cage is triangulated; `subdivision_level` is ignored, so a
/// smoothed subdivision surface is drawn as its unsmoothed cage. Crease levels
/// (entity `blend_crease` plus per-edge `edges[].crease`) and the version /
/// override bookkeeping are dropped as well. The dispatch site reports each
/// reason once per import.
pub(crate) const SUBD_MESH_UNMODELLED: [&str; 3] = [
    "subd mesh: subdivision_level is ignored, so the base cage is drawn rather than the \
     smoothed subdivision surface",
    "subd mesh: blend_crease and the per-edge edges[].crease values are ignored, so \
     creases are not honoured",
    "subd mesh: version and override_option are not applied",
];
pub(crate) fn subd_mesh_semantics(m: &acadrust::entities::Mesh) -> SemanticGeometry {
    let vertices: Vec<Point3> = m.vertices.iter().map(|v| p3(*v)).collect();
    let faces: Vec<Vec<usize>> = m.faces.iter().map(|face| face.vertices.clone()).collect();
    triangle_mesh(vertices, &faces)
}
/// A WIPEOUT's clip boundary as the modelled [`SemanticGeometry::Mask`].
///
/// `boundary` is the world-space closed loop (the same construction as before:
/// `insertion + u*x + v*y` from the clip vertices, else the size corners) and
/// `inverted` mirrors the DXF clip mode.
///
/// Both fill modes are rendered: `cad-representation` maps the mask to its
/// colourless `Mask` primitive (carrying `inverted`) and the renderer fills
/// either the boundary or its complement in a final pass with the clear colour
/// (ADR 0022 C1/C2). The complement adds a viewport-covering ring to the same
/// even-odd fill, so it needs no stencil.
///
/// The brightness/contrast/fade and clipping flags are still not applied, so this
/// stays `Partial`.
pub(crate) fn wipeout_semantics(
    w: &acadrust::entities::Wipeout,
) -> (SemanticGeometry, Completeness) {
    let origin = p3(w.insertion_point);
    let u = p3(w.u_vector);
    let v = p3(w.v_vector);
    let mut boundary: Vec<Point3> = w
        .clip_boundary_vertices
        .iter()
        .map(|p| {
            cad_geometry::add(
                origin,
                cad_geometry::add(cad_geometry::scale(u, p.x), cad_geometry::scale(v, p.y)),
            )
        })
        .collect();
    if boundary.len() < 3 {
        boundary = vec![
            origin,
            cad_geometry::add(origin, cad_geometry::scale(u, w.size.x)),
            cad_geometry::add(
                origin,
                cad_geometry::add(
                    cad_geometry::scale(u, w.size.x),
                    cad_geometry::scale(v, w.size.y),
                ),
            ),
            cad_geometry::add(origin, cad_geometry::scale(v, w.size.y)),
        ];
    }
    let inverted = w.clip_mode == acadrust::entities::WipeoutClipMode::Inside;
    // Both fill modes are rendered (ADR 0022 C1/C2), so the only remaining gap
    // is the unapplied WIPEOUT display attributes.
    (
        SemanticGeometry::Mask { boundary, inverted },
        Completeness::Partial(vec![
            "wipeout mask: brightness/contrast/fade and clipping_enabled are ignored".into(),
        ]),
    )
}
/// A paper-space VIEWPORT's own border rectangle. The viewport's model content
/// is assembled by the plot path, not here; the border is drawable geometry.
///
/// This is the frame of an *unclipped* viewport. [`viewport_frame_semantics`] is
/// what the dispatch site calls, because a `VPCLIP` viewport's drawn frame is its
/// clip boundary, not this rectangle.
pub(crate) fn viewport_semantics(v: &acadrust::entities::Viewport) -> SemanticGeometry {
    let c = p3(v.center);
    let hw = v.width.abs() / 2.0;
    let hh = v.height.abs() / 2.0;
    polyline_semantics(
        vec![
            Point3 {
                x: c.x - hw,
                y: c.y - hh,
                z: c.z,
            },
            Point3 {
                x: c.x + hw,
                y: c.y - hh,
                z: c.z,
            },
            Point3 {
                x: c.x + hw,
                y: c.y + hh,
                z: c.z,
            },
            Point3 {
                x: c.x - hw,
                y: c.y + hh,
                z: c.z,
            },
        ],
        true,
    )
}
/// The drawn frame of a paper-space VIEWPORT: the clip boundary the file carries,
/// or its own rectangle when it has none.
///
/// VPCLIP makes the boundary the visible frame, so drawing the full rectangle
/// would show a frame the file does not have. A boundary that cannot be
/// represented keeps the rectangle frame — the viewport still exists — but the
/// capability row is `Partial` with the named refusal instead of a false
/// `Complete`.
pub(crate) fn viewport_frame_semantics(
    v: &acadrust::entities::Viewport,
    acad: &acadrust::CadDocument,
) -> (SemanticGeometry, Completeness) {
    match read_clip_boundary(v, acad) {
        ClipBoundary::ViewportRectangle => (viewport_semantics(v), Completeness::Complete),
        ClipBoundary::Area(points) => (polyline_semantics(points, true), Completeness::Complete),
        ClipBoundary::Refused(refusal) => (
            viewport_semantics(v),
            Completeness::Partial(vec![refusal.reason()]),
        ),
    }
}
/// A geometric TOLERANCE: a frame rectangle plus the (font-dependent) text.
///
/// The sizes follow the entity's own stored R13/R14 values (`text_height` /
/// `dimension_gap`) when it has them. Every R2000+ DWG and every DXF stores
/// none (acadrust 0.7.0 leaves both 0), so there the row height is the
/// resolved DIMSTYLE's `DIMTXT * DIMSCALE` and the spacing is `DIMGAP *
/// DIMSCALE`, with the entity's DSTYLE overrides already applied. Only a
/// tolerance whose style cannot be resolved at all falls back to acadrust's
/// 0.18 text height and 0.09 gap. The frame pads the widest `^J`-separated
/// line by one gap on each side and gives each line 1.6 row heights, so a
/// multi-line feature-control frame is not sized as a single line.
///
/// The width is still an estimate (the exact extent needs shaped glyph
/// metrics) and stays `Partial` at the call site. Returns the frame geometry,
/// its width and height, and the text height and gap it was sized from, so
/// the caller models the same text height and reports both sizes.
pub(crate) fn tolerance_frame(
    t: &acadrust::entities::Tolerance,
    style: Option<&DimensionStyleValues>,
) -> (SemanticGeometry, f64, f64, f64, f64) {
    let origin = p3(t.insertion_point);
    let height = if t.text_height.is_finite() && t.text_height > 0.0 {
        t.text_height
    } else {
        style
            .map(|style| style.text_height)
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(0.18)
    };
    let gap = if t.dimension_gap.is_finite() && t.dimension_gap > 0.0 {
        t.dimension_gap
    } else {
        style
            .map(|style| style.text_gap)
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(0.09)
    };
    let lines = t.text_lines();
    let line_count = lines.len().max(1);
    let widest = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0)
        .max(1);
    let frame_height = height * 1.6 * line_count as f64;
    let frame_width = (widest as f64) * height * 0.62 + 2.0 * gap;
    let direction = cad_geometry::normalize(p3(t.direction));
    let angle = direction.y.atan2(direction.x);
    let ux = Point3 {
        x: angle.cos(),
        y: angle.sin(),
        z: 0.0,
    };
    let uy = Point3 {
        x: -angle.sin(),
        y: angle.cos(),
        z: 0.0,
    };
    let corner = |u: f64, w: f64| {
        cad_geometry::add(
            origin,
            cad_geometry::add(cad_geometry::scale(ux, u), cad_geometry::scale(uy, w)),
        )
    };
    let mut points = vec![
        corner(0.0, 0.0),
        corner(frame_width, 0.0),
        corner(frame_width, frame_height),
        corner(0.0, frame_height),
    ];
    points.dedup();
    (
        polyline_semantics(points, true),
        frame_width,
        frame_height,
        height,
        gap,
    )
}
/// A RASTERIMAGE as a real [`SemanticGeometry::Image`].
///
/// The image is placed by `origin` and the per-pixel edge vectors `u`/`v`, with
/// `pixels` its `(width, height)` in pixels. `file` is a *logical* resource key
/// the host/representation resolves and sanitises; this importer never touches
/// the filesystem. `clip` maps the clip boundary when clipping is enabled.
///
/// The texture is decoded by the host/representation, not here, so the result
/// is `Partial`: the representation builds the fallback frame when the texture
/// is unavailable. The four-corner frame is therefore *not* returned as the
/// geometry.
pub(crate) fn raster_image_semantics(
    img: &acadrust::entities::RasterImage,
) -> (SemanticGeometry, Completeness) {
    let origin = p3(img.insertion_point);
    let u = p3(img.u_vector);
    let v = p3(img.v_vector);
    let file = if img.file_path.trim().is_empty() {
        None
    } else {
        Some(img.file_path.clone())
    };
    let clip = if img.clipping_enabled {
        Some(ImageClip {
            vertices: img
                .clip_boundary
                .vertices
                .iter()
                .map(|p| [p.x, p.y])
                .collect(),
            inside: img.clip_boundary.clip_mode == acadrust::entities::ClipMode::Inside,
        })
    } else {
        None
    };
    let visible = img
        .flags
        .contains(acadrust::entities::ImageDisplayFlags::SHOW_IMAGE);
    // `brightness`/`contrast`/`fade` are the DXF 281/282/283 percentages and
    // map one-to-one (acadrust stores them as the same 0..=100 `u8`). The
    // MONOCHROME display flag has **no acadrust field**, so it is imported as
    // `false` and the loss is declared in the completeness reasons below rather
    // than invented.
    let adjust = ImageAdjust {
        brightness: img.brightness,
        contrast: img.contrast,
        fade: img.fade,
        monochrome: false,
    };
    (
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels: [img.size.x, img.size.y],
            file,
            clip,
            visible,
            adjust,
        },
        Completeness::Partial(vec![
            "raster image texture is resolved by the host/representation; \
             the frame is the fallback when the texture is unavailable"
                .into(),
            "raster image monochrome display has no model field; imported as colour \
             (brightness/contrast/fade are mapped)"
                .into(),
        ]),
    )
}
/// Per-vertex travel directions for an MLINE: the stored direction, else the
/// neighbour chord (so a vertex with no direction still gets a usable normal).
pub(crate) fn mline_directions(m: &acadrust::entities::MLine) -> Vec<Point3> {
    let count = m.vertices.len();
    (0..count)
        .map(|i| {
            let given = cad_geometry::normalize(p3(m.vertices[i].direction));
            if cad_geometry::length(given) > 1e-9 {
                return given;
            }
            let prev = if i > 0 {
                p3(m.vertices[i - 1].position)
            } else {
                p3(m.vertices[i].position)
            };
            let next = if i + 1 < count {
                p3(m.vertices[i + 1].position)
            } else {
                p3(m.vertices[i].position)
            };
            cad_geometry::normalize(cad_geometry::sub(next, prev))
        })
        .collect()
}
