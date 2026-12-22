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

/// Outcome of trying to make one external reference available.
///
/// The status is a **contract**, not a placeholder: a reference that could not
/// be loaded keeps its actual reason instead of being silently reported as
/// loaded or dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalReferenceStatus {
    /// The referenced drawing was found and its content is attached.
    Loaded,
    /// The referenced file does not exist under any allowed root.
    Missing,
    /// This runtime has no filesystem/network access for external references
    /// (for example a browser/wasm carrier without a host bridge).
    BrowserUnavailable,
    /// The reference failed the lexical path policy (unsafe/out-of-root path).
    RefusedPath,
    /// The reference exists but was deliberately not loaded (for example an
    /// unloaded xref the user has disabled).
    Unloaded,
    /// Loading this reference would form a reference cycle.
    Cycle,
    /// Loading this reference would exceed the nested-reference depth limit.
    DepthExceeded,
    /// An overlay reference that was skipped because overlays are not resolved
    /// in this context.
    SkippedOverlay,
    /// The reference uses a feature this build cannot decode (unsupported
    /// version, encrypted content, ...).
    Unsupported,
}

impl ExternalReferenceStatus {
    /// Stable wire/diagnostic spelling. Never localized prose.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Loaded => "loaded",
            Self::Missing => "missing",
            Self::BrowserUnavailable => "browser-unavailable",
            Self::RefusedPath => "refused-path",
            Self::Unloaded => "unloaded",
            Self::Cycle => "cycle",
            Self::DepthExceeded => "depth-exceeded",
            Self::SkippedOverlay => "skipped-overlay",
            Self::Unsupported => "unsupported",
        }
    }

    /// Whether the reference's content is attached to the database.
    ///
    /// Only [`Self::Loaded`] is true; every other status is an explicit
    /// non-loaded state and must stay visible in diagnostics.
    pub fn is_loaded(self) -> bool {
        matches!(self, Self::Loaded)
    }
}

/// A before/after record of one external-reference table row.
///
/// `None` means the row did not exist (`before`) / no longer exists (`after`).
/// The type is public so `cad-history` carries the exact row shape instead of
/// inventing a second, divergent one. The row itself (`ExternalReference`) does
/// not change: detach only deletes it and undo puts it back verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefPatch {
    pub name: String,
    pub before: Option<ExternalReference>,
    pub after: Option<ExternalReference>,
}

impl XrefPatch {
    /// The inverse patch (swap the before/after sides).
    pub fn inverse(&self) -> XrefPatch {
        XrefPatch {
            name: self.name.clone(),
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

/// The full cascade one `-XREF DETACH <name>` applies, computed **before**
/// anything is mutated.
///
/// Only a direct attachment (`depth == 0`) is detachable. The plan carries the
/// block definitions owned by the reference (the xref block itself and every
/// `<name>$0$...` block the splice created), the entities to delete (the
/// directly referencing INSERT instances and the owned block members), the
/// xref-dependent layers used by nothing else, and every xref metadata row that
/// disappears with it (the target plus any nested reference rows owned by the
/// deleted blocks). A refusal leaves the drawing untouched.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefDetachPlan {
    /// The resolved target reference row.
    pub reference: ExternalReference,
    /// Owned block rows to delete.
    pub block_rows: Vec<(BlockId, BlockRow)>,
    /// Entities to delete (block members and directly referencing INSERTs).
    pub entity_rows: Vec<(EntityId, DbEntity)>,
    /// Xref-dependent layers to delete (shared/locked layers are handled by the
    /// plan rules: shared rows are skipped, locked rows refuse).
    pub layer_rows: Vec<(LayerId, LayerRow)>,
    /// External-reference metadata rows to delete.
    pub xref_rows: Vec<(String, ExternalReference)>,
    /// Number of INSERT instances of the target block that are deleted.
    pub instance_count: usize,
}

/// The plan of one `-XREF UNLOAD <name>`.
///
/// Unload is not detach: the external-reference row, the blocks it owns, its
/// xref-dependent layers and every member entity stay in the database. The
/// plan only captures the row's new status and the top-level `INSERT` instances
/// whose display follows that status. No entity row is deleted or rewritten.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefUnloadPlan {
    /// The resolved reference row before the write.
    pub reference: ExternalReference,
    /// The same row with status [`ExternalReferenceStatus::Unloaded`] and no
    /// non-loaded reason (unload is intentional, not an import failure).
    pub unloaded: ExternalReference,
    /// Top-level model/paper-space `INSERT` instances of the reference block,
    /// sorted by id. They are hidden through the status-derived display rule,
    /// never deleted.
    pub instance_entities: Vec<EntityId>,
}

/// How an external reference's saved path is interpreted.
///
/// `Full` is the legacy interpretation of a row that predates the path-type
/// field (or a DXF/DWG import, which does not carry a path-type value). `Full`
/// keeps the typed path as given; `Relative` resolves and stores the path
/// relative to the host drawing's directory; `None` stores the path without
/// resolving or loading it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrefPathType {
    /// Store/resolve the path as typed (relative to the host directory only
    /// when the path itself is relative, the legacy behavior).
    Full,
    /// Store the path relative to the host drawing's own directory.
    Relative,
    /// Store the path without resolving or loading the referenced drawing.
    None,
}

