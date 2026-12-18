//! Snapshot capture/install and the persistence-state accessors (ADR-0037 D1/D2/D12).
//!
//! `cad-db` owns the authoritative content and `cad-store-zip` owns the archive,
//! but neither may name the other (D1). The host is the only layer that holds
//! both a `Document` (units/identity/resource keys) and a database, so the two
//! conversions live here:
//!
//! * [`HostController::snapshot_document`] — database + document state → snapshot,
//!   for an archive write.
//! * [`HostController::install_snapshot`] — snapshot → a whole new authoritative
//!   document, for an archive read.
//!
//! Both keep the two revisions straight (D2): a snapshot carries
//! `manifest.saved_revision` as its revision, and the import baseline travels
//! separately in [`crate::PersistenceState::open_revision`].

#![allow(unused_imports, unused_macros)]
use super::*;

mod install_snapshot;
mod max_export_records;
mod persisted_settings;
mod set_units;
pub use max_export_records::{SnapshotInput, MAX_EXPORT_RECORDS};
