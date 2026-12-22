#![allow(unused_imports, unused_macros)]
use super::*;

/// The canonical name of the DIMSTYLE/MLEADERSTYLE row creation resolves. It is
/// the one row this build refuses to delete.
pub const DEFAULT_DIM_STYLE_NAME: &str = "Standard";
/// The extra text-style fields of one patch side.
///
/// The row proper ([`Style`]) and its attributes ([`StyleAttributes`]) are two
/// maps in the database but one row on disk, so an undo record keeps both: a
/// `STYLE SET <name> HEIGHT 5` patch carries `before`/`after` rows that are equal
/// and the real difference here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StyleAttributesPatch {
    /// The attribute state before the write (`None` = the defaults / no entry).
    pub before: Option<StyleAttributes>,
    /// The attribute state after the write (`None` = the defaults / no entry).
    pub after: Option<StyleAttributes>,
}
/// A before/after record of one text-style row.
#[derive(Debug, Clone, PartialEq)]
pub struct StylePatch {
    pub id: StyleId,
    pub before: Option<Style>,
    pub after: Option<Style>,
    /// The extra-field state of the same row, on both sides.
    pub attributes: StyleAttributesPatch,
}
/// A before/after record of one dimension-style row.
#[derive(Debug, Clone, PartialEq)]
pub struct DimStylePatch {
    pub id: DimStyleId,
    pub before: Option<DimStyle>,
    pub after: Option<DimStyle>,
}
/// A before/after record of one multileader-style row.
#[derive(Debug, Clone, PartialEq)]
pub struct MLeaderStylePatch {
    pub id: MLeaderStyleId,
    pub before: Option<MLeaderStyle>,
    pub after: Option<MLeaderStyle>,
}
/// The three style-table batches of one atomic write.
///
/// Grouping them keeps the combined write path readable and makes it impossible
/// to pass a cascade half-way (a text-style rename that retargets the dim-style
/// references must carry both batches in one call).
#[derive(Debug, Clone, Copy, Default)]
pub struct StyleTableChanges<'a> {
    pub styles: &'a [(StyleId, Option<Style>)],
    /// The extra text-style fields of the same rows: `Some` stages an attribute
    /// set, `None` clears it back to [`StyleAttributes::default`]. A row may be
    /// staged in `styles` and here in the same batch (one revision).
    pub style_attributes: &'a [(StyleId, Option<StyleAttributes>)],
    pub dim_styles: &'a [(DimStyleId, Option<DimStyle>)],
    pub mleader_styles: &'a [(MLeaderStyleId, Option<MLeaderStyle>)],
}
impl StyleTableChanges<'_> {
    /// Whether every batch is empty.
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
            && self.style_attributes.is_empty()
            && self.dim_styles.is_empty()
            && self.mleader_styles.is_empty()
    }
}
impl DrawingDatabase {
    /// The next id a created text style will receive.
    pub fn next_style_id(&self) -> StyleId {
        StyleId(self.next_style_id)
    }

    /// The next id a created dimension style will receive.
    pub fn next_dim_style_id(&self) -> DimStyleId {
        DimStyleId(self.next_dim_style_id)
    }

    /// The next id a created multileader style will receive.
    pub fn next_mleader_style_id(&self) -> MLeaderStyleId {
        MLeaderStyleId(self.next_mleader_style_id)
    }

