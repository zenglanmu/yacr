//! Read-only inquiry commands: `LIST`, `STATUS` and `FS`.
//!
//! All three are **report-only**: they open no transaction, bump no revision,
//! record no undo entry and never publish a `ChangeSet`. `LIST` and `STATUS`
//! also mutate no session state; `FS` mutates only the session selection (a
//! read-only union), so Viewer and Work both admit the three commands.
//!
//! Declared divergences from AutoCAD (pinned in `docs/autocad-2026-command-coverage.md`):
//!
//! * `LIST` reads the **current selection** instead of prompting "Select
//!   objects"; a non-addressable ref is reported per-ref (`list.not_addressable`)
//!   and does not abort the whole report. A directly addressable entity is
//!   reported in **any** space — model, paper and block definition rows all
//!   resolve through the same `drawing.entity(id)` path (block-instance
//!   *members* still need their own ref path and are reported, not expanded).
//!   The report names the entity's space and every display property this build
//!   models: canonical colour/linetype/linetype scale/lineweight/transparency
//!   (ByLayer/ByBlock or the explicit value), the baked hidden (visibility)
//!   flag, the geometry source, the annotative flag, the resolved TEXT style
//!   name, the DIMENSION style name and (in the geometry summary) the INSERT
//!   block name. Thickness and extrusion are **not modelled** by this build and
//!   the report says so; 3D data is out of scope build-wide;
//! * `STATUS` prints the drawing's stored `$INSBASE`/`$LIMMIN`/`$LIMMAX` values
//!   (`status.limits_base`) and names an absent one instead of defaulting it; it
//!   does **not** track drawing creation/edit time or memory usage and says so
//!   with explicit `status.not_tracked` diagnostics;
//! * `FS` is an Express tool (command-line only, no ribbon button). `FSMODE=OFF`
//!   (AutoCAD's initial value) adds only **directly touching** entities — a
//!   crossing and a tangent contact both count — never a transitive chain;
//!   `FSMODE=ON` follows the transitive **tangent** chain and refuses by name what
//!   it cannot chain (`fs.chain_nontangent`, `fs.chain_ambiguous`,
//!   `fs.chain_bound`; see [`super::fs_chain`]). It enumerates directly addressable
//!   model-space entities only — block instance members are not expanded, and
//!   hidden layers are skipped.

#![allow(unused_imports, unused_macros)]
use cad_domain::{MLeaderContentKind, TolerancePolicy};
use cad_geometry::{distance, DefaultGeometryEngine};

use super::*;

mod document_drawing;
mod list_objects;
pub(crate) use document_drawing::{
    display_summary, document_drawing, fmt_point, geometry_summary, handle_label, layer_label,
    require_none_payload, space_label, truncate_text, type_summary,
};
