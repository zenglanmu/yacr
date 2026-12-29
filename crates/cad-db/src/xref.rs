//! External-reference (XREF) metadata and provenance.
//!
//! Spec v2.0 §7.3, §16.2: an external reference is a drawing-level attachment,
//! not geometry. The importer records what the source declared and what the host
//! decided; nothing in this module performs I/O or path resolution. The actual
//! path policy lives in `cad-resources::check_xref_path` and the host is the
//! only layer allowed to read a referenced file.
//!
//! The metadata starts import-only: it is populated through
//! [`crate::DrawingDatabaseBuilder::insert_external_reference`]. Runtime
//! **detach** removes the row through the combined drawing-changes path (same
//! revision / ChangeSet as the block, entity and layer cascade), and
//! [`XrefPatch`] is the history patch that restores it on undo. Runtime
//! **unload** keeps the row, its owned blocks and its xref-dependent layers and
//! only changes the recorded status to [`ExternalReferenceStatus::Unloaded`];
//! the top-level `INSERT` instances of an unloaded reference are not displayed
//! (see [`crate::DrawingDatabase::entity_hidden`]), so the materialized content
//! is kept for a later reload instead of being faked as loaded. Runtime
//! **reload** / **change path** replace one directly attached reference's
//! content through [`DrawingDatabase::plan_xref_replace`] plus the
//! builder-independent merge entry. Runtime **attach** creates a new directly
//! attached (or overlay) row, block, namespaced layers/members and placement
//! `INSERT` through the same merge entry and combined drawing-changes path
//! (`XrefPatch` before `None` → after `Some`). **Bind** keeps the xref namespace:
//! the loaded direct reference's `<name>$0$...` blocks keep/advance their
//! `$<n>$` slot and `<name>|...` layers become `<name>$0$...` (incrementing n
//! on a conflict); it removes the row through
//! [`DrawingDatabase::plan_xref_bind`] plus the combined drawing-changes path
//! (the manifest in [`crate::xref_bind`]). **Insert** strips the xref name:
//! `<name>$0$...` blocks become `<block>` and `<name>|...` layers become
//! `<name>`; a same-name local object is reused without incrementing (layers
//! retarget entity references, blocks retarget INSERT references and drop
//! their owned members) and the row is removed through
//! [`DrawingDatabase::plan_xref_insert`]. Both refuse nested/unloaded/opaque/
//! dynamic/unresolved-symbol cases with zero writes. The persisted row carries
//! an optional minor-75 `path_type` field (omitted for legacy/imported rows,
//! which read as `Full`).

use std::collections::BTreeSet;

use cad_domain::{BlockId, EntityId, LayerId, SemanticGeometry, SpaceId};

use crate::drawing::{BlockRow, LayerRow};
use crate::entity::DbEntity;
use crate::tables::LayerAttributes;
include!("external_reference.rs");

impl crate::DrawingDatabase {}
include!("resolve_xref.rs");
include!("apply_drawing.rs");