    /// The full combined write path plus the three style-table batches.
    ///
    /// See [`Self::apply_drawing_changes_combined`] for the entity/block/layer/
    /// layout contract and the module docs for the style batches. This wrapper
    /// exists so a `cad-history` record that mixes entity and style rows (for
    /// example a future style write that also retargets an entity) is one
    /// revision.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_drawing_changes_with_blocks_display_layers_and_layouts_and_styles(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        block_changes: &[(BlockId, Option<super::super::BlockRow>)],
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        display_changes: &[(EntityId, Option<super::super::EntityDisplayState>)],
        layer_changes: &[(LayerId, Option<super::super::LayerRow>)],
        layout_changes: &[(LayoutId, Option<super::super::LayoutRow>)],
        style_changes: StyleTableChanges<'_>,
    ) -> CadResult<ChangeSet> {
        let display: Vec<(EntityId, super::super::EntityDisplayState)> = display_changes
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
            layout_changes,
            style_changes,
            &[],
            &[],
            &[],
            super::super::EntityGeometryCheck::NewWrite,
        )
    }

    /// Apply one DIMSTYLE row write: `Some(row)` creates or updates it, `None`
    /// deletes it.
    ///
    /// This is the single-row spelling of
    /// [`Self::apply_style_table_changes`], and it delegates to that batch so
    /// the two cannot disagree about any rule: names are trimmed and unique
    /// case-insensitively, `Standard` is undeletable, a row a stored dimension's
    /// snapshot still names is refused for delete/rename, and re-staging the
    /// stored row (a re-spelling) is an authoritative no-op. One real write is
    /// one revision; a refusal mutates nothing.
    pub fn apply_dim_style_change(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        id: DimStyleId,
        row: Option<&DimStyle>,
    ) -> CadResult<ChangeSet> {
        let change = (id, row.cloned());
        self.apply_style_table_changes(
            reason,
            transaction,
            StyleTableChanges {
                dim_styles: std::slice::from_ref(&change),
                ..Default::default()
            },
        )
    }

    /// Validate and apply one batch per style table in a single revision.
    ///
    /// See the module docs for the contract. An empty batch (all three tables)
    /// returns an unchanged [`ChangeSet`] without raising the revision.
    pub fn apply_style_table_changes(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        changes: StyleTableChanges<'_>,
    ) -> CadResult<ChangeSet> {
        let before = self.revision;
        if changes.is_empty() {
            return Ok(ChangeSet {
                database: self.id,
                before,
                after: before,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: ChangeScope::default(),
            });
        }

        // Phase 1: validate every batch before the first mutation.
        validate_style_batch(
            self,
            changes.styles,
            changes.dim_styles,
            changes.mleader_styles,
            None,
        )?;
        validate_style_attribute_batch(self, changes.styles, changes.style_attributes)?;
        validate_dim_style_batch(self, changes.dim_styles, None)?;
        validate_mleader_style_batch(self, changes.mleader_styles)?;

        // Phase 2: a patch that stages the stored row unchanged is an
        // authoritative no-op — a re-spelling of the same name (`Text`/
        // ` text `) or a value the row already carries writes nothing and does
        // not bump the revision. Only real writes remain.
        let dim_styles = effective_dim_style_changes(self, changes.dim_styles);
        let styles = effective_style_changes(self, changes.styles);
        let style_attributes = effective_style_attribute_changes(self, changes.style_attributes);
        let mleader_styles = effective_mleader_style_changes(self, changes.mleader_styles);
        if styles.is_empty()
            && style_attributes.is_empty()
            && dim_styles.is_empty()
            && mleader_styles.is_empty()
        {
            return Ok(ChangeSet {
                database: self.id,
                before,
                after: before,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: ChangeScope::default(),
            });
        }
        let changes = StyleTableChanges {
            styles: &styles,
            style_attributes: &style_attributes,
            dim_styles: &dim_styles,
            mleader_styles: &mleader_styles,
        };
        // Read before the mutation: the header part is decided afterwards, once
        // the installs have moved the allocators.
        let watermarks_before = self.identity_watermarks();
        let mut scope = self.style_batch_scope(changes);

        // Phase 3: upserts first, deletes last, so a row freed by the batch is
        // not observed half-applied.
        for (id, change) in changes.styles {
            if let Some(row) = change {
                self.install_style_row(*id, row);
            }
        }
        for (id, change) in changes.dim_styles {
            if let Some(row) = change {
                self.install_dim_style_row(*id, row);
            }
        }
        for (id, change) in changes.style_attributes {
            if let Some(attributes) = change {
                self.install_style_attributes_row(*id, attributes);
            }
        }
        for (id, change) in changes.mleader_styles {
            if let Some(row) = change {
                self.install_mleader_style_row(*id, row);
            }
        }
        for (id, change) in changes.styles {
            if change.is_none() {
                self.remove_style_row(*id);
            }
        }
        for (id, change) in changes.style_attributes {
            if change.is_none() {
                self.remove_style_attributes_row(*id);
            }
        }
        for (id, change) in changes.dim_styles {
            if change.is_none() {
                self.remove_dim_style_row(*id);
            }
        }
        for (id, change) in changes.mleader_styles {
            if change.is_none() {
                self.remove_mleader_style_row(*id);
            }
        }

        if watermarks_before != self.identity_watermarks() {
            scope.header();
        }
        let after = Revision(before.0 + 1);
        self.revision = after;
        // A style edit is not a geometry change, but text dimensions/metrics can
        // depend on the table (font keys, resolved DIMSTYLE values), so the
        // revision-keyed bounds memo is cleared explicitly.
        self.invalidate_bounds_cache();
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }

    /// The dirty scope of the three style batches, read before the mutation.
    ///
    /// Reused by [`Self::apply_drawing_changes_combined`] so the combined path
    /// and [`Self::apply_style_table_changes`] cannot disagree about which tables
    /// a staged row dirties. A batch that is non-empty after the no-op filter
    /// rewrites rows; a row that does not exist yet also moves the table's id
    /// high-water mark, which lives in `document.json`.
    pub(crate) fn style_batch_scope(&self, changes: StyleTableChanges<'_>) -> ChangeScope {
        let mut scope = ChangeScope::default();
        if !changes.styles.is_empty() || !changes.style_attributes.is_empty() {
            scope.table(TableKind::Styles);
            if changes
                .styles
                .iter()
                .any(|(id, change)| change.is_some() && !self.styles.contains_key(id))
            {
                scope.header();
            }
        }
        if !changes.dim_styles.is_empty() {
            scope.table(TableKind::DimStyles);
            if changes
                .dim_styles
                .iter()
                .any(|(id, change)| change.is_some() && !self.dim_styles.contains_key(id))
            {
                scope.header();
            }
        }
        if !changes.mleader_styles.is_empty() {
            scope.table(TableKind::MLeaderStyles);
            if changes
                .mleader_styles
                .iter()
                .any(|(id, change)| change.is_some() && !self.mleader_styles.contains_key(id))
            {
                scope.header();
            }
        }
        scope
    }

    /// Validate the three style batches of a combined write.
    ///
    /// Reused by [`Self::apply_drawing_changes_combined`] so the combined path
    /// and [`Self::apply_style_table_changes`] cannot disagree about names or
    /// delete safety.
    pub(crate) fn validate_style_batches_for_combined(
        &self,
        changes: StyleTableChanges<'_>,
        entity_changes: &[(cad_domain::EntityId, Option<crate::entity::DbEntity>)],
    ) -> CadResult<()> {
        validate_style_batch(
            self,
            changes.styles,
            changes.dim_styles,
            changes.mleader_styles,
            Some(entity_changes),
        )?;
        validate_style_attribute_batch(self, changes.styles, changes.style_attributes)?;
        validate_dim_style_batch(self, changes.dim_styles, Some(entity_changes))?;
        validate_mleader_style_batch(self, changes.mleader_styles)
    }

    /// Apply the three batches' upserts (creates/updates) in table order.
    pub(crate) fn install_style_batches(&mut self, changes: StyleTableChanges<'_>) {
        for (id, change) in changes.styles {
            if let Some(row) = change {
                self.install_style_row(*id, row);
            }
        }
        for (id, change) in changes.style_attributes {
            if let Some(attributes) = change {
                self.install_style_attributes_row(*id, attributes);
            }
        }
        for (id, change) in changes.dim_styles {
            if let Some(row) = change {
                self.install_dim_style_row(*id, row);
            }
        }
        for (id, change) in changes.mleader_styles {
            if let Some(row) = change {
                self.install_mleader_style_row(*id, row);
            }
        }
    }

    /// Apply the three batches' deletes (`None` entries) in table order.
    pub(crate) fn remove_style_batches(&mut self, changes: StyleTableChanges<'_>) {
        for (id, change) in changes.styles {
            if change.is_none() {
                self.remove_style_row(*id);
            }
        }
        for (id, change) in changes.style_attributes {
            if change.is_none() {
                self.remove_style_attributes_row(*id);
            }
        }
        for (id, change) in changes.dim_styles {
            if change.is_none() {
                self.remove_dim_style_row(*id);
            }
        }
        for (id, change) in changes.mleader_styles {
            if change.is_none() {
                self.remove_mleader_style_row(*id);
            }
        }
    }

    /// Store one validated text-style row and keep its allocator ahead.
    pub(super) fn install_style_row(&mut self, id: StyleId, row: &Style) {
        let name = row.name.trim().to_string();
        self.styles.insert(
            id,
            Style {
                id,
                name,
                resource_keys: row.resource_keys.clone(),
            },
        );
        self.next_style_id = self.next_style_id.max(id.0.saturating_add(1));
    }

    fn remove_style_row(&mut self, id: StyleId) {
        self.styles.remove(&id);
        // The attributes belong to the row: dropping the row drops them, so a
        // deleted-then-recreated style cannot inherit the old fields.
        self.style_attributes.remove(&id);
        self.next_style_id = self.next_style_id.max(id.0.saturating_add(1));
    }

    /// Store one validated attribute set beside its style row.
    ///
    /// A default set is dropped rather than stored, so "no entry" and "the
    /// defaults" stay one state and an archive does not record a row that says
    /// nothing.
    pub(super) fn install_style_attributes_row(&mut self, id: StyleId, row: &StyleAttributes) {
        if row.is_default() {
            self.style_attributes.remove(&id);
        } else {
            self.style_attributes.insert(id, row.clone());
        }
    }

    fn remove_style_attributes_row(&mut self, id: StyleId) {
        self.style_attributes.remove(&id);
    }

    /// Store one validated dimension-style row and keep both the exact-case
    /// name index and the allocator consistent.
    pub(super) fn install_dim_style_row(&mut self, id: DimStyleId, row: &DimStyle) {
        let mut row = row.clone();
        row.id = id;
        row.name = row.name.trim().to_string();
        if let Some(previous) = self.dim_styles.insert(id, row.clone()) {
            if previous.name != row.name {
                self.dim_style_ids_by_name.remove(&previous.name);
            }
        }
        self.dim_style_ids_by_name.insert(row.name, id);
        self.next_dim_style_id = self.next_dim_style_id.max(id.0.saturating_add(1));
    }

    fn remove_dim_style_row(&mut self, id: DimStyleId) {
        if let Some(removed) = self.dim_styles.remove(&id) {
            self.dim_style_ids_by_name.remove(&removed.name);
        }
        self.next_dim_style_id = self.next_dim_style_id.max(id.0.saturating_add(1));
    }

    /// Store one validated multileader-style row (same rules as the dim style).
    pub(super) fn install_mleader_style_row(&mut self, id: MLeaderStyleId, row: &MLeaderStyle) {
        let mut row = row.clone();
        row.id = id;
        row.name = row.name.trim().to_string();
        if let Some(previous) = self.mleader_styles.insert(id, row.clone()) {
            if previous.name != row.name {
                self.mleader_style_ids_by_name.remove(&previous.name);
            }
        }
        self.mleader_style_ids_by_name.insert(row.name, id);
        self.next_mleader_style_id = self.next_mleader_style_id.max(id.0.saturating_add(1));
    }

    fn remove_mleader_style_row(&mut self, id: MLeaderStyleId) {
        if let Some(removed) = self.mleader_styles.remove(&id) {
            self.mleader_style_ids_by_name.remove(&removed.name);
        }
        self.next_mleader_style_id = self.next_mleader_style_id.max(id.0.saturating_add(1));
    }
}
