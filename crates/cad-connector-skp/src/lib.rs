//! SketchUp (`.skp`) **preview** import adapter.
//!
//! This is a preview path, not a measurement path. [`skpwright`] 0.6.0 is a
//! clean-room reader (no Trimble SDK, no SDK-derived knowledge) for both
//! containers SketchUp has used: the stream container of releases 3–8 and
//! 2013–2020, and the ZIP/tagged-record container of 2026 and 2027. It returns
//! one materialized mesh per geometry run with **vertices already in metres**,
//! faces as ordered vertex rings with holes, and a composed scene of instances
//! with row-major world transforms.
//!
//! What that buys, and what it does not:
//!
//! * **Read** is real: model geometry runs, instances/components and groups,
//!   per-instance transforms, tags (layers), hidden flags, materials with
//!   colour, opacity, and front-face base-colour textures (ADR-0038): an
//!   embedded image is registered as a document asset and the face group carries
//!   §4v UV0. SketchUp's own line/curve geometry is carried as real edges
//!   (ADR-0049): a material group whose visible face rings are all backed by
//!   `MeshEdge` records becomes a display body with those boundary edges, and
//!   the remaining visible edges become standalone wire bodies.
//! * **Not imported:** back-face textures, images that only exist as external
//!   paths, scenes/pages, section planes, annotations, dynamic-component
//!   attributes, and any CAD semantics. Edge soft/smooth flags, per-edge
//!   materials on face boundaries, and curve geometry (flattened to its chord)
//!   are reported rather than modelled. A file with neither triangles nor edges
//!   is an **explicit refusal** ([`NO_GEOMETRY`]); an edge-only file imports as
//!   `Partial` wire bodies ([`DIAG_EDGES_ONLY`]), never as an empty success.
//! * Tags are flattened onto layer `0` (the shared mesh-import contract inserts
//!   a single layer) but **visibility is honoured**: hidden instances, hidden
//!   faces, hidden/soft edges and invisible tags are pruned, and the counts are
//!   reported.
//! * Every successful import is `Completeness::Partial`. `measure` is
//!   `Unsupported` for triangle-only carriers and `Partial` for a carrier that
//!   stored real visible display edges (endpoint/midpoint snap only, no
//!   area/volume).
//!
//! The status ceiling follows the release, because the reader's own support
//! matrix does: releases with observed corpus files (3–8, 2013–2020, 2026,
//! 2027) may claim `Verified`; 2021–2025 are read through the 2026 container by
//! **container equivalence only** (no observed sample), so they are
//! `Unverified`; anything else is refused.
//!
//! Units are metres: `skpwright` converts the stored inches and the composed
//! node translations to metres. See [`DIAG_UNITS_METRES`].

#![allow(unused_imports, unused_macros)]
mod convert;
// Real `MeshEdge` records: visibility, canonical endpoints and the
// face-boundary / standalone-wire split (ADR-0049). Split out for the code-size
// gate.
mod edges;
// The textured-material bridge (asset registration + §4v UV planning), split
// out for the code-size gate.
mod texture;

/// The writer half of this connector (the 2026/2027 container).
pub mod export;

#[cfg(test)]
mod tests;

pub use convert::{
    determinant3, material_style, read_scene, style_of, FaceSkip, PlacedEdges, PlacedMesh,
    SkpScene, SkpStats, DEFAULT_MAX_MESH_EDGES, MAX_DEPTH,
};
pub use edges::EdgeStats;
pub use export::SkpExporter;

use cad_connector_core::{
    compute_identity, ConnectorDescriptor, ImportCapability, ImportPhase, ImportProgress,
    ImportProgressSink, ImportReport, ImportRequest, ImportedDrawing, Importer, MeshImport,
    NoopProgress,
};
use cad_db::{EntityColor, EntityRenderAttributes, EntityTransparency};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, CadError, CadResult, Completeness, Diagnostic,
    EntityCapability, Mesh, Point3, Precision, SupportStatus, UnitContext,
};

#[path = "lib/lib_apply_ceiling.rs"]
mod lib_apply_ceiling;
#[path = "lib/lib_preview_body_reason.rs"]
mod lib_preview_body_reason;
pub use lib_apply_ceiling::DESCRIPTOR_SKP;
pub(crate) use lib_apply_ceiling::{
    apply_ceiling, record_document, record_edges, record_losses, record_version, weaker,
};
pub use lib_preview_body_reason::{
    ceiling_for, major_release, SkpImporter, DIAG_BACK_TEXTURE_NOT_IMPORTED, DIAG_DOCUMENT,
    DIAG_EDGES_HIDDEN_FALLBACK, DIAG_EDGES_ONLY, DIAG_EDGE_CURVES_FLATTENED,
    DIAG_EDGE_FLAGS_NOT_MODELED, DIAG_FACES_DROPPED, DIAG_GROUPS_WITHOUT_EDGE_RECORDS,
    DIAG_HIDDEN_PRUNED, DIAG_LAYERS_FLATTENED, DIAG_MEASURE_EDGES_PARTIAL, DIAG_PREVIEW_GEOMETRY,
    DIAG_TEXTURES_NOT_SAMPLED, DIAG_TEXTURE_UNAVAILABLE, DIAG_UNITS_METRES, DIAG_UV_UNAVAILABLE,
    DIAG_VERSION, DIAG_VERSION_UNVERIFIED, LIMITS_EXCEEDED, NOT_A_SKETCHUP_FILE, NO_GEOMETRY,
    PARSE_FAILED, SKP_EDGE_TYPE_KEY, SKP_MESH_TYPE_KEY, VERSION_UNSUPPORTED,
};
pub(crate) use lib_preview_body_reason::{
    preview_body, PREVIEW_BODY_REASON, PREVIEW_EXACT_REASON, PREVIEW_WIRE_EXACT_REASON,
};
