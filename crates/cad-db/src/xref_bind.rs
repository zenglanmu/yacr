//! Planning for `-XREF BIND <name...>` and `-XREF INSERT <name...>`: merge one
//! loaded, directly attached external reference's symbols into the host
//! drawing.
//!
//! The plan is computed **before anything mutates**, so every refusal leaves
//! the database untouched. Only a bounded subset is bindable:
//!
//! * the reference must be directly attached (`depth == 0`) and `loaded`;
//! * its provenance block must exist and be a plain static block (no dynamic
//!   visibility descriptor);
//! * no nested external-reference row may be owned by the reference, and no
//!   surviving entity may place an owned block inside a block definition;
//! * the member entities must not contain opaque/proxy geometry (its hidden
//!   references cannot be proven rename-safe), and every text/dimension/
//!   multileader style and linetype they or the owned layers name must resolve
//!   in the host drawing (the xref import does not namespace style or linetype
//!   tables, so a bind never renames them and never pretends to);
//! * no member entity or owned xref-dependent layer may be locked.
//!
//! What the plan renames (keeping ids, so every id-based reference — member
//! `layer`, INSERT `block`, nested block references, display-state visibility
//! memberships and layout viewport layer overrides — follows automatically):
//!
//! * every owned namespaced block `<prefix>$0$<name>` becomes `<name>`; a
//!   conflict with a surviving block name is resolved with a numeric suffix
//!   `<name>_<n>` (case-insensitive);
//! * every xref-dependent layer `<prefix>|<name>` becomes `<name>` with
//!   `xref_dependent` cleared; a conflict with a surviving layer name uses the
//!   same `<name>_<n>` rule; a layer still used by a surviving host entity is
//!   renamed in place, never deleted or split;
//! * the target xref block keeps its own name and becomes an ordinary local
//!   block; top-level INSERT instances of it are kept verbatim;
//! * the external-reference row is removed (nested rows are refused, so only
//!   the target row disappears).
//!
//! `-XREF INSERT` follows the official bind-type Insert rule: it keeps the xref
//! namespace instead of stripping it. Owned blocks keep their original
//! `<prefix>$0$<name>` names; every xref-dependent layer `<prefix>|<name>`
//! becomes `<prefix>$0$<name>` (the `|` separator never stays in the final
//! layer name) with `xref_dependent` cleared; conflicts with surviving names
//! get the same `_<n>` suffix. Validation, row removal, member/style/linetype
//! rules and zero-write refusals are identical to BIND, with stable
//! `xref.insert_*` codes.
//!
//! The persisted row shape is unchanged (no minor bump).

use std::collections::BTreeSet;

use cad_domain::{BlockId, CadError, CadResult, EntityId, LayerId, SemanticGeometry, SpaceId};

use crate::drawing::{BlockRow, LayerRow};
use crate::entity::DbEntity;
use crate::tables::{BlockMetadata, Layer};
use crate::xref::ExternalReference;
use crate::DrawingDatabase;

/// Which naming rule a namespace merge applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamespaceMergeMode {
    /// `-XREF BIND`: strip the xref namespace (local names).
    Bind,
    /// `-XREF INSERT`: keep the xref namespace (`<prefix>$0$<name>` names).
    Insert,
}

impl NamespaceMergeMode {
    fn operation(self) -> &'static str {
        match self {
            Self::Bind => "bind",
            Self::Insert => "insert",
        }
    }

    fn code(self, suffix: &str) -> String {
        format!("xref.{}_{suffix}", self.operation())
    }
}

/// The full rename/merge one `-XREF BIND` or `-XREF INSERT` applies, computed
/// before any mutation. For INSERT `renamed_blocks` is empty (blocks keep
/// their namespaced names) while `renamed_layers` carries the
/// `<prefix>|<name>` → `<prefix>$0$<name>` renames.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefBindPlan {
    /// The resolved target reference row before the bind.
    pub reference: ExternalReference,
    /// Namespaced block rows renamed in place: `(id, before, after)`.
    pub renamed_blocks: Vec<(BlockId, BlockRow, BlockRow)>,
    /// Xref-dependent layer rows renamed and converted to local: `(id, before,
    /// after)`.
    pub renamed_layers: Vec<(LayerId, LayerRow, LayerRow)>,
    /// External-reference metadata rows removed (the target row).
    pub removed_xref_rows: Vec<(String, ExternalReference)>,
    /// Member entities of the owned blocks (kept verbatim).
    pub member_count: usize,
    /// Top-level INSERT instances of the target xref block (kept verbatim).
    pub instance_count: usize,
    /// Renamed layers that are also used by surviving host entities.
    pub shared_layers: Vec<String>,
}

