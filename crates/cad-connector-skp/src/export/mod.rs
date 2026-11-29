//! SketchUp (`.skp`) export writer.
//!
//! `skpwright` 0.6.0 authors the **2026 container** (`{26.x}`, a ZIP archive of
//! tagged records) from a [`skpwright::Model`]. Its mesh vertices are metres and
//! the crate converts them to the inches the container stores, so this writer
//! must scale `cad-db` coordinates by the document's **declared** source unit.
//! There is no default unit: a job without a known unit is refused
//! ([`UNITS_UNKNOWN`]) rather than guessed.
//!
//! Scope: a projection of the `cad-db` authority into SketchUp faces and
//! free-standing edges.
//!
//! * **One** root [`skpwright::GeometryRun`] (`def_index: None`) holds every
//!   written source. The pinned writer emits only the *first* root run
//!   (`build26.rs`: `model.geometry.iter().find(|r| r.def_index.is_none())`), so
//!   the earlier one-run-per-source layout silently dropped every source but the
//!   first while still reporting them exact. Sources are merged in deterministic
//!   database order and each source's triangle indices are offset by the running
//!   vertex base; grouping is the price, named once by
//!   [`ENTITY_GROUPING_FLATTENED`] when more than one source is written.
//! * Every triangle becomes one triangular [`skpwright::MeshFace`] with its own
//!   unit Newell normal. Collinear/zero-area triangles are dropped by name
//!   ([`DEGENERATE_TRIANGLE`]). Each written triangle's three sides are
//!   regenerated as `MeshEdge`s (one canonical pair each, shared across sources).
//! * A display body with **no** triangles but non-empty `display.edges` is
//!   written as free edges: each polyline appends its own endpoints (no welding
//!   to mesh vertices or other polylines), chains its N>2 points into N-1
//!   segments with the interior indices shared, and each segment becomes a
//!   default [`skpwright::MeshEdge`] (`curve: None`, layer 0, no material,
//!   default flags). Repeated endpoint pairs inside one polyline are written
//!   once; zero-length segments are skipped by name ([`ZERO_LENGTH_EDGE`]).
//!   Collapsing a retraced duplicate pair is coordinate normalization (the
//!   written edge set is unchanged), so such a source still counts `exact`; a
//!   source with a skipped zero-length segment does not, because that segment
//!   is geometry the file does not carry. A wire body whose segments are **all**
//!   zero-length contributes nothing at all, so the entity itself is dropped by
//!   name ([`WIRE_BODY_NO_WRITABLE_EDGES`]) instead of leaving an empty written
//!   model behind a `Partial` note.
//!   Curve/arc identity, per-edge flags, material and layer have no carrier in
//!   a display polyline and are reported once ([`EDGE_SEMANTICS_NOT_WRITTEN`]).
//! * A **mesh-bearing** display body's stored edge set/segmentation is not
//!   copied (ADR-0049 §2): its triangles are written and only their boundaries
//!   are regenerated, so a stored face-boundary edge survives as a triangle
//!   boundary while loose or separately segmented stored edges do not. Each
//!   affected entity gets a `Partial` [`STORED_EDGES_NOT_WRITTEN`] entry. When
//!   every triangle is degenerate and the body therefore writes no surface
//!   geometry, only the drop is reported ([`DEGENERATE_TRIANGLE`]); no
//!   stored-edge loss is claimed for an entity that wrote nothing.
//! * Layers, materials, colours and every other non-mesh semantic are **not**
//!   written; when a source entity carries one, the report says so
//!   ([`LAYER_MATERIAL_FLATTENED`]). Per-vertex colours and normals are named
//!   separately ([`COLORS_DROPPED`], [`NORMALS_DROPPED`]) because neither has a
//!   SketchUp face carrier. Geometry the writer cannot represent is a
//!   dropped entry ([`UNSUPPORTED_GEOMETRY`]), never a silent omission.
//! * Byte-identical output for the same document: the save time and the GUID
//!   seed are fixed ([`export_env`]) instead of taken from the system clock.
//!
//! Evidence boundary: the bytes are a container the pinned **reader** can parse
//! back (self-consistency only). No SketchUp/Trimble product was used to open
//! them, and this is not a vendor acceptance claim.
//!
//! The descriptor is supplied by the caller ([`SkpExporter::new`]) so this
//! writer half does not declare connector metadata of its own: the merged crate
//! root declares the single [`crate::DESCRIPTOR_SKP`] (it describes both
//! directions) and the registry passes it in.
//!
//! ```text
//! cad-db (source units) --× metres per source unit--> skpwright::Model (metres)
//!     --Document::from_model_with(WriteEnv)--> 2026 container bytes
//! ```

#![allow(unused_imports, unused_macros)]
mod write;

#[cfg(test)]
mod tests;

use cad_connector_core::{
    CompatCounts, CompatEntry, CompatReport, ConnectorDescriptor, ExportJob, ExportOutput,
    ExportSpace, Exporter, FidelityLevel, ReportDirection,
};
use cad_domain::{CadError, CadResult, Completeness, EntityCapability, SupportStatus};

pub use write::{
    export_env, metres_per_source_unit, COLORS_DROPPED, DEGENERATE_TRIANGLE,
    EDGE_SEMANTICS_NOT_WRITTEN, ENTITY_GROUPING_FLATTENED, LAYER_MATERIAL_FLATTENED,
    LIMITS_EXCEEDED, MISMATCHED_DESCRIPTOR, MODEL_REJECTED, NORMALS_DROPPED, NO_GEOMETRY,
    PAPER_SPACE_DROPPED, STORED_EDGES_NOT_WRITTEN, TEXTURE_NOT_WRITTEN, UNITS_UNKNOWN,
    UNSUPPORTED_GEOMETRY, WIRE_BODY_NO_WRITABLE_EDGES, WRITE_FAILED, WRITE_SEED, WRITE_UNIX_TIME,
    ZERO_LENGTH_EDGE,
};

mod append_mesh_source;
pub(crate) mod new;
mod skp_exporter;
pub use skp_exporter::SkpExporter;
pub(crate) use skp_exporter::{
    coordinate_pair, point_key, CoordinatePair, MergedRun, Report, SourceGeometry,
};
