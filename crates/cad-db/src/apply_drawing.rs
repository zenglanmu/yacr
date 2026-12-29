impl crate::DrawingDatabase {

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
