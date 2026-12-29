//! Geometry collection and orthographic projection for `MAKE2D`.
//!
//! The command works from the stored display cache, never from a second kernel
//! evaluation: body display meshes provide occlusion triangles, stored
//! `BodyDisplay.edges` and mesh crease/silhouette edges provide candidate
//! curves, and ordinary curve entities are tessellated with the shared
//! `cad-geometry` sampler. This is the same data the renderer draws, so a
//! `MAKE2D` result is reproducible from the `.ymodel` without the source file.

use std::collections::HashMap;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{Body3d, Mesh, Point3, SemanticGeometry, SpaceId};
use cad_geometry::{tessellate_geometry, TessellationParams};

/// A crease is where adjacent face normals differ by more than roughly 20°.
const CREASE_COS: f64 = 0.94;
const SILHOUETTE_EPS: f64 = 1.0e-9;

type EdgeKey = [u64; 6];
type Segment = (Point3, Point3);
type EdgeFaces = HashMap<EdgeKey, (Point3, Point3, Vec<Point3>)>;

/// One orthographic view frame.
///
/// `axis`/`viewer` define the eye side and the cutting coordinate: the viewer
/// sits at `+viewer * infinity` on `axis`. `u`/`v` are the paper axes and
/// `direction` is the unit model→viewer/depth direction. For the six
/// axis-aligned `from_direction` frames `direction` is exactly
/// `viewer * axis` and `axis`/`viewer` stay meaningful for `MAKE2D` section
/// clipping. Axonometric frames (`from_view_rotation`/`from_rows`) only use
/// `u`/`v`/`direction`; `axis`/`viewer` are placeholders and the axis-aligned
/// `coordinate`/`cut_depth`/`world_point` helpers are not meaningful for them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ViewAxes {
    pub axis: usize,
    pub viewer: f64,
    pub u: [f64; 3],
    pub v: [f64; 3],
    /// Direction from the model towards the viewer; also the depth gradient.
    pub direction: [f64; 3],
}