/// Strip the xref namespace prefix (`<prefix>$0$` for blocks, `<prefix>|` for
/// layers) from a namespaced symbol name.
fn strip_namespaced<'a>(name: &'a str, prefixes: &[String], separator: &str) -> Option<&'a str> {
    for prefix in prefixes {
        let marker = format!("{prefix}{separator}");
        if let Some(rest) = name.strip_prefix(&marker) {
            return Some(rest);
        }
    }
    None
}

/// Split a namespaced symbol into the matched prefix and the remainder.
fn split_namespaced<'a>(
    name: &'a str,
    prefixes: &[String],
    separator: &str,
) -> Option<(&'a str, &'a str)> {
    for prefix in prefixes {
        let marker = format!("{prefix}{separator}");
        if let Some(rest) = name.strip_prefix(&marker) {
            return Some((&name[..prefix.len()], rest));
        }
    }
    None
}

/// Allocate a unique symbol name, appending `_<n>` on (case-insensitive)
/// conflicts. The chosen name is recorded in `taken` so later symbols in the
/// same merge (and, in the application, later names of the same command line)
/// cannot reuse it.
fn allocate_local_name(base: &str, taken: &mut BTreeSet<String>) -> String {
    let mut candidate = base.to_string();
    let mut index = 1u64;
    while taken.contains(&candidate.to_lowercase()) {
        candidate = format!("{base}_{index}");
        index += 1;
    }
    taken.insert(candidate.to_lowercase());
    candidate
}

/// Whether a linetype name resolves in the host drawing. The default
/// `Continuous` name is implicitly available even when no explicit row exists
/// (hand-built fixtures and drawings with only the default never store it).
fn linetype_resolves(db: &DrawingDatabase, name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(crate::DEFAULT_LINETYPE_NAME) {
        return true;
    }
    db.linetypes()
        .any(|linetype| linetype.name.trim().eq_ignore_ascii_case(trimmed))
}

impl DrawingDatabase {
    /// Plan one `-XREF BIND <name>` without mutating the database.
    ///
    /// All refusals are stable `xref.bind_*` codes and are decided before any
    /// mutation:
    ///
    /// | code | meaning |
    /// | --- | --- |
    /// | `xref.bind_name_empty` | empty name |
    /// | `xref.bind_unknown` | no reference with that name |
    /// | `xref.bind_ambiguous` | several case-insensitive matches |
    /// | `xref.bind_not_loaded` | the reference is not `loaded` |
    /// | `xref.bind_nested` | depth > 0, a nested reference row is owned, an owned block is placed inside a block definition, or a namespaced name is nested/multi-level |
    /// | `xref.bind_block_missing` | the row has no materialized provenance block |
    /// | `xref.bind_dynamic_block` | an owned block carries a dynamic-visibility descriptor |
    /// | `xref.bind_in_use` | another direct reference owns the same block |
    /// | `xref.bind_opaque` | a member entity is opaque/proxy geometry |
    /// | `xref.bind_unresolved_style` | a member references a missing style/dimstyle/mleader style |
    /// | `xref.bind_unresolved_linetype` | a member or owned layer references a missing linetype |
    /// | `xref.bind_unresolved_block` | a member INSERT references a missing block row |
    /// | `xref.bind_locked` | a member entity or owned layer is locked |
    /// | `xref.bind_invalid_name` | the stripped local name is empty/invalid |
    pub fn plan_xref_bind(&self, name: &str) -> CadResult<XrefBindPlan> {
        self.plan_xref_namespace_merge(name, NamespaceMergeMode::Bind)
    }

    /// Plan one `-XREF INSERT <name>` without mutating the database.
    ///
    /// Uses the same bounded rules and stable codes as
    /// [`Self::plan_xref_bind`], with `xref.insert_*` in place of `xref.bind_*`.
    /// Namespaced blocks keep their names and xref-dependent layers are renamed
    /// from `<prefix>|<name>` to `<prefix>$0$<name>` instead of being stripped.
    pub fn plan_xref_insert(&self, name: &str) -> CadResult<XrefBindPlan> {
        self.plan_xref_namespace_merge(name, NamespaceMergeMode::Insert)
    }

