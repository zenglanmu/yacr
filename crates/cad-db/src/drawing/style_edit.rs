//! Post-import writes for the three named **style** tables.
//!
//! The importer fills `DB.STYLE`, `DB.DIMSTYLE` and `DB.MLEADERSTYLE` through
//! [`crate::DrawingDatabaseBuilder::insert_style`],
//! [`crate::DrawingDatabaseBuilder::insert_dim_style`] and
//! [`crate::DrawingDatabaseBuilder::insert_mleader_style`]. Until this module
//! existed those were the **only** writers: once the builder was finished the
//! tables were read-only, so `STYLE`, `DIMSTYLE`, `MLEADERSTYLE` and `RENAME`
//! could not change a name or a value. This module is the sanctioned post-import
//! path, mirroring [`super::layer_edit`] and [`super::layout_edit`].
//!
//! # One validated batch, one revision
//!
//! [`DrawingDatabase::apply_style_table_changes`] takes the three tables at
//! once. A rename that cascades (renaming text style `Standard` also retargets
//! the `DIMTXSTY`/`MLEADERSTYLE 342` name references in the same edit) must land
//! in one revision or a reader could observe a dangling name between the two
//! halves. The contract, in order:
//!
//! 1. **shape**: no duplicate id inside a batch and the key matches the row id;
//!    a patch that stages the stored row unchanged (`before == after` after the
//!    stored name trim) is an authoritative **no-op**: it is dropped, so a
//!    batch of re-spellings returns `before == after` and bumps no revision;
//! 2. **names**: trimmed, non-empty, free of the AutoCAD-illegal characters
//!    ([`super::layer_edit::ILLEGAL_LAYER_NAME_CHARS`]) and unique
//!    case-insensitively inside their own table's **final** name set (a name
//!    freed by a delete is available; names in different tables may coincide,
//!    because STYLE/DIMSTYLE/MLEADERSTYLE are separate symbol tables);
//! 3. **deletes**: the row must exist; a DIMSTYLE/MLEADERSTYLE named `Standard`
//!    is refused (dimension/leader creation resolves it), and a style that a
//!    dimension, multileader, text entity or another style row still references
//!    is refused by name instead of leaving a dangling reference. A DIMSTYLE
//!    row that a stored dimension's snapshot still names is also refused for a
//!    **rename** (group 3 would dangle; ADR 0017 snapshots are not rewritten);
//! 4. **reserved ids**: a style row may not be *created* with an id that still
//!    exists in the other side of the patch (an upsert of an existing id is an
//!    update, which is fine).
//!
//! Every refusal happens before any mutation, so a refused batch leaves the
//! tables, the name indexes, the allocators and the revision exactly as they
//! were.
//!
//! # Text-style rows and their extra fields
//!
//! A `Style` row is three fields; the font tokens, fixed height, width factor,
//! oblique angle and generation/annotative flags live beside it in
//! [`StyleAttributes`]. [`StyleTableChanges::style_attributes`] stages them in the
//! **same** call, so one `STYLE SET` is one revision and one undo step even when
//! the row proper is unchanged (an attribute-only edit). A default attribute set
//! is dropped rather than stored, and deleting the row drops its attributes.
//!
//! # What the change set carries
//!
//! Like the layer/layout writes, a style-table edit publishes a [`ChangeSet`]
//! with an **empty** object-change list and a raised revision. There is no
//! style object-change kind; the revision is the staleness tag the derived
//! consumers already bind to, and inventing an entity `Update` would claim
//! geometry changed when it did not.
//!
//! # These methods record no undo step themselves
//!
//! The command layer (`cad-app`) records the before/after rows in one
//! `cad-history` record, exactly like the layer commands, so create, rename,
//! delete and modify are one undo step each.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::layer_edit::ILLEGAL_LAYER_NAME_CHARS;
use super::DrawingDatabase;
use crate::change::ChangeSet;
use crate::dim_style::DimStyle;
use crate::entity::DbEntity;
use crate::mleader_style::MLeaderStyle;
use crate::scope::{ChangeScope, TableKind};
use crate::tables::{Style, StyleAttributes};

mod default_dim_style_name;
mod effective_style_changes;
pub use default_dim_style_name::{
    DimStylePatch, MLeaderStylePatch, StyleAttributesPatch, StylePatch, StyleTableChanges,
    DEFAULT_DIM_STYLE_NAME,
};
pub(crate) use effective_style_changes::{
    effective_dim_style_changes, effective_mleader_style_changes,
    effective_style_attribute_changes, effective_style_changes, entity_uses_text_style,
    validate_dim_style_batch, validate_mleader_style_batch, validate_name_set,
    validate_patch_shape, validate_style_attribute_batch, validate_style_batch,
    validated_style_name,
};