impl XrefPathType {
    /// The closed set of path-type tokens, in dialog order.
    pub const ALL: [XrefPathType; 3] = [Self::Full, Self::Relative, Self::None];
    /// Stable persisted/wire token. Never localized prose.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Relative => "relative",
            Self::None => "none",
        }
    }
    /// Parse one stable token (case-insensitive, surrounding whitespace
    /// ignored); an unknown token is refused, never defaulted.
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "full" => Some(Self::Full),
            "relative" => Some(Self::Relative),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Import-time metadata of one external reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalReference {
    /// The xref block name (the key in the database's reference map).
    pub name: String,
    /// The path exactly as it was read from the source file, before any
    /// trimming, folding or host resolution. Kept verbatim so a refusal can be
    /// diagnosed against the original spelling.
    pub raw_path: String,
    /// The lexically normalized path the importer accepted for this reference
    /// (the result of `cad_resources::check_xref_path`). It is **not** a
    /// filesystem-canonical path: the importer never canonicalizes, so a
    /// symlink or `..`-free relative spelling is recorded as folded. Provenance
    /// only; it is not a promise that the file still exists.
    pub resolved_path: Option<String>,
    /// Provenance: the block whose member entities are owned by this xref, when
    /// the importer materialized one.
    pub block: Option<BlockId>,
    /// Whether the source marked this attachment as an overlay (as opposed to a
    /// regular attachment).
    pub overlay: bool,
    /// Nesting depth: `0` for an attachment in the host drawing, `1` for an
    /// attachment inside a referenced drawing, and so on.
    pub depth: u32,
    /// What happened when the reference was (or was not) loaded.
    pub status: ExternalReferenceStatus,
    /// Stable code or host detail for a non-loaded status. Never localized
    /// prose: UI text is produced from the status and this code at the UI layer.
    pub reason: Option<String>,
    /// How the saved path is interpreted (minor 75). `None` means the row
    /// predates the field (or came from an importer that does not carry one)
    /// and keeps the legacy `Full` interpretation; the key is then omitted on
    /// save so an ordinary row keeps its lower minor and byte-identical shape.
    pub path_type: Option<XrefPathType>,
}

impl ExternalReference {
    /// The effective path type: an explicit value, or the legacy `Full`
    /// interpretation of a row without one.
    pub fn effective_path_type(&self) -> XrefPathType {
        self.path_type.unwrap_or(XrefPathType::Full)
    }
}

