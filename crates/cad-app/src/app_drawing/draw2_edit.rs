//! The 2026-11-07 selection-edit batch: `TREX`, `EXTRIM`, `MPEDIT` and
//! `DRAWORDER`.
//!
//! Both trim commands reuse the existing planner
//! (`app_drawing::trim_curves::plan_trim` / `plan_extend`) and its boundary
//! collector — there is no second trim implementation. Every command resolves
//! and plans all of its work before a transaction opens, stages the whole plan in
//! one transaction and publishes one undo step.
//!
//! Full contracts: [`crate::command_id::draw2`].

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use super::helpers::distance;
use super::trim_boundary::{collect_boundaries, BoundarySet};
use super::trim_curves::{
    cut_tolerance, plan_extend, plan_trim, PlanRefusal, TargetCurve, TrimPlan,
};
use super::trim_polyline::{plan_trim_polyline, polyline_midpoint};
use super::*;

mod extrim_targets;
mod mpedit;
pub(crate) use extrim_targets::{
    arc_endpoint, convert_mpedit_object, refusal, skipped, unsupported, CurveChange, EXTRIM_TARGETS,
};
pub(crate) use mpedit::{plan_reason, refusal_detail};
