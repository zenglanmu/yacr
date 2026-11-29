//! The explicit dirty scope of one commit (ADR-0037 D1/D8/D11/D12).
//!
//! [`ChangeSet::changes`](crate::ChangeSet) answers "which *entities* changed and
//! how" with a 5-bit [`ChangeMask`](crate::ChangeMask). It cannot answer "which
//! persisted rows must be rewritten": layer, layout, style, linetype, scale and
//! header writers publish an **empty** change list and only raise the revision
//! (see `drawing::layer_edit`), and even an entity entry carries no table or
//! model identity. A saver that only knew `revision != saved_revision` could
//! therefore "succeed" while writing nothing.
//!
//! [`ChangeScope`] is that missing answer: the exact set of
//! element shards, table rows and the document header a commit made stale.
//! Every write path in this crate fills it; the session accumulates it across
//! commits, and the store uses it as the dirty half of D11's entry set
//! (`new_entries = live_shards ∪ dirty_shards ∪ tables_present ∪
//! foreign_entries`, where `dirty_shards = shards ∪ prev_shards`).
//!
//! # In memory only, never persisted
//!
//! A `ChangeScope` is **commit metadata**, not document state. It is never
//! serialized into `.ymodel`: the file records data, and the dirty set is
//! recomputed from the edits since the last save. Nothing on disk depends on it.
//!
//! # Why it lives on `ChangeSet` and not in `DrawingDatabase`
//!
//! [`DrawingDatabase`] is `Clone`, is shared with the scene thread behind an
//! `Arc`, and is edited through `Arc::make_mut` (see
//! `crates/cad-app/src/app_history.rs`). A batch stored inside it would be
//! **forked** by that clone: the editor's copy would accumulate dirt while the
//! scene thread's snapshot kept the old set, and `Arc::make_mut` would reset it
//! on every first write after a snapshot. The `ChangeSet` is the value that
//! travels with the edit (host → session → store), so the scope belongs there.
//!
//! # What each field means
//!
//! * [`ChangeScope::shards`] — `elements/<model>-<shard>.json` entries whose
//!   **new** content must be written (insert/update rows, plus any row whose
//!   non-`DbEntity` payload changed, e.g. a linetype/scale name cascade that
//!   retargets render attributes);
//! * [`ChangeScope::prev_shards`] — entries the **old** row occupied. A moved
//!   entity dirties both sides (the old shard loses a row); a delete has only
//!   this side;
//! * [`ChangeScope::tables`] — named tables whose rows changed;
//! * [`ChangeScope::header`] — `document.json` must be rewritten: a header
//!   field changed, or an id high-water mark moved (a row was created).
//!
//! Shard assignment follows ADR-0037 D11 exactly: `seq / 2048` inside one Model,
//! the Model derived from the in-memory [`SpaceId`] ([`ModelKey::from_space`]).
//! A block's **members** live in [`ModelKey::Block`]. Block **definition** rows
//! are a table in v1 ([`TableKind::Blocks`]), per the storage deviation recorded
//! in ADR-0037 D7: the semantic object model still calls them elements of the
//! definition model, but their payload codec is not Phase 1 work.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use cad_domain::ymodel::{shard_of, ModelKey, Shard};
use cad_domain::{BlockId, EntityId, LayerId, LayoutId, LinetypeId, SemanticGeometry, SpaceId};

#[cfg(test)]
mod tests {
    use super::*;

    fn _assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn scope_is_send_and_sync() {
        // The session accumulates scopes across threads (edit path vs. store)
        // and must be able to hand one to a saver.
        _assert_send_sync::<ChangeScope>();
        _assert_send_sync::<TableKind>();
    }

    #[test]
    fn default_is_empty_and_a_table_alone_is_not() {
        let mut scope = ChangeScope::default();
        assert!(scope.is_empty());
        scope.table(TableKind::Layers);
        assert!(!scope.is_empty());
    }

    #[test]
    fn elements_use_the_shard_rule_and_model_of_their_space() {
        let mut scope = ChangeScope::default();
        scope.element(&SpaceId::Model, 2049);
        scope.prev_element(&SpaceId::Paper(cad_domain::LayoutId(1)), 0);
        scope.table(TableKind::Blocks);
        let expected = [(ModelKey::ModelSpace, Shard(1))];
        assert_eq!(
            scope.shards.iter().copied().collect::<Vec<_>>(),
            expected.to_vec()
        );
        assert_eq!(
            scope.prev_shards.iter().copied().collect::<Vec<_>>(),
            vec![(ModelKey::Paper(cad_domain::LayoutId(1)), Shard(0))]
        );
    }

    #[test]
    fn merge_unions_every_part() {
        let mut left = ChangeScope::default();
        left.table(TableKind::Layers);
        let mut right = ChangeScope::default();
        right.element(&SpaceId::Model, 3);
        right.header();
        left.merge(&right);
        assert!(left.tables.contains(&TableKind::Layers));
        assert!(left.shards.contains(&(ModelKey::ModelSpace, Shard(0))));
        assert!(left.header);
        // Merging is idempotent.
        left.merge(&right);
        assert_eq!(left.shards.len(), 1);
    }

    #[test]
    fn merge_is_idempotent_for_every_part() {
        // The host accumulates a scope from several publish paths (the outer
        // outcome and every traced command), so the same commit may be merged
        // twice; a second merge must not grow or change anything.
        let mut commit = ChangeScope::default();
        commit.element(&SpaceId::Model, 0);
        commit.prev_element(&SpaceId::Paper(LayoutId(2)), 2048);
        commit.table(TableKind::Layers);
        commit.header();

        let mut accumulated = ChangeScope::default();
        accumulated.merge(&commit);
        let once = accumulated.clone();
        accumulated.merge(&commit);
        assert_eq!(accumulated, once);
        assert!(accumulated.header);
        assert_eq!(accumulated.shards.len(), 1);
        assert_eq!(accumulated.prev_shards.len(), 1);
        assert_eq!(accumulated.tables.len(), 1);
    }

    #[test]
    fn touches_shard_covers_both_sides_of_a_move() {
        let mut scope = ChangeScope::default();
        // A delete-only commit records the old side.
        scope.prev_element(&SpaceId::Model, 0);
        assert!(scope.touches_shard(ModelKey::ModelSpace, Shard(0)));
        // A shard the commit never mentioned is not touched.
        assert!(!scope.touches_shard(ModelKey::ModelSpace, Shard(1)));
        assert!(!scope.touches_shard(ModelKey::Paper(LayoutId(1)), Shard(0)));

        // A move into another shard dirties both sides.
        scope.element(&SpaceId::Model, 2048);
        assert!(scope.touches_shard(ModelKey::ModelSpace, Shard(1)));
        assert!(scope.touches_shard(ModelKey::ModelSpace, Shard(0)));
    }
}
mod identity_watermarks;
mod table_kind;
pub use table_kind::{ChangeScope, TableKind};
