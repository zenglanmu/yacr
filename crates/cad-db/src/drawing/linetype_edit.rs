//! Post-import write for the named **linetype** table.
//!
//! The importer fills `DB.LTYPE` through
//! [`crate::DrawingDatabaseBuilder::insert_linetype`]. Until this module existed
//! that was the only writer, so `RENAME LINETYPE` had no API and was refused by
//! name. This module is the sanctioned post-import path for the three linetype
//! table writes this build models: **rename** (`RENAME LINETYPE`), **create**
//! ([`DrawingDatabase::create_linetype`], the typed `LINETYPE CREATE` form) and
//! **delete** ([`DrawingDatabase::delete_linetype`], `LINETYPE DELETE` and
//! `PURGE LINETYPE`). A `None` batch entry is a validated delete; a `Some` entry
//! at a missing id is a create (or the undo replay that reinstalls a deleted
//! row).
//!
//! # A rename cascades, and the database owns the cascade
//!
//! A linetype **name** is stored in two other places:
//!
//! * `LayerAttributes::linetype` (the layer row's `DXF 6` name), which the
//!   representation resolves for every `ByLayer` entity;
//! * [`EntityLineType::Explicit::name`](crate::EntityLineType), the diagnostic
//!   copy an entity with an explicit linetype keeps beside its resolved pattern.
//!
//! Renaming the row without retargeting both would leave dangling name
//! references that a later DXF/DWG save or export would write, so the cascade is
//! part of the same mutation as the row write — not a second command the caller
//! has to remember. [`DrawingDatabase::install_linetype_batch`] rewrites the
//! references from the **stored** name to the new one, which also makes an undo
//! replay (which installs the `before` row) cascade back automatically.
//!
//! # A create is validated against the renderable pattern subset
//!
//! [`DrawingDatabase::create_linetype`] refuses an empty pattern, a non-finite or
//! zero-length element and a pattern with no visible dash
//! (`linetype.bad_pattern`), because `LinetypePattern::from_elements` would
//! otherwise silently drop an unrenderable entry. A **stored** row is not
//! re-validated (a real drawing can carry importer patterns outside that subset,
//! and undoing a delete must restore it verbatim).
//!
//! # The default linetype cannot be renamed
//!
//! [`DEFAULT_LINETYPE_NAME`] (`Continuous`) is the implicit value of every layer
//! row that has no stored attributes (`LayerAttributes::default`) and the
//! fallback the representation uses for an unresolvable name. Those implicit
//! references are not rows this batch could retarget, so renaming the row would
//! break them; the write is refused by name
//! (`linetype.continuous_unrenameable`) exactly like the layer `0` / DIMSTYLE
//! `Standard` protections; creating a row with that name is refused as
//! `linetype.continuous_reserved`, and deleting it as
//! `linetype.continuous_undeletable`.
//!
//! # One revision, one `ChangeSet`
//!
//! The row write, the layer-attribute cascade and the entity-attribute cascade
//! raise the revision once and publish one [`ChangeSet`]. A cascade that
//! retargeted an entity's explicit name also publishes that entity as an
//! `Update` with `ChangeMask::STYLE`, so its representation is rebuilt; a
//! `ByLayer` reference needs no entity update because the layer row (plus the
//! revision stamp) already invalidates it.
//!
//! This module records no undo step itself: the command layer keeps the
//! before/after [`LinetypePatch`] in one `cad-history` step.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::style_edit::validated_style_name;
use super::DrawingDatabase;
use crate::change::ChangeSet;
use crate::entity::{EntityLineType, LinetypePattern};
use crate::tables::{LineType, DEFAULT_LINETYPE_NAME};

mod linetype_patch;
mod validate_linetype_batch;
pub(crate) use linetype_patch::validate_linetype_pattern;
pub use linetype_patch::LinetypePatch;
pub(crate) use validate_linetype_batch::validate_linetype_batch;
