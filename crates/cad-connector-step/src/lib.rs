//! ISO 10303-21 (STEP) import adapter for AP203/AP214/AP242.
//!
//! STEP carries an exact B-rep, not a mesh. This adapter uses
//! [`cadmpeg_codec_step`] to decode the Part 21 file into `cadmpeg-ir`'s neutral
//! topology and [`cadmpeg_tessellate`] to turn each face into triangles. The
//! neutral meshes are written through the shared
//! [`cad_connector_core::MeshImport`] scaffold, so STEP publishes exactly the same
//! capability rows as OBJ/STL: draw/pick verified, measure unsupported (a mesh
//! is not a MEASURE target, and the exact B-rep is not exposed to the domain).
//!
//! Losses are never silent:
//! * Every per-face tessellation refusal becomes one diagnostic with
//!   [`DIAG_FACE_REFUSED`] and makes the import `Partial`. Refusals are real:
//!   on the reference samples they are a minority of faces (for example 155 of
//!   156 on NIST `nist-ctc05`, 22 of 25 on an ABC AP214 file), never a
//!   guarantee.
//! * Every `DecodeReport::losses` entry is propagated under
//!   `import.step.loss.<codec code>` with its severity in the message.
//!   Warning/Error/Blocking losses make the import `Partial`.
//! * A body whose faces all tessellate to nothing, unattributed faces, dropped
//!   normals and uninstantiated bodies are each reported by their own code.
//! * A file whose every face is refused is a [`CadError::Unsupported`], never an
//!   empty success.
//!
//! **Bounded loop-order salvage.** Some AP214 producers emit `EDGE_LOOP`
//! records whose `ORIENTED_EDGE` members are out of sequence (and sometimes
//! with a reversed `.T.`/`.F.` flag) even though each loop's undirected edge
//! set is a single closed cycle; cadmpeg then rejects every topology root with
//! `topology.root-rejected: ... edge loop continuity ...` and transfers no
//! face. When the report carries such a continuity rejection, [`salvage`]
//! reorders each repairable loop in the Part 21 text and flips only the flags
//! it must, then decodes again. It also reverses a repaired loop whose Newell
//! normal disagrees with its `PLANE` surface and `FACE_OUTER_BOUND`/
//! `FACE_BOUND` role: cadmpeg classifies a clockwise loop as a hole and refuses
//! a face that has only holes. Coordinates, curves and face ids are never
//! edited. A successful repair records [`LOOP_ORDER_REPAIRED`] and makes the
//! import `Partial`; if the reordered text still yields no face, the original
//! decode result is kept and [`NO_BREP_FACES`] fires exactly as before.
//!
//! Two facts come from the verified `cadmpeg-ir` 0.6.12 source, not from
//! guesses:
//!
//! * **Units.** The IR stores every length in **millimetres** and its canonical
//!   unit wire has exactly one variant (`Millimeter`); it does not expose the
//!   declared STEP unit. The codec rescales each source record to millimetres,
//!   so this adapter reports millimetres and records
//!   [`DIAG_UNITS_CANONICALISED`]. If the decoder's own
//!   `geometry.document-length-unit-unresolved` loss is present the coordinates
//!   are unscaled, so the adapter falls back to
//!   [`UnitContext::drawing_units`] and records [`DIAG_UNITS_UNKNOWN`] instead
//!   of assuming millimetres.
//! * **Placement.** Per-face meshes are in local body coordinates. Assembly
//!   placement comes from `Model::occurrences` (`Occurrence::transform` composed
//!   through `OccurrenceParent`) and `ProductDefinition::bodies`; see
//!   [`placement`]. If any placement is unresolved/ambiguous in the decode
//!   report, a multi-body file is refused with
//!   [`ASSEMBLY_PLACEMENT_UNSUPPORTED`] rather than stacking every body at the
//!   origin.
//!
//! `cadmpeg-ir` 0.6.12 added two feature-tree operations
//! (`FeatureOperation::InsertComponents` / `ComponentTransfer`) without changing
//! `IR_VERSION`. This adapter reads geometry, topology, products and the decode
//! report only — never `Model::features` — and `cadmpeg-codec-step` 0.6.12 does
//! not decode AP242 feature trees, so neither operation can reach this crate and
//! nothing is dropped silently here. The one exhaustive IR match in this crate
//! (`OccurrenceParent`, `placement.rs`) has no `_` arm, so a new variant there is
//! a compile error rather than a silent fallback.
//!
//! IFC files also start with `ISO-10303-21;`. `detect_format` separates them
//! into `DrawingFormat::Ifc`, and the dispatcher routes them to
//! `cad-connector-ifc`. This adapter repeats the `FILE_SCHEMA` check before
//! invoking cadmpeg and refuses with [`IFC_SCHEMA_REFUSED`], so a direct caller
//! cannot decode IFC as AP203/AP214/AP242 either.

#![allow(unused_imports, unused_macros)]
mod placement;
mod salvage;

use std::collections::{BTreeMap, BTreeSet};

use cad_connector_core::{
    compute_identity, ifc_schema, ConnectorDescriptor, ImportCapability, ImportLimits, ImportPhase,
    ImportProgress, ImportProgressSink, ImportReport, ImportRequest, ImportedDrawing, Importer,
    MeshImport, NoopProgress, SpecVisibility, IFC_SCHEMA_REFUSED,
};
use cad_db::EntityColor;
use cad_domain::{CadError, CadResult, Diagnostic, Mesh, Point3, Unit, UnitContext};
use cadmpeg_ir::document::CadIr;
use cadmpeg_ir::ids::FaceId;
use cadmpeg_ir::report::decode::DecodeReport;
use cadmpeg_ir::report::Severity;
use cadmpeg_ir::topology::{Body, Region, Shell};
use cadmpeg_tessellate::{Options as TessellationOptions, Tessellator};

use placement::{placements_of, resolve_body_placements, Affine, PlacementPlan};

#[cfg(test)]
mod tests;

#[path = "lib/lib_descriptor_step.rs"]
mod lib_descriptor_step;
#[path = "lib/lib_diag_face_refused.rs"]
mod lib_diag_face_refused;
#[path = "lib/lib_placed_mesh.rs"]
mod lib_placed_mesh;
pub use lib_descriptor_step::DESCRIPTOR_STEP;
pub(crate) use lib_diag_face_refused::{
    BodyGroup, LossView, TessellationStats, LENGTH_UNIT_LOSS, PLACEMENT_LOSS_CODES,
};
pub use lib_diag_face_refused::{
    StepImporter, ASSEMBLY_PLACEMENT_UNSUPPORTED, DIAG_BODY_UNINSTANTIATED,
    DIAG_DEGENERATE_TRIANGLE, DIAG_EMPTY_BODY, DIAG_FACE_EMPTY, DIAG_FACE_REFUSED,
    DIAG_FACE_UNATTRIBUTED, DIAG_NORMALS_DROPPED, DIAG_UNITS_CANONICALISED, DIAG_UNITS_UNKNOWN,
    LOOP_ORDER_REPAIRED, NO_BREP_FACES, NO_TESSELLATED_FACES, STEP_MESH_TYPE_KEY,
};
pub(crate) use lib_placed_mesh::{
    body_color, body_faces, body_groups, decode_losses, index_to_u32, millimetre_units, place_mesh,
    tessellate_body, PlacedMesh,
};
