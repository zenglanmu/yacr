#![allow(unused_imports, unused_macros)]
use super::*;

/// A reversible change to one drawing entity (spec F-EDIT).
///
/// It keeps the full [`DbEntity`] before and after so an undo or redo restores
/// the geometry *and* the identity/layer/space/draw_order exactly, without
/// re-executing the original command. `None` on either side means "did not
/// exist" (a creation or a deletion). A record may apply several of these in one
/// commit (for example a MOVE over a multi-selection).
///
/// A delete also prunes per-entity display state (render attributes and
/// dynamic-visibility membership) that the [`DbEntity`] does not carry, so the
/// patch keeps an optional [`EntityDisplayState`] for each side; the undo/redo
/// applier restores it when that side is re-inserted.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingPatch {
    pub id: EntityId,
    /// `None` means the entity did not exist before (a creation).
    pub before: Option<DbEntity>,
    /// `None` means the entity does not exist after (a deletion).
    pub after: Option<DbEntity>,
    /// Display state to restore when the `before` side is (re-)inserted.
    pub before_state: Option<EntityDisplayState>,
    /// Display state to restore when the `after` side is (re-)inserted.
    pub after_state: Option<EntityDisplayState>,
}
/// Build a drawing patch from the difference between two entity states.
///
/// Display state is not captured; use [`drawing_patch_deleted`] for a deletion
/// that removed render attributes / dynamic-visibility membership.
pub fn drawing_patch(
    id: EntityId,
    before: Option<DbEntity>,
    after: Option<DbEntity>,
) -> DrawingPatch {
    DrawingPatch {
        id,
        before,
        after,
        before_state: None,
        after_state: None,
    }
}
/// A deletion patch that also captures the pre-delete display state, so an undo
/// restores the entity's render attributes and dynamic-visibility membership.
pub fn drawing_patch_deleted(
    id: EntityId,
    before: DbEntity,
    before_state: EntityDisplayState,
) -> DrawingPatch {
    DrawingPatch {
        id,
        before: Some(before),
        after: None,
        before_state: Some(before_state),
        after_state: None,
    }
}
/// Build a reversible layer-table patch from the before/after rows.
///
/// `None` on either side means the row did not exist (a create) / no longer
/// exists (a delete). Handlers that will record layer writes use this instead of
/// spelling the struct out, so the row shape stays in `cad-db`.
pub fn layer_patch(
    id: LayerId,
    before: Option<cad_db::LayerRow>,
    after: Option<cad_db::LayerRow>,
) -> cad_db::LayerPatch {
    cad_db::LayerPatch { id, before, after }
}
/// Build a reversible layout-table patch from the before/after rows.
///
/// `None` on either side means the row did not exist (a create) / no longer
/// exists (a delete). The row carries its plot settings, so the delete cascade
/// (delete the layout ⇒ delete its plot row) round-trips exactly.
pub fn layout_patch(
    id: LayoutId,
    before: Option<cad_db::LayoutRow>,
    after: Option<cad_db::LayoutRow>,
) -> cad_db::LayoutPatch {
    cad_db::LayoutPatch { id, before, after }
}
/// Build a reversible text-style-table patch from the before/after rows.
///
/// `None` on either side means the row did not exist (a create) / no longer
/// exists (a delete).
pub fn style_patch(
    id: StyleId,
    before: Option<cad_db::Style>,
    after: Option<cad_db::Style>,
) -> cad_db::StylePatch {
    style_patch_with_attributes(id, before, after, cad_db::StyleAttributesPatch::default())
}
/// Build a reversible text-style patch that also carries the row's **extra
/// fields** (font tokens, fixed height, width factor, oblique angle, flags).
///
/// The row proper and its attributes are two maps in the database but one row on
/// disk, so a write that changes only the attributes stages equal
/// `before`/`after` rows and the real difference in `attributes`.
pub fn style_patch_with_attributes(
    id: StyleId,
    before: Option<cad_db::Style>,
    after: Option<cad_db::Style>,
    attributes: cad_db::StyleAttributesPatch,
) -> cad_db::StylePatch {
    cad_db::StylePatch {
        id,
        before,
        after,
        attributes,
    }
}
/// Build a reversible dimension-style-table patch from the before/after rows.
pub fn dim_style_patch(
    id: DimStyleId,
    before: Option<cad_db::DimStyle>,
    after: Option<cad_db::DimStyle>,
) -> cad_db::DimStylePatch {
    cad_db::DimStylePatch { id, before, after }
}
/// Build a reversible multileader-style-table patch from the before/after rows.
pub fn mleader_style_patch(
    id: MLeaderStyleId,
    before: Option<cad_db::MLeaderStyle>,
    after: Option<cad_db::MLeaderStyle>,
) -> cad_db::MLeaderStylePatch {
    cad_db::MLeaderStylePatch { id, before, after }
}
/// Build a reversible linetype-table patch from the before/after rows.
///
/// The linetype table has a rename but no create/delete API in this build, so
/// both sides are normally `Some`; the shape still mirrors the other table
/// patches so a future create/delete cannot need a second type.
pub fn linetype_patch(
    id: LinetypeId,
    before: Option<cad_db::LineType>,
    after: Option<cad_db::LineType>,
) -> cad_db::LinetypePatch {
    cad_db::LinetypePatch { id, before, after }
}
/// A reversible batch of drawing-entity changes.
///
/// The patches carry the full before/after [`DbEntity`]; `transaction` is the
/// id to reuse when the record is undone/redone so the resulting [`ChangeSet`]
/// is traceable to the same logical edit. An empty record (no entity, block,
/// layer or layout patch) is a caller bug and [`History`] rejects it, so a
/// command can never record a silent no-op.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingUndoRecord {
    pub transaction: TransactionId,
    pub label: String,
    pub patches: Vec<DrawingPatch>,
    /// Reversible block-table rows (definition + metadata) committed together
    /// with `patches` as one revision. A future `BLOCK` command records the new
    /// definition here and the member moves/reference insert as entity patches,
    /// so undo/redo restores the whole edit atomically.
    pub block_patches: Vec<cad_db::BlockPatch>,
    /// Reversible layer-table rows (layer + attributes) committed together with
    /// `patches`/`block_patches` as one revision. A layer-only record (create,
    /// rename, delete, attribute write) carries these and no entity patch; a
    /// record that deletes a layer and its entities carries both, and the
    /// database applies the layer deletes last.
    pub layer_patches: Vec<cad_db::LayerPatch>,
    /// Reversible layout-table rows (layout + plot settings) committed together
    /// with the other batches as one revision. A layout-only record (create,
    /// rename, delete, viewport/plot write) carries these and no entity patch; a
    /// record that moves the last entity out of a layout and deletes it carries
    /// both, and the database applies layout upserts first and layout deletes
    /// last.
    pub layout_patches: Vec<cad_db::LayoutPatch>,
    /// Reversible text-style-table rows committed together with the other
    /// batches as one revision. A style-only record (create, rename, delete,
    /// modify) carries these and no entity patch.
    pub style_patches: Vec<cad_db::StylePatch>,
    /// Reversible dimension-style-table rows (same atomic rule). A text-style
    /// rename that retargets `DIMTXSTY` carries the dim-style rows here too, so
    /// the cascade is one revision.
    pub dim_style_patches: Vec<cad_db::DimStylePatch>,
    /// Reversible multileader-style-table rows (same atomic rule).
    pub mleader_style_patches: Vec<cad_db::MLeaderStylePatch>,
    /// Records with an equal merge key may be coalesced (e.g. a drag). The
    /// drawing commands in `cad-app` deliberately pass `None` so each user
    /// action is exactly one undo step.
    pub merge_key: Option<String>,
}
impl DrawingUndoRecord {
    /// An entity-patch-only record: the common shape, with every table batch
    /// empty. Callers that write a table use the struct literal so a new batch
    /// cannot be forgotten silently.
    pub fn entity_only(
        transaction: TransactionId,
        label: impl Into<String>,
        patches: Vec<DrawingPatch>,
    ) -> Self {
        DrawingUndoRecord {
            transaction,
            label: label.into(),
            patches,
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            layout_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            merge_key: None,
        }
    }

