//! ADR-0036 phase C3a: `MASSPROP` for exact `Body3d` solids.
//!
//! The contracts use a **fake** [`SolidModeler`] that answers the
//! `MassProperties` operation with a hand-written unit-box mass, so the command
//! layer is pinned independently of the kernel. The real kernel is exercised by
//! the `cad-cli-tools` integration contract (`tests/solid_command.rs`).
//!
//! Pinned here: one `massprop.object` row per selected body carrying volume,
//! surface area, centroid, moments, products and the **requested** accuracy
//! wording; body-face refs resolving to the owning body (once); every named
//! refusal (`body_modeler_unavailable`, `body_not_liftable`, `body_kernel_failed`,
//! `body_not_exact`, `body_not_solid`, `body_not_positive_volume`,
//! `mixed_selection`, `kernel_busy`) with zero revision/undo change; per-body
//! all-or-nothing failure; and that a display mesh is never integrated as the
//! solid.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tasks::{SolidBooleanOperand, SolidBooleanPlan};
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_kernel_adapter::{
    BooleanOp, MassAccuracy, ModelerCapabilities, ModelerPrimitives, SolidMassProperties,
    SolidModeler, SolidOperation, SolidOutcome, SolidProduct, SolidRequest, SolidResult,
    SolidUnsupportedReason,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::solids::{p, unit_box};

mod a_body_without_exact_geometry_refuses_and_never;
mod body_a;
pub(crate) use a_body_without_exact_geometry_refuses_and_never::{
    a_body_face_ref_alone_measures_the_owning_body,
    a_body_face_ref_resolves_to_its_body_and_counts_once,
    a_body_without_exact_geometry_refuses_and_never_measures_the_display_mesh,
    a_mixed_body_and_region_selection_names_the_kinds_and_counts,
    a_negative_volume_refuses_as_not_positive, a_non_solid_body_refuses_by_name,
    a_sub_element_ref_on_non_body_geometry_still_refuses_not_addressable,
    an_empty_exact_brep_refuses_by_name, massprop_refuses_while_a_solid_boolean_runs,
    measuregeom_volume_refuses_multi_body_non_body_and_unavailable_kernel_by_name,
    measuregeom_volume_reports_the_single_exact_body,
    one_failing_body_makes_the_whole_run_report_nothing,
    two_selected_bodies_report_two_object_rows,
};
pub(crate) use body_a::{
    a_carrier_without_a_modeler_refuses_a_body_by_name,
    a_kernel_failure_reports_the_first_diagnostic, an_unsupported_lift_reports_the_modeler_reason,
    app_with_bodies, body_entity, body_ref, circle_entity, display_mesh, exact_box, face, massprop,
    massprop_measures_an_exact_unit_box_body_through_the_modeler, negative_volume_mass, revision,
    select_bodies, select_refs, unit_box_mass, unsupported_text, with_modeler,
    with_modeler_sequence, Answer, BlockingBooleanModeler, FakeMassModeler, BODY_A, BODY_B,
    CIRCLE_A,
};
