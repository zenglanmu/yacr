#![allow(unused_imports, unused_macros)]
//! Per-vertex `MLEADEREDIT` edits (`ADDVERTEX` / `REMOVEVERTEX`).
//!
//! A leader line stores its **path vertices** as
//! `[arrow, bends…, dogleg_start]`: the first vertex is the arrow position and
//! the last is the derived dogleg start that connects to the root's landing
//! point and annotation. These helpers edit only the **bends** in between:
//!
//! * `ADDVERTEX <line> <index> <x> <y>` inserts one finite, coplanar vertex at
//!   a 0-based `index` strictly after the arrow and at/before the dogleg start
//!   (`1..=len-1`); the arrow, the dogleg start and the root's landing point
//!   stay fixed.
//! * `REMOVEVERTEX <line> <index>` removes one **interior** vertex; the first
//!   (arrow) and last (derived dogleg start) vertices are structural and are
//!   refused by name (`mleaderedit.vertex_endpoint`). Removing a middle vertex
//!   reconnects its two neighbours — when it was the last bend, the previous
//!   bend now connects directly to the dogleg start — while the derived dogleg
//!   start, the root's landing point and the annotation stay unchanged. The
//!   new neighbour pair must not coincide (`mleaderedit.vertex_degenerate`).
//!
//! Both edits rebuild through [`MultiLeaderGeometry::new`], the single
//! constructor creation also uses, so the derived display follows the line's
//! **own** path type with the same rule: `LINE` is a polyline through the
//! vertices and `SPLINE` is the real B-spline with control points = vertices and
//! degree `min(3, n - 1)` (the creation rule). Nothing is sampled, fitted or
//! truncated. The vertex budget is the model/display bound
//! [`MAX_SPLINE_LEADER_POINTS`] (`2..=1024`); the creation budget of 64 remains
//! the creation input bound, so an added vertex never makes a stored leader
//! unrepresentable. A refused edit writes nothing and opens no transaction.

use super::*;
use cad_domain::MAX_SPLINE_LEADER_POINTS;

/// Consecutive-vertex coincidence tolerance, the same `1e-12` the creation
/// builder uses for `mleader.leader_degenerate`.
const VERTEX_EPS: f64 = 1e-12;

/// Insert one bend vertex into a leader line's stored vertex list.
///
/// Refusals (named, nothing written): the line index (`mleaderedit.index`), a
/// non-finite coordinate (`mleaderedit.vertex`), a coordinate off the line's
/// `+Z` plane (`mleaderedit.plane`), an insertion index outside `1..=len-1`
/// (`mleaderedit.vertex_index`), a vertex coincident with either neighbour
/// (`mleaderedit.vertex_degenerate`) and a count above
/// [`MAX_SPLINE_LEADER_POINTS`] (`mleaderedit.vertex_budget`).
pub(crate) fn add_leader_vertex(
    leader: &MultiLeaderGeometry,
    line_index: usize,
    vertex_index: usize,
    vertex: Point3,
) -> CadResult<Option<MultiLeaderGeometry>> {
    let line = leader
        .lines()
        .get(line_index)
        .ok_or_else(|| line_index_refusal(leader, line_index))?;
    if !vertex.x.is_finite() || !vertex.y.is_finite() || !vertex.z.is_finite() {
        return Err(invalid(
            "mleaderedit",
            "vertex",
            "the new leader vertex must be finite; nothing was changed",
        ));
    }
    // The line plane is the arrow's plane: creation requires every vertex on
    // one `+Z` plane, so a new vertex must lie there too (the typed pair is on
    // the flat work plane `z = 0`).
    let arrow = *line.points.first().ok_or_else(|| {
        unsupported(
            "mleaderedit",
            "no_vertices",
            "the leader line has no stored vertices to insert into",
        )
    })?;
    if (vertex.z - arrow.z).abs() > 1e-9 * (1.0 + arrow.z.abs() + vertex.z.abs()) {
        return Err(invalid(
            "mleaderedit",
            "plane",
            format!(
                "the new leader vertex z = {} is off the leader line's +Z plane (z = {}); \
                 every vertex of a leader line must be coplanar, so nothing was changed",
                vertex.z, arrow.z
            ),
        ));
    }
    if line.points.len() >= MAX_SPLINE_LEADER_POINTS {
        return Err(unsupported(
            "mleaderedit",
            "vertex_budget",
            format!(
                "the leader line already has {} vertices, the {MAX_SPLINE_LEADER_POINTS}-vertex \
                 model bound; ADDVERTEX would exceed it, so nothing was changed",
                line.points.len()
            ),
        ));
    }
    let last = line.points.len() - 1;
    if vertex_index == 0 || vertex_index > last {
        return Err(invalid(
            "mleaderedit",
            "vertex_index",
            format!(
                "vertex insertion index {vertex_index} is out of range for leader line \
                 {line_index} with {} vertices; the arrow is index 0 and the derived dogleg \
                 start is last, so a bend can be inserted at 1..={last}",
                line.points.len()
            ),
        ));
    }
    let previous = line.points[vertex_index - 1];
    let next = line.points[vertex_index];
    if cad_geometry::distance(previous, vertex) <= VERTEX_EPS
        || cad_geometry::distance(vertex, next) <= VERTEX_EPS
    {
        return Err(invalid(
            "mleaderedit",
            "vertex_degenerate",
            format!(
                "the new vertex at ({}, {}) coincides with a neighbouring leader vertex; \
                 consecutive path vertices must differ, so nothing was changed",
                vertex.x, vertex.y
            ),
        ));
    }
    let mut parts = parts_of(leader);
    parts.lines[line_index].points.insert(vertex_index, vertex);
    MultiLeaderGeometry::new(parts).map(Some)
}

