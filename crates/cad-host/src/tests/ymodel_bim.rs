//! BIM semantics through the host `.ymodel` funnel (ADR-0042 Phase 1).
//!
//! The end-to-end claim: an IFC file imported through the one connector registry,
//! saved as a native `.ymodel` and reopened gives back the same
//! `cad_db::BimElement` / `cad_db::BimDefinition` rows, the same `bim_key`
//! components, and the same property-panel BIM rows.
//!
//! `cad-store-zip` is carrier-owned (`scripts/check-architecture.py` keeps it out
//! of every shared `cad-*` layer), so these contracts drive a **capturing** fake
//! [`DocumentArchive`] exactly like [`super::ymodel`] and
//! [`super::texture_round_trip`]: the snapshot the host hands the archive is the
//! only authority this layer can see, and the fake serves that snapshot back on
//! reopen — which is what a real store's encode → decode round trip does.
//!
//! The fake also models the carrier's `manifest.format.minor` decision from
//! public snapshot state ([`DocumentSnapshot::has_bim`] and the resources tier),
//! i.e. the same three tiers `cad-store-zip::minor` documents. The real stamp and
//! the archive entry naming are pinned by that crate's own
//! `tests/bim_minor.rs`; here the projection turns "a save dropped the BIM block"
//! into a failing manifest number instead of a silent downgrade.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{
    BimDefinitionKind, BimDefinitions, BimElement, BimKey, DocumentSnapshot, DrawingDatabase,
    FormatVersion, ManifestSummary,
};
use cad_domain::ymodel::FORMAT_MINOR;
use cad_domain::{EntityId, Revision};
use cad_platform::{ArchiveBytes, ArchiveError, ArchiveWrite, DocumentArchive, LoadedArchive};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

mod ifc_fixture;
mod reopening_a_bim_document_exposes_bim_property_ro;
pub(crate) use ifc_fixture::{
    a_bim_document_is_written_at_minor_seven, a_bim_free_document_stays_at_minor_four, bim_core,
    count_kind, fixture_path, has_cjk, ifc_bim_survives_a_ymodel_save_and_reopen, manifest,
    open_bim_fixture, reopen, save, snapshot_bim, stand_in_document_minor, target, BimArchive,
    BimFiles, DocumentBim, IFC_FIXTURE, WALL_A_GLOBAL_ID, YMODEL_PATH,
};
pub(crate) use reopening_a_bim_document_exposes_bim_property_ro::{
    a_plain_mesh_element_has_no_bim_rows, reopening_a_bim_document_exposes_bim_property_rows,
};