impl crate::DrawingDatabase {
    /// Resolve one xref name for a runtime write (`detach`/`unload`): exact
    /// match first, then a unique ASCII case-insensitive match. Unknown and
    /// ambiguous names refuse by name with the operation's stable code prefix.
    pub fn resolve_xref_named(
        &self,
        name: &str,
        operation: &str,
    ) -> cad_domain::CadResult<ExternalReference> {
        if name.trim().is_empty() {
            return Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_name_empty: -XREF {} needs at least one non-empty reference \
                 name",
                operation.to_ascii_uppercase()
            )));
        }
        if let Some(reference) = self.external_references.get(name) {
            return Ok(reference.clone());
        }
        let matches: Vec<&ExternalReference> = self
            .external_references
            .values()
            .filter(|reference| reference.name.eq_ignore_ascii_case(name))
            .collect();
        match matches.len() {
            0 => Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_unknown: this drawing has no external reference named '{name}'"
            ))),
            1 => Ok(matches[0].clone()),
            count => Err(cad_domain::CadError::InvalidInput(format!(
                "xref.{operation}_ambiguous: {count} external references match '{name}' \
                 case-insensitively; spell the exact name"
            ))),
        }
    }

    /// Plan the full detach cascade for one external reference name.
    ///
    /// All refusals are computed before any mutation:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.detach_name_empty` | empty name |
    /// | `xref.detach_unknown` | no reference with that name |
    /// | `xref.detach_ambiguous` | several case-insensitive matches |
    /// | `xref.detach_nested` | `depth > 0`, or the reference is inserted inside a block definition |
    /// | `xref.detach_in_use` | another reference owns the same block / a surviving entity references an owned block |
    /// | `xref.detach_locked` | the cascade would delete entities or a layer on a locked layer |
    pub fn plan_xref_detach(&self, name: &str) -> cad_domain::CadResult<XrefDetachPlan> {
        use cad_domain::CadError;
        let reference = self.resolve_xref_named(name, "detach")?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "xref.detach_nested: external reference '{}' is nested (depth {}); only a \
                 directly attached reference can be detached here",
                reference.name, reference.depth
            )));
        }
        let Some(block_id) = reference.block else {
            return Ok(XrefDetachPlan {
                reference: reference.clone(),
                block_rows: Vec::new(),
                entity_rows: Vec::new(),
                layer_rows: Vec::new(),
                xref_rows: vec![(reference.name.clone(), reference)],
                instance_count: 0,
            });
        };
        if !self.blocks.contains_key(&block_id) {
            return Err(CadError::Invariant(format!(
                "xref.detach_unknown: external reference '{}' names missing block {}",
                reference.name, block_id.0
            )));
        }
        let block_name = self
            .block_metadata(block_id)
            .map(|metadata| metadata.name.clone())
            .unwrap_or_else(|| reference.name.clone());
        let prefixes: Vec<String> = {
            let mut prefixes = vec![block_name.clone()];
            if !prefixes.contains(&reference.name) {
                prefixes.push(reference.name.clone());
            }
            prefixes
        };
        // Every block this reference owns: the xref block itself plus each
        // namespaced definition the splice created (`<name>$0$<source name>`).
        let mut owned_blocks: BTreeSet<BlockId> = BTreeSet::new();
        owned_blocks.insert(block_id);
        for (id, metadata) in self.block_metadata_entries() {
            if id == block_id {
                continue;
            }
            if prefixes
                .iter()
                .any(|prefix| metadata.name.starts_with(&format!("{prefix}$0$")))
            {
                owned_blocks.insert(id);
            }
        }
        // Xref metadata rows that disappear with this detach: the target plus
        // nested reference rows whose block lives inside the owned set. A second
        // direct reference claiming an owned block is malformed state: refuse.
        let mut xref_rows = vec![(reference.name.clone(), reference.clone())];
        for other in self.external_references.values() {
            if other.name == reference.name {
                continue;
            }
            let Some(other_block) = other.block else {
                continue;
            };
            if !owned_blocks.contains(&other_block) {
                continue;
            }
            if other.depth > 0 {
                xref_rows.push((other.name.clone(), other.clone()));
            } else {
                return Err(CadError::InvalidInput(format!(
                    "xref.detach_in_use: external reference '{}' also owns block {} of '{}'; \
                     two direct references share one block",
                    other.name, other_block.0, reference.name
                )));
            }
        }
        // Entities: every member of an owned block, plus every direct INSERT of
        // the target block in model/paper space. An INSERT of an owned block
        // inside another block definition means the xref is nested in a block
        // the host owns: refused. An INSERT of a *nested* owned block at top
        // level is not part of the direct attachment: refused as in use.
        let mut delete_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut instance_count = 0usize;
        for entity in self.entities.values() {
            let in_owned_block = matches!(
                &entity.space,
                SpaceId::Block(owner) if owned_blocks.contains(owner)
            );
            if in_owned_block {
                delete_entities.insert(entity.id);
                continue;
            }
            if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
                if !owned_blocks.contains(block) {
                    continue;
                }
                match &entity.space {
                    SpaceId::Block(_) => {
                        return Err(CadError::InvalidInput(format!(
                            "xref.detach_nested: external reference '{}' is inserted inside \
                             block definition space by entity {}; nested references are not \
                             detached from this drawing",
                            reference.name, entity.id.0
                        )));
                    }
                    _ => {
                        if *block == block_id {
                            delete_entities.insert(entity.id);
                            instance_count += 1;
                        } else {
                            return Err(CadError::InvalidInput(format!(
                                "xref.detach_in_use: entity {} references owned block {} outside \
                                 the detach cascade of '{}'",
                                entity.id.0, block.0, reference.name
                            )));
                        }
                    }
                }
            }
        }
        // A saved block member list is authoritative too: include any member the
        // space scan missed (the database invariant keeps them equal, so this is
        // a defensive union, never an invented delete).
        for id in &owned_blocks {
            if let Some(definition) = self.blocks.get(id) {
                for member in &definition.entities {
                    if self.entities.contains_key(member) {
                        delete_entities.insert(*member);
                    }
                }
            }
        }
        // Any entity that survives and references an owned block would dangle
        // after the block rows are deleted: refuse before touching anything.
        for entity in self.entities.values() {
            if delete_entities.contains(&entity.id) {
                continue;
            }
            if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
                if owned_blocks.contains(block) {
                    return Err(CadError::InvalidInput(format!(
                        "xref.detach_in_use: entity {} still references block {} owned by '{}'",
                        entity.id.0, block.0, reference.name
                    )));
                }
            }
        }
        // Locked layers refuse the whole detach (zero writes).
        for id in &delete_entities {
            if let Some(entity) = self.entities.get(id) {
                if self.layer_locked(entity.layer) {
                    let layer_name = self
                        .layers
                        .get(&entity.layer)
                        .map(|layer| layer.name.as_str())
                        .unwrap_or("<unknown>");
                    return Err(CadError::InvalidInput(format!(
                        "xref.detach_locked: detaching '{}' would delete entity {} on locked \
                         layer '{layer_name}'; unlock the layer first",
                        reference.name, entity.id.0
                    )));
                }
            }
        }
        // Xref-dependent layers owned by this reference: only rows whose name is
        // in this reference's namespace are candidates. A row still used by a
        // surviving entity or a layout viewport is shared and is kept. A locked
        // candidate refuses.
        let mut layer_rows = Vec::new();
        for layer in self.layers.values() {
            let attributes: LayerAttributes = self.layer_attributes(layer.id);
            if !attributes.xref_dependent {
                continue;
            }
            if !prefixes
                .iter()
                .any(|prefix| layer.name.starts_with(&format!("{prefix}|")))
            {
                continue;
            }
            let used_by_survivor = self
                .entities
                .values()
                .any(|entity| !delete_entities.contains(&entity.id) && entity.layer == layer.id);
            if used_by_survivor {
                continue;
            }
            let used_by_viewport = self.layouts.values().any(|layout| {
                layout
                    .viewports
                    .iter()
                    .any(|viewport| viewport.layer_overrides.contains_key(&layer.id))
            });
            if used_by_viewport {
                continue;
            }
            if attributes.locked {
                return Err(CadError::InvalidInput(format!(
                    "xref.detach_locked: detaching '{}' would delete the locked xref-dependent \
                     layer '{}'; unlock the layer first",
                    reference.name, layer.name
                )));
            }
            layer_rows.push((
                layer.id,
                LayerRow {
                    layer: layer.clone(),
                    attributes,
                },
            ));
        }
        let mut block_rows = Vec::new();
        for id in &owned_blocks {
            if let Some(row_definition) = self.blocks.get(id).cloned() {
                let metadata = self.block_metadata(*id).cloned();
                block_rows.push((
                    *id,
                    BlockRow {
                        definition: row_definition,
                        metadata,
                    },
                ));
            }
        }
        let mut entity_rows: Vec<(EntityId, DbEntity)> = delete_entities
            .iter()
            .filter_map(|id| self.entities.get(id).cloned().map(|entity| (*id, entity)))
            .collect();
        entity_rows.sort_by_key(|(id, _)| id.0);
        let mut xref_rows_sorted = xref_rows;
        xref_rows_sorted.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(XrefDetachPlan {
            reference,
            block_rows,
            entity_rows,
            layer_rows,
            xref_rows: xref_rows_sorted,
            instance_count,
        })
    }

    /// Plan one `-XREF UNLOAD <name>` without mutating the database.
    ///
    /// Unload keeps the reference row, every block it owns (`<name>` plus the
    /// namespaced `<name>$0$...` definitions), every xref-dependent layer and
    /// every member entity. Only the row status changes to `Unloaded`; the
    /// top-level `INSERT` instances that target the reference block become
    /// effectively hidden because a non-loaded reference is not displayed.
    ///
    /// All refusals are decided before any write:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.unload_name_empty` | empty name |
    /// | `xref.unload_unknown` | no reference with that name |
    /// | `xref.unload_ambiguous` | several case-insensitive matches |
    /// | `xref.unload_already` | the reference is already `Unloaded` |
    /// | `xref.unload_nested` | `depth > 0`, or the reference is inserted inside a block definition / an owned block escapes the target block |
    /// | `xref.unload_in_use` | another direct reference owns the same block (ambiguous provenance) |
    /// | `xref.unload_locked` | the reference would hide content on a locked layer |
    pub fn plan_xref_unload(&self, name: &str) -> cad_domain::CadResult<XrefUnloadPlan> {
        use cad_domain::CadError;
        let reference = self.resolve_xref_named(name, "unload")?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "xref.unload_nested: external reference '{}' is nested (depth {}); only a \
                 directly attached reference can be unloaded here",
                reference.name, reference.depth
            )));
        }
        if reference.status == ExternalReferenceStatus::Unloaded {
            return Err(CadError::InvalidInput(format!(
                "xref.unload_already: external reference '{}' is already unloaded; nothing was \
                 changed",
                reference.name
            )));
        }
        let mut instance_entities = Vec::new();
        if let Some(block_id) = reference.block {
            if !self.blocks.contains_key(&block_id) {
                return Err(CadError::Invariant(format!(
                    "xref.unload_block_missing: external reference '{}' names missing block {}",
                    reference.name, block_id.0
                )));
            }
            let block_name = self
                .block_metadata(block_id)
                .map(|metadata| metadata.name.clone())
                .unwrap_or_else(|| reference.name.clone());
            let mut prefixes = vec![block_name.clone()];
            if !prefixes.contains(&reference.name) {
                prefixes.push(reference.name.clone());
            }
            // The blocks this reference owns: the reference block itself plus
            // every namespaced definition the import splice created.
            let mut owned_blocks: BTreeSet<BlockId> = BTreeSet::new();
            owned_blocks.insert(block_id);
            for (id, metadata) in self.block_metadata_entries() {
                if id == block_id {
                    continue;
                }
                if prefixes
                    .iter()
                    .any(|prefix| metadata.name.starts_with(&format!("{prefix}$0$")))
                {
                    owned_blocks.insert(id);
                }
            }
            // Two direct references claiming one owned block would make the
            // status-derived display rule ambiguous (which row decides the
            // INSERT's visibility?): refuse instead of guessing, exactly like
            // detach's shared-block refusal.
            for other in self.external_references.values() {
                if other.name == reference.name {
                    continue;
                }
                let Some(other_block) = other.block else {
                    continue;
                };
                if owned_blocks.contains(&other_block) && other.depth == 0 {
                    return Err(CadError::InvalidInput(format!(
                        "xref.unload_in_use: external reference '{}' also owns block {} of '{}'; \
                         two direct references share one block",
                        other.name, other_block.0, reference.name
                    )));
                }
            }
            // Classify every reference to the owned blocks. Members inside the
            // owned blocks are xref content: they stay and are hidden with the
            // outer INSERT. A direct top-level INSERT of the reference block is
            // an unload instance. Any other placement means the reference is
            // nested (or an owned block escapes the target block): refuse.
            for entity in self.entities.values() {
                if matches!(
                    &entity.space,
                    SpaceId::Block(owner) if owned_blocks.contains(owner)
                ) {
                    continue;
                }
                let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
                    continue;
                };
                if !owned_blocks.contains(block) {
                    continue;
                }
                match &entity.space {
                    SpaceId::Block(_) => {
                        return Err(CadError::InvalidInput(format!(
                            "xref.unload_nested: external reference '{}' is inserted inside \
                             block definition space by entity {}; nested references are not \
                             unloaded from this drawing",
                            reference.name, entity.id.0
                        )));
                    }
                    _ => {
                        if *block == block_id {
                            instance_entities.push(entity.id);
                        } else {
                            return Err(CadError::InvalidInput(format!(
                                "xref.unload_nested: entity {} references owned block {} of '{}' \
                                 outside the target reference block; nested references are not \
                                 unloaded from this drawing",
                                entity.id.0, block.0, reference.name
                            )));
                        }
                    }
                }
            }
            // Locked layers refuse the unload with zero writes: the INSERT
            // instances to hide, the owned block members whose display follows
            // the reference, and any locked xref-dependent layer in this
            // reference's namespace.
            let mut checked_entities: BTreeSet<EntityId> =
                instance_entities.iter().copied().collect();
            for id in &owned_blocks {
                if let Some(definition) = self.blocks.get(id) {
                    checked_entities.extend(definition.entities.iter().copied());
                }
            }
            for id in &checked_entities {
                let Some(entity) = self.entities.get(id) else {
                    continue;
                };
                if !self.layer_locked(entity.layer) {
                    continue;
                }
                let layer_name = self
                    .layers
                    .get(&entity.layer)
                    .map(|layer| layer.name.as_str())
                    .unwrap_or("<unknown>");
                return Err(CadError::InvalidInput(format!(
                    "xref.unload_locked: unloading '{}' would hide entity {} on locked layer \
                     '{layer_name}'; unlock the layer first",
                    reference.name, entity.id.0
                )));
            }
            for layer in self.layers.values() {
                let attributes: LayerAttributes = self.layer_attributes(layer.id);
                if !attributes.xref_dependent || !attributes.locked {
                    continue;
                }
                if !prefixes
                    .iter()
                    .any(|prefix| layer.name.starts_with(&format!("{prefix}|")))
                {
                    continue;
                }
                return Err(CadError::InvalidInput(format!(
                    "xref.unload_locked: unloading '{}' would hide content on the locked \
                     xref-dependent layer '{}'; unlock the layer first",
                    reference.name, layer.name
                )));
            }
        }
        instance_entities.sort_by_key(|id| id.0);
        let unloaded = ExternalReference {
            status: ExternalReferenceStatus::Unloaded,
            reason: None,
            ..reference.clone()
        };
        Ok(XrefUnloadPlan {
            reference,
            unloaded,
            instance_entities,
        })
    }

    /// The combined write path plus an external-reference table batch.
    ///
    /// Used by `-XREF DETACH`: the block/entity/layer cascade and the xref row
    /// deletions land in **one** revision and **one** `ChangeSet`. All
    /// validation happens before the first mutation (the batch validators plus
    /// the xref-name/block-provenance checks in the combined path), so a
    /// refusal leaves the database untouched.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_drawing_changes_with_blocks_display_layers_and_xrefs(
        &mut self,
        reason: &str,
        transaction: cad_domain::TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        display_changes: &[(EntityId, Option<crate::drawing::EntityDisplayState>)],
        layer_changes: &[(LayerId, Option<LayerRow>)],
        xref_changes: &[(String, Option<ExternalReference>)],
    ) -> cad_domain::CadResult<crate::change::ChangeSet> {
        let display: Vec<(EntityId, crate::drawing::EntityDisplayState)> = display_changes
            .iter()
            .filter_map(|(id, state)| state.clone().map(|state| (*id, state)))
            .collect();
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            block_changes,
            entity_changes,
            &display,
            layer_changes,
            &[],
            crate::drawing::StyleTableChanges::default(),
            &[],
            &[],
            xref_changes,
            crate::drawing::EntityGeometryCheck::NewWrite,
        )
    }

    /// The history-replay sibling of
    /// [`Self::apply_drawing_changes_with_blocks_display_layers_and_xrefs`].
    ///
    /// Same batch, same one-revision semantics, with the entity rows restored
    /// verbatim (see the replay entry point in `drawing::block_edit`). Every
    /// reference and xref-name/provenance rule still runs.
    #[allow(clippy::too_many_arguments)]
    pub fn replay_drawing_changes_with_blocks_display_layers_and_xrefs(
        &mut self,
        reason: &str,
        transaction: cad_domain::TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        display_changes: &[(EntityId, Option<crate::drawing::EntityDisplayState>)],
        layer_changes: &[(LayerId, Option<LayerRow>)],
        xref_changes: &[(String, Option<ExternalReference>)],
    ) -> cad_domain::CadResult<crate::change::ChangeSet> {
        let display: Vec<(EntityId, crate::drawing::EntityDisplayState)> = display_changes
            .iter()
            .filter_map(|(id, state)| state.clone().map(|state| (*id, state)))
            .collect();
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            block_changes,
            entity_changes,
            &display,
            layer_changes,
            &[],
            crate::drawing::StyleTableChanges::default(),
            &[],
            &[],
            xref_changes,
            crate::drawing::EntityGeometryCheck::RestoreStored,
        )
    }
}
