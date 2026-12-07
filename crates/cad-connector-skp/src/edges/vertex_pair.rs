#![allow(unused_imports, unused_macros)]
use super::*;

/// A canonical (unordered) pair of run-local vertex indices.
pub(crate) type VertexPair = (u32, u32);
/// Order a pair so `(a, b)` and `(b, a)` name the same edge.
pub(crate) fn canonical(v0: u32, v1: u32) -> VertexPair {
    if v0 <= v1 {
        (v0, v1)
    } else {
        (v1, v0)
    }
}
/// Every counter the edge pass reports. Each skipped record lands in exactly
/// one bucket, and every stored segment is counted, so nothing is a silent drop.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EdgeStats {
    /// `MeshEdge` records in every placed run.
    pub records: usize,
    /// Records pruned because the edge itself is hidden.
    pub hidden_skipped: usize,
    /// Records pruned because the edge is soft (SketchUp hides it at a
    /// camera-facing rule this preview does not model).
    pub soft_skipped: usize,
    /// Records pruned because their tag (layer) is invisible.
    pub invisible_layer_skipped: usize,
    /// Records pruned because their two endpoints are the same point.
    pub zero_length_skipped: usize,
    /// Records pruned because an endpoint index does not name a vertex.
    pub index_skipped: usize,
    /// Records pruned because the group already stores the same segment.
    pub duplicate_skipped: usize,
    /// Records that carry a flag or semantic this preview does not model
    /// (hidden/soft/smooth, a per-edge material, a shadow flag set off).
    ///
    /// The `edge_flags_not_modeled` diagnostic fires when this is non-zero, or
    /// when `zero_length_skipped`/`index_skipped` dropped a malformed record: a
    /// file whose records are all plain visible edges has nothing to report, so
    /// the note stays silent.
    pub flag_records: usize,
    /// Stored 2-point polylines (body boundaries plus standalone wires).
    pub emitted: usize,
    /// Stored polylines that are a face boundary on a body.
    pub boundary: usize,
    /// Stored polylines that are standalone (uncovered) wire edges.
    pub wire: usize,
    /// Stored polylines whose record belongs to a curve; the chord is stored.
    pub curves_flattened: usize,
    /// Visible records whose line is already drawn because the record was stored
    /// on a preview body's `BodyDisplay.edges` (a face-ring boundary), so no
    /// standalone wire is stored for it.
    pub covered_by_body: usize,
    /// Visible records whose line is already drawn by a mesh group's derived
    /// surface boundary (ADR-0045), so no document edge is stored for them.
    pub covered_by_mesh: usize,
    /// Groups that kept the plain mesh carrier because a ring segment had no
    /// `MeshEdge` record.
    pub groups_without_records: usize,
    /// Ring segments of those groups that have no record (the evidence behind
    /// `groups_without_records`).
    pub unrecorded_boundary_segments: usize,
    /// Groups that had complete records but whose visible boundary was empty
    /// after filtering, so they kept the mesh carrier (never an edge-less body).
    pub groups_empty_boundary: usize,
}
impl EdgeStats {
    /// Records pruned for any reason (the `hidden_pruned` sum).
    pub fn skipped(&self) -> usize {
        self.hidden_skipped
            + self.soft_skipped
            + self.invisible_layer_skipped
            + self.zero_length_skipped
            + self.index_skipped
            + self.duplicate_skipped
    }
}
/// The outcome of asking a group's faces for their real boundary edges.
#[derive(Debug)]
pub(crate) enum Boundary {
    /// Every ring segment is backed by a `MeshEdge` record. `curves` counts the
    /// stored segments whose record names a curve (flattened to its chord).
    Complete {
        edges: Vec<Vec<Point3>>,
        curves: usize,
    },
    /// At least one ring segment has no `MeshEdge` record; the group keeps the
    /// mesh carrier. The count is the number of uncovered segments.
    MissingRecords(usize),
}
/// One standalone wire group's stored polylines.
#[derive(Debug, Default)]
pub(crate) struct WireEdges {
    pub edges: Vec<Vec<Point3>>,
    /// Stored segments whose record belongs to a curve.
    pub curves: usize,
    /// Duplicate records dropped inside this group.
    pub duplicates: usize,
    /// Segments whose world endpoints coincide (a collapsing instance).
    pub degenerate: usize,
}
/// One run's edge records, split into "proves a face boundary" and "visible".
pub(crate) struct RunEdges<'a> {
    /// The first record for each canonical pair, used to prove that a face ring
    /// segment really is a SketchUp edge. Hidden/soft/invisible records stay
    /// here: the edge exists, it is only not drawn.
    records: BTreeMap<VertexPair, &'a MeshEdge>,
    /// Records that survive the visibility filter, in file order.
    visible: Vec<(&'a MeshEdge, VertexPair)>,
    /// Canonical pairs of `visible`, for the boundary emission test.
    visible_pairs: BTreeSet<VertexPair>,
}
impl<'a> RunEdges<'a> {
    /// Index one placed run's records. `layer_visible` is the walk's own tag
    /// visibility rule, so an edge and a face on the same tag agree.
    pub(crate) fn new(
        mesh: &'a Mesh,
        layer_visible: &dyn Fn(u16) -> bool,
        stats: &mut EdgeStats,
    ) -> Self {
        let mut records = BTreeMap::new();
        let mut visible = Vec::new();
        let mut visible_pairs = BTreeSet::new();
        for edge in &mesh.edges {
            stats.records += 1;
            if edge.hidden
                || edge.soft
                || edge.smooth
                || edge.material.is_some()
                || !edge.casts_shadows
                || !edge.receives_shadows
            {
                stats.flag_records += 1;
            }
            if edge.v0 == edge.v1 {
                stats.zero_length_skipped += 1;
                continue;
            }
            let (Some(v0), Some(v1)) = (
                mesh.vertices.get(edge.v0 as usize),
                mesh.vertices.get(edge.v1 as usize),
            ) else {
                stats.index_skipped += 1;
                continue;
            };
            let pair = canonical(edge.v0, edge.v1);
            records.entry(pair).or_insert(edge);
            if edge.hidden {
                stats.hidden_skipped += 1;
                continue;
            }
            if edge.soft {
                stats.soft_skipped += 1;
                continue;
            }
            if !layer_visible(edge.layer) {
                stats.invisible_layer_skipped += 1;
                continue;
            }
            if same_point(*v0, *v1) {
                stats.zero_length_skipped += 1;
                continue;
            }
            visible.push((edge, pair));
            visible_pairs.insert(pair);
        }
        RunEdges {
            records,
            visible,
            visible_pairs,
        }
    }

