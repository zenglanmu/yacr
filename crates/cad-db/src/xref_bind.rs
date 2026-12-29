// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! Planning for `-XREF BIND` / `-XREF INSERT`: merge one loaded, directly
//! attached external reference's symbols into the host drawing.
//!
//! The plan is computed before anything mutates (zero-write refusals). Bounded
//! rules: direct (`depth == 0`) loaded reference; static provenance block; no
//! owned nested reference row or block placement inside a block definition; no
//! opaque/proxy members; every referenced style/linetype resolves; no locked
//! member or owned xref-dependent layer.
//!
//! **BIND** keeps the xref namespace: `<prefix>|<name>` becomes
//! `<prefix>$0$<name>` (next `$1$`, `$2$`, … slot on a conflict) with
//! `xref_dependent` cleared; owned `<prefix>$0$<block>` keeps its name or moves
//! to the next `$<n>$` slot; no bare local name and no `_<n>` suffix. The target
//! block keeps its name and top-level INSERTs stay; the xref row is removed.
//!
//! **INSERT** strips the xref name: `<prefix>|<name>` becomes `<name>` and
//! `<prefix>$0$<block>` becomes `<block>`. No incrementing: a same-name local
//! object is reused (layer id reused with entity refs retargeted; block row kept
//! with INSERT refs retargeted and owned members dropped); otherwise the owned
//! row is renamed in place. The `|` separator never remains. Validation, row
//! removal and zero-write refusals match BIND (`xref.insert_*` codes). The
//! persisted row shape is unchanged (no minor bump).

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::{BlockId, CadError, CadResult, EntityId, LayerId, SemanticGeometry, SpaceId};

use crate::drawing::{BlockRow, LayerRow};
use crate::entity::DbEntity;
use crate::tables::{BlockMetadata, Layer};
use crate::xref::ExternalReference;
use crate::DrawingDatabase;

/// Which naming rule a namespace merge applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamespaceMergeMode {
    /// `-XREF BIND`: keep the xref namespace (`<prefix>$<n>$<name>`).
    Bind,
    /// `-XREF INSERT`: strip the xref name (`<name>`), reusing local objects.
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
/// before any mutation.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefBindPlan {
    /// The resolved target reference row before the bind.
    pub reference: ExternalReference,
    /// Owned block rows renamed in place: `(id, before, after)`.
    pub renamed_blocks: Vec<(BlockId, BlockRow, BlockRow)>,
    /// Owned block rows merged into an existing local block (INSERT only):
    /// `(id, before)`.
    pub deleted_blocks: Vec<(BlockId, BlockRow)>,
    /// Owned layer rows renamed in place: `(id, before, after)`.
    pub renamed_layers: Vec<(LayerId, LayerRow, LayerRow)>,
    /// Owned layer rows merged into an existing local layer (INSERT only):
    /// `(id, before)`.
    pub deleted_layers: Vec<(LayerId, LayerRow)>,
    /// Member/host entity rows whose layer/block reference was retargeted:
    /// `(id, before, after)`.
    pub updated_entities: Vec<(EntityId, DbEntity, DbEntity)>,
    /// Member entity rows of merged block definitions removed with the row:
    /// `(id, before)`.
    pub deleted_entities: Vec<(EntityId, DbEntity)>,
    /// Merged xref-dependent layer id → reused local layer id (INSERT only).
    pub layer_remaps: Vec<(LayerId, LayerId)>,
    /// External-reference metadata rows removed (the target row).
    pub removed_xref_rows: Vec<(String, ExternalReference)>,
    /// Member entities of the owned blocks validated by the plan.
    pub member_count: usize,
    /// Top-level INSERT instances of the target xref block (kept verbatim).
    pub instance_count: usize,
    /// Renamed layers that are also used by surviving host entities.
    pub shared_layers: Vec<String>,
    /// Namespaced block definitions merged into local objects: `(owned, local)`.
    pub merged_blocks: Vec<(String, String)>,
    /// Xref-dependent layers merged into local layers: `(owned, local)`.
    pub merged_layers: Vec<(String, String)>,
    /// Owned namespaced blocks considered (excluding the target block).
    pub owned_block_count: usize,
    /// Xref-dependent layers considered.
    pub owned_layer_count: usize,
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

