#![allow(unused_imports, unused_macros)]
use super::*;

/// A read-only projection of one layer row for the layer panel.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerRow {
    pub id: LayerId,
    pub name: String,
    /// Visibility stored in the DWG layer table. Never modified by the UI.
    pub database_visible: bool,
    /// The temporary override, when the session set one. `None` means the
    /// database flag is authoritative for this layer.
    pub override_visible: Option<bool>,
    /// The visibility the scene should honour right now.
    pub effective_visible: bool,
    /// The row's stored attributes (colour, linetype, lineweight, transparency,
    /// off/frozen/locked/plottable), as [`DrawingDatabase::layer_attributes`]
    /// answers them.
    ///
    /// Carried on the row so the panel's projection and a property write address
    /// the **same** stored state: the wire layer (`CadLayer`) formats these
    /// values with [`crate::layer_property`]'s canonical projections, so a value
    /// a row shows can be sent straight back to `SETLAYERPROPERTY`. This is a
    /// read-only snapshot — `locked`, `plottable`, the colour and the line
    /// properties have **no behaviour** yet (see the module docs of
    /// `cad_db::LayerAttributes`).
    pub attributes: LayerAttributes,
}
impl LayerRow {
    pub fn is_overridden(&self) -> bool {
        self.override_visible.is_some()
    }
}
/// Session-scoped, temporary layer visibility. Never writes the drawing DB.
///
/// This is a plain value type so it can be cloned into the renderer/scene
/// request path and compared to detect changes without touching the database.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerOverrideSet {
    overrides: BTreeMap<LayerId, bool>,
}
impl LayerOverrideSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build an override set from stored (layer, visible) pairs.
    ///
    /// Used when a named layer state is restored from a `.ymodel` archive: the
    /// archive codec already validated that every override names a layer the
    /// state captured.
    pub fn from_map(overrides: BTreeMap<LayerId, bool>) -> Self {
        Self { overrides }
    }

    /// Set an explicit temporary visibility for `layer`.
    pub fn set(&mut self, layer: LayerId, visible: bool) {
        self.overrides.insert(layer, visible);
    }

    /// Drop the override for one layer, restoring the database flag.
    pub fn remove(&mut self, layer: LayerId) -> Option<bool> {
        self.overrides.remove(&layer)
    }

    /// Drop every override (the `RestoreLayers` behaviour).
    pub fn clear(&mut self) {
        self.overrides.clear();
    }

    /// Drop every override, reporting whether anything changed.
    pub fn clear_changed(&mut self) -> bool {
        let changed = !self.overrides.is_empty();
        self.overrides.clear();
        changed
    }

    pub fn get(&self, layer: LayerId) -> Option<bool> {
        self.overrides.get(&layer).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.overrides.is_empty()
    }

    pub fn len(&self) -> usize {
        self.overrides.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = (LayerId, bool)> + '_ {
        self.overrides.iter().map(|(id, v)| (*id, *v))
    }

    /// Effective visibility of a layer given the database's own flag.
    pub fn effective(&self, layer: LayerId, database_visible: bool) -> bool {
        self.get(layer).unwrap_or(database_visible)
    }

    /// Whether a layer should be drawn under this override set.
    ///
    /// The database flag of `layer` plus the temporary override. Callers that
    /// resolved `layer` through [`cad_db::LayerScope`] — a block member on layer
    /// `0` follows the containing INSERT's layer — pass the **effective** layer
    /// here, so the visibility answer and the `ByLayer` style resolution always
    /// come from one resolution.
    pub fn is_layer_visible(&self, database: &DrawingDatabase, layer: LayerId) -> bool {
        // The base flag is the shared effective-visibility predicate (also used
        // by every plot path), never a second copy of the layer rule.
        let base = cad_representation::layer_is_visible(database, layer);
        self.effective(layer, base)
    }

    /// Whether an entity should be drawn under this override set, judged by the
    /// layer it is **stored** on (`DbEntity::layer`).
    ///
    /// This is the rule for a model-space (top-level) entity, whose stored layer
    /// is its effective layer. An entity inside a block definition is judged on
    /// its effective layer instead — see
    /// [`crate::picking::ref_visibility`], the one walk that resolves the
    /// instance path's `LayerScope` chain and then calls
    /// [`Self::is_layer_visible`].
    pub fn is_entity_visible(&self, database: &DrawingDatabase, entity: &DbEntity) -> bool {
        self.is_layer_visible(database, entity.layer)
    }

    /// A stable, comparable fingerprint of the override state.
    ///
    /// A render bridge stores this so a pure visibility change triggers a scene
    /// rebuild while an unchanged snapshot does not (spec §4.8 incremental
    /// update; audit F03 "显隐需不重新生成全部几何").
    pub fn fingerprint(&self) -> u64 {
        // FNV-1a over the ordered (BTreeMap) layer ids and flags. Stable across
        // runs; collisions are not security-relevant, only used for change
        // detection.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for (id, visible) in self.iter() {
            for byte in id.0.to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
            hash ^= u64::from(visible);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }
}
/// Build the full layer-panel projection for a drawing.
///
/// The order is the database's own `layers()` iteration order (a `BTreeMap`,
/// so it is deterministic by `LayerId`). No synthetic rows are invented; an
/// empty database yields an empty list, which the UI shows as an empty state.
pub fn layer_rows(database: &DrawingDatabase, overrides: &LayerOverrideSet) -> Vec<LayerRow> {
    database
        .layers()
        .map(|layer| LayerRow {
            id: layer.id,
            name: layer.name.clone(),
            database_visible: layer.visible,
            override_visible: overrides.get(layer.id),
            effective_visible: overrides.effective(layer.id, layer.visible),
            attributes: database.layer_attributes(layer.id),
        })
        .collect()
}
/// Case-insensitive substring filter over layer names.
///
/// An empty needle returns every row. This backs the panel's search entry
/// (audit F03/U03 "搜索/恢复入口").
pub fn filter_layer_rows(rows: &[LayerRow], needle: &str) -> Vec<LayerRow> {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|row| row.name.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}
/// The model-space entities a scene build should include under `overrides`.
///
/// This is the exact, testable decision the render bridge uses; keeping it in
/// `cad-app` means the filtering rule is covered by `cargo test -p cad-app`
/// without the UI host's graphics/font toolchain (fontconfig/GTK). Order
/// follows [`DrawingDatabase::model_space`] (draw order).
///
/// Two independent reasons exclude an entity: its effective layer is hidden
/// under `overrides`, or the source file baked it `invisible`
/// ([`DrawingDatabase::entity_hidden`]). Picking/selection is a separate path and
/// deliberately keeps such entities selectable.
pub fn visible_model_entities<'a>(
    database: &'a DrawingDatabase,
    overrides: &LayerOverrideSet,
) -> Vec<&'a DbEntity> {
    database
        .model_space()
        .into_iter()
        .filter(|entity| {
            !database.entity_hidden(entity.id) && overrides.is_entity_visible(database, entity)
        })
        .collect()
}
/// Paged layer query through the shared [`QueryService`], bound to a revision.
///
/// This is the revision-aware path a host uses when it wants to discard stale
/// projections after a document switch (spec §4.9). It returns the database's
/// own visibility flag; overrides are layered on top by [`layer_rows`].
pub fn query_layers(
    query: &QueryService,
    database: &DrawingDatabase,
    request: QueryRequest,
) -> CadResult<QueryPage<cad_query::LayerRow>> {
    query.layers(database, request)
}
/// Revision a layer projection is bound to.
pub fn layer_revision(database: &DrawingDatabase) -> Revision {
    database.revision()
}
/// A layer's database row, for callers that need the raw stored flag.
pub fn database_layer(database: &DrawingDatabase, id: LayerId) -> Option<&Layer> {
    database.layer(id)
}
