//! Sub-element selection highlight overlay (spec F05 / F14).
//!
//! **Whole-entity selection is no longer an overlay.** Since P3a-2 an
//! entity-level selection/hover/hidden state is carried by the renderer's
//! *in-stream flags* path ([`FLAG_SELECTED`] / [`FLAG_HOVERED`] / [`FLAG_HIDDEN`],
//! see `cad-render-wgpu`), which tints (or discards) the resident scene geometry
//! in the shader — no second draw, no scene rebuild. `highlight_batches`
//! therefore only builds the **sub-element** overlay: a mesh face cannot be
//! expressed as a whole-batch flag because the static merged streams do not
//! re-upload per selection change, so a face still needs its own small draw (the
//! user explicitly authorized a separate draw for the few selected sub-elements).
//!
//! This module turns the **sub-element** [`SelectionRef`]s plus the already-built
//! [`DisplayRepresentation`]s into **overlay batches** that reuse the existing
//! [`RenderBatch`] type — there is deliberately no second renderer and no
//! mutation of the authoritative scene.
//!
//! ## What is converted
//!
//! | selection | overlay |
//! |---|---|
//! | whole entity (any primitive) | **nothing** — routed to the flags path, not here |
//! | mesh **face** sub-element | only the triangles whose `face_sources` match |
//!
//! The emitted batches use a distinct [`HighlightOptions::draw_order`] (default
//! [`HIGHLIGHT_DRAW_ORDER`], above the drawing but below the annotation overlay
//! so committed markup stays on top) and a configurable
//! [`HighlightOptions::alpha`] so a host can composite them after the scene.
//!
//! ## Explicit, non-silent limitations
//!
//! - **Entity-level refs contribute no batch.** They are the flags path: a
//!   whole-entity selection tints the resident geometry in-shader, so drawing a
//!   second overlay batch for it would double-highlight. This function silently
//!   ignores an entity-level ref **by design**; the app layer routes those refs
//!   to `cad_render_wgpu`'s `set_entity_flags` instead.
//! - **Highlight tint.** Since `RenderBatch` gained a per-batch RGB channel the
//!   overlay carries [`HighlightOptions::color`] (a selection tint); ordering and
//!   alpha blending still apply. A host that installs no tint uses the documented
//!   default.
//! - **A sub-element only resolves where the geometry carries a stable id.** A
//!   face is drawn iff `Mesh::face_sources[triangle]` equals the selected id;
//!   otherwise nothing is drawn and `highlight.face-missing` is reported. An
//!   edge has no source id in the domain mesh at all, so an edge sub-element is
//!   always unresolved. When the target fragment is **not a mesh** at all
//!   (wireframe `LineSegments`, a polyline, a conic) the distinct
//!   `highlight.primitive-unsupported` reason is reported instead: the face
//!   highlight needs a shaded body, and `face-missing` is reserved for a mesh
//!   whose source ids really do not contain the selection.
//! - **Hidden selections contribute nothing.** A ref rejected by the caller's
//!   `visible` predicate is skipped silently (a session choice, not a gap,
//!   exactly like the annotation overlay). A visible sub-element whose fragments
//!   are all fully transparent (`alpha <= 0`, which the renderer classifies
//!   invisible) is reported as `highlight.invisible` and still contributes no
//!   batch.
//! - **Text / image / instance primitives are not batched** by the scene (same
//!   as [`crate::SceneCache::build`]); a sub-element of one is an explicit
//!   `highlight.unsupported` diagnostic rather than a fake batch.

#![allow(unused_imports, unused_macros)]
use cad_domain::{Completeness, Diagnostic, Mesh, SelectionRef, SubElementId};
use cad_representation::{DisplayFragment, DisplayPrimitive, DisplayRepresentation};

use crate::{sanitize_alpha, RenderBatch, RenderTopology};

mod highlight_draw_order;
mod missing;
#[cfg(test)]
mod tests;
pub(crate) use highlight_draw_order::{
    face_only, mesh_batch, same_entity_instance, SelectionLabel,
};
pub use highlight_draw_order::{
    highlight_batches, HighlightOptions, HighlightScene, DEFAULT_HIGHLIGHT_ALPHA,
    DEFAULT_HIGHLIGHT_COLOR, FLAG_HIDDEN, FLAG_HOVERED, FLAG_SELECTED, HIGHLIGHT_DRAW_ORDER,
};
