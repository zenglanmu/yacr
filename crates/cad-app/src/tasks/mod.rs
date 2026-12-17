//! Host-agnostic background import worker (spec F01, §4.10/§8.3).
//!
//! Importing a DWG is the one long-running operation a viewer must not run on
//! the UI thread. This module owns the *decision* half of running it in the
//! background: exactly one job may be current, a superseded or cancelled job
//! must never publish its database, and progress is delivered as a real event
//! stream rather than polled state.
//!
//! It is deliberately dependency-light: a plain [`std::thread`], a
//! [`std::sync::mpsc`] progress channel and [`cad_platform::CancellationToken`].
//! No Tokio, no platform API, so it is exercisable on a bare Linux host. The
//! worker thread runs the synchronous [`cad_connector_acadrust::Importer`]; a host
//! that has a real executor can drive the same [`ImportJob`] contract without
//! this default implementation (see `docs/import-async.md`).
//!
//! Invariants encoded here (all covered by tests):
//!
//! * **One current job.** Starting a new import supersedes any running one; the
//!   superseded job is cancelled and its eventual result is discarded.
//! * **Cancelled/superseded results never publish.** [`ImportJob::try_take`]
//!   returns `Err(CadError::StaleResult)` unless the finished job's
//!   [`TaskStamp`] still matches the manager's current stamp.
//! * **Cancellation is reported as `Cancelled`, not `StaleResult`.** A job the
//!   host explicitly cancelled yields `CadError::Cancelled`; a result that lost
//!   the race to a newer job yields `StaleResult`. Both discard the database.
//! * **Cancel is asynchronous and idempotent.** [`ImportJob::cancel`] flips a
//!   token the importer polls at phase boundaries; the thread still returns a
//!   terminal error.

#![allow(unused_imports, unused_macros)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::thread::JoinHandle;

use cad_connector_acadrust::{
    ImportPhase, ImportProgress, ImportProgressSink, ImportRequest, ImportedDrawing, Importer,
    XrefOptions,
};
use cad_domain::{CadError, CadResult, DocumentId, TaskStamp};

use crate::import::FormatImporter;
use cad_platform::CancellationToken;

use crate::host::HostController;

mod mesh;
mod point_cloud;
mod solid;

pub use mesh::MESH_JOB_WORKER_PANICKED;
pub(crate) use mesh::{
    is_mesh_operand, mesh_geometry, MeshJobKind, MeshJobManager, MeshJobOperand, MeshJobPlan,
    MeshJobTake,
};
pub(crate) use point_cloud::{
    PointCloudAttachManager, PointCloudAttachPlan, PointCloudAttachProduct, PointCloudAttachTake,
};
pub use point_cloud::{
    PointCloudAttachPhase, PointCloudAttachProgressSnapshot, POINT_CLOUD_ATTACH_WORKER_PANICKED,
};
pub use solid::SOLID_BOOLEAN_WORKER_PANICKED;
pub(crate) use solid::{
    SolidBooleanManager, SolidBooleanOperand, SolidBooleanPlan, SolidBooleanTake,
};

mod async_open_poll;
mod terminal;
#[cfg(test)]
mod tests;
pub use async_open_poll::AsyncOpenPoll;
pub use terminal::{
    import_phase_key, ImportJob, ImportManager, ImportProgressSnapshot, ImportTerminal,
};
pub(crate) use terminal::{next_generation, worker_progress, Terminal, JOB_GENERATION};
