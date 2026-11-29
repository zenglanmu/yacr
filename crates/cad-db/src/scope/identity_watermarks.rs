#![allow(unused_imports, unused_macros)]
use super::*;

impl crate::drawing::DrawingDatabase {
    /// The id high-water marks persisted today (ADR-0037 D5), in a fixed order.
    ///
    /// A commit that moved one of these has made `document.json` stale even when
    /// it changed no header field: the counters are stored there, and rebuilding
    /// them from `max(id) + 1` on load would hand a deleted id to a new object.
    pub(crate) fn identity_watermarks(&self) -> [u128; 9] {
        [
            self.next_entity_id,
            self.next_block_id,
            self.next_layer_id,
            self.next_layout_id,
            self.next_style_id,
            self.next_dim_style_id,
            self.next_mleader_style_id,
            self.next_linetype_id,
            self.next_scale_id,
        ]
    }

    /// The dirty scope of one combined drawing batch, read **before** it mutates.
    ///
    /// [`Self::apply_drawing_changes_combined`](crate::DrawingDatabase::apply_drawing_changes_combined)
    /// is the choke point for entity, block, layer, layout, style and linetype
    /// rows, so this is where all of them are mapped onto persisted entries:
    ///
    /// * an entity row dirties the shard of its **new** space and the shard of
    ///   the **old** row (a move straddles two, a delete has only the old side);
    /// * a block **definition** row dirties [`TableKind::Blocks`], while its
    ///   member entities live in [`ModelKey::Block`];
    /// * a non-empty table batch dirties its [`TableKind`], and a page-setup row
    ///   that appears, changes or disappears dirties [`TableKind::PlotSettings`]
    ///   even when its layout row only moved;
    /// * a row that did not exist yet moves that table's id high-water mark, so
    ///   `document.json` must be rewritten (`header`);
    /// * a linetype rename cascades the stored name into every layer row's
    ///   attributes in the same mutation, so those layer rows are dirty too.
    ///
    /// Deliberately not filled here: display states and the entity ids a linetype
    /// cascade retargeted. Their rows exist only **after** the batch lands, so
    /// the apply path adds them once the mutation is done.
    pub(crate) fn combined_change_scope(
        &self,
        block_changes: &[(BlockId, Option<crate::drawing::BlockRow>)],
        changes: &[(EntityId, Option<crate::entity::DbEntity>)],
        layer_changes: &[(LayerId, Option<crate::drawing::LayerRow>)],
        layout_changes: &[(LayoutId, Option<crate::drawing::LayoutRow>)],
        style_changes: crate::drawing::StyleTableChanges<'_>,
        linetype_changes: &[(LinetypeId, Option<crate::tables::LineType>)],
    ) -> ChangeScope {
        let mut scope = ChangeScope::default();
        // ADR-0055: a definition edit changes the block's attribute set, so the
        // `Blocks` table row (which owns the member list the definition lives in)
        // is dirty alongside the member entity's own shard. An `INSERT` value
        // edit is an ordinary entity update and needs nothing extra.
        let is_attribute_definition = |entity: &crate::entity::DbEntity| {
            matches!(entity.geometry, SemanticGeometry::AttributeDefinition(_))
        };
        for (id, change) in changes {
            match change {
                Some(entity) => {
                    scope.element(&entity.space, id.0);
                    match self.entities.get(id) {
                        Some(previous) => scope.prev_element(&previous.space, id.0),
                        // A row entered the document: its id must be reflected by
                        // the persisted high-water mark, which the allocator (or
                        // the explicitly supplied id) already advanced.
                        None => scope.header(),
                    }
                    if is_attribute_definition(entity) {
                        scope.table(TableKind::Blocks);
                    }
                }
                None => {
                    if let Some(previous) = self.entities.get(id) {
                        scope.prev_element(&previous.space, id.0);
                        if is_attribute_definition(previous) {
                            scope.table(TableKind::Blocks);
                        }
                    }
                }
            }
        }
        if !block_changes.is_empty() {
            scope.table(TableKind::Blocks);
            if block_changes
                .iter()
                .any(|(id, change)| change.is_some() && !self.blocks.contains_key(id))
            {
                // A new block row moves the block high-water mark.
                scope.header();
            }
        }
        if !layer_changes.is_empty() {
            scope.table(TableKind::Layers);
            if layer_changes
                .iter()
                .any(|(id, change)| change.is_some() && !self.layers.contains_key(id))
            {
                scope.header();
            }
        }
        if !layout_changes.is_empty() {
            scope.table(TableKind::Layouts);
            for (id, change) in layout_changes {
                let had_plot = self.plot_settings.contains_key(id);
                let writes_plot = change.as_ref().is_some_and(|row| row.plot.is_some());
                if had_plot || writes_plot {
                    scope.table(TableKind::PlotSettings);
                }
                if change.is_some() && !self.layouts.contains_key(id) {
                    scope.header();
                }
            }
        }
        if !style_changes.is_empty() {
            // One helper for the combined path and the public style entry, so the
            // two cannot disagree about which tables a staged row dirties.
            scope.merge(&self.style_batch_scope(style_changes));
        }
        if !linetype_changes.is_empty() {
            scope.table(TableKind::Linetypes);
            if linetype_changes
                .iter()
                .any(|(id, change)| change.is_some() && !self.linetypes.contains_key(id))
            {
                // A new linetype row moves the linetype high-water mark.
                scope.header();
            }
            let renamed: Vec<&str> = linetype_changes
                .iter()
                .filter_map(|(id, change)| {
                    let previous = self.linetypes.get(id)?.name.trim();
                    let after = change.as_ref()?.name.trim();
                    (previous != after).then_some(previous)
                })
                .collect();
            if !renamed.is_empty()
                && self.layer_attributes.values().any(|attributes| {
                    renamed
                        .iter()
                        .any(|old| attributes.linetype.eq_ignore_ascii_case(old))
                })
            {
                scope.table(TableKind::Layers);
            }
        }
        scope
    }
}
