//! Real SketchUp `MeshEdge` records: visibility, canonical endpoints, and the
//! face-boundary / standalone-wire split (ADR-0049).
//!
//! `skpwright` materializes one `MeshEdge` per SketchUp edge, with a run-local
//! vertex pair plus soft/smooth/hidden flags, a tag (layer) slot, a material
//! slot and an optional curve membership. This module is the only place that
//! decides which of those records become document geometry:
//!
//! * a **face/material group** may move to [`crate::convert::PlacedMesh`]'s
//!   body carrier only when **every** consecutive pair of every visible face
//!   ring has a matching record — otherwise the group keeps the mesh carrier and
//!   ADR-0045 derives its wireframe from the triangles;
//! * visible records **not** covered by a visible face boundary (loose line
//!   work, and edges of faces in a group that produced no mesh triangles)
//!   become standalone wire polylines, grouped by the edge's own effective
//!   material.
//!
//! Everything here is a filter or an index; nothing invents a coordinate. The
//! stored polylines are always the edge's own two endpoints, transformed by the
//! instance's world matrix — a curve is its chord (`curve` is counted, not
//! evaluated), and a `smooth` edge keeps no normal-smoothing state.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::Point3;
use skpwright::{Mesh, MeshEdge, MeshFace};

use crate::convert::apply_point;

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: [f64; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];

    fn quad_vertices() -> Vec<[f64; 3]> {
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ]
    }

    fn edge(v0: u32, v1: u32) -> MeshEdge {
        MeshEdge {
            v0,
            v1,
            ..Default::default()
        }
    }

    fn quad_ring() -> MeshFace {
        MeshFace {
            outer: vec![0, 1, 2, 3],
            normal: [0.0, 0.0, 1.0],
            ..Default::default()
        }
    }

    fn mesh(edges: Vec<MeshEdge>) -> Mesh {
        Mesh {
            vertices: quad_vertices(),
            edges,
            ..Default::default()
        }
    }

    fn visible(_: u16) -> bool {
        true
    }

    #[test]
    fn a_complete_quad_boundary_is_the_four_ring_segments() {
        let run = mesh(vec![edge(0, 1), edge(1, 2), edge(2, 3), edge(3, 0)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let face = quad_ring();
        let Boundary::Complete { edges, curves } = index.boundary(&run, &[&face], &IDENTITY) else {
            panic!("every ring segment has a record");
        };
        assert_eq!(edges.len(), 4);
        assert_eq!(curves, 0);
        // No triangle diagonal: every stored segment joins two ring neighbours.
        for segment in &edges {
            let length = ((segment[1].x - segment[0].x).powi(2)
                + (segment[1].y - segment[0].y).powi(2))
            .sqrt();
            assert!((length - 1.0).abs() < 1e-9, "chord length {length}");
        }
        assert_eq!(stats.records, 4);
        assert_eq!(stats.skipped(), 0);
    }

    #[test]
    fn an_unordered_pair_names_one_edge() {
        let run = mesh(vec![edge(1, 0), edge(2, 1), edge(3, 2), edge(0, 3)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let face = quad_ring();
        assert!(matches!(
            index.boundary(&run, &[&face], &IDENTITY),
            Boundary::Complete { edges, .. } if edges.len() == 4
        ));
    }

    #[test]
    fn a_ring_segment_without_a_record_is_reported() {
        let run = mesh(vec![edge(0, 1), edge(1, 2), edge(2, 3)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let face = quad_ring();
        assert!(matches!(
            index.boundary(&run, &[&face], &IDENTITY),
            Boundary::MissingRecords(1)
        ));
    }

    #[test]
    fn hidden_soft_and_invisible_tag_edges_are_pruned_and_counted() {
        let mut hidden = edge(0, 1);
        hidden.hidden = true;
        let mut soft = edge(1, 2);
        soft.soft = true;
        let mut on_invisible_tag = edge(2, 3);
        on_invisible_tag.layer = 9;
        let run = mesh(vec![hidden, soft, on_invisible_tag, edge(3, 0)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &|slot| slot != 9, &mut stats);
        assert_eq!(stats.hidden_skipped, 1);
        assert_eq!(stats.soft_skipped, 1);
        assert_eq!(stats.invisible_layer_skipped, 1);
        assert_eq!(stats.records, 4);
        let face = quad_ring();
        // The records still exist, so the group qualifies; but only the one
        // visible segment is stored.
        let Boundary::Complete { edges, .. } = index.boundary(&run, &[&face], &IDENTITY) else {
            panic!("records exist for every ring segment");
        };
        assert_eq!(edges.len(), 1);
    }

    #[test]
    fn a_boundary_whose_records_are_all_pruned_stores_nothing() {
        let mut hidden = edge(0, 1);
        hidden.hidden = true;
        let mut soft = edge(1, 2);
        soft.soft = true;
        let mut hidden2 = edge(2, 3);
        hidden2.hidden = true;
        let mut hidden3 = edge(3, 0);
        hidden3.hidden = true;
        let run = mesh(vec![hidden, soft, hidden2, hidden3]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let face = quad_ring();
        assert!(matches!(
            index.boundary(&run, &[&face], &IDENTITY),
            Boundary::Complete { edges, .. } if edges.is_empty()
        ));
    }

    #[test]
    fn a_degenerate_record_is_counted_and_not_stored() {
        let run = mesh(vec![
            edge(1, 1),
            // Two distinct indices at the same coordinate.
            edge(0, 4),
            edge(0, 1),
        ]);
        let mut vertices = quad_vertices();
        vertices.push([0.0, 0.0, 0.0]);
        let run = Mesh { vertices, ..run };
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        assert_eq!(stats.zero_length_skipped, 2);
        assert_eq!(stats.records, 3);
        let covered = BTreeSet::new();
        let wires = index.wires(&run, &BTreeSet::new(), &covered, &IDENTITY, &mut stats);
        // Only the real unit edge survives, as an un-materialled wire.
        assert_eq!(wires[&0].edges.len(), 1);
    }

    #[test]
    fn an_out_of_range_endpoint_is_counted_not_indexed() {
        let run = mesh(vec![edge(0, 99)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        assert_eq!(stats.index_skipped, 1);
        assert_eq!(stats.records, 1);
        assert!(index
            .wires(
                &run,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &IDENTITY,
                &mut stats
            )
            .is_empty());
    }

    #[test]
    fn uncovered_edges_become_wires_grouped_by_material() {
        let mut painted = edge(2, 3);
        painted.material = Some(7);
        let run = mesh(vec![edge(0, 1), painted]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let mut covered = BTreeSet::new();
        covered.insert(canonical(0, 1));
        let wires = index.wires(&run, &BTreeSet::new(), &covered, &IDENTITY, &mut stats);
        assert_eq!(wires.len(), 1, "only the painted edge is uncovered");
        let group = &wires[&7];
        assert_eq!(group.edges.len(), 1);
        assert_eq!(group.edges[0][0].x, 1.0);
        assert_eq!(group.edges[0][1].y, 1.0);
    }

    #[test]
    fn a_duplicate_record_inside_one_group_is_stored_once() {
        let mut first = edge(0, 1);
        first.material = Some(2);
        let mut second = edge(1, 0);
        second.material = Some(2);
        let run = mesh(vec![first, second]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let wires = index.wires(
            &run,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &IDENTITY,
            &mut stats,
        );
        assert_eq!(wires[&2].edges.len(), 1);
        assert_eq!(wires[&2].duplicates, 1);
    }

    #[test]
    fn a_curve_edge_keeps_its_chord_and_is_counted() {
        let mut curved = edge(0, 1);
        curved.curve = Some(0);
        let run = mesh(vec![curved]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let wires = index.wires(
            &run,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &IDENTITY,
            &mut stats,
        );
        assert_eq!(wires[&0].curves, 1);
        assert_eq!(wires[&0].edges.len(), 1);
        assert_eq!(wires[&0].edges[0][0].x, 0.0);
        assert_eq!(wires[&0].edges[0][1].x, 1.0);
    }

    #[test]
    fn the_instance_transform_moves_both_endpoints() {
        let world = [
            1.0, 0.0, 0.0, 10.0, //
            0.0, 1.0, 0.0, 20.0, //
            0.0, 0.0, 1.0, 30.0, //
            0.0, 0.0, 0.0, 1.0,
        ];
        let run = mesh(vec![edge(0, 1)]);
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        let wires = index.wires(&run, &BTreeSet::new(), &BTreeSet::new(), &world, &mut stats);
        let segment = &wires[&0].edges[0];
        assert_eq!(
            (segment[0].x, segment[0].y, segment[0].z),
            (10.0, 20.0, 30.0)
        );
        assert_eq!(
            (segment[1].x, segment[1].y, segment[1].z),
            (11.0, 20.0, 30.0)
        );
    }

    #[test]
    fn a_hole_ring_must_have_records_too() {
        let run = mesh(vec![
            edge(0, 1),
            edge(1, 2),
            edge(2, 3),
            edge(3, 0),
            edge(0, 1),
        ]);
        let mut vertices = quad_vertices();
        vertices.extend([
            [0.25, 0.25, 0.0],
            [0.5, 0.25, 0.0],
            [0.5, 0.5, 0.0],
            [0.25, 0.5, 0.0],
        ]);
        let run = Mesh { vertices, ..run };
        let mut hole = quad_ring();
        hole.holes = vec![vec![4, 5, 6, 7]];
        let mut stats = EdgeStats::default();
        let index = RunEdges::new(&run, &visible, &mut stats);
        assert!(matches!(
            index.boundary(&run, &[&hole], &IDENTITY),
            Boundary::MissingRecords(4)
        ));
    }
}
mod vertex_pair;
pub use vertex_pair::EdgeStats;
pub(crate) use vertex_pair::{
    canonical, extend_face_ring_pairs, point, required_pairs, same_point, world_segment, Boundary,
    RunEdges, VertexPair, WireEdges,
};