    /// The real boundary of `faces`, in world metres.
    ///
    /// A group may only take the body carrier when every ring segment of every
    /// visible face has a record. When it can, the stored set is the records
    /// that passed the visibility filter — an edge SketchUp hides is not drawn
    /// here either, so the set may be smaller than the rings (or empty, which
    /// the caller treats as "keep the mesh carrier").
    pub(crate) fn boundary(&self, mesh: &Mesh, faces: &[&MeshFace], world: &[f64; 16]) -> Boundary {
        let required = required_pairs(faces);
        let missing = required
            .iter()
            .filter(|pair| !self.records.contains_key(pair))
            .count();
        if missing > 0 {
            return Boundary::MissingRecords(missing);
        }
        let mut edges = Vec::with_capacity(required.len());
        let mut curves = 0;
        for pair in &required {
            if !self.visible_pairs.contains(pair) {
                continue;
            }
            let Some(record) = self.records.get(pair) else {
                continue;
            };
            let (Some(a), Some(b)) = (
                mesh.vertices.get(pair.0 as usize),
                mesh.vertices.get(pair.1 as usize),
            ) else {
                continue;
            };
            if record.curve.is_some() {
                curves += 1;
            }
            edges.push(world_segment(world, *a, *b));
        }
        Boundary::Complete { edges, curves }
    }

