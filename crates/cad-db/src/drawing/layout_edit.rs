//! The sanctioned layout/paper-viewport write paths: create, rename, delete,
//! the viewport write, and the undo/redo apply entry.
//!
//! A layout is one row in [`DrawingDatabase::layouts`] plus its plot configuration
//! in [`DrawingDatabase::plot_settings`] beside it, exactly like a layer is a
//! [`Layer`](crate::tables::Layer) plus its attributes (see
//! `drawing::layer_patch`). Every method here validates **everything** first,
//! then mutates, then raises the revision exactly once and publishes a
//! [`ChangeSet`]: a refusal leaves the layout table, the plot settings and the
//! revision exactly as they were.
//!
//! # Why the change set carries no object changes
//!
//! [`ObjectChange`](crate::ObjectChange) addresses entities; there is no layout
//! object-change kind. A layout edit therefore publishes a `ChangeSet` with an
//! empty `changes` list and a raised revision: the revision is the documented
//! staleness tag every derived consumer already binds to (layout tabs, paper
//! scene identity, plot preview), so a new/renamed/deleted layout invalidates
//! them without inventing a fake entity `Update`.
//!
//! # These writes record no undo step
//!
//! [`LayoutRow`]/[`LayoutPatch`] are the row shapes a caller records
//! before/after a layout edit; this module only offers the validated apply entry
//! ([`DrawingDatabase::apply_layout_changes`]) that a later record/replay layer
//! drives. Recording the patch is that layer's job, not this one.
//!
//! # Naming rules
//!
//! Mirrors the app's `validate_layout_name`: the name is stored **trimmed**, and
//! is refused when empty or whitespace-only, when it contains a line break, when
//! it is longer than 255 characters, or when it contains an AutoCAD-illegal
//! character. Names are unique **case-insensitively** (like AutoCAD symbol-table
//! names, so `Sheet` and `SHEET` may not coexist). Nothing is clamped or silently
//! renamed.
//!
//! # Id allocation
//!
//! Layout ids are allocated monotonically from [`DrawingDatabase::next_layout_id`]
//! (initialised by the builder to `max(existing) + 1`, at least 1): allocation is
//! not rewound by a delete, so a deleted id is never handed out again.
//! `LayoutId(0)` is reserved for the synthetic model row and is never allocated
//! by [`DrawingDatabase::create_layout`].
//!
//! # Tab order
//!
//! `LayoutId` order is tab order. These writes never renumber an existing layout:
//! a create appends (monotonic id) and rename/delete leave the other ids alone.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::layer_patch::LayerRow;
use super::{BlockRow, DrawingDatabase, EntityDisplayState};
use crate::change::ChangeSet;
use crate::entity::DbEntity;
use crate::scope::{ChangeScope, TableKind};
use crate::tables::{Layout, PaperViewport, PlotSettingsRecord};

mod illegal_layout_name_chars;
mod next_layout_id;
mod validate_layout_batch;
mod viewport_frames;
pub use illegal_layout_name_chars::{
    LayoutPatch, LayoutRow, ILLEGAL_LAYOUT_NAME_CHARS, MAX_LAYOUT_NAME_CHARS,
};
pub(crate) use validate_layout_batch::{
    finite_matrix, finite_point, in_use, paper_entity_count, reserved_layout_id, unknown_layout,
    validate_layout_batch, validated_layout_name,
};
pub(crate) use viewport_frames::{validate_viewport_frames, validate_viewport_frames_after_batch};
