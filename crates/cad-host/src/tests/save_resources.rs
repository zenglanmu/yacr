//! Save-time collection of external resources and the recovery rule
//! (ADR-0040 D9/D10/D11/D13/D17).
//!
//! The collector is I/O around the authoritative database, and the archive is
//! carrier-owned, so these contracts drive a **fake** archive that captures the
//! snapshot the host asks it to encode. What is under test is exactly the host
//! half: which candidates are accepted, what lands in `cad-db` before the
//! snapshot, what the save reports, and that a missing/over-budget resource never
//! turns a save into a failure.
//!
//! The font files are synthetic bytes: the collector copies bytes and never parses
//! a face (shaping is `cad-platform`'s job), so a parseable font would add nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{
    DbEntity, DbObject, DocumentSnapshot, DrawingDatabaseBuilder, Layer, Style, TableKind,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
    StyleId, TextAlignH, TextAlignV, UnitContext,
};
use cad_platform::{
    ArchiveBytes, ArchiveError, ArchiveWrite, DocumentArchive, LoadedArchive, Persistence,
    RecoveryKey, RecoveryRecord, RecoverySnapshot,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

mod a_resolvable_font_is_embedded_and_a_missing_one;
mod font_name;
pub(crate) use a_resolvable_font_is_embedded_and_a_missing_one::{
    a_recovery_snapshot_drops_the_documents_resources_and_says_so,
    a_resolvable_font_is_embedded_and_a_missing_one_is_reported_without_failing_the_save,
    a_second_save_does_not_advance_the_revision_again,
    an_over_budget_entry_is_skipped_and_reported_while_the_rest_saves,
    the_preview_refuses_on_a_carrier_without_an_archive,
    the_preview_resolves_candidates_and_mutates_nothing,
};
pub(crate) use font_name::{
    a_document_without_the_flag_collects_nothing_and_does_not_move_the_revision,
    an_opted_in_document_with_nothing_to_embed_keeps_the_ordinary_save_status, font_document,
    install, resources_core, saving_core, write_font, CapturingArchive, QuietPersistence,
    ResourceFiles, Scratch, FONT_BYTES, FONT_NAME, MISSING_NAME,
};
