//! `DETAILVIEW` exact `Body3d` sources (r200): the top-model scan expands
//! bodies into their deduplicated exact B-rep edges like `DRAWVIEW`, then
//! applies the existing detail boundary rules. Body LINE edges clip by their
//! XY projection (vertical edges collapse and contribute nothing); body
//! CIRCLE/ARC edges in the model XY plane (±Z normal) keep the exact/sampled
//! paths (a −Z ARC is re-expressed in the +Z frame); non-XY body circles/arcs
//! are projected onto model XY as sampled polylines clipped by the boundary
//! (counted once by `drawing.detail_approx` when a chord survives).
//! `Unavailable` bodies and `Unsupported` edges produce nothing (no display
//! fallback).

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use cad_domain::{BodyExact, BodyKind, BrepCurve, SemanticGeometry};
include!("rect_detail.rs");
include!("mixed_body.rs");