    fn plan_xref_namespace_merge(
        &self,
        name: &str,
        mode: NamespaceMergeMode,
    ) -> CadResult<XrefBindPlan> {
        let reference = self.resolve_xref_named(name, mode.operation())?;
        if reference.depth > 0 {
            return Err(CadError::InvalidInput(format!(
                "{}: external reference '{}' is nested (depth {}); only a directly attached \
                 reference can be merged here",
                mode.code("nested"),
                reference.name,
                reference.depth
            )));
        }
        if reference.status != crate::ExternalReferenceStatus::Loaded {
            return Err(CadError::InvalidInput(format!(
                "{}: external reference '{}' is {}; only a loaded reference can be merged",
                mode.code("not_loaded"),
                reference.name,
                reference.status.as_str()
            )));
        }
        let Some(block_id) = reference.block else {
            return Err(CadError::InvalidInput(format!(
                "{}: external reference '{}' has no materialized provenance block to merge",
                mode.code("block_missing"),
                reference.name
            )));
        };
        if !self.blocks.contains_key(&block_id) {
            return Err(CadError::InvalidInput(format!(
                "{}: external reference '{}' names missing block {}",
                mode.code("block_missing"),
                reference.name,
                block_id.0
            )));
        }
        let block_name = self
            .block_metadata(block_id)
            .map(|metadata| metadata.name.clone())
            .unwrap_or_else(|| reference.name.clone());
        let mut prefixes = vec![block_name];
        if !prefixes.contains(&reference.name) {
            prefixes.push(reference.name.clone());
        }
        // Longest prefix first so a prefix that is a prefix of another still
        // strips correctly.
        prefixes.sort_by(|left, right| right.len().cmp(&left.len()));

        // Owned blocks: the xref provenance block plus every namespaced
        // `<prefix>$0$...` definition the splice created.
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
        for id in &owned_blocks {
            let definition = self.blocks.get(id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "{}: owned block {} is missing",
                    mode.code("block_missing"),
                    id.0
                ))
            })?;
            if definition.dynamic_visibility.is_some() {
                let owned_name = self
                    .block_metadata(*id)
                    .map(|metadata| metadata.name.as_str())
                    .unwrap_or("<unnamed>");
                return Err(CadError::InvalidInput(format!(
                    "{}: block '{owned_name}' (id {}) carries a \
                     dynamic-visibility descriptor; dynamic blocks are not bound here",
                    mode.code("dynamic_block"),
                    id.0
                )));
            }
        }
        // A nested reference row owned by this reference, or a second direct
        // reference claiming an owned block, refuses the merge.
        for other in self.external_references() {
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
                return Err(CadError::InvalidInput(format!(
                    "{}: external reference '{}' owns nested reference row '{}'; only the \
                     removal of a directly attached reference is supported",
                    mode.code("nested"),
                    reference.name,
                    other.name
                )));
            }
            return Err(CadError::InvalidInput(format!(
                "{}: external reference '{}' also owns block {} of '{}'; two \
                 direct references share one block",
                mode.code("in_use"),
                other.name,
                other_block.0,
                reference.name
            )));
        }

        // Members: every entity inside an owned block. A top-level INSERT of
        // the target block is a kept placement instance; any other placement of
        // an owned block is a nested/escaping reference and refuses.
        let mut members: BTreeSet<EntityId> = BTreeSet::new();
        for id in &owned_blocks {
            if let Some(definition) = self.blocks.get(id) {
                for member in &definition.entities {
                    if self.entities.contains_key(member) {
                        members.insert(*member);
                    }
                }
            }
        }
        let mut instance_count = 0usize;
        for entity in self.entities.values() {
            if matches!(&entity.space, SpaceId::Block(owner) if owned_blocks.contains(owner)) {
                members.insert(entity.id);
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
                        "{}: external reference '{}' is inserted inside block definition \
                         space by entity {}; nested references are not merged here",
                        mode.code("nested"),
                        reference.name,
                        entity.id.0
                    )));
                }
                _ => {
                    if *block == block_id {
                        instance_count += 1;
                    } else {
                        return Err(CadError::InvalidInput(format!(
                            "{}: entity {} references namespaced block {} of '{}' \
                             outside the target reference block",
                            mode.code("nested"),
                            entity.id.0,
                            block.0,
                            reference.name
                        )));
                    }
                }
            }
        }

        // Owned xref-dependent layers: `<prefix>|...`.
        let mut owned_layers: BTreeSet<LayerId> = BTreeSet::new();
        for layer in self.layers.values() {
            let attributes = self.layer_attributes(layer.id);
            if !attributes.xref_dependent {
                continue;
            }
            if prefixes
                .iter()
                .any(|prefix| layer.name.starts_with(&format!("{prefix}|")))
            {
                owned_layers.insert(layer.id);
            }
        }

        // Locked members or locked owned layers refuse the whole merge.
        for member in &members {
            let Some(entity) = self.entities.get(member) else {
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
                "{}: merging '{}' would rewrite entity {} on locked layer \
                 '{layer_name}'; unlock the layer first",
                mode.code("locked"),
                reference.name,
                entity.id.0
            )));
        }
        for id in &owned_layers {
            let attributes = self.layer_attributes(*id);
            if !attributes.locked {
                continue;
            }
            let layer_name = self
                .layers
                .get(id)
                .map(|layer| layer.name.as_str())
                .unwrap_or("<unknown>");
            return Err(CadError::InvalidInput(format!(
                "{}: merging '{}' would rewrite the locked xref-dependent layer \
                 '{layer_name}'; unlock the layer first",
                mode.code("locked"),
                reference.name
            )));
        }

        // Member geometry: opaque/proxy content, missing block rows and
        // unresolved style/linetype references refuse (styles and linetypes are
        // not namespaced by the xref import, so the merge cannot rename them).
        for member in &members {
            let entity = self.entities.get(member).ok_or_else(|| {
                CadError::Invariant(format!(
                    "{}: entity {} is missing",
                    mode.code("member_missing"),
                    member.0
                ))
            })?;
            self.validate_namespace_member(entity, mode)?;
        }
        for id in &owned_layers {
            let attributes = self.layer_attributes(*id);
            if !linetype_resolves(self, &attributes.linetype) {
                let layer_name = self
                    .layers
                    .get(id)
                    .map(|layer| layer.name.as_str())
                    .unwrap_or("<unknown>");
                return Err(CadError::InvalidInput(format!(
                    "{}: xref-dependent layer '{layer_name}' uses \
                     linetype '{}', which does not resolve in this drawing; linetypes are not \
                     namespaced by the xref import",
                    mode.code("unresolved_linetype"),
                    attributes.linetype
                )));
            }
        }

        // ---- Rename the namespaced blocks (ids kept) -------------------
        let mut renamed_blocks: Vec<(BlockId, BlockRow, BlockRow)> = Vec::new();
        let mut other_blocks: Vec<BlockId> = owned_blocks
            .iter()
            .copied()
            .filter(|id| *id != block_id)
            .collect();
        other_blocks.sort_by_key(|id| id.0);
        if mode == NamespaceMergeMode::Bind {
            let mut taken_blocks: BTreeSet<String> = self
                .block_metadata_entries()
                .filter(|(id, _)| !owned_blocks.contains(id))
                .map(|(_, metadata)| metadata.name.to_lowercase())
                .collect();
            if let Some(metadata) = self.block_metadata(block_id) {
                taken_blocks.insert(metadata.name.to_lowercase());
            }
            for id in other_blocks {
                let definition = self.blocks.get(&id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: block {} is missing",
                        mode.code("block_missing"),
                        id.0
                    ))
                })?;
                let metadata = self.block_metadata(id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: namespaced block {} has no name metadata",
                        mode.code("invalid_name"),
                        id.0
                    ))
                })?;
                let current = metadata.name.clone();
                let base = strip_namespaced(&current, &prefixes, "$0$").ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: owned block '{current}' does not start with an \
                         xref namespace prefix",
                        mode.code("invalid_name")
                    ))
                })?;
                let base = base.trim().to_string();
                if base.is_empty() || base.contains(['\n', '\r']) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' has an empty or multi-line local name",
                        mode.code("invalid_name")
                    )));
                }
                if base.contains('|') || base.contains("$0$") {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' would keep a nested xref namespace \
                         ('{base}'); nested references are not merged here",
                        mode.code("nested")
                    )));
                }
                let new_name = allocate_local_name(&base, &mut taken_blocks);
                let before = BlockRow {
                    definition: definition.clone(),
                    metadata: Some(metadata.clone()),
                };
                let after = BlockRow {
                    definition,
                    metadata: Some(BlockMetadata {
                        name: new_name,
                        base_point: metadata.base_point,
                    }),
                };
                renamed_blocks.push((id, before, after));
            }
        } else {
            // INSERT keeps every namespaced block name, but still refuses an
            // owned block whose name would be a nested/multi-level namespace
            // (same bounded rule as BIND) or has no name metadata.
            for id in other_blocks {
                let metadata = self.block_metadata(id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: namespaced block {} has no name metadata",
                        mode.code("invalid_name"),
                        id.0
                    ))
                })?;
                let current = metadata.name.clone();
                let base = strip_namespaced(&current, &prefixes, "$0$").ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: owned block '{current}' does not start with an \
                         xref namespace prefix",
                        mode.code("invalid_name")
                    ))
                })?;
                let base = base.trim();
                if base.is_empty() || base.contains(['\n', '\r']) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' has an empty or multi-line name",
                        mode.code("invalid_name")
                    )));
                }
                if base.contains('|') || base.contains("$0$") {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' carries a nested xref namespace \
                         ('{base}'); nested references are not merged here",
                        mode.code("nested")
                    )));
                }
            }
        }

        // ---- Rename the xref-dependent layers (ids kept) ---------------
        let mut taken_layers: BTreeSet<String> = self
            .layers
            .values()
            .filter(|layer| !owned_layers.contains(&layer.id))
            .map(|layer| layer.name.to_lowercase())
            .collect();
        let mut layer_ids: Vec<LayerId> = owned_layers.iter().copied().collect();
        layer_ids.sort_by_key(|id| id.0);
        let mut renamed_layers: Vec<(LayerId, LayerRow, LayerRow)> = Vec::new();
        let mut shared_layers: Vec<String> = Vec::new();
        for id in layer_ids {
            let layer = self.layers.get(&id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "{}: layer {} is missing",
                    mode.code("layer_missing"),
                    id.0
                ))
            })?;
            let attributes = self.layer_attributes(id);
            let (matched_prefix, base) =
                split_namespaced(&layer.name, &prefixes, "|").ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: owned layer '{}' does not start with an xref namespace prefix",
                        mode.code("invalid_name"),
                        layer.name
                    ))
                })?;
            let base = base.trim().to_string();
            if base.is_empty() || base.contains(['\n', '\r']) {
                return Err(CadError::InvalidInput(format!(
                    "{}: layer '{}' has an empty or multi-line local name",
                    mode.code("invalid_name"),
                    layer.name
                )));
            }
            if base.contains('|') {
                return Err(CadError::InvalidInput(format!(
                    "{}: layer '{}' would keep a nested xref namespace ('{base}'); \
                     nested references are not merged here",
                    mode.code("nested"),
                    layer.name
                )));
            }
            if let Some(illegal) = base
                .chars()
                .find(|c| crate::ILLEGAL_LAYER_NAME_CHARS.contains(c))
            {
                return Err(CadError::InvalidInput(format!(
                    "{}: layer '{}' local name '{base}' contains the \
                     illegal character '{illegal}'",
                    mode.code("invalid_name"),
                    layer.name
                )));
            }
            let requested_name = match mode {
                NamespaceMergeMode::Bind => base.clone(),
                NamespaceMergeMode::Insert => format!("{matched_prefix}$0${base}"),
            };
            if requested_name.contains('|') {
                return Err(CadError::InvalidInput(format!(
                    "{}: layer '{}' would keep the `|` separator in the final name '{requested_name}'",
                    mode.code("nested"),
                    layer.name
                )));
            }
            let new_name = allocate_local_name(&requested_name, &mut taken_layers);
            let used_by_survivor = self
                .entities
                .values()
                .any(|entity| entity.layer == id && !members.contains(&entity.id));
            if used_by_survivor {
                shared_layers.push(new_name.clone());
            }
            let before = LayerRow {
                layer: layer.clone(),
                attributes: attributes.clone(),
            };
            let mut after_attributes = attributes;
            after_attributes.xref_dependent = false;
            let after = LayerRow {
                layer: Layer {
                    id,
                    name: new_name,
                    visible: after_attributes.is_visible(),
                },
                attributes: after_attributes,
            };
            renamed_layers.push((id, before, after));
        }

        Ok(XrefBindPlan {
            removed_xref_rows: vec![(reference.name.clone(), reference.clone())],
            reference,
            renamed_blocks,
            renamed_layers,
            member_count: members.len(),
            instance_count,
            shared_layers,
        })
    }

    /// Validate one member entity for a namespace merge: opaque/proxy geometry,
    /// missing block rows and unresolved style/linetype symbols refuse.
    fn validate_namespace_member(
        &self,
        entity: &DbEntity,
        mode: NamespaceMergeMode,
    ) -> CadResult<()> {
        if let SemanticGeometry::Insert { block, .. } = &entity.geometry {
            if !self.blocks.contains_key(block) {
                return Err(CadError::InvalidInput(format!(
                    "{}: member entity {} references block {}, which \
                     does not exist in this drawing",
                    mode.code("unresolved_block"),
                    entity.id.0,
                    block.0
                )));
            }
        }
        self.validate_namespace_geometry(&entity.geometry, entity.id.0, mode)?;
        let attributes = self.entity_render_attributes(entity.id);
        if let cad_domain::EntityLineType::Explicit { name, .. } = &attributes.linetype {
            if !linetype_resolves(self, name) {
                return Err(CadError::InvalidInput(format!(
                    "{}: member entity {} uses linetype '{name}', \
                     which does not resolve in this drawing; linetypes are not namespaced by \
                     the xref import",
                    mode.code("unresolved_linetype"),
                    entity.id.0
                )));
            }
        }
        Ok(())
    }

    /// Recursively check one geometry payload for a namespace merge.
    fn validate_namespace_geometry(
        &self,
        geometry: &SemanticGeometry,
        entity: u128,
        mode: NamespaceMergeMode,
    ) -> CadResult<()> {
        match geometry {
            SemanticGeometry::Opaque { type_key, .. } => Err(CadError::InvalidInput(format!(
                "{}: member entity {entity} is opaque/proxy geometry \
                 ('{type_key}'); its hidden references cannot be proven merge-safe",
                mode.code("opaque")
            ))),
            SemanticGeometry::Compound(items) => {
                for item in items {
                    self.validate_namespace_geometry(item, entity, mode)?;
                }
                Ok(())
            }
            SemanticGeometry::Text { style, .. } => {
                if self.style(*style).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: member entity {entity} references text \
                         style {}, which does not exist in this drawing; text styles are not \
                         namespaced by the xref import",
                        mode.code("unresolved_style"),
                        style.0
                    )));
                }
                Ok(())
            }
            SemanticGeometry::Dimension(dimension) => {
                if self.dim_style_by_name(dimension.style_name()).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: member entity {entity} references dimension \
                         style '{}', which does not exist in this drawing; dimension styles are \
                         not namespaced by the xref import",
                        mode.code("unresolved_style"),
                        dimension.style_name()
                    )));
                }
                Ok(())
            }
            SemanticGeometry::MultiLeader(leader) => {
                if self.mleader_style_by_name(leader.style_name()).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: member entity {entity} references \
                         multileader style '{}', which does not exist in this drawing; \
                         multileader styles are not namespaced by the xref import",
                        mode.code("unresolved_style"),
                        leader.style_name()
                    )));
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Apply one [`XrefBindPlan`] as a single combined database write. Used by
    /// the application both for the real commit and for the in-memory planning
    /// scratch that gives later names of the same command line their conflict
    /// suffixes.
    pub fn apply_xref_bind_plan(
        &mut self,
        plan: &XrefBindPlan,
        label: &str,
        transaction: cad_domain::TransactionId,
    ) -> CadResult<crate::change::ChangeSet> {
        let block_changes: Vec<(BlockId, Option<BlockRow>)> = plan
            .renamed_blocks
            .iter()
            .map(|(id, _, after)| (*id, Some(after.clone())))
            .collect();
        let layer_changes: Vec<(LayerId, Option<LayerRow>)> = plan
            .renamed_layers
            .iter()
            .map(|(id, _, after)| (*id, Some(after.clone())))
            .collect();
        let xref_changes: Vec<(String, Option<ExternalReference>)> = plan
            .removed_xref_rows
            .iter()
            .map(|(name, _)| (name.clone(), None))
            .collect();
        self.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &block_changes,
            Vec::new(),
            &[],
            &layer_changes,
            &xref_changes,
        )
    }

    /// Apply one [`XrefBindPlan`] produced by [`Self::plan_xref_insert`] as a
    /// single combined database write. The row changes are the same shape as
    /// BIND (blocks are empty for INSERT; layers carry the `<prefix>$0$` names).
    pub fn apply_xref_insert_plan(
        &mut self,
        plan: &XrefBindPlan,
        label: &str,
        transaction: cad_domain::TransactionId,
    ) -> CadResult<crate::change::ChangeSet> {
        self.apply_xref_bind_plan(plan, label, transaction)
    }
}
