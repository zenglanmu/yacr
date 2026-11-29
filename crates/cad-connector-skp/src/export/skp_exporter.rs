#![allow(unused_imports, unused_macros)]
use super::*;

/// SketchUp `.skp` writer for the connector whose descriptor it was built with.
///
/// Holds only the descriptor: the document comes from every [`ExportJob`], so
/// one exporter instance is reusable across exports.
pub struct SkpExporter {
    descriptor: &'static ConnectorDescriptor,
}
impl SkpExporter {
    /// Build a writer for `descriptor` (normally [`crate::DESCRIPTOR_SKP`],
    /// the single declaration of the `skp` connector).
    pub fn new(descriptor: &'static ConnectorDescriptor) -> Self {
        SkpExporter { descriptor }
    }
}
impl Exporter for SkpExporter {
    fn descriptor(&self) -> &'static ConnectorDescriptor {
        self.descriptor
    }

    /// The descriptor's registry key: `"skp"`.
    fn format_id(&self) -> &'static str {
        self.descriptor.id
    }

    fn export(&self, format_id: &'static str, job: &ExportJob<'_>) -> CadResult<ExportOutput> {
        let expected = self.format_id();
        if format_id != expected {
            return Err(write::refusal(
                MISMATCHED_DESCRIPTOR,
                format!("requested \"{format_id}\", this exporter writes \"{expected}\""),
            ));
        }
        // Only model space exists in this build; the match states that instead of
        // silently projecting whatever `space` names.
        match job.space {
            ExportSpace::Model => {}
        }
        let metres_per_unit = write::metres_per_source_unit(job.units)?;

        let mut report = Report::new(expected);
        let sources = report.collect(job);
        if sources.is_empty() && report.dropped == 0 {
            // An empty model would be an empty success: refuse instead of writing
            // a file that says nothing about a document that holds nothing.
            return Err(write::refusal(
                NO_GEOMETRY,
                "the database has no entities to write",
            ));
        }
        let model = report.build_model(&sources, metres_per_unit)?;
        report.check_limits(job, &model)?;
        let bytes = write::write_model(&model, job)?;
        if bytes.is_empty() {
            return Err(write::refusal(
                WRITE_FAILED,
                "skpwright wrote zero bytes for a non-empty model",
            ));
        }
        let counts = report.finish_counts(bytes.len());
        Ok(ExportOutput {
            bytes,
            report: report.finish(counts),
        })
    }
}
/// One source entity selected for writing.
///
/// A source with triangles is a mesh source; one with no triangles but display
/// polylines is a free-edge (wire) source. `edges` is empty for mesh sources:
/// their stored edges are reported, not written (ADR-0049 §2).
pub(crate) struct SourceGeometry<'a> {
    pub(crate) object: cad_domain::ObjectId,
    pub(crate) type_key: &'a str,
    pub(crate) mesh: &'a cad_domain::Mesh,
    pub(crate) edges: &'a [Vec<cad_domain::Point3>],
}
/// The single merged root run under construction.
#[derive(Default)]
pub(crate) struct MergedRun {
    vertices: Vec<[f64; 3]>,
    pub(crate) faces: Vec<skpwright::MeshFace>,
    edges: Vec<skpwright::MeshEdge>,
    /// Canonical vertex-index pairs already written: one set for regenerated
    /// triangle boundaries and free edges, so no pair is written twice.
    edge_ends: std::collections::HashSet<(u32, u32)>,
    /// Free (wire) edge segments appended, for the edge-semantics note.
    pub(crate) free_edges: usize,
}
impl MergedRun {
    /// The running vertex base, refusing a run that outgrows `u32` indices.
    fn vertex_base(&self) -> CadResult<u32> {
        u32::try_from(self.vertices.len()).map_err(|_| {
            write::refusal(
                MODEL_REJECTED,
                "the merged geometry run holds more than u32::MAX vertices",
            )
        })
    }

    /// Append one source's scaled vertices, refusing an index overflow.
    pub(crate) fn append_vertices(&mut self, scaled: Vec<[f64; 3]>) -> CadResult<u32> {
        let base = self.vertex_base()?;
        if scaled.len() > u32::MAX as usize - base as usize {
            return Err(write::refusal(
                MODEL_REJECTED,
                "the merged geometry run holds more than u32::MAX vertices",
            ));
        }
        self.vertices.extend(scaled);
        Ok(base)
    }

