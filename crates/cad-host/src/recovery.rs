//! The recovery-snapshot lifecycle (ADR-0037 D12 "恢复快照生命周期").
//!
//! An explicit-save document loses every edit since the last save if the process
//! dies. A recovery snapshot bounds that window: while a document is dirty the
//! host writes the same archive it *would* have saved into a carrier-private
//! directory, at most once per [`RECOVERY_INTERVAL`]. Restore needs no command
//! and no dialog — the snapshot is an ordinary `.ymodel`, so the user opens it
//! through the existing OPEN path.
//!
//! The rules that keep this from becoming a rollback mechanism:
//!
//! * written **only while dirty**, at most once per interval, from the same
//!   `snapshot_document()` the save path uses;
//! * **discarded after a successful save** (a stale snapshot offered at the next
//!   start would silently undo saved work);
//! * offered only when `record.revision > saved_revision`; a snapshot at or
//!   below the saved revision is stale by definition and is discarded.
//!
//! Timing follows the hover dwell: a deadline checked once per tick, no timer
//! thread, on the crate's monotonic [`Instant`](crate::Instant). The encode and
//! store run on a background worker; the tick only captures the immutable input,
//! submits it, and polls the terminal state/progress.
//!
//! Nothing here ever writes the document's own file: the store is a separate
//! `cad_platform::Persistence` capability, and a failure is a status (and, for
//! the periodic write, one report per document) — never a failed command.

use super::*;
use cad_platform::{Persistence, RecoveryKey, RecoveryRecord};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
include!("recovery_phase.rs");

impl HostCore {}
include!("set_persistence.rs");
include!("observe_recovery.rs");
include!("recovery_snapshot.rs");