    /// Whether every batch of this record is empty.
    pub(crate) fn is_empty(&self) -> bool {
        self.patches.is_empty()
            && self.block_patches.is_empty()
            && self.layer_patches.is_empty()
            && self.layout_patches.is_empty()
            && self.style_patches.is_empty()
            && self.dim_style_patches.is_empty()
            && self.mleader_style_patches.is_empty()
    }

    /// Validate the batch shape and the duplicate/coalescing rules.
    ///
    /// Does **not** require a non-empty batch: a linetype-only step carries its
    /// row beside the record (see [`DrawingHistoryStep`]).
    pub(crate) fn validate_batches(&self) -> CadResult<()> {
        // Block, layer and layout rows are not orthogonal per-key edits like a
        // drag: coalescing them into the previous record could silently drop a
        // definition or its members/attributes. Refuse the combination instead
        // of guessing.
        if self.merge_key.is_some()
            && (!self.block_patches.is_empty()
                || !self.layer_patches.is_empty()
                || !self.layout_patches.is_empty()
                || !self.style_patches.is_empty()
                || !self.dim_style_patches.is_empty()
                || !self.mleader_style_patches.is_empty())
        {
            return Err(CadError::InvalidInput(
                "a drawing undo record with block, layer or layout patches cannot be merged".into(),
            ));
        }
        let mut block_ids = HashSet::new();
        for patch in &self.block_patches {
            if !block_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate block ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a block patch needs a before or after state".into(),
                ));
            }
        }
        let mut layer_ids = HashSet::new();
        for patch in &self.layer_patches {
            if !layer_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate layer ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a layer patch needs a before or after state".into(),
                ));
            }
        }
        let mut layout_ids = HashSet::new();
        for patch in &self.layout_patches {
            if !layout_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate layout ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a layout patch needs a before or after state".into(),
                ));
            }
        }
        let mut style_ids = HashSet::new();
        for patch in &self.style_patches {
            if !style_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate style ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a style patch needs a before or after state".into(),
                ));
            }
        }
        let mut dim_style_ids = HashSet::new();
        for patch in &self.dim_style_patches {
            if !dim_style_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate dim style ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a dim style patch needs a before or after state".into(),
                ));
            }
        }
        let mut mleader_style_ids = HashSet::new();
        for patch in &self.mleader_style_patches {
            if !mleader_style_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate multileader style ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a multileader style patch needs a before or after state".into(),
                ));
            }
        }
        let mut ids = HashSet::new();
        for patch in &self.patches {
            if !ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate entity ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a drawing patch needs a before or after state".into(),
                ));
            }
            for entity in patch.before.iter().chain(patch.after.iter()) {
                if entity.id != patch.id || entity.object.id.0 != patch.id.0 {
                    return Err(CadError::InvalidInput(
                        "drawing patch key does not match snapshot identity".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn approx_bytes(&self) -> usize {
        record_bytes::approx_bytes(self)
    }
}
/// One retained history step: the drawing record plus the batches committed
/// with it.
///
/// Table batches that are not [`DrawingUndoRecord`] fields live here: linetype
/// (one writer, rename-only), BIM element patches (a replace-only `bim` block),
/// parameters/bindings, groups, named views and the material document. They are
/// side lanes because every command's record literal would otherwise have to
/// name them, while only one command writes each.
///
/// The step is the unit undo and redo move: the record's rows go through the
/// database's combined write path, BIM through `apply_bim_updates`, parameters
/// through `apply_parametric_update`, and each table lane through its own apply
/// method — each as one revision. A step carries at most one kind of write (see
/// `validate`); a parametric step must also carry an empty `record.patches`,
/// because its geometry is derived/carried on the binding patch and a mixed
/// step would be silently dropped by the replay branch.
///
/// # Replay contract
///
/// A parametric step is replayed by `apply_parametric_update` with the
/// direction's before/after sides (redo stored, undo swapped); the binding
/// patch's `before_geometry`/`after_geometry` travel with it. The record's
/// entity patches are not replayed on that branch, which is why `validate`
/// requires them empty.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingHistoryStep {
    pub record: DrawingUndoRecord,
    pub linetype_patches: Vec<cad_db::LinetypePatch>,
    /// Reversible BIM element rows committed with the record. Replace-only (both
    /// sides always present), so a step carrying these never creates or deletes
    /// a `bim` block — see [`cad_db::BimPatch`].
    pub bim_patches: Vec<cad_db::BimPatch>,
    /// Reversible parameter rows (ADR-0043 D8). Unlike [`Self::bim_patches`],
    /// these do **not** ride with any `DrawingUndoRecord` batch: the derived
    /// geometry travels on [`cad_db::ParamBindingPatch::before_geometry`]/
    /// `after_geometry`, so a parametric step carries no record entity/table
    /// rows. Both halves still go through a single
    /// [`cad_db::DrawingDatabase::apply_parametric_update`] call (one revision).
    pub param_patches: Vec<cad_db::ParamPatch>,
    /// Reversible element slot-binding rows committed with the parameter rows.
    pub param_binding_patches: Vec<cad_db::ParamBindingPatch>,
    /// Reversible persisted-group rows (create/delete/rename/member edits).
    pub group_patches: Vec<cad_db::GroupPatch>,
    /// Reversible named-view rows (`tables/views.json`).
    pub view_patches: Vec<cad_db::ViewPatch>,
    /// Reversible document-material writes (`tables/materials.json`): the whole
    /// material document before and after.
    pub material_patches: Vec<cad_db::MaterialPatch>,
    /// Reversible scene rows (`tables/scenes.json`).
    pub scene_patches: Vec<cad_db::ScenePatch>,
    /// Reversible document display settings (`tables/display.json`, minor 22):
    /// the whole Shadows/Fog record before and after a `SHADOWS`/`FOG` write.
    pub display_patches: Vec<cad_db::DisplayPatch>,
    /// Reversible construction-guide writes (`tables/guides.json`, minor 26):
    /// the whole guide table before and after one measurement-guide/`GUIDE` write.
    pub guide_patches: Vec<cad_db::GuidePatch>,
    /// Reversible section-plane writes (`tables/sections.json`, minor 32): the
    /// whole optional plane before and after one `SECTIONPLANE` write.
    pub section_patches: Vec<cad_db::SectionPatch>,
    /// Reversible document georeference writes (`tables/georeference.json`,
    /// `.ymodel` minor 117): the whole optional georeference record before and
    /// after one `GEOGRAPHICLOCATION SET`/`RESET` write. Exclusive like the
    /// section lane: the replay applies one whole-slot patch through
    /// [`cad_db::DrawingDatabase::apply_georeference_patches`] in one revision
    /// and carries no layer/entity rows.
    pub georeference_patches: Vec<cad_db::GeoReferencePatch>,
    /// Reversible external-reference table rows (`tables/external-references`
    /// side table): one row per referenced xref name. Unlike the exclusive
    /// lanes above, these may ride **with** the record's entity/block/layer
    /// batches: `-XREF DETACH` deletes the xref row together with its INSERT
    /// instances, its block definitions and its xref-dependent layers in one
    /// revision, and undo restores them all in one step.
    pub xref_patches: Vec<cad_db::XrefPatch>,
    /// Reversible whole-table BIM definition writes (`tables/bim-definitions.json`,
    /// `LOADFAMILY`/`LOADFAMILYTYPE`). Exclusive like the material/display
    /// lanes: replay applies the whole table before/after through
    /// [`cad_db::DrawingDatabase::apply_bim_definitions`] in one revision.
    pub bim_definition_patches: Vec<cad_db::BimDefinitionsPatch>,
}
