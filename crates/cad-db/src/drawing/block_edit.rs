//! Atomic block-table writes: the runtime create path behind a future `BLOCK`
//! command.
//!
//! A block is not a second drawing. It is a row in [`DrawingDatabase::blocks`]
//! plus name/base-point [`BlockMetadata`] beside it, while its geometry is
//! ordinary [`DbEntity`] rows whose [`SpaceId`] is [`SpaceId::Block`]. Creating
//! a block therefore always edits **both** tables: the definition row and the
//! selected entities that become its members. Doing that through two writes
//! would publish two revisions (and, later, two undo steps) and could leave a
//! row without its geometry if the second write failed.
//!
//! [`DrawingDatabase::apply_drawing_changes_with_blocks`] is the single
//! all-or-nothing path for such a combined write (and its `_and_display` variant
//! additionally commits staged display states in the same revision):
//!
//! 1. validate the block batch (ids, names, member lists, delete safety) with a
//!    **post-batch** entity view, so a member created/moved by the same batch is
//!    seen;
//! 2. validate the entity batch through the existing layer-lock +
//!    [`validate_entity_in`] chokepoint, with the batch's block ids staged as
//!    valid references;
//! 3. mutate block creates/updates first, then the entity batch (the existing
//!    membership attach/detach), then the display states, then block deletes
//!    last;
//! 4. raise the revision **exactly once** and publish the entity-scoped
//!    [`ChangeSet`] in the caller's order.
//!
//! # Membership is a stored, ordered list
//!
//! [`BlockDefinition::entities`] is the authoritative member list (the block
//! geometry query, bounds expansion and dynamic visibility all read it). The
//! entity write path silently appends a member to its block when the row exists
//! — an INSERT that names a missing block would otherwise "work" while never
//! drawing anything. To make that silent no-op impossible, a block row in this
//! batch must list **exactly** the post-batch entities whose `space` is
//! `Block(id)`, ordered by `draw_order` (no phantom member, no orphan member).
//! The check runs before any mutation, so a mismatch is refused
//! all-or-nothing.
//!
//! # Runtime rules are stricter than the importer
//!
//! The importer allows duplicate block names (its own name map is last-wins,
//! and [`DrawingDatabase::block_by_name`] reproduces that). A **create** through
//! this path refuses a name that already resolves (exact, then ASCII
//! case-insensitive) because inventing a second block with an existing name is
//! ambiguous to every later `INSERT`/`BLOCK` command; the importer behaviour is
//! untouched. A runtime create also cannot carry a dynamic-visibility descriptor:
//! a descriptor mirrors a source parameter list, and nothing in a new block
//! defines one.
//!
//! # Two write modes: a new write, and a history replay
//!
//! Every command/transaction commit is a **new write**: the entity row must be
//! storable, so `validate_entity_in` runs `validate_geometry` on it and a
//! degenerate row (zero-length line, empty polyline, zero radius, …) is refused.
//!
//! History replay is a different question. Undo/redo reinstalls rows the
//! database itself held a moment ago, and the importer is deliberately
//! permissive — a real drawing can contain geometry the write validator rejects
//! (an imported zero-length line inside a block definition or a paper layout is
//! the real-machine case). Re-validating such a row makes the database refuse to
//! restore **its own** stored state, which breaks the whole undo step for that
//! drawing. Replay therefore runs under
//! [`EntityGeometryCheck::RestoreStored`]: geometry is written back
//! byte-for-byte, while every reference rule here still applies —
//!
//! * the entity key/`ObjectId` identity relationship;
//! * the layer exists (or is staged by the same batch);
//! * `SpaceId::Model` / `Paper(existing-or-staged)` / `Block(existing-or-staged)`;
//! * an `INSERT` names an existing-or-staged block;
//! * the display-state, block membership, layer and layout batch rules below;
//! * the layer-lock rule (`layer.locked`), which is replayed-state-independent.
//!
//! Only [`DrawingDatabase::replay_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes`]
//! selects the replay mode; the geometry rule is a crate-private parameter, not a
//! flag a command can pass, and `validate_geometry` itself is unchanged.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::layer_patch::{validate_layer_batch, LayerRow};
use super::layout_edit::{validate_layout_batch, LayoutRow};
use super::style_edit::StyleTableChanges;
use super::{DrawingDatabase, EntityDisplayState, EntityGeometryCheck};
use crate::bim::{validate_element as validate_bim_element, BimElement};
use crate::change::{ChangeMask, ChangeSet, ObjectChange};
use crate::entity::DbEntity;
use crate::scope::ChangeScope;
use crate::tables::{BlockDefinition, BlockMetadata, LineType};
use crate::validate::validate_entity_in;

mod apply_drawing_changes_combined;
mod block_row;
mod install_block_row;
pub use block_row::{BlockPatch, BlockRow};
pub(crate) use install_block_row::{
    expected_members, post_batch_block, post_batch_entities, references_block,
    validate_block_batch, validate_block_row, validate_display_state_blocks,
};
