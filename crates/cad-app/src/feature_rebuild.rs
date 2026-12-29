//! Dependency-aware rebuild of one applied-body feature chain.
//!
//! The target body's applied history is a small ordered program: one base
//! EXTRUDE, REVOLVE, LOFT or SWEEP, then EXTRUDECUT/SHELL operations on the same body.
//! Editing any row re-runs the program from the base with the new value and
//! replays the downstream rows. A base REVOLVE row replays its recorded inputs
//! (profile geometry plus an optional construction-line axis) and angle through
//! the same `revolve_setup`/`revolve_brep` path the `REVOLVE` command uses; when
//! no construction line is among the inputs it uses the command's default world
//! X axis. A base LOFT row replays its recorded whole-entity profile inputs
//! through the same `app_loft_geom::loft_geometry` path the `LOFT` command uses
//! with the row's `loft_closed` flag (open or closed); the loft base needs no
//! solid modeler, and a legacy loft row without `loft_closed` refuses with
//! `feature.loft_closed_missing` instead of guessing. `FEATUREEDIT <order> LOFT
//! CLOSED|OPEN` edits the base loft row's flag and replays the chain; the
//! historical numeric form still refuses a loft row (`feature.edit_unsupported`),
//! and the chain edit commands (suppress/delete/reorder/rollback) replay it.
//! A base SWEEP row replays its recorded whole-entity
//! profile/path/guide inputs through the same `app_sweep_geom::place` path the
//! `SWEEP` command uses with the row's `sweep_twist` and `sweep_twist_law`
//! settings; a legacy sweep row missing either setting refuses with
//! `feature.sweep_settings_missing` instead of guessing the twist. A single
//! straight untwisted, unguided path extrudes through the kernel and needs the
//! modeler; multi-point, twisted, guided or sampled paths build analytically.
//! A face sub-element profile cannot be restored from a whole-entity id and
//! refuses with the shared plan's own stable `sweep.*` error. `FEATUREEDIT
//! <order> SWEEP TWIST <deg> LAW <0|1|2>` edits the base sweep row's settings
//! and replays the chain; the historical numeric form still refuses a sweep row
//! (`feature.edit_unsupported: sweep has no editable distance or angle`).
//! A `BooleanSubtract` row with `value = Some(depth)` and
//! `symmetric = false` is a blind cut: the recorded depth is kept and the
//! direction follows the current rebuilt body's centroid relative to the
//! profile plane. A row with `value = None` is through-all and recomputes its
//! reach from the current body. A symmetric row keeps its mid-plane cutter
//! (a requested value is the total width; without one the through length is
//! doubled). A shell row replays the opening face recorded on the row
//! (`opening`), falling back to the default `+Z` top opening when the row or a
//! pre-minor-98 archive carries none. The final B-rep replaces the body in one
//! transaction; the caller
//! updates the row values with [`RebuildOutcome::values`].
//!
//! This is deliberately **not** a general parametric evaluator: it understands
//! exactly the two downstream operations this build records, refuses a second
//! base (extrude, revolve, loft or sweep)/unknown row by name, and refuses a
//! shell whose current body is no longer an axis-aligned box. A chain with no
//! extrude, revolve, loft or sweep base refuses with `feature.rebuild_missing_base`.

use crate::app_extrude::{
    resolve_cut_scope, translate_curves_z, validate_extrude_cut_depth, validate_extrude_distance,
    ExtrudeProfile,
};
use crate::app_revolve::{revolve_brep, validate_revolve_angle, DEFAULT_REVOLVE_AXIS_CODE};
use crate::*;
use cad_domain::{BrepCurve, BrepData, EntityId, Point3, SelectionRef, TaskStamp};
include!("rebuild_outcome.rs");
include!("rebuild_feature.rs");
