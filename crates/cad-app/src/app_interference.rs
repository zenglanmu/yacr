//! `INTERFERENCECHECK`: bounded, read-only interference evaluation of between
//! two and eight selected whole bodies or meshes, checked pairwise. An empty
//! selection is not an arity refusal: it auto-collects every top-level
//! `Body3d`/`Mesh` row in the current document's model space (ascending entity
//! id order) and applies the same 2..=8 limit. The optional `IGNOREHIDDEN`
//! keyword (payload `ignore_hidden: true`) drops rows whose layer is not
//! visible in the drawing's layer table or that the session `hidden_entities`
//! set names, before the 2..=8 limit is applied. Bare `INTERFERENCECHECK`
//! (payload `None` or `ignore_hidden: false`) keeps the original unfiltered
//! collection, selection order and error precedence exactly.
//!
//! One `interference.bounds` diagnostic is emitted per selected row first, then
//! every pair is screened in selection order. Axis-aligned display boxes are the
//! first filter: disjoint boxes **prove** the pair cannot interfere, so the
//! kernel is never called for it. Overlapping boxes are then routed:
//!
//! * when both operands are exact closed `Body3d` solids and the carrier
//!   injected a [`cad_kernel_adapter::SolidModeler`], the modeler computes the
//!   real `Boolean { op: Intersect }` and its `MassProperties`. The report
//!   (`interference.volume`) carries the intersection volume, surface area and
//!   centroid at the kernel's **requested** relative accuracy — an estimate,
//!   never a proved bound. At most four overlapping pairs per command take
//!   this exact path; any further eligible overlapping pair is reported as
//!   `interference.candidate` with `interference.pair_budget`;
//! * an empty kernel intersection or a zero-volume result is reported as
//!   `interference.none` (contact or no penetration), never as a 0-volume
//!   candidate;
//! * a mesh, a body without an exact closed B-rep, a carrier without a modeler,
//!   a busy background boolean, or a kernel refusal/failure keeps the
//!   `interference.candidate` diagnostic with a named reason; no volume is
//!   fabricated. These non-exact outcomes never consume the exact-pair budget.
//!
//! # Synchronous carve-out (iron rule 10)
//!
//! Like `MASSPROP` of exact bodies, this is one bounded read: the modeler is
//! called synchronously on the command thread with an always-`false`
//! cancellation probe. While a background solid boolean owns the kernel mutex
//! the command refuses by name (`interference.kernel_busy`) instead of blocking
//! behind it. There is no batch progress and no mid-kernel cancellation; at most
//! four two-body intersections (one boolean plus one mass-properties
//! integration each) are the declared budget. The command is read-only: it
//! never writes the drawing, creates no temporary entity and adds no undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{BodyExact, BodyKind, BrepData, TaskStamp};
include!("volume_tolerance.rs");
include!("interference_check.rs");
include!("interference_interfere.rs");
include!("interference_slice.rs");