/// Allocate the first free `<prefix>$<n>$<base>` slot (n = 0, 1, 2, …,
/// case-insensitive). The chosen name is recorded in `taken`.
fn allocate_namespaced_name(prefix: &str, base: &str, taken: &mut BTreeSet<String>) -> String {
    let mut index = 0u64;
    loop {
        let candidate = format!("{prefix}${index}${base}");
        if !taken.contains(&candidate.to_lowercase()) {
            taken.insert(candidate.to_lowercase());
            return candidate;
        }
        index += 1;
    }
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
    /// Refusals are stable `xref.bind_*` codes decided before any mutation
    /// (empty/unknown/ambiguous name, not loaded, nested, missing/dynamic block,
    /// shared block, opaque member, locked member/layer, unresolved
    /// style/linetype/block, empty or multi-line name).
    pub fn plan_xref_bind(&self, name: &str) -> CadResult<XrefBindPlan> {
        self.plan_xref_namespace_merge(name, NamespaceMergeMode::Bind)
    }

    /// Plan one `-XREF INSERT <name>` without mutating the database.
    ///
    /// Uses the same bounded rules and stable codes as
    /// [`Self::plan_xref_bind`], with `xref.insert_*` in place of `xref.bind_*`.
    /// Namespaced blocks/layers are stripped to local names; a same-name local
    /// object is reused without incrementing.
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
        let mut prefixes = vec![block_name.clone()];
        if !prefixes.contains(&reference.name) {
            prefixes.push(reference.name.clone());
        }
        // Longest prefix first so a prefix that is a prefix of another still
        // strips correctly.
        prefixes.sort_by_key(|prefix| std::cmp::Reverse(prefix.len()));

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

        // ---- Name the owned blocks (ids kept) --------------------------
        let mut renamed_blocks: Vec<(BlockId, BlockRow, BlockRow)> = Vec::new();
        let mut deleted_blocks: Vec<(BlockId, BlockRow)> = Vec::new();
        let mut merged_blocks: Vec<(String, String)> = Vec::new();
        let mut block_remaps: BTreeMap<BlockId, BlockId> = BTreeMap::new();
        let mut other_blocks: Vec<BlockId> = owned_blocks
            .iter()
            .copied()
            .filter(|id| *id != block_id)
            .collect();
        other_blocks.sort_by_key(|id| id.0);
        let owned_block_count = other_blocks.len();

        // Existing local blocks (rows the merge will not touch), keyed
        // case-insensitively. INSERT reuses these on a name match instead of
        // incrementing.
        let mut local_blocks: BTreeMap<String, (BlockId, String)> = BTreeMap::new();
        for (id, metadata) in self.block_metadata_entries() {
            if owned_blocks.contains(&id) {
                continue;
            }
            local_blocks
                .entry(metadata.name.trim().to_lowercase())
                .or_insert((id, metadata.name.clone()));
        }

        if mode == NamespaceMergeMode::Bind {
            // Official Bind order: `<prefix>$<n>$<name>` (n = 0 first, then
            // 1, 2, … on a case-insensitive conflict). Never a bare local name
            // and never a `_<n>` suffix.
            let mut taken_blocks: BTreeSet<String> = self
                .block_metadata_entries()
                .filter(|(id, _)| !owned_blocks.contains(id))
                .map(|(_, metadata)| metadata.name.trim().to_lowercase())
                .collect();
            if let Some(metadata) = self.block_metadata(block_id) {
                taken_blocks.insert(metadata.name.trim().to_lowercase());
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
                let (matched_prefix, base) = split_namespaced(&current, &prefixes, "$0$")
                    .ok_or_else(|| {
                        CadError::Invariant(format!(
                            "{}: owned block '{current}' does not start with an \
                             xref namespace prefix",
                            mode.code("invalid_name")
                        ))
                    })?;
                let base = base.trim().to_string();
                if base.is_empty() || base.contains(['\n', '\r']) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' has an empty or multi-line name",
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
                let new_name = allocate_namespaced_name(matched_prefix, &base, &mut taken_blocks);
                if new_name != current {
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
            }
        } else {
            // Official Insert order: strip the xref name. A same-named local
            // block wins (no incrementing): the owned block row is removed, its
            // INSERT references are retargeted to the local block id, and its
            // member entities are dropped with the row. Otherwise the owned row
            // is renamed in place to the stripped local name.
            let mut claimed_blocks: BTreeSet<String> = BTreeSet::new();
            if let Some(metadata) = self.block_metadata(block_id) {
                claimed_blocks.insert(metadata.name.trim().to_lowercase());
            }
            let mut all_owned: Vec<BlockId> = owned_blocks.iter().copied().collect();
            all_owned.sort_by_key(|id| id.0);
            for id in all_owned {
                let is_target = id == block_id;
                let definition = self.blocks.get(&id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: block {} is missing",
                        mode.code("block_missing"),
                        id.0
                    ))
                })?;
                let metadata = self.block_metadata(id).cloned();
                let current = metadata
                    .as_ref()
                    .map(|metadata| metadata.name.clone())
                    .unwrap_or_else(|| block_name.clone());
                let desired = if is_target {
                    current.trim().to_string()
                } else {
                    let metadata = metadata.clone().ok_or_else(|| {
                        CadError::Invariant(format!(
                            "{}: namespaced block {} has no name metadata",
                            mode.code("invalid_name"),
                            id.0
                        ))
                    })?;
                    let (_matched_prefix, base) =
                        split_namespaced(&metadata.name, &prefixes, "$0$").ok_or_else(|| {
                            CadError::Invariant(format!(
                                "{}: owned block '{}' does not start with an \
                                 xref namespace prefix",
                                mode.code("invalid_name"),
                                metadata.name
                            ))
                        })?;
                    let base = base.trim().to_string();
                    if base.is_empty() || base.contains(['\n', '\r']) {
                        return Err(CadError::InvalidInput(format!(
                            "{}: block '{}' has an empty or multi-line name",
                            mode.code("invalid_name"),
                            metadata.name
                        )));
                    }
                    if base.contains('|') || base.contains("$0$") {
                        return Err(CadError::InvalidInput(format!(
                            "{}: block '{}' carries a nested xref namespace \
                             ('{base}'); nested references are not merged here",
                            mode.code("nested"),
                            metadata.name
                        )));
                    }
                    base
                };
                if desired.is_empty() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' has an empty local name",
                        mode.code("invalid_name")
                    )));
                }
                if let Some((local_id, local_name)) =
                    local_blocks.get(&desired.to_lowercase()).cloned()
                {
                    let before = BlockRow {
                        definition,
                        metadata,
                    };
                    deleted_blocks.push((id, before));
                    block_remaps.insert(id, local_id);
                    merged_blocks.push((current.clone(), local_name));
                    continue;
                }
                if is_target {
                    claimed_blocks.insert(current.trim().to_lowercase());
                    continue;
                }
                if !claimed_blocks.insert(desired.to_lowercase()) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: block '{current}' would reuse the name '{desired}' of another \
                         block in this merge",
                        mode.code("block_collision")
                    )));
                }
                let metadata = metadata.ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{}: namespaced block {} has no name metadata",
                        mode.code("invalid_name"),
                        id.0
                    ))
                })?;
                if current != desired {
                    let before = BlockRow {
                        definition: definition.clone(),
                        metadata: Some(metadata.clone()),
                    };
                    let after = BlockRow {
                        definition,
                        metadata: Some(BlockMetadata {
                            name: desired,
                            base_point: metadata.base_point,
                        }),
                    };
                    renamed_blocks.push((id, before, after));
                }
            }
        }

        // ---- Name the xref-dependent layers (ids kept) -----------------
        let mut layer_ids: Vec<LayerId> = owned_layers.iter().copied().collect();
        layer_ids.sort_by_key(|id| id.0);
        let owned_layer_count = layer_ids.len();
        let mut renamed_layers: Vec<(LayerId, LayerRow, LayerRow)> = Vec::new();
        let mut deleted_layers: Vec<(LayerId, LayerRow)> = Vec::new();
        let mut merged_layers: Vec<(String, String)> = Vec::new();
        let mut layer_remaps: Vec<(LayerId, LayerId)> = Vec::new();
        let mut shared_layers: Vec<String> = Vec::new();
        let mut taken_layers: BTreeSet<String> = self
            .layers
            .values()
            .filter(|layer| !owned_layers.contains(&layer.id))
            .map(|layer| layer.name.trim().to_lowercase())
            .collect();
        let mut local_layers: BTreeMap<String, (LayerId, String)> = self
            .layers
            .values()
            .filter(|layer| !owned_layers.contains(&layer.id))
            .map(|layer| {
                (
                    layer.name.trim().to_lowercase(),
                    (layer.id, layer.name.clone()),
                )
            })
            .collect();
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
                    "{}: layer '{}' has an empty or multi-line name",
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
            let used_by_survivor = self
                .entities
                .values()
                .any(|entity| entity.layer == id && !members.contains(&entity.id));
            let before = LayerRow {
                layer: layer.clone(),
                attributes: attributes.clone(),
            };
            match mode {
                NamespaceMergeMode::Bind => {
                    let new_name =
                        allocate_namespaced_name(matched_prefix, &base, &mut taken_layers);
                    if used_by_survivor {
                        shared_layers.push(new_name.clone());
                    }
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
                NamespaceMergeMode::Insert => {
                    if let Some((local_id, local_name)) =
                        local_layers.get(&base.to_lowercase()).cloned()
                    {
                        deleted_layers.push((id, before));
                        layer_remaps.push((id, local_id));
                        merged_layers.push((layer.name.clone(), local_name.clone()));
                        if used_by_survivor {
                            shared_layers.push(local_name);
                        }
                    } else {
                        let new_name = base.clone();
                        taken_layers.insert(new_name.trim().to_lowercase());
                        local_layers.insert(new_name.trim().to_lowercase(), (id, new_name.clone()));
                        if used_by_survivor {
                            shared_layers.push(new_name.clone());
                        }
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
                }
            }
        }

        // ---- Entity consequences of INSERT local-object merges ----------
        let mut deleted_entities: Vec<(EntityId, DbEntity)> = Vec::new();
        let mut updated_entities: Vec<(EntityId, DbEntity, DbEntity)> = Vec::new();
        if mode == NamespaceMergeMode::Insert {
            let dropped_blocks: BTreeSet<BlockId> = block_remaps.keys().copied().collect();
            let kept_blocks: BTreeSet<BlockId> = owned_blocks
                .iter()
                .copied()
                .filter(|id| !dropped_blocks.contains(id))
                .collect();
            let mut kept_entities: BTreeSet<EntityId> = BTreeSet::new();
            for id in &kept_blocks {
                if let Some(definition) = self.blocks.get(id) {
                    kept_entities.extend(definition.entities.iter().copied());
                }
            }
            for entity in self.entities.values() {
                if matches!(&entity.space, SpaceId::Block(owner) if kept_blocks.contains(owner)) {
                    kept_entities.insert(entity.id);
                }
            }
            let mut deleted_ids: BTreeSet<EntityId> = BTreeSet::new();
            for id in &dropped_blocks {
                if let Some(definition) = self.blocks.get(id) {
                    for member in &definition.entities {
                        if !kept_entities.contains(member) && self.entities.contains_key(member) {
                            deleted_ids.insert(*member);
                        }
                    }
                }
                for entity in self.entities.values() {
                    if entity.space == SpaceId::Block(*id) && !kept_entities.contains(&entity.id) {
                        deleted_ids.insert(entity.id);
                    }
                }
            }
            let mut deleted_sorted: Vec<EntityId> = deleted_ids.iter().copied().collect();
            deleted_sorted.sort_by_key(|id| id.0);
            for id in deleted_sorted {
                if let Some(entity) = self.entities.get(&id) {
                    deleted_entities.push((id, entity.clone()));
                }
            }
            let layer_remap_map: BTreeMap<LayerId, LayerId> =
                layer_remaps.iter().copied().collect();
            let mut updated_sorted: Vec<EntityId> = self
                .entities
                .values()
                .filter(|entity| !deleted_ids.contains(&entity.id))
                .map(|entity| entity.id)
                .collect();
            updated_sorted.sort_by_key(|id| id.0);
            for id in updated_sorted {
                let Some(entity) = self.entities.get(&id) else {
                    continue;
                };
                let mut after = entity.clone();
                let mut changed = false;
                if let Some(local_id) = layer_remap_map.get(&entity.layer) {
                    after.layer = *local_id;
                    changed = true;
                }
                if let SemanticGeometry::Insert { block, .. } = &mut after.geometry {
                    if let Some(local_id) = block_remaps.get(block) {
                        *block = *local_id;
                        changed = true;
                    }
                }
                if changed {
                    updated_entities.push((id, entity.clone(), after));
                }
            }
        }

        Ok(XrefBindPlan {
            removed_xref_rows: vec![(reference.name.clone(), reference.clone())],
            reference,
            renamed_blocks,
            deleted_blocks,
            renamed_layers,
            deleted_layers,
            updated_entities,
            deleted_entities,
            layer_remaps,
            member_count: members.len(),
            instance_count,
            shared_layers,
            merged_blocks,
            merged_layers,
            owned_block_count,
            owned_layer_count,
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
        let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = plan
            .renamed_blocks
            .iter()
            .map(|(id, _, after)| (*id, Some(after.clone())))
            .collect();
        block_changes.extend(plan.deleted_blocks.iter().map(|(id, _)| (*id, None)));
        let mut layer_changes: Vec<(LayerId, Option<LayerRow>)> = plan
            .renamed_layers
            .iter()
            .map(|(id, _, after)| (*id, Some(after.clone())))
            .collect();
        layer_changes.extend(plan.deleted_layers.iter().map(|(id, _)| (*id, None)));
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = plan
            .updated_entities
            .iter()
            .map(|(id, _, after)| (*id, Some(after.clone())))
            .collect();
        entity_changes.extend(plan.deleted_entities.iter().map(|(id, _)| (*id, None)));
        let xref_changes: Vec<(String, Option<ExternalReference>)> = plan
            .removed_xref_rows
            .iter()
            .map(|(name, _)| (name.clone(), None))
            .collect();
        self.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &block_changes,
            entity_changes,
            &[],
            &layer_changes,
            &xref_changes,
        )
    }

    /// Apply one [`XrefBindPlan`] produced by [`Self::plan_xref_insert`] as a
    /// single combined database write, including the local-object merges
    /// (retargeted entity references and dropped rows).
    pub fn apply_xref_insert_plan(
        &mut self,
        plan: &XrefBindPlan,
        label: &str,
        transaction: cad_domain::TransactionId,
    ) -> CadResult<crate::change::ChangeSet> {
        self.apply_xref_bind_plan(plan, label, transaction)
    }
}