    /// Visible records not covered by a visible face boundary, grouped by the
    /// edge's effective material slot (`0` = none).
    ///
    /// `covered_by_body` is the run's union of every face-ring pair a preview
    /// body already stores (its `BodyDisplay.edges`); `covered_by_mesh` is the
    /// union of the rings a mesh-carrier group actually triangulated. Every
    /// covered record is counted in exactly one bucket, so the two numbers never
    /// both claim the same drawn line. A record used twice within one group is
    /// stored once; the duplicate is counted.
    pub(crate) fn wires(
        &self,
        mesh: &Mesh,
        covered_by_body: &BTreeSet<VertexPair>,
        covered_by_mesh: &BTreeSet<VertexPair>,
        world: &[f64; 16],
        stats: &mut EdgeStats,
    ) -> BTreeMap<u16, WireEdges> {
        let mut groups: BTreeMap<u16, WireEdges> = BTreeMap::new();
        let mut seen: BTreeMap<u16, BTreeSet<VertexPair>> = BTreeMap::new();
        for (record, pair) in &self.visible {
            if covered_by_body.contains(pair) {
                stats.covered_by_body += 1;
                continue;
            }
            if covered_by_mesh.contains(pair) {
                stats.covered_by_mesh += 1;
                continue;
            }
            let (Some(a), Some(b)) = (
                mesh.vertices.get(pair.0 as usize),
                mesh.vertices.get(pair.1 as usize),
            ) else {
                continue;
            };
            let material = record.material.unwrap_or(0);
            let group = groups.entry(material).or_default();
            if !seen.entry(material).or_default().insert(*pair) {
                group.duplicates += 1;
                continue;
            }
            let start = apply_point(world, *a);
            let end = apply_point(world, *b);
            if same_point(start, end) {
                group.degenerate += 1;
                continue;
            }
            if record.curve.is_some() {
                group.curves += 1;
            }
            group.edges.push(vec![point(start), point(end)]);
        }
        groups
    }
}
/// Every canonical ring pair of these faces (outer loops and holes).
pub(crate) fn required_pairs(faces: &[&MeshFace]) -> BTreeSet<VertexPair> {
    let mut pairs = BTreeSet::new();
    for face in faces {
        for ring in std::iter::once(&face.outer).chain(face.holes.iter()) {
            if ring.len() < 2 {
                continue;
            }
            for index in 0..ring.len() {
                let a = ring[index];
                let b = ring[(index + 1) % ring.len()];
                pairs.insert(canonical(a, b));
            }
        }
    }
    pairs
}
/// Insert one face's ring pairs into an existing set.
///
/// Equivalent to `set.extend(face_ring_pairs(face))`, but without allocating a
/// fresh `BTreeSet` per face. A real SketchUp model emits over a million faces,
/// so the per-face set was a measurable allocation/CPU cost in the import walk.
pub(crate) fn extend_face_ring_pairs(set: &mut BTreeSet<VertexPair>, face: &MeshFace) {
    for ring in std::iter::once(&face.outer).chain(face.holes.iter()) {
        if ring.len() < 2 {
            continue;
        }
        for index in 0..ring.len() {
            let a = ring[index];
            let b = ring[(index + 1) % ring.len()];
            set.insert(canonical(a, b));
        }
    }
}
pub(crate) fn world_segment(world: &[f64; 16], a: [f64; 3], b: [f64; 3]) -> Vec<Point3> {
    vec![point(apply_point(world, a)), point(apply_point(world, b))]
}
pub(crate) fn point(value: [f64; 3]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: value[2],
    }
}
pub(crate) fn same_point(a: [f64; 3], b: [f64; 3]) -> bool {
    a == b
}
