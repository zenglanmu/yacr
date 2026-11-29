//! ADR-0036 phase C2: boolean **command** contracts (validation + job start).
//!
//! These use a fake [`SolidModeler`] (a hand-built planar unit box) exactly like
//! the C1 primitive contracts: the kernel is not linked into `cad-app`. The
//! worker itself is real (a thread + `CancellationToken`); its commit path is
//! exercised by `host::tests::solids`.
//!
//! Every refusal here happens **before** the job starts, so the drawing, its
//! revision, the id allocator and history stay untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tasks::SolidBooleanTake;
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};
use std::sync::{Arc, Mutex};

mod fake_modeler;
mod operands_must_share_one_layer;
pub(crate) use fake_modeler::{
    a_boolean_starts_a_job_and_writes_nothing_until_it_settles,
    a_non_body_operand_is_refused_by_name,
    a_non_operand_is_described_by_its_stored_type_not_a_broken_article,
    a_sub_element_reference_is_refused_by_name, app_with_modeler, create_box, entity_count,
    fewer_than_two_distinct_bodies_is_refused_by_name_and_starts_nothing, invalid_text, p,
    plane_face, revision, select, undo_depth, unit, unit_box, vcross, vlen, vsub, FakeModeler,
};
pub(crate) use operands_must_share_one_layer::{
    a_boolean_takes_no_payload, a_carrier_without_a_modeler_refuses_every_boolean_before_it_starts,
    a_multi_shell_or_empty_boolean_result_is_refused_by_name, operands_must_share_one_layer,
};
