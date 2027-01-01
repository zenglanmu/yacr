//! Tessellation-based hidden-line removal for `MAKE2D`.
//!
//! Occlusion is resolved against the **same display triangles** the renderer
//! uses. A spatial grid of projected triangles answers "what is the nearest
//! surface at this paper point?"; a candidate edge is hidden where a triangle
//! lies strictly in front of it. Each source segment is sampled at a bounded
//! paper-space step, and consecutive samples with the same visibility become one
//! output polyline. This is not an analytic B-rep HLR: its boundary accuracy is
//! the sampling step, and a curved surface is only as accurate as its stored
//! tessellation. Both limits are reported by the command, never hidden.

use cad_domain::Point3;

use super::geom::ViewAxes;

const MAX_SAMPLES: usize = 1024;
const MIN_CELLS: usize = 8;
const MAX_CELLS: usize = 512;
const BARY_EPS: f64 = 1.0e-9;

#[derive(Debug, Clone, Copy)]
struct ProjectedTriangle {
    p: [[f64; 2]; 3],
    depth: [f64; 3],
    bbox: [f64; 4],
}

/// A uniform grid over the projected occlusion triangles.
pub(crate) struct Occluders {
    triangles: Vec<ProjectedTriangle>,
    cells: Vec<Vec<u32>>,
    min: [f64; 2],
    cell: [f64; 2],
    size: usize,
}

impl Occluders {
    pub(crate) fn new(triangles: &[[Point3; 3]], axes: &ViewAxes, extent: f64) -> Self {
        let area_eps = (extent * extent * 1.0e-14).max(1.0e-24);
        let mut projected: Vec<ProjectedTriangle> = Vec::new();
        for triangle in triangles {
            let p = [
                axes.project(triangle[0]),
                axes.project(triangle[1]),
                axes.project(triangle[2]),
            ];
            let area = cross2(
                [p[1][0] - p[0][0], p[1][1] - p[0][1]],
                [p[2][0] - p[0][0], p[2][1] - p[0][1]],
            )
            .abs();
            if !area.is_finite() || area <= area_eps {
                continue;
            }
            let depth = [
                axes.depth(triangle[0]),
                axes.depth(triangle[1]),
                axes.depth(triangle[2]),
            ];
            projected.push(ProjectedTriangle {
                p,
                depth,
                bbox: bbox_of(p),
            });
        }
        if projected.is_empty() {
            return Occluders {
                triangles: projected,
                cells: Vec::new(),
                min: [0.0, 0.0],
                cell: [1.0, 1.0],
                size: 0,
            };
        }
        let mut min = [f64::INFINITY, f64::INFINITY];
        let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
        for triangle in &projected {
            min[0] = min[0].min(triangle.bbox[0]);
            min[1] = min[1].min(triangle.bbox[1]);
            max[0] = max[0].max(triangle.bbox[2]);
            max[1] = max[1].max(triangle.bbox[3]);
        }
        let size = ((projected.len() as f64).sqrt() * 1.5).ceil() as usize;
        let size = size.clamp(MIN_CELLS, MAX_CELLS);
        let width = (max[0] - min[0]).max(extent * 1.0e-9).max(1.0e-12);
        let height = (max[1] - min[1]).max(extent * 1.0e-9).max(1.0e-12);
        let cell = [width / size as f64, height / size as f64];
        let mut cells: Vec<Vec<u32>> = vec![Vec::new(); size * size];
        for (index, triangle) in projected.iter().enumerate() {
            let (x0, y0) = cell_of(triangle.bbox[0], triangle.bbox[1], min, cell, size);
            let (x1, y1) = cell_of(triangle.bbox[2], triangle.bbox[3], min, cell, size);
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells[y * size + x].push(index as u32);
                }
            }
        }
        Occluders {
            triangles: projected,
            cells,
            min,
            cell,
            size,
        }
    }

    fn empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// The nearest stored surface depth at `point`, if the point is covered.
    fn front_depth(&self, point: [f64; 2]) -> Option<f64> {
        if self.empty() {
            return None;
        }
        let (x, y) = cell_of(point[0], point[1], self.min, self.cell, self.size);
        // Depth grows towards the viewer, so the closest stored surface is the
        // **maximum** depth at this paper point.
        let mut nearest: Option<f64> = None;
        for offset_x in -1..=1i32 {
            for offset_y in -1..=1i32 {
                let cx = x as i32 + offset_x;
                let cy = y as i32 + offset_y;
                if cx < 0 || cy < 0 || cx >= self.size as i32 || cy >= self.size as i32 {
                    continue;
                }
                for index in &self.cells[cy as usize * self.size + cx as usize] {
                    let triangle = &self.triangles[*index as usize];
                    if point[0] < triangle.bbox[0]
                        || point[0] > triangle.bbox[2]
                        || point[1] < triangle.bbox[1]
                        || point[1] > triangle.bbox[3]
                    {
                        continue;
                    }
                    if let Some(weights) = barycentric(point, triangle.p) {
                        let depth = weights[0] * triangle.depth[0]
                            + weights[1] * triangle.depth[1]
                            + weights[2] * triangle.depth[2];
                        nearest = Some(nearest.map_or(depth, |current| current.max(depth)));
                    }
                }
            }
        }
        nearest
    }

    fn visible(&self, paper: [f64; 2], depth: f64, epsilon: f64) -> bool {
        match self.front_depth(paper) {
            Some(front) => depth + epsilon >= front,
            None => true,
        }
    }
}

