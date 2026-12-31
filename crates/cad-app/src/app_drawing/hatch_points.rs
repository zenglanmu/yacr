//! HATCH **Pick points**: one hatch from the internal point(s) captured inside
//! the running HATCH command (P0 of the multi-step creation work).
//!
//! The boundary source is the **internal point** the user picked, exactly like
//! [`crate::CommandId::HatchPoint`], but the command is the same
//! [`crate::CommandId::Hatch`] the selection form uses: the payload
//! [`CommandPayload::HatchPoints`] replaces `Hatch { refs }`, so the fill
//! parameters are the **same** session typed channel and the commit is the same
//! one-transaction funnel.
//!
//! # One pipeline
//!
//! `create_hatch_from_points` (this module) and `create_hatch_point`
//! ([`super::hatch_internal_point`]) share [`resolve_picked_boundaries`]: for each
//! seed it runs the existing discovery (`discover_candidates` → `choose_boundary`
//! → the smallest containing loop plus every nested island), projects into the
//! first seed's `+Z` plane frame, collapses loops already contributed by an
//! earlier seed, and returns exactly the values the unique creation-path
//! constructor [`HatchGeometry::new`] consumes. A one-seed `HatchPoints` payload
//! is therefore **field-for-field** the same hatch as `HATCHPOINT`.
//!
//! # Declared P0 limits (do not read more into this form)
//!
//! * the interactive [`crate::draw_tool::DrawToolKind::HatchPick`] capture is
//!   open-ended with a one-point minimum (`AtLeast(1)`); every additional
//!   internal point accumulates, then **Enter** applies (Esc cancels through the
//!   generic capture cancel);
//! * model space only, exactly like `HATCHPOINT` (`hatch.points_not_model`);
//! * every seed must share the first seed's elevation (`hatch.points_mixed_plane`);
//! * boundary candidates and the island rule are the HATCHPOINT v1 set (whole
//!   visible `Circle`/full `Ellipse`/closed `Polyline` plus stitched `LINE`/`ARC`
//!   faces in the seed's `+Z` plane); the current selection is read only by the
//!   creation-time option selectors, never as the boundary itself;
//! * the creation-time [`HatchPickOptions`] (`boundary_set`, `excluded`,
//!   `additions`) are applied inside this one pipeline: a boundary set narrows
//!   the discovery sources, `excluded` removes sources **before** discovery
//!   (re-discovery, never a forced loop deletion) and `additions` merges whole
//!   closed loops into the result; the source entities are retained;
//! * no live preview, no in-canvas object-pick mode for Remove/Add (the option
//!   selectors consume the current selection) and no current-viewport
//!   boundary-set default — all declared out of scope. `HPGAPTOL` (the session
//!   system variable, default `0.0`) **is** read: when positive, the internal-
//!   point face walk bridges free endpoints of open `LINE`/`ARC` chains whose
//!   distance is at most the tolerance with straight segments (greedy nearest
//!   gap, each endpoint used once) before dangling chains are pruned — the
//!   selection stitcher uses the same rule, and `hatch.gap_bridged` reports the
//!   count and tolerance. `0` keeps the pre-tolerance discovery exactly.
//!   A boundary association IS recorded for the final source entities (a
//!   record only: boundary edits do not update the hatch automatically; a
//!   bridge segment is never an association source);
//! * the boundary entities are **retained**; one transaction / one undo step.
//!
//! # Refusals (stable codes, nothing written)
//!
//! * `hatch.points` — an empty seed list (a payload-only caller can send one);
//! * `hatch.points_not_model` — the active space is not model space;
//! * `hatch.points_mixed_plane` — a later seed is on another elevation;
//! * `hatch.boundary_invalid` — a non-finite seed;
//! * `hatch.boundary_on_edge` / `hatch.boundary_not_found` /
//!   `hatch.boundary_ambiguous` — the shared pick rules (the official "a closed
//!   boundary could not be determined" case is `hatch.boundary_not_found`);
//! * `hatch.boundary_face_degenerate` and every `HatchGeometry::new`
//!   creation-path rejection, mapped through [`hatch_creation_refusal`];
//! * `hatch.set_empty` / `hatch.set_not_candidate` — the boundary set is
//!   `Some` but empty, or names a ref that is not a visible, directly
//!   addressable, model-space closed shape or `LINE`/`ARC` edge in the seed
//!   plane (never widened back to the whole drawing);
//! * `hatch.remove_not_candidate` — an `excluded` ref is not such a source;
//! * `hatch.add_not_candidate` — an `additions` ref is not a whole closed
//!   circle/full ellipse/closed polyline in the seed plane;
//! * `hatch.add_conflict` — an added entity is also excluded, or the added loop
//!   duplicates a loop already in the boundary definition.
//!
//! # Creation-time boundary options (`HatchPickOptions`)
//!
//! The options apply only to this **Pick points** payload; the `HatchPick`
//! capture carries them from its session option entry points
//! (`HATCHBOUNDARYSET` / `HATCHREMOVEBOUNDARIES` / `HATCHADDBOUNDARIES`, each
//! consuming the real current selection), and the Select Objects payloads
//! (`Hatch`/`HatchPattern`) never read these options.
//!
//! * **Boundary set** — `Some(refs)` restricts every seed's discovery sources to
//!   exactly those entities; an empty set is refused and a seed outside the named
//!   set is the shared `hatch.boundary_not_found` (no whole-drawing fallback).
//! * **Remove boundaries (`excluded`)** — the named entities are removed from
//!   the discovery source set *before* the closed-entity scan and the `LINE`/
//!   `ARC` face walk, so the boundary is re-discovered from what remains. An
//!   excluded island therefore disappears and the filled area grows; excluding
//!   every containing boundary refuses with `hatch.boundary_not_found`; source
//!   entities are never deleted.
//! * **Add boundaries (`additions`)** — whole closed shapes are converted to
//!   bulged loops and appended to the loop set merged across seeds. They are
//!   merged **after** the `boundary_set`-filtered discovery and do not have to
//!   be named in `boundary_set` (fixed combined rule). A new loop inside the
//!   existing boundary is a new island, an enclosing loop is a new outer loop;
//!   a duplicate loop or an entity also listed in `excluded` is
//!   `hatch.add_conflict`, and touching/crossing additions are refused by
//!   `HatchGeometry::new`.

#![allow(unused_imports, unused_macros)]
use super::*;

use std::collections::BTreeSet;

use super::hatch_boundary::{plane_projection, plane_tolerance};
use super::hatch_internal_point::{
    choose_boundary, discover_candidates, discovery_source, hatch_pick_refusal, seed_plane,
    whole_closed_candidate, SourceFilter,
};
use super::hatch_parameters::{
    gap_bridged_diagnostic, hatch_creation_refusal, hatch_diagnostic, hatch_parameters, hatch_style,
};
use crate::command_id::hatch::HatchPickOptions;
include!("ring_tolerance.rs");