/// Remove one interior bend vertex from a leader line's stored vertex list.
///
/// The first vertex (arrow) and the last vertex (derived dogleg start) are
/// structural: `mleaderedit.vertex_endpoint` refuses their removal. Removing a
/// middle vertex reconnects its two neighbours — including the connection into
/// the derived dogleg start — while the root's landing point and the annotation
/// are unchanged. A removal that makes the new neighbours coincide is
/// `mleaderedit.vertex_degenerate`; the line always keeps at least two
/// vertices.
pub(crate) fn remove_leader_vertex(
    leader: &MultiLeaderGeometry,
    line_index: usize,
    vertex_index: usize,
) -> CadResult<Option<MultiLeaderGeometry>> {
    let line = leader
        .lines()
        .get(line_index)
        .ok_or_else(|| line_index_refusal(leader, line_index))?;
    let count = line.points.len();
    let which = if vertex_index == 0 {
        Some("the arrow (the first vertex)")
    } else if count > 0 && vertex_index == count - 1 {
        Some("the derived dogleg start (the last vertex)")
    } else {
        None
    };
    if let Some(which) = which {
        return Err(invalid(
            "mleaderedit",
            "vertex_endpoint",
            format!(
                "vertex {vertex_index} of leader line {line_index} is {which}; the first and \
                 last vertices are structural (the arrow position and the dogleg/landing \
                 connection) and cannot be removed by REMOVEVERTEX — only interior bends can, \
                 so nothing was changed"
            ),
        ));
    }
    if vertex_index >= count {
        return Err(invalid(
            "mleaderedit",
            "vertex_index",
            format!(
                "vertex index {vertex_index} is out of range for leader line {line_index} with \
                 {count} vertices; only an interior bend (1..={}) can be removed, so nothing \
                 was changed",
                count.saturating_sub(2)
            ),
        ));
    }
    let previous = line.points[vertex_index - 1];
    let next = line.points[vertex_index + 1];
    if cad_geometry::distance(previous, next) <= VERTEX_EPS {
        return Err(invalid(
            "mleaderedit",
            "vertex_degenerate",
            format!(
                "removing vertex {vertex_index} would make its neighbours coincide; consecutive \
                 path vertices must differ, so nothing was changed"
            ),
        ));
    }
    let mut parts = parts_of(leader);
    parts.lines[line_index].points.remove(vertex_index);
    MultiLeaderGeometry::new(parts).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::DrawingDatabaseBuilder;
    use cad_domain::{
        DatabaseId, MLeaderCreateContent, MLeaderCreateOptions, MLeaderStyleValues,
        MultiLeaderGeometry, Point3,
    };

    /// A 1024-vertex leader (the model/display bound) built from a 64-vertex
    /// creation (the creation input bound) whose line is then extended directly
    /// to the model bound: `MultiLeaderGeometry::new` accepts it because the
    /// stored model has no 64-vertex creation limit.
    fn leader_with_1024_vertices() -> MultiLeaderGeometry {
        let drawing = DrawingDatabaseBuilder::new(DatabaseId(1))
            .finish()
            .expect("a default drawing");
        let resolution = drawing
            .resolve_mleader_style("Standard")
            .expect("the Standard MLEADERSTYLE row");
        let style: MLeaderStyleValues = resolution.values.clone();
        let mut vertices: Vec<Point3> = Vec::with_capacity(64);
        vertices.push(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        for step in 1..63u32 {
            let value = f64::from(step);
            vertices.push(Point3 {
                x: value,
                y: value,
                z: 0.0,
            });
        }
        vertices.push(Point3 {
            x: 100.0,
            y: 100.0,
            z: 0.0,
        });
        let created = MultiLeaderGeometry::created_with_vertices(
            style,
            "Standard".into(),
            resolution.left_attachment,
            &vertices,
            MLeaderCreateContent::Text("Note".into()),
            MLeaderCreateOptions::default(),
        )
        .expect("the 64-vertex creation is within the creation budget");
        assert_eq!(created.lines()[0].points.len(), 64);
        let mut parts = parts_of(&created);
        let points = &mut parts.lines[0].points;
        let dogleg_start = points.pop().expect("the derived dogleg start");
        for step in 0..960u32 {
            let value = 200.0 + f64::from(step);
            points.push(Point3 {
                x: value,
                y: 200.0,
                z: 0.0,
            });
        }
        points.push(dogleg_start);
        let leader = MultiLeaderGeometry::new(parts).expect("the 1024-vertex model builds");
        assert_eq!(leader.lines()[0].points.len(), MAX_SPLINE_LEADER_POINTS);
        leader
    }

    /// The `MLEADEREDIT ADDVERTEX` / `REMOVEVERTEX` vertex bound is the
    /// 1024-vertex model bound: 1024 refuses one more (never truncates), 1023
    /// accepts one, and the line always keeps its two structural vertices.
    #[test]
    fn vertex_edits_keep_the_line_between_two_and_1024_vertices() {
        let full = leader_with_1024_vertices();
        let error = add_leader_vertex(
            &full,
            0,
            1,
            Point3 {
                x: 50.0,
                y: 50.0,
                z: 0.0,
            },
        )
        .expect_err("the 1024-vertex bound refuses one more");
        assert!(
            error.to_string().contains("mleaderedit.vertex_budget"),
            "{error}"
        );
        assert_eq!(full.lines()[0].points.len(), MAX_SPLINE_LEADER_POINTS);

        // One interior vertex may be removed; the two structural endpoints stay.
        let smaller = remove_leader_vertex(&full, 0, 1)
            .expect("removing an interior bend runs")
            .expect("a change");
        assert_eq!(smaller.lines()[0].points.len(), 1023);
        assert_eq!(
            smaller.lines()[0].points.first(),
            full.lines()[0].points.first(),
            "the arrow stays the first vertex"
        );
        assert_eq!(
            smaller.lines()[0].points.last(),
            full.lines()[0].points.last(),
            "the derived dogleg start stays the last vertex"
        );

        // A 1023-vertex line still accepts one insert back to the bound.
        let restored = add_leader_vertex(
            &smaller,
            0,
            1,
            Point3 {
                x: 50.0,
                y: 50.0,
                z: 0.0,
            },
        )
        .expect("1023 -> 1024 is within the bound")
        .expect("a change");
        assert_eq!(restored.lines()[0].points.len(), MAX_SPLINE_LEADER_POINTS);
        let error = add_leader_vertex(
            &restored,
            0,
            2,
            Point3 {
                x: 51.0,
                y: 51.0,
                z: 0.0,
            },
        )
        .expect_err("the bound refuses one more again");
        assert!(
            error.to_string().contains("mleaderedit.vertex_budget"),
            "{error}"
        );

        // A two-vertex line (arrow + dogleg start) has no interior vertex to
        // remove and cannot lose either structural endpoint.
        let mut parts = parts_of(&full);
        let arrow = parts.lines[0].points[0];
        let dogleg_start = *parts.lines[0].points.last().expect("a last vertex");
        parts.lines[0].points = vec![arrow, dogleg_start];
        let two = MultiLeaderGeometry::new(parts).expect("the two-vertex line builds");
        assert_eq!(two.lines()[0].points.len(), 2);
        for index in [0usize, 1] {
            let error = remove_leader_vertex(&two, 0, index)
                .expect_err("a structural endpoint cannot be removed");
            assert!(
                error.to_string().contains("mleaderedit.vertex_endpoint"),
                "{error}"
            );
        }
        assert_eq!(two.lines()[0].points.len(), 2);
        // The only valid insertion index on a two-vertex line is 1 (before the
        // dogleg start), which turns it into a real three-vertex bend.
        let grown = add_leader_vertex(
            &two,
            0,
            1,
            Point3 {
                x: 50.0,
                y: 5.0,
                z: 0.0,
            },
        )
        .expect("a bend inserts before the dogleg start")
        .expect("a change");
        assert_eq!(grown.lines()[0].points.len(), 3);
        assert_eq!(grown.lines()[0].points[0], arrow);
        assert_eq!(grown.lines()[0].points[2], dogleg_start);
    }
}
