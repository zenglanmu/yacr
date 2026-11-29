//! `QDIM` (AutoCAD 2026): the documented generation modes over the current
//! selection.
//!
//! The nine documented modes map onto one typed payload
//! ([`crate::QDimCommand`]): **Continuous** (default), **Staggered**,
//! **Baseline**, **Ordinate**, **Radius** and **Diameter** are the generation
//! modes; **Datum Point**, **Edit** and **Settings** are the payload's `datum`,
//! `remove` and `snap` option fields. Angular is deliberately absent — AutoCAD
//! 2026 has no angular QDIM mode.
//!
//! Linear modes derive **extension-line origins** from the selection: a straight
//! `LINE` contributes both endpoints (or its pairwise intersections when
//! `SETTINGS INTERSECTIONS` is selected — in that setting only selected LINEs
//! contribute; other entities are still per-item skips), a non-associative
//! linear/aligned
//! dimension its two extension origins, an ordinate dimension its feature point
//! and a radius/diameter dimension its arc point. Radial modes consume selected
//! `CIRCLE`/`ARC` entities instead.
//!
//! Every unsupported selected entity is a **per-item skip** with the stable
//! `qdim.skipped` diagnostic (never a silent drop); a selection with no usable
//! target is the named `qdim.no_targets` refusal. Whole-run refusals (another
//! document, block-instance member, sub-element, missing entity, non-model space)
//! are named before any write and change nothing.
//!
//! Declared readings (AutoCAD 2026 does not document them):
//!
//! * the **Staggered** increment is the resolved `DIMDLI` unless the payload
//!   overrides it (the documented `AutoCAD` help does not name the increment
//!   source);
//! * the chain direction is the first selected `LINE`'s direction (or the first
//!   linear dimension's rotation), and origins are ordered by projection on it;
//! * **Continuous** places every row on one line at `+DIMDLI` off the first
//!   origin; **Staggered** steps `i · increment`; **Baseline** starts at the
//!   datum (or the first origin) and steps `i · DIMDLI` (an origin with the
//!   datum's own projection would measure zero and is skipped);
//! * **Ordinate** measures the dominant axis of `origin − datum` with the leader
//!   on the chain normal column; the default datum is the drawing origin;
//! * **Edit** removes 0-based indices from the ordered origin list (linear
//!   modes) or the radial target list, before generation.
//!
//! The whole batch lands in **one transaction / one undo step** on the active
//! layer through the shared insert funnel.

#![allow(unused_imports, unused_macros)]
use super::dimension_edit::drawing_of;
use super::*;

use crate::{DimensionBatchPayload, QDimCommand, QDimMode, QDimSnap};

mod linear_plan;
mod qdim_eps;
#[cfg(test)]
mod tests;
pub(crate) use linear_plan::{
    add, dot, ensure_advance, length_of, linear_definition, linear_plan, normalize_xy, radial_plan,
    scale_point, segment_intersection, sub,
};
pub(crate) use qdim_eps::{
    invalid, is_linear_mode, is_radial_mode, mode_name, skip, RadialTarget, QDIM_EPS,
};