/// The visible and (optionally) hidden output runs, in paper coordinates.
pub(crate) struct HiddenLineOutput {
    pub visible: Vec<Vec<[f64; 2]>>,
    pub hidden: Vec<Vec<[f64; 2]>>,
}

/// How one whole exact edge curve was classified against the display
/// triangles of the same pass (`FLATSHOT` exact-curve selection).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EdgeCurveVisibility {
    /// Every sampled point on the curve is visible.
    Visible,
    /// Every sampled point on the curve is occluded.
    Hidden,
    /// Both visible and hidden points occur, or the sample was empty (nothing
    /// determinate): the caller keeps the sampled HLR line fallback.
    Mixed,
}

/// The display-triangle occlusion grid of one HLR pass, reusable to classify
/// whole exact edge curves with the same triangles and depth rule [`classify`]
/// uses for its sampled edge segments.
pub(crate) struct CurveOccluders {
    occluders: Occluders,
    axes: ViewAxes,
    epsilon: f64,
    extent: f64,
}

impl CurveOccluders {
    /// Build the occlusion grid from the triangles/extent of one `classify`
    /// pass (the same construction `classify` performs internally).
    pub(crate) fn new(axes: &ViewAxes, triangles: &[[Point3; 3]], extent: f64) -> Self {
        Self {
            occluders: Occluders::new(triangles, axes, extent),
            axes: *axes,
            epsilon: (extent * 1.0e-6).max(1.0e-9),
            extent,
        }
    }

    /// The model-space diagonal of the scene (the HLR sampling step is
    /// `extent / 1024`).
    pub(crate) fn extent(&self) -> f64 {
        self.extent
    }

    /// Classify a whole curve from ordered world-space sample points. The
    /// visibility test is the same point query `classify` performs at segment
    /// midpoints: `visible(paper(point), depth(point), epsilon)`. An empty
    /// sample is `Mixed` (never guessed).
    pub(crate) fn visibility(&self, points: &[Point3]) -> EdgeCurveVisibility {
        if points.is_empty() {
            return EdgeCurveVisibility::Mixed;
        }
        let mut visible = false;
        let mut hidden = false;
        for point in points {
            let paper = self.axes.project(*point);
            let is_visible = self
                .occluders
                .visible(paper, self.axes.depth(*point), self.epsilon);
            if is_visible {
                visible = true;
            } else {
                hidden = true;
            }
            if visible && hidden {
                return EdgeCurveVisibility::Mixed;
            }
        }
        if visible {
            EdgeCurveVisibility::Visible
        } else {
            EdgeCurveVisibility::Hidden
        }
    }
}

