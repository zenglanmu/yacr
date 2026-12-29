//! CPU mesh cluster LOD (ADR-0114 P3).
//!
//! This is the **render-derived** half of a large mesh: the authoritative
//! `BodyDisplay.mesh` in `cad-db` is never modified and picking/measurement/
//! export always read it. A batch above [`MIN_LOD_TRIANGLES`] gets a small set of
//! simplified triangle buffers built at upload; each simplified level carries a
//! real world-space error bound, and the frame selects the sharpest level whose
//! projected error stays below [`MAX_CLUSTER_ERROR_PX`] CSS pixels.
//!
//! # Simplification
//!
//! Vertices are clustered on a regular grid and welded per cell; triangles that
//! collapse to fewer than three distinct cells are dropped. The level error is
//! the maximum world distance from a cell representative to a cell corner
//! (`cell · √3 / 2`), so the screen-space error is a bounded estimate, not a
//! claim of losslessness. Clusters are spatial groups of about
//! [`CLUSTER_TRIANGLES`] triangles used for the diagnostics and (on native)
//! per-cluster GPU culling.
//!
//! Deliberately **not** done here: QEM edge collapse, per-cluster independent
//! simplification (which would need skirts for cracks), and a software
//! rasterizer/visibility buffer. Textured/coloured/PBR batches keep the original
//! mesh: welding would have to merge UVs/colours as well, and a wrong merge is
//! worse than no LOD.

include!("large_flat.rs");
include!("plan_frame.rs");
