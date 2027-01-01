//! Building a snapshot from a database, and hydrating a database from one.
//!
//! This is the only place that knows both sides: element rows and table rows in,
//! [`super::DocumentSnapshot`] out (and back). The store never sees a database
//! and the database never sees an archive, per ADR-0037 D1.
//!
//! # What the header may not say
//!
//! [`DrawingDatabase::snapshot`] takes the unit context, the document identity,
//! the resource keys and the revision from its caller, but it takes the database
//! id and the nine identifier counters from `self`. A header that disagreed with
//! the rows it describes would make a later load either refuse (a counter below
//! the row high-water mark) or mint an id that aliases a row — so the caller is
//! never allowed to supply them.
//!
//! # Models (D7)
//!
//! Models are derived from the in-memory spaces, not allocated: model space, one
//! `PaperSpace` per stored layout (never `LayoutId(0)`, which is synthetic model
//! space), one `BlockModel` per stored block. v1 emits **no** definition model:
//! style/layer/linetype/scale/layout/block rows are table rows (D7's explicit
//! storage deviation), so a `Definitions` model would be empty.
//!
//! # Hydration order
//!
//! Rows go in dependency order (layers before layer attributes, blocks before
//! their metadata, layouts before plot settings) and every refusal is surfaced:
//! a row that does not decode, or a reference that dangles, fails the load with
//! [`SnapshotError::invalid`] instead of dropping the row. `finish()` is the last
//! word on referential integrity; the header variables are applied after it
//! because they are document scalars, not rows.
#![allow(unused_imports, unused_macros)]
use super::bim;
use super::configurations;
use super::elements;
use super::features;
use super::groups;
use super::parameters;
use super::relations;
use super::relations_in_context;
use super::resources;
use super::tables;
use super::variables;
use super::views;
use super::{
    table_entry, DocumentSnapshot, ElementSnapshot, ModelKind, ModelRecord, ShardSnapshot,
    SnapshotError,
};
use crate::drawing::DrawingDatabase;
use crate::scope::TableKind;
use crate::DrawingDatabaseBuilder;
use cad_domain::ymodel::{shard_of, DocumentHeader, ModelKey, PersistentIdOf, Shard};
use cad_domain::{CadResult, DocumentIdentity, Revision, SpaceId, UnitContext};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
mod tests {
    include!("document_times.rs");
    include!("multiline_styles.rs");

    #[test]
    fn a_bare_sequence_identifier_is_refused() {
        let mut a = snapshot_of(&fixture(), Revision(7));
        let rows = a
            .tables
            .rows
            .get_mut(&crate::scope::TableKind::Layers)
            .expect("the layer table is written");
        let row = rows
            .iter_mut()
            .find(|row| row["id"].as_i64() == Some(LayerId(1).persistent().raw()))
            .expect("the Walls row");
        // A bare sequence collides across families on disk; the codec refuses it.
        row["id"] = Value::from(1);
        let error = DrawingDatabase::from_snapshot(&a).expect_err("a bare id is not persistent");
        assert_eq!(error.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
        assert!(
            error.detail.contains("not a persistent id"),
            "{}",
            error.detail
        );
    }
}
#[allow(clippy::module_inception)]
#[path = "build/build.rs"]
mod build;
#[path = "build/snapshot_model.rs"]
mod snapshot_model;
#[cfg(test)]
#[path = "build/tests_layer_settings.rs"]
mod tests_layer_settings;
#[cfg(test)]
#[path = "build/tests_layer_states.rs"]
mod tests_layer_states;
#[cfg(test)]
#[path = "build/tests_page_setups.rs"]
mod tests_page_setups;
pub(crate) use snapshot_model::checked;