/// Classify every clipped edge segment against the occlusion triangles.
///
/// `extent` is the model-space diagonal: it scales the sampling step and the
/// depth bias, never a pixel budget. `include_hidden` controls only whether the
/// hidden half is returned; the visible half is always the same computation.
///
/// `progress(done, total)` reports classified source segments at a bounded
/// interval; `cancelled` is polled there too. `None` means the caller cancelled
/// and the partial classification must be discarded.
#[allow(clippy::too_many_arguments)]
pub(crate) fn classify(
    edges: &[(Point3, Point3)],
    axes: &ViewAxes,
    triangles: &[[Point3; 3]],
    extent: f64,
    include_hidden: bool,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Option<HiddenLineOutput> {
    let occluders = Occluders::new(triangles, axes, extent);
    let step = (extent / 1024.0).max(1.0e-9);
    let epsilon = (extent * 1.0e-6).max(1.0e-9);
    let total = edges.len() as u64;
    progress(0, total);
    let mut visible = Vec::new();
    let mut hidden = Vec::new();
    for (index, (start, end)) in edges.iter().enumerate() {
        if index % 1024 == 0 {
            if cancelled() {
                return None;
            }
            progress(index as u64, total);
        }
        let a = axes.project(*start);
        let b = axes.project(*end);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if !length.is_finite() || length <= 1.0e-12 {
            continue;
        }
        let steps = ((length / step).ceil() as usize).clamp(1, MAX_SAMPLES);
        let mut runs: Vec<(bool, [f64; 2], [f64; 2])> = Vec::new();
        for index in 0..steps {
            let t0 = index as f64 / steps as f64;
            let t1 = (index + 1) as f64 / steps as f64;
            let mid = 0.5 * (t0 + t1);
            let point = lerp3(*start, *end, mid);
            let paper = axes.project(point);
            let is_visible = occluders.visible(paper, axes.depth(point), epsilon);
            let paper_a = axes.project(lerp3(*start, *end, t0));
            let paper_b = axes.project(lerp3(*start, *end, t1));
            if let Some(last) = runs.last_mut() {
                if last.0 == is_visible {
                    last.2 = paper_b;
                    continue;
                }
            }
            runs.push((is_visible, paper_a, paper_b));
        }
        for (is_visible, a, b) in runs {
            if is_visible {
                visible.push(vec![a, b]);
            } else if include_hidden {
                hidden.push(vec![a, b]);
            }
        }
    }
    if cancelled() {
        return None;
    }
    progress(total, total);
    Some(HiddenLineOutput { visible, hidden })
}

fn bbox_of(p: [[f64; 2]; 3]) -> [f64; 4] {
    [
        p[0][0].min(p[1][0]).min(p[2][0]),
        p[0][1].min(p[1][1]).min(p[2][1]),
        p[0][0].max(p[1][0]).max(p[2][0]),
        p[0][1].max(p[1][1]).max(p[2][1]),
    ]
}

fn cell_of(x: f64, y: f64, min: [f64; 2], cell: [f64; 2], size: usize) -> (usize, usize) {
    let cx = ((x - min[0]) / cell[0]).floor();
    let cy = ((y - min[1]) / cell[1]).floor();
    (
        (cx as isize).clamp(0, size as isize - 1) as usize,
        (cy as isize).clamp(0, size as isize - 1) as usize,
    )
}

fn barycentric(point: [f64; 2], p: [[f64; 2]; 3]) -> Option<[f64; 3]> {
    let v0 = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
    let v1 = [p[2][0] - p[0][0], p[2][1] - p[0][1]];
    let den = cross2(v0, v1);
    if den.abs() <= f64::EPSILON {
        return None;
    }
    let w0 = cross2(
        [p[1][0] - point[0], p[1][1] - point[1]],
        [p[2][0] - point[0], p[2][1] - point[1]],
    ) / den;
    let w1 = cross2(
        [p[2][0] - point[0], p[2][1] - point[1]],
        [p[0][0] - point[0], p[0][1] - point[1]],
    ) / den;
    let w2 = 1.0 - w0 - w1;
    if w0 < -BARY_EPS || w1 < -BARY_EPS || w2 < -BARY_EPS {
        return None;
    }
    Some([w0, w1, w2])
}

fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn lerp3(a: Point3, b: Point3, t: f64) -> Point3 {
    Point3 {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
    }
}
