//! ADR-0036 phase C2: the background boolean's host-side commit.
//!
//! These contracts drive the **real** worker (thread + cancellation token) with
//! a gated fake modeler, then commit through the real `HostController` poll path:
//! one transaction, one undo step, operand display states preserved. The kernel
//! itself is exercised by `cad-cli-tools/tests/solid_command.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::host::SolidBooleanPoll;
use crate::{CommandId, CommandPayload, ExtendedCommandId, SelectionSet};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

// ---- a gated fake modeler -------------------------------------------------

mod gate;
mod the_result_inherits_the_first_operand_explicit_d;
mod union_commits_one_body_deletes_the_operands_and;
pub(crate) use gate::{
    boolean, box_at, box_command, controller, controller_with, create_box, entity_count, is_solid,
    p3, plane_face, revision, select, set_color, two_shell_box, undo_depth, unit, unit_box, vcross,
    vlen, vsub, wait_settled, Answer, Gate, GatedModeler, PanicModeler,
};
pub(crate) use the_result_inherits_the_first_operand_explicit_d::{
    a_primitive_while_a_boolean_runs_is_refused_by_name_before_any_write,
    the_result_inherits_the_first_operand_explicit_display_state,
};
pub(crate) use union_commits_one_body_deletes_the_operands_and::{
    a_multi_shell_boolean_result_is_refused_by_name_and_writes_nothing,
    a_panicking_worker_is_failed_never_cancelled,
    a_second_boolean_supersedes_the_first_and_the_old_result_never_publishes,
    an_operand_edited_while_the_job_ran_discards_the_result_as_stale,
    an_unsupported_kernel_answer_is_reported_and_writes_nothing,
    cancelling_the_job_never_publishes,
    replacing_the_document_cancels_the_job_before_it_can_publish,
    subtract_and_intersect_commit_one_body_each,
    the_result_inherits_the_first_operand_layer_space_and_draw_order,
    union_commits_one_body_deletes_the_operands_and_one_undo_restores_them,
};