    /// Write one canonical edge pair unless the run already holds it.
    ///
    /// Returns whether a new `MeshEdge` was appended.
    pub(crate) fn push_edge(&mut self, a: u32, b: u32) -> bool {
        let ends = (a.min(b), a.max(b));
        if self.edge_ends.insert(ends) {
            self.edges.push(skpwright::MeshEdge {
                v0: ends.0,
                v1: ends.1,
                ..Default::default()
            });
            true
        } else {
            false
        }
    }

    /// The finished run, or `None` when no face or edge survived.
    pub(crate) fn into_run(self) -> Option<skpwright::GeometryRun> {
        if self.faces.is_empty() && self.edges.is_empty() {
            return None;
        }
        Some(skpwright::GeometryRun {
            def_index: None,
            mesh: skpwright::Mesh {
                vertex_pids: vec![0; self.vertices.len()],
                vertices: self.vertices,
                faces: self.faces,
                edges: self.edges,
                vertices_in: Vec::new(),
            },
            ..Default::default()
        })
    }
}
/// Canonical key of one segment's endpoint coordinates, for de-duplicating a
/// retraced segment inside a polyline.
pub(crate) type CoordinatePair = ([u64; 3], [u64; 3]);
/// Canonical (order-independent) coordinate key of one point.
pub(crate) fn point_key(point: [f64; 3]) -> [u64; 3] {
    [point[0].to_bits(), point[1].to_bits(), point[2].to_bits()]
}
/// Canonical coordinate pair of a segment.
pub(crate) fn coordinate_pair(a: [f64; 3], b: [f64; 3]) -> CoordinatePair {
    let (a, b) = (point_key(a), point_key(b));
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}
/// Accumulates the compatibility report while the model is built.
pub(crate) struct Report {
    pub(crate) connector: &'static str,
    pub(crate) entries: Vec<CompatEntry>,
    pub(crate) capabilities: Vec<EntityCapability>,
    /// Geometries that produced no output at all.
    pub(crate) dropped: usize,
    /// Geometries written in full.
    pub(crate) exact: usize,
    /// Every source entity `collect` selected, including ones that later
    /// contribute no geometry (all triangles degenerate, every wire segment
    /// zero-length). This is what `max_output_entities` budgets: a source that
    /// writes nothing still consumed budget, so counting only written sources
    /// would let a document of dropped bodies bypass the limit.
    pub(crate) sources_seen: usize,
    /// Geometries that contributed geometry to the merged run. Kept apart from
    /// [`Report::sources_seen`] because it drives exact reporting and the
    /// one-run grouping note, neither of which should count a silent source.
    pub(crate) sources_written: usize,
    /// Human-facing reasons behind a `Missing`/`Partial` verdict.
    pub(crate) reasons: Vec<String>,
    /// Set when layers/materials/colours had to be flattened.
    pub(crate) flattened: bool,
    /// A source mesh carried per-vertex colours, which a face cannot hold.
    pub(crate) colours_dropped: bool,
    /// A source mesh carried per-vertex normals; faces get their own Newell
    /// normal instead.
    pub(crate) normals_dropped: bool,
    /// Free wire-edge segments written into the merged run.
    pub(crate) free_edges_written: usize,
    /// Zero-length display segments skipped while writing free edges.
    pub(crate) zero_length_edges: usize,
    /// Written meshes that reference a document base-colour texture, one entry
    /// per source entity (the message names the entity and the texture key).
    pub(crate) texture_losses: Vec<(cad_domain::ObjectId, String)>,
    /// How many of those texture entries were recorded by the last model build.
    pub(crate) texture_count: usize,
    /// Mesh-bearing display bodies whose stored edges were not written, one
    /// entry per source entity (ADR-0049 §2).
    pub(crate) stored_edge_losses: Vec<(cad_domain::ObjectId, usize)>,
    /// How many of those edge entries were recorded by the last model build.
    pub(crate) stored_edge_count: usize,
}
