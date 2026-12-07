//! Recovery-snapshot lifecycle contracts (ADR-0037 D12).
//!
//! The snapshot store is a carrier capability, so these contracts drive a
//! **fake** [`Persistence`] and a **fake** [`DocumentArchive`]: what is under
//! test is the host wiring — when a snapshot is written, when it is discarded,
//! when it is offered, and that a failure never becomes a command error or a
//! write to the document's own file.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::RECOVERY_INTERVAL;
use cad_db::{FormatVersion, ManifestSummary};
use cad_domain::Revision;
use cad_platform::{
    ArchiveBytes, ArchiveError, ArchiveWrite, DocumentArchive, LoadedArchive, Persistence,
    RecoveryKey, RecoveryRecord, RecoverySnapshot,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

mod a_stale_snapshot_is_discarded_instead_of_offered;
mod ymodel_path;
pub(crate) use a_stale_snapshot_is_discarded_instead_of_offered::{
    a_changed_interval_is_honoured_per_tick, a_failed_save_keeps_the_snapshot,
    a_refusing_store_is_reported_once_per_document,
    a_stale_snapshot_is_discarded_instead_of_offered,
    a_zero_interval_disables_the_writes_and_discards_the_snapshot, listed_record,
    opening_a_listed_recovery_starts_the_open_at_the_store_hint,
    opening_a_recovery_refuses_an_unknown_or_non_hex_key,
    the_snapshot_list_is_the_store_list_in_its_own_order,
    without_a_recovery_store_nothing_is_written,
};
pub(crate) use ymodel_path::{
    a_clean_document_never_snapshots, a_dirty_document_snapshots_once_per_interval,
    a_newer_snapshot_is_offered_when_the_document_installs,
    a_successful_native_save_discards_the_snapshot, drive_recovery_until, key_for, loaded_archive,
    manifest, offer, recovery_core, target, FakePersistence, RecoveryFiles, SavedSnapshot,
    SnapshotArchive, RECOVERY_HINT, YMODEL_PATH,
};
