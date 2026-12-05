//! The CPU half of `MAKE2D`: collect, clip and classify one frozen document
//! snapshot. It never touches `cad-db`, the session or the host; the caller
//! publishes the returned world-space runs only when the snapshot is still
//! current.

use cad_db::DrawingDatabase;
use cad_domain::{CadError, CadResult, Point3, SemanticGeometry, SpaceId};

use super::geom::{self, Scene, ViewAxes};
use super::hlr;
use super::job::{Make2DPhase, Make2DPlan, Make2DProduct, Make2DProgressState};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn scene_bounds(scene: &Scene) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut include = |point: Point3| {
        if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            min[2] = min[2].min(point.z);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
            max[2] = max[2].max(point.z);
        }
    };
    for triangle in &scene.triangles {
        include(triangle[0]);
        include(triangle[1]);
        include(triangle[2]);
    }
    for (a, b) in &scene.edges {
        include(*a);
        include(*b);
    }
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    let extent = dx.hypot(dy).hypot(dz);
    (extent.is_finite() && extent > 0.0).then_some((min, max))
}

/// Whether the drawing carries any geometry `MAKE2D` can project.
///
/// This is a cheap type scan, deliberately **not** a tessellation: it lets the
/// command refuse an obviously empty drawing synchronously while the expensive
/// work stays on the worker. An `INSERT` reference is excluded because block
/// definitions are not traversed here; an insert-only drawing is empty for this
/// command, exactly like the projectable scan below.
pub(crate) fn has_projectable_geometry(drawing: &DrawingDatabase) -> bool {
    drawing.entities().any(|entity| {
        entity.space == SpaceId::Model
            && matches!(
                entity.geometry,
                SemanticGeometry::Body3d(_)
                    | SemanticGeometry::Mesh(_)
                    | SemanticGeometry::Line { .. }
                    | SemanticGeometry::Polyline { .. }
                    | SemanticGeometry::Circle { .. }
                    | SemanticGeometry::Arc { .. }
                    | SemanticGeometry::Ellipse { .. }
                    | SemanticGeometry::Spline { .. }
            )
    })
}

fn world_runs(runs: Vec<Vec<[f64; 2]>>, axes: &ViewAxes, plane: f64) -> Vec<Vec<Point3>> {
    runs.into_iter()
        .map(|run| {
            run.into_iter()
                .map(|paper| axes.world_point(paper, plane))
                .collect()
        })
        .collect()
}

/// Run the whole projection for one frozen snapshot.
///
/// `progress` receives `(phase, done, total)` updates from the collect and
/// classify loops; `cancelled` is polled at the same bounded intervals, so a
/// document replacement can stop a long pass promptly instead of waiting for
/// every edge.
pub(crate) fn compute(
    plan: &Make2DPlan,
    progress: &Make2DProgressState,
    cancelled: &(dyn Fn() -> bool + Sync),
) -> CadResult<Make2DProduct> {
    let direction = plan.input.direction.trim().to_ascii_uppercase();
    let Some(axes) = ViewAxes::from_direction(&direction) else {
        return Err(invalid(
            "make2d.direction",
            format!(
                "MAKE2D supports TOP, BOTTOM, FRONT, BACK, RIGHT and LEFT; got {}",
                plan.input.direction
            ),
        ));
    };
    if plan.input.cut.is_some_and(|cut| !cut.is_finite()) {
        return Err(invalid("make2d.cut", "the cut coordinate must be finite"));
    }

    let drawing = &plan.drawing;
    let mut cut = plan.input.cut;
    if cut.is_none() {
        if let Some(plane) = drawing.section_plane() {
            if plane.active {
                let view = axes.view_dir();
                let alignment =
                    plane.normal.x * view[0] + plane.normal.y * view[1] + plane.normal.z * view[2];
                if alignment > 0.999 {
                    cut = Some(axes.coordinate(plane.origin));
                }
            }
        }
    }

    progress.set(Make2DPhase::Collect, 0, 0);
    let scene = geom::collect(
        drawing,
        &axes,
        &mut |done, total| progress.set(Make2DPhase::Collect, done, total),
        cancelled,
    )
    .ok_or(CadError::Cancelled)?;
    if cancelled() {
        return Err(CadError::Cancelled);
    }
    if scene.triangles.is_empty() && scene.edges.is_empty() {
        return Err(invalid(
            "make2d.empty",
            "MAKE2D needs model-space display triangles or curves",
        ));
    }
    let Some((min, max)) = scene_bounds(&scene) else {
        return Err(invalid(
            "make2d.empty",
            "MAKE2D found no finite model-space geometry",
        ));
    };
    let extent = (max[0] - min[0])
        .hypot(max[1] - min[1])
        .hypot(max[2] - min[2]);
    let margin = (extent * 0.005).max(1.0e-6);
    // Put the flat result on the section plane when there is a cut, else just
    // outside the model towards the viewer. A drawing on z = 0 would be buried
    // inside a shaded 3D model and look like "nothing happened".
    let output_plane = cut.unwrap_or_else(|| {
        if axes.viewer > 0.0 {
            max[axes.axis] + margin
        } else {
            min[axes.axis] - margin
        }
    });
    let cut_depth = cut.map(|coordinate| axes.cut_depth(coordinate));
    let mut triangles = scene.triangles.clone();
    let mut edge_segments: Vec<(Point3, Point3)> = Vec::new();
    let mut section_segments: Vec<(Point3, Point3)> = Vec::new();
    if let Some(cut_depth) = cut_depth {
        let mut clipped = Vec::with_capacity(triangles.len());
        for triangle in &triangles {
            clipped.extend(geom::clip_triangle(*triangle, &axes, cut_depth));
        }
        section_segments =
            geom::section_segments(&triangles, &axes, cut_depth, (extent * 1.0e-9).max(1.0e-12));
        triangles = clipped;
        for (a, b) in &scene.edges {
            for run in geom::clip_polyline(&[*a, *b], &axes, cut_depth) {
                for pair in run.windows(2) {
                    edge_segments.push((pair[0], pair[1]));
                }
            }
        }
    } else {
        edge_segments = scene.edges.clone();
    }
    if cancelled() {
        return Err(CadError::Cancelled);
    }

    progress.set(Make2DPhase::Classify, 0, edge_segments.len() as u64);
    let Some(lines) = hlr::classify(
        &edge_segments,
        &axes,
        &triangles,
        extent,
        plan.input.hidden,
        &mut |done, total| progress.set(Make2DPhase::Classify, done, total),
        cancelled,
    ) else {
        return Err(CadError::Cancelled);
    };
    let section: Vec<Vec<[f64; 2]>> = section_segments
        .iter()
        .map(|(a, b)| vec![axes.project(*a), axes.project(*b)])
        .collect();
    if lines.visible.is_empty() && section.is_empty() && lines.hidden.is_empty() {
        return Err(invalid(
            "make2d.empty",
            "the selected view/cut produced no drawable lines",
        ));
    }
    let mut visible = lines.visible;
    visible.extend(section.iter().cloned());

    Ok(Make2DProduct {
        visible: world_runs(visible, &axes, output_plane),
        hidden: world_runs(lines.hidden, &axes, output_plane),
        section: world_runs(section, &axes, output_plane),
        insert_references: scene.insert_references,
    })
}

/// A stable key for the command-start diagnostic (`make2d.started`).
pub(crate) const STARTED_CODE: &str = "make2d.started";
