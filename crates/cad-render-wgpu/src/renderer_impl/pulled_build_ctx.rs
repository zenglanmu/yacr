use super::*;

/// Mutable build state shared by the two accelerated class builders.
///
/// The reuse plan, retained base segments and diagnostics are decided before the
/// error-scoped build and live here so the line and mesh builders can update them
/// without re-deriving any of it.
pub(super) struct PulledBuildCtx {
    pub(super) checkpoint: Option<PulledPrefixCheckpoint>,
    pub(super) establish: Option<usize>,
    pub(super) reuse_line_boundary: Option<usize>,
    pub(super) reuse_mesh_boundary: Option<usize>,
    pub(super) reusable_line_segments: Vec<PulledLineSegment>,
    pub(super) reusable_mesh_segments: Vec<PulledMeshSegment>,
    pub(super) line_base_ranges: Vec<(usize, usize)>,
    pub(super) mesh_base_ranges: Vec<(usize, usize)>,
    pub(super) reuse_failed: bool,
    pub(super) limit: u64,
    pub(super) unsegmentable: Option<(u64, u64)>,
    pub(super) table_bytes_uploaded: u64,
}
