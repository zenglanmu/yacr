//! End-to-end document acceptance for `.ymodel` (ADR-0037 D2/D5/D11/D12).
//!
//! Every case starts from a real [`DrawingDatabase`], writes a real archive
//! through [`ZipDocumentStore`], reads it back and hydrates a second database.
//! No test inspects the store's private state, and no test asserts a value that
//! was not handed back out of an archive.
//!
//! The one exception is the last test: it hand-builds an archive holding an entry
//! this build does not model, which is precisely the situation the store must
//! preserve and which no API can produce. It reuses the fixture shape of
//! `tests/archive.rs` rather than inventing a second mechanism.
//!
//! The sample drawing is one shared fixture, populated once with every persisted
//! surface (the ten tables it writes, the header variables, the hidden set, render
//! attributes) so the fixed-point test cannot pass by writing a near-empty
//! document.

#![allow(unused_imports, unused_macros)]
mod common;

use std::collections::BTreeMap;

use serde_json::Value;

use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue, BlockDefinition, ChangeScope, DbEntity, DbObject, DimStyle, DocumentSnapshot,
    DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, EntityColor, EntityLineWeight,
    EntityRenderAttributes, ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
    LayerColor, LayerLineWeight, Layout, LineType, LinetypePattern, MLeaderStyle, MemorySink,
    MemorySource, PaperViewport, PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation,
    PlotSettingsRecord, PlotType, SaveReport, Scale, Style,
};
use cad_domain::{
    BlockId, Completeness, DatabaseId, DimStyleId, DocumentIdentity, EntityId, LayerId, LayoutId,
    LinetypeId, MLeaderStyleId, ObjectId, Point3, Revision, ScaleId, SemanticGeometry, SpaceId,
    StyleId, TransactionId, Transform3, UnitContext,
};
use cad_store_zip::ZipDocumentStore;

use common::{assemble, explode};

#[path = "document_fixed_point/document_fixed_point_foreign_path.rs"]
mod document_fixed_point_foreign_path;
#[path = "document_fixed_point/document_fixed_point_two_saves_of_one_document_are_byte_identica.rs"]
mod document_fixed_point_two_saves_of_one_document_are_byte_identica;
pub(crate) use document_fixed_point_foreign_path::{
    a_document_is_a_fixed_point_through_the_archive, database, identity,
    identity_counters_survive_and_never_reuse_a_deleted_id, line, point, read_archive,
    resource_keys, round_trip, snapshot_of, the_import_baseline_never_advances_across_saves, units,
    viewport, with_unlisted_entry, write_archive, FOREIGN_BODY, FOREIGN_PATH,
};
pub(crate) use document_fixed_point_two_saves_of_one_document_are_byte_identica::{
    a_foreign_entry_survives_a_real_save_cycle,
    bim_data_is_a_fixed_point_through_a_minor_seven_archive, bim_database, bim_source,
    content_that_a_table_only_check_would_miss_survives,
    paper_and_block_models_with_equal_sequences_do_not_collide,
    two_saves_of_one_document_are_byte_identical,
};
