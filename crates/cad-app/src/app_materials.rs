//! `PAINT` and `MATERIALS`: SketchUp's Paint Bucket at the command layer.
//!
//! # Shapes
//!
//! * `PAINT <name>` applies one material to the **current selection**: whole,
//!   directly addressable entities and mesh faces (`SelectionRef.sub_element`
//!   carrying a `Mesh.face_sources` key). A face selection paints only that face
//!   and wins over the entity's own material; no block-instance path is
//!   accepted. The name resolves in the document table first and then in the
//!   built-in palette; painting a built-in creates the document row on first
//!   use, so a document only ever stores the materials it actually uses. One
//!   paint is one `tables/materials.json` write, one revision and one undo step;
//!   the first paint that changes nothing is refused as `paint.no_change`.
//! * `MATERIALS` is the read-only report (the command-level Materials Browser):
//!   the document's materials with their colours and painted-entity counts, plus
//!   the built-in palette names. `MATBROWSEROPEN`/`MATEDITOROPEN` are the
//!   chrome-local dialog entry words and answer the same read-only report over
//!   IPC. None of them writes.
//! * `MATERIAL <name> RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW|COPY` edits
//!   or creates one row (one whole-table write and one undo step). `NEW` refuses
//!   a duplicate name instead of reusing a row; `COPY` copies values (and the
//!   texture key) from a document row or built-in into a fresh unassigned row.
//!
//! # Refusals
//!
//! `paint.requires_material` (no name), `paint.unknown_material` (neither the
//! document nor the palette has it), `paint.selection_required`,
//! `paint.not_addressable` (a block member), `paint.face_not_paintable` (the
//! sub-element is not a mesh face), `paint.face_unknown` (the face key is not in
//! the mesh's `face_sources`), `paint.mixed_targets` (a whole-mesh ref and a face
//! ref on the same entity), `paint.selection_changed` (the row is gone),
//! `paint.insert_not_paintable` (an INSERT is not an expanded row, so painting it
//! would render nothing) and `paint.no_change`. A refusal happens before the
//! table write and records no undo step.
//!
//! # Scope
//!
//! Paint is per **entity** or per **mesh face**. A material row carries an
//! optional base-colour texture key in addition to its colour; the key names
//! one entry of the open document's own texture library (the mesh texture/PBR
//! channels importers fill are untouched). A face key that no longer exists (a
//! mesh edit dropped the face) stays stored but is inert: the report names it
//! rather than pretending the paint is visible.

use super::*;
use crate::app_extrude::invalid;
use cad_domain::material::{builtin_material, color_hex, markers, MaterialDocument, MATERIAL_CAP};
use cad_history::DrawingUndoRecord;
include!("material_texture.rs");

impl Application {}
include!("paint_selection.rs");
include!("list_materials.rs");
include!("mesh_face.rs");