impl ViewAxes {
    /// Parse one stable direction token. `TOP` is the plan view; the other five
    /// match `DRAWVIEW`'s vocabulary.
    pub(crate) fn from_direction(direction: &str) -> Option<Self> {
        let (axis, viewer, u, v) = match direction {
            "TOP" => (2, 1.0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            "BOTTOM" => (2, -1.0, [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            "FRONT" => (1, -1.0, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            "BACK" => (1, 1.0, [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            "RIGHT" => (0, 1.0, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            "LEFT" => (0, -1.0, [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
            _ => return None,
        };
        let mut direction = [0.0; 3];
        direction[axis] = viewer;
        Some(ViewAxes {
            axis,
            viewer,
            u,
            v,
            direction,
        })
    }

    /// Build a frame from the `DRAWVIEW` rotation rows for an axonometric
    /// direction (`ISO`, `DIMETRIC`, `TRIMETRIC`): `u` is paper x (row 0),
    /// `v` is paper y (row 1) and `direction` is the depth/sight row (row 2)
    /// of `projection_rotation`. The six axis-aligned views keep
    /// `from_direction` so their `axis`/`viewer` and `MAKE2D` clipping stay
    /// unchanged.
    pub(crate) fn from_view_rotation(direction: &str) -> Option<Self> {
        if !matches!(direction, "ISO" | "DIMETRIC" | "TRIMETRIC") {
            return None;
        }
        let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)?;
        let m = rotation.matrix;
        Some(Self::from_rows(
            [m[0][0], m[0][1], m[0][2]],
            [m[1][0], m[1][1], m[1][2]],
            [m[2][0], m[2][1], m[2][2]],
        ))
    }

    /// Build an arbitrary orthonormal view frame from explicit paper axes and
    /// the model→viewer sight/depth direction. `axis`/`viewer` are placeholders
    /// because only `u`/`v`/`direction` define this frame.
    pub(crate) fn from_rows(u: [f64; 3], v: [f64; 3], direction: [f64; 3]) -> Self {
        ViewAxes {
            axis: 0,
            viewer: 0.0,
            u,
            v,
            direction,
        }
    }

    pub(crate) fn coordinate(&self, point: Point3) -> f64 {
        match self.axis {
            0 => point.x,
            1 => point.y,
            _ => point.z,
        }
    }

    /// Direction from the model towards the viewer.
    pub(crate) fn view_dir(&self) -> [f64; 3] {
        self.direction
    }

    /// Depth used by hidden-line removal: larger is closer to the viewer.
    pub(crate) fn depth(&self, point: Point3) -> f64 {
        dot(self.direction, point)
    }

    /// Project to paper coordinates. No recentering: the result keeps model
    /// coordinates on the chosen plane, so it can be compared with the source.
    pub(crate) fn project(&self, point: Point3) -> [f64; 2] {
        [dot(self.u, point), dot(self.v, point)]
    }

    pub(crate) fn cut_depth(&self, cut: f64) -> f64 {
        self.viewer * cut
    }

    /// Map a paper point back to the plane at `coordinate` on the view axis.
    ///
    /// `u`/`v` have no component on that axis, so the result is a true flat
    /// drawing parallel to the projection plane. `MAKE2D` uses a plane just
    /// outside the model (or the section plane) so the result is not buried
    /// inside the source geometry.
    pub(crate) fn world_point(&self, paper: [f64; 2], coordinate: f64) -> Point3 {
        let mut point = Point3 {
            x: self.u[0] * paper[0] + self.v[0] * paper[1],
            y: self.u[1] * paper[0] + self.v[1] * paper[1],
            z: self.u[2] * paper[0] + self.v[2] * paper[1],
        };
        match self.axis {
            0 => point.x = coordinate,
            1 => point.y = coordinate,
            _ => point.z = coordinate,
        }
        point
    }
}

fn dot(axis: [f64; 3], point: Point3) -> f64 {
    axis[0] * point.x + axis[1] * point.y + axis[2] * point.z
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn length(point: Point3) -> f64 {
    point.x.hypot(point.y).hypot(point.z)
}

fn dot3(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn lerp(a: Point3, b: Point3, t: f64) -> Point3 {
    Point3 {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
    }
}

/// Everything `MAKE2D` can project from one document.
pub(crate) struct Scene {
    /// Occlusion triangles in world space.
    pub triangles: Vec<[Point3; 3]>,
    /// Candidate visible/hidden curve segments, de-duplicated.
    pub edges: Vec<Segment>,
    /// `INSERT` block references seen but not traversed (reported on settle).
    pub insert_references: usize,
}

/// Collect display triangles and candidate edges from one drawing.
///
/// `progress(done, total)` is called at bounded intervals (and with the final
/// total); `cancelled` is polled at the same points. `None` means the caller
/// cancelled and no partial scene may be used.
pub(crate) fn collect(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Scene> {
    collect_filtered(drawing, axes, |_| true, progress, cancelled)
}

/// [`collect`] restricted to the model-space entities accepted by `include`.
/// The caller uses this to keep drawing-copy layers (`VIEW_*` etc.) out of a
/// projection while leaving `MAKE2D`'s historical all-model scan untouched.
pub(crate) fn collect_filtered(
    drawing: &DrawingDatabase,
    axes: &ViewAxes,
    include: impl Fn(&DbEntity) -> bool,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<Scene> {
    let params = TessellationParams {
        tolerance: 0.001,
        max_segments: 2048,
        min_segments: 8,
    };
    let view = axes.view_dir();
    let view_point = Point3 {
        x: view[0],
        y: view[1],
        z: view[2],
    };
    let mut scene = Scene {
        triangles: Vec::new(),
        edges: Vec::new(),
        insert_references: 0,
    };
    let mut seen: HashMap<EdgeKey, Segment> = HashMap::new();
    let total = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Model && include(entity))
        .count() as u64;
    progress(0, total);
    for (scanned, entity) in drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Model && include(entity))
        .enumerate()
    {
        // A bounded cancellation/progress interval: the callback itself is
        // cheap, and a long scan must not leave the host waiting for the end.
        if scanned % 256 == 0 {
            if cancelled() {
                return None;
            }
            progress(scanned as u64, total);
        }
        match &entity.geometry {
            SemanticGeometry::Body3d(body) => {
                collect_body(body, view_point, &mut scene, &mut seen);
            }
            SemanticGeometry::Mesh(mesh) => {
                collect_mesh(
                    mesh,
                    view_point,
                    &mut scene.triangles,
                    &mut scene.edges,
                    &mut seen,
                );
            }
            SemanticGeometry::Insert { .. } => scene.insert_references += 1,
            SemanticGeometry::Line { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Circle { .. }
            | SemanticGeometry::Arc { .. }
            | SemanticGeometry::Ellipse { .. }
            | SemanticGeometry::Spline { .. } => {
                let points = tessellate_geometry(&entity.geometry, params);
                add_polyline(&points, &mut scene.edges, &mut seen);
            }
            _ => {}
        }
    }
    if cancelled() {
        return None;
    }
    progress(total, total);
    Some(scene)
}

fn collect_body(
    body: &Body3d,
    view: Point3,
    scene: &mut Scene,
    seen: &mut HashMap<EdgeKey, Segment>,
) {
    collect_mesh(
        &body.display.mesh,
        view,
        &mut scene.triangles,
        &mut scene.edges,
        seen,
    );
    for edge in &body.display.edges {
        add_polyline(edge, &mut scene.edges, seen);
    }
}

fn collect_mesh(
    mesh: &Mesh,
    view: Point3,
    triangles: &mut Vec<[Point3; 3]>,
    edges: &mut Vec<Segment>,
    seen: &mut HashMap<EdgeKey, Segment>,
) {
    for triangle in &mesh.triangles {
        let (Some(a), Some(b), Some(c)) = (
            mesh.vertices.get(triangle[0] as usize).copied(),
            mesh.vertices.get(triangle[1] as usize).copied(),
            mesh.vertices.get(triangle[2] as usize).copied(),
        ) else {
            continue;
        };
        triangles.push([a, b, c]);
    }
    // A mesh face's boundary is either a real boundary edge or a crease. The
    // triangulation's internal coplanar diagonals are suppressed; silhouette
    // edges of a smooth surface are kept because one adjacent face turns away
    // from the viewer.
    let mut faces: EdgeFaces = HashMap::new();
    for triangle in &mesh.triangles {
        let (Some(a), Some(b), Some(c)) = (
            mesh.vertices.get(triangle[0] as usize).copied(),
            mesh.vertices.get(triangle[1] as usize).copied(),
            mesh.vertices.get(triangle[2] as usize).copied(),
        ) else {
            continue;
        };
        let normal = cross(sub(b, a), sub(c, a));
        let normal = if length(normal) > 1.0e-12 {
            Some(Point3 {
                x: normal.x / length(normal),
                y: normal.y / length(normal),
                z: normal.z / length(normal),
            })
        } else {
            None
        };
        for (start, end) in [(a, b), (b, c), (c, a)] {
            let key = edge_key(start, end);
            let entry = faces.entry(key).or_insert((start, end, Vec::new()));
            if let Some(normal) = normal {
                entry.2.push(normal);
            }
        }
    }
    for (_, (a, b, normals)) in faces {
        let keep = match normals.len() {
            0 => true,
            1 => true,
            _ => {
                let crease = normals
                    .windows(2)
                    .any(|pair| dot3(pair[0], pair[1]) < CREASE_COS);
                let front = normals
                    .iter()
                    .any(|normal| dot3(*normal, view) > SILHOUETTE_EPS);
                let back = normals
                    .iter()
                    .any(|normal| dot3(*normal, view) < -SILHOUETTE_EPS);
                crease || (front && back)
            }
        };
        if keep {
            add_segment(a, b, edges, seen);
        }
    }
}

fn add_polyline(points: &[Point3], edges: &mut Vec<Segment>, seen: &mut HashMap<EdgeKey, Segment>) {
    for pair in points.windows(2) {
        add_segment(pair[0], pair[1], edges, seen);
    }
}

fn add_segment(
    a: Point3,
    b: Point3,
    edges: &mut Vec<Segment>,
    seen: &mut HashMap<EdgeKey, Segment>,
) {
    if length(sub(b, a)) <= 1.0e-12 {
        return;
    }
    let key = edge_key(a, b);
    if seen.insert(key, (a, b)).is_none() {
        edges.push((a, b));
    }
}

fn edge_key(a: Point3, b: Point3) -> EdgeKey {
    let key = |point: Point3| {
        [
            canonical_bits(point.x),
            canonical_bits(point.y),
            canonical_bits(point.z),
        ]
    };
    let (ka, kb) = (key(a), key(b));
    if ka <= kb {
        [ka[0], ka[1], ka[2], kb[0], kb[1], kb[2]]
    } else {
        [kb[0], kb[1], kb[2], ka[0], ka[1], ka[2]]
    }
}

fn canonical_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}

/// Clip one triangle to the kept half-space and triangulate the result.
pub(crate) fn clip_triangle(
    triangle: [Point3; 3],
    axes: &ViewAxes,
    cut_depth: f64,
) -> Vec<[Point3; 3]> {
    let mut polygon: Vec<Point3> = triangle.to_vec();
    let mut output: Vec<Point3> = Vec::with_capacity(4);
    for index in 0..polygon.len() {
        let current = polygon[index];
        let next = polygon[(index + 1) % polygon.len()];
        let current_depth = axes.depth(current);
        let next_depth = axes.depth(next);
        let current_inside = current_depth <= cut_depth;
        let next_inside = next_depth <= cut_depth;
        if current_inside {
            output.push(current);
        }
        if current_inside != next_inside {
            let denominator = next_depth - current_depth;
            if denominator.abs() > f64::EPSILON {
                let t = (cut_depth - current_depth) / denominator;
                output.push(lerp(current, next, t.clamp(0.0, 1.0)));
            }
        }
    }
    polygon.clear();
    if output.len() < 3 {
        return Vec::new();
    }
    let mut triangles = Vec::with_capacity(output.len() - 2);
    for index in 1..output.len() - 1 {
        triangles.push([output[0], output[index], output[index + 1]]);
    }
    triangles
}

/// Clip one polyline to the kept half-space, returning zero or more runs.
pub(crate) fn clip_polyline(
    points: &[Point3],
    axes: &ViewAxes,
    cut_depth: f64,
) -> Vec<Vec<Point3>> {
    let mut runs = Vec::new();
    let mut current: Vec<Point3> = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let da = axes.depth(a);
        let db = axes.depth(b);
        let a_inside = da <= cut_depth;
        let b_inside = db <= cut_depth;
        match (a_inside, b_inside) {
            (true, true) => {
                if current.is_empty() {
                    current.push(a);
                }
                current.push(b);
            }
            (true, false) => {
                if current.is_empty() {
                    current.push(a);
                }
                let t = (cut_depth - da) / (db - da);
                current.push(lerp(a, b, t.clamp(0.0, 1.0)));
                if current.len() >= 2 {
                    runs.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
            }
            (false, true) => {
                current.clear();
                let t = (cut_depth - da) / (db - da);
                current.push(lerp(a, b, t.clamp(0.0, 1.0)));
                current.push(b);
            }
            (false, false) => {
                if current.len() >= 2 {
                    runs.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
            }
        }
    }
    if current.len() >= 2 {
        runs.push(current);
    }
    runs
}

/// Intersection segments between triangles and the cut plane.
pub(crate) fn section_segments(
    triangles: &[[Point3; 3]],
    axes: &ViewAxes,
    cut_depth: f64,
    tolerance: f64,
) -> Vec<Segment> {
    let mut segments = Vec::new();
    for triangle in triangles {
        let depths = [
            axes.depth(triangle[0]) - cut_depth,
            axes.depth(triangle[1]) - cut_depth,
            axes.depth(triangle[2]) - cut_depth,
        ];
        if depths.iter().all(|depth| depth.abs() <= tolerance) {
            continue;
        }
        if depths.iter().all(|depth| *depth > tolerance)
            || depths.iter().all(|depth| *depth < -tolerance)
        {
            continue;
        }
        let mut points: Vec<Point3> = Vec::with_capacity(3);
        for (index, next) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (triangle[index], triangle[next]);
            let (da, db) = (depths[index], depths[next]);
            let straddles = (da <= 0.0 && db >= 0.0) || (da >= 0.0 && db <= 0.0);
            if straddles && (db - da).abs() > f64::EPSILON {
                let t = (-da / (db - da)).clamp(0.0, 1.0);
                let point = lerp(a, b, t);
                if points
                    .iter()
                    .all(|existing| length(sub(*existing, point)) > tolerance)
                {
                    points.push(point);
                }
            }
        }
        if points.len() == 2 {
            segments.push((points[0], points[1]));
        }
    }
    segments
}
