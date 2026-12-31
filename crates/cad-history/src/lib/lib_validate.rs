#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingHistoryStep {
    /// Validate the step as a whole: at least one entity/table row, linetype row,
    /// BIM patch or parameter patch; the record's own batch rules; and no
    /// duplicate ids.
    ///
    /// A step carrying BIM patches must be **that alone**: the record's batches
    /// and the linetype batch are applied by a different database path than
    /// [`cad_db::DrawingDatabase::apply_bim_updates`], so mixing them would make
    /// one undo span two revisions.
    ///
    /// A step carrying parameter patches is the deliberate opposite of a BIM
    /// step. ADR-0043 D8's "one command" intent lives on the binding patches
    /// (`before_geometry`/`after_geometry`), so a parametric step must have an
    /// **empty** `record.patches` and every other record batch empty. A mixed
    /// step would be silently dropped by the parametric replay branch, so it is
    /// refused. A linetype row or BIM patch is refused for the same
    /// one-revision reason, and a merge key cannot coalesce a row.
    pub(crate) fn validate(&self) -> CadResult<()> {
        let parametric = !self.param_patches.is_empty() || !self.param_binding_patches.is_empty();
        let view_step = !self.view_patches.is_empty();
        let material_step = !self.material_patches.is_empty();
        let scene_step = !self.scene_patches.is_empty();
        let display_step = !self.display_patches.is_empty();
        let guide_step = !self.guide_patches.is_empty();
        let section_step = !self.section_patches.is_empty();
        let georeference_step = !self.georeference_patches.is_empty();
        let xref_step = !self.xref_patches.is_empty();
        let bim_definition_step = !self.bim_definition_patches.is_empty();
        if self.record.is_empty()
            && self.linetype_patches.is_empty()
            && self.bim_patches.is_empty()
            && self.group_patches.is_empty()
            && !parametric
            && !view_step
            && !material_step
            && !scene_step
            && !display_step
            && !guide_step
            && !section_step
            && !georeference_step
            && !xref_step
            && !bim_definition_step
        {
            return Err(CadError::InvalidInput(
                "a drawing undo step needs at least one entity, block, layer, layout, style, \
                 linetype, BIM, BIM definition, parameter or named-view row"
                    .into(),
            ));
        }
        self.record.validate_batches()?;
        if bim_definition_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.param_patches.is_empty()
                || !self.param_binding_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || !self.display_patches.is_empty()
                || !self.guide_patches.is_empty()
                || !self.section_patches.is_empty()
                || !self.georeference_patches.is_empty()
                || !self.xref_patches.is_empty())
        {
            return Err(CadError::InvalidInput(
                "a BIM definition undo step cannot also carry entity, table, linetype, BIM \
                 element, material, scene, display, guide, section, xref or parameter rows"
                    .into(),
            ));
        }
        if bim_definition_step {
            if self.bim_definition_patches.len() != 1 {
                return Err(CadError::InvalidInput(
                    "a BIM definition undo step carries exactly one whole-table patch".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with BIM definition patches cannot be merged".into(),
                ));
            }
            let patch = &self.bim_definition_patches[0];
            if patch.before == patch.after {
                return Err(CadError::InvalidInput(
                    "a BIM definition patch needs two different tables".into(),
                ));
            }
        }
        if xref_step {
            // The xref batch rides only with the record's entity/block/layer
            // batches (the `-XREF DETACH` cascade). It is replayed through the
            // xref-aware combined path, which does not apply style/layout/
            // linetype/display/guide/section/scene/material/group/view/param
            // rows; a mixed step would silently drop them, so it is refused.
            if !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || display_step
                || guide_step
                || section_step
                || georeference_step
                || parametric
                || !self.record.layout_patches.is_empty()
                || !self.record.style_patches.is_empty()
                || !self.record.dim_style_patches.is_empty()
                || !self.record.mleader_style_patches.is_empty()
            {
                return Err(CadError::InvalidInput(
                    "an xref undo step can only pair with entity, block and layer rows".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with xref patches cannot be merged".into(),
                ));
            }
            let mut xref_names = HashSet::new();
            for patch in &self.xref_patches {
                if !xref_names.insert(patch.name.clone()) {
                    return Err(CadError::InvalidInput(
                        "a drawing undo record cannot contain duplicate xref names".into(),
                    ));
                }
                if patch.before.is_none() && patch.after.is_none() {
                    return Err(CadError::InvalidInput(
                        "an xref patch needs a before or after state".into(),
                    ));
                }
                for side in patch.before.iter().chain(patch.after.iter()) {
                    if side.name != patch.name {
                        return Err(CadError::InvalidInput(
                            "an xref patch key does not match the stored reference name".into(),
                        ));
                    }
                }
            }
        }
        if display_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || !self.guide_patches.is_empty()
                || section_step
                || georeference_step
                || xref_step
                || parametric)
        {
            return Err(CadError::InvalidInput(
                "a display undo step cannot also carry entity, table, linetype, BIM, group, \
                 view, material, scene or parameter rows"
                    .into(),
            ));
        }
        if display_step {
            // One whole-record write per step: a record is not an orthogonal
            // per-key edit, so two patches would be two revisions in one undo.
            if self.display_patches.len() != 1 {
                return Err(CadError::InvalidInput(
                    "a display undo step carries exactly one whole-record patch".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with display patches cannot be merged".into(),
                ));
            }
            let patch = &self.display_patches[0];
            if patch.before == patch.after {
                return Err(CadError::InvalidInput(
                    "a display patch needs two different records".into(),
                ));
            }
        }
        if guide_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || display_step
                || section_step
                || georeference_step
                || xref_step
                || parametric)
        {
            return Err(CadError::InvalidInput(
                "a guide undo step cannot also carry entity, table, linetype, BIM, group, view, \
                 material, scene or parameter rows"
                    .into(),
            ));
        }
        if guide_step {
            if self.guide_patches.len() != 1 {
                return Err(CadError::InvalidInput(
                    "a guide undo step carries exactly one whole-table patch".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with guide patches cannot be merged".into(),
                ));
            }
            let patch = &self.guide_patches[0];
            if patch.before == patch.after {
                return Err(CadError::InvalidInput(
                    "a guide patch needs two different tables".into(),
                ));
            }
        }
        if section_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || display_step
                || guide_step
                || georeference_step
                || xref_step
                || parametric)
        {
            return Err(CadError::InvalidInput(
                "a section undo step cannot also carry entity, table, linetype, BIM, group, \
                 view, material, scene or parameter rows"
                    .into(),
            ));
        }
        if section_step {
            if self.section_patches.len() != 1 {
                return Err(CadError::InvalidInput(
                    "a section undo step carries exactly one whole-slot patch".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with section patches cannot be merged".into(),
                ));
            }
            let patch = &self.section_patches[0];
            if patch.before == patch.after {
                return Err(CadError::InvalidInput(
                    "a section patch needs two different slots".into(),
                ));
            }
        }
        if georeference_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || !self.scene_patches.is_empty()
                || display_step
                || guide_step
                || section_step
                || xref_step
                || parametric
                || bim_definition_step)
        {
            return Err(CadError::InvalidInput(
                "a georeference undo step cannot also carry entity, table, linetype, BIM, \
                 group, view, material, scene, display, guide, section, xref, BIM definition \
                 or parameter rows"
                    .into(),
            ));
        }
        if georeference_step {
            if self.georeference_patches.len() != 1 {
                return Err(CadError::InvalidInput(
                    "a georeference undo step carries exactly one whole-slot patch".into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with georeference patches cannot be merged".into(),
                ));
            }
            let patch = &self.georeference_patches[0];
            if patch.before == patch.after {
                return Err(CadError::InvalidInput(
                    "a georeference patch needs two different slots".into(),
                ));
            }
        }
        if scene_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || !self.material_patches.is_empty()
                || display_step
                || guide_step
                || section_step
                || georeference_step
                || xref_step
                || parametric)
        {
            return Err(CadError::InvalidInput(
                "a scene undo step cannot also carry entity, table, linetype, BIM, group, view, \
                 material or parameter rows"
                    .into(),
            ));
        }
        if material_step
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || !self.group_patches.is_empty()
                || !self.view_patches.is_empty()
                || display_step
                || georeference_step
                || parametric)
        {
            return Err(CadError::InvalidInput(
                "a material undo step cannot also carry entity, table, linetype, BIM, group, view \
                 or parameter rows"
                    .into(),
            ));
        }
        if !self.group_patches.is_empty()
            && (!self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || parametric
                || xref_step)
        {
            return Err(CadError::InvalidInput(
                "a group undo step cannot also carry entity, table, linetype, BIM or parameter \
                 rows"
                    .into(),
            ));
        }
        let mut group_seqs = HashSet::new();
        for patch in &self.group_patches {
            if !group_seqs.insert(patch.seq) {
                return Err(CadError::InvalidInput(
                    "a group undo step cannot contain duplicate group sequences".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a group patch needs a before or after state".into(),
                ));
            }
        }
        let mut ids = HashSet::new();
        for patch in &self.linetype_patches {
            if !ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate linetype ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a linetype patch needs a before or after state".into(),
                ));
            }
        }
        // A linetype row is not an orthogonal per-key edit: coalescing it into a
        // drag would drop the row. Refuse the combination like the other tables.
        if self.record.merge_key.is_some() && !self.linetype_patches.is_empty() {
            return Err(CadError::InvalidInput(
                "a drawing undo record with linetype patches cannot be merged".into(),
            ));
        }
        let mut bim_ids = HashSet::new();
        for patch in &self.bim_patches {
            if !bim_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo record cannot contain duplicate BIM element ids".into(),
                ));
            }
        }
        if self.record.merge_key.is_some() && !self.bim_patches.is_empty() {
            return Err(CadError::InvalidInput(
                "a drawing undo record with BIM patches cannot be merged".into(),
            ));
        }
        // BIM patches are applied by their own write path when the step carries
        // no entity batch. A command that **creates** an entity and its `bim`
        // block (WALL/LEVEL/GRID/ROOM, ...) needs one step to carry both sides
        // of that create, so the mixed shape is legal under one exact rule: the
        // BIM ids must be a subset of the record's entity ids, and each patch's
        // two sides must agree (an entity that exists after the step owns a
        // `bim` block after it, and the same for the before side). The replay
        // then applies both batches through the one-revision combined path, so
        // the step is still a single revision.
        if !self.bim_patches.is_empty()
            && (!self.record.is_empty() || !self.linetype_patches.is_empty() || xref_step)
        {
            let only_entity_rows = self.linetype_patches.is_empty()
                && self.xref_patches.is_empty()
                && self.record.block_patches.is_empty()
                && self.record.layer_patches.is_empty()
                && self.record.style_patches.is_empty()
                && self.record.dim_style_patches.is_empty()
                && self.record.mleader_style_patches.is_empty()
                && self.record.layout_patches.is_empty()
                && !self.record.patches.is_empty();
            if !only_entity_rows {
                return Err(CadError::InvalidInput(
                    "a drawing undo step with BIM patches can only pair with entity rows, \
                     never a linetype or another table batch"
                        .into(),
                ));
            }
            for patch in &self.bim_patches {
                let Some(entity) = self
                    .record
                    .patches
                    .iter()
                    .find(|candidate| candidate.id == patch.id)
                else {
                    return Err(CadError::InvalidInput(
                        "a mixed BIM/entity undo step must pair every BIM patch with the \
                         entity row it belongs to"
                            .into(),
                    ));
                };
                if entity.before.is_some() != patch.before.is_some()
                    || entity.after.is_some() != patch.after.is_some()
                {
                    return Err(CadError::InvalidInput(
                        "a mixed BIM/entity undo step needs matching before/after sides: an \
                         entity without a row cannot own a `bim` block"
                            .into(),
                    ));
                }
            }
        }
        let mut param_seqs = HashSet::new();
        for patch in &self.param_patches {
            if !param_seqs.insert(patch.seq) {
                return Err(CadError::InvalidInput(
                    "a drawing undo step cannot contain duplicate parameter sequences".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a parameter patch needs a before or after row".into(),
                ));
            }
        }
        let mut binding_ids = HashSet::new();
        for patch in &self.param_binding_patches {
            if !binding_ids.insert(patch.id) {
                return Err(CadError::InvalidInput(
                    "a drawing undo step cannot contain duplicate parameter binding ids".into(),
                ));
            }
            if patch.before.is_none() && patch.after.is_none() {
                return Err(CadError::InvalidInput(
                    "a parameter binding patch needs a before or after state".into(),
                ));
            }
        }
        if parametric {
            // A parametric commit is one `apply_parametric_update` revision, so it
            // cannot ride with the BIM write path or a linetype row (each is its
            // own revision). Record rows are refused too: derived geometry travels
            // on the binding patches, and the replay branch never applies record
            // rows.
            if !self.bim_patches.is_empty() || !self.linetype_patches.is_empty() {
                return Err(CadError::InvalidInput(
                    "a drawing undo step with parameter patches cannot also carry BIM or \
                     linetype rows"
                        .into(),
                ));
            }
            // A parametric step must not carry record rows at all: the replay
            // branch never applies them, so a mixed step would be silently
            // dropped. Derived geometry travels on the binding patches instead.
            if !self.record.patches.is_empty()
                || !self.record.block_patches.is_empty()
                || !self.record.layer_patches.is_empty()
                || !self.record.layout_patches.is_empty()
                || !self.record.style_patches.is_empty()
                || !self.record.dim_style_patches.is_empty()
                || !self.record.mleader_style_patches.is_empty()
            {
                return Err(CadError::InvalidInput(
                    "a drawing undo step with parameter patches may not carry record rows; \
                     derived geometry travels on the binding patches"
                        .into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with parameter patches cannot be merged".into(),
                ));
            }
        }
        if view_step {
            // A named-view step is one `apply_named_view_patches` revision, so it
            // cannot carry a record batch or another exclusive patch family.
            if !self.record.is_empty()
                || !self.linetype_patches.is_empty()
                || !self.bim_patches.is_empty()
                || display_step
                || parametric
                || xref_step
            {
                return Err(CadError::InvalidInput(
                    "a drawing undo step with named-view patches cannot also carry other rows"
                        .into(),
                ));
            }
            if self.record.merge_key.is_some() {
                return Err(CadError::InvalidInput(
                    "a drawing undo record with named-view patches cannot be merged".into(),
                ));
            }
            let mut view_names = HashSet::new();
            for patch in &self.view_patches {
                if !view_names.insert(patch.name.to_ascii_lowercase()) {
                    return Err(CadError::InvalidInput(
                        "a drawing undo step cannot contain duplicate named-view names".into(),
                    ));
                }
                if patch.before.is_none() && patch.after.is_none() {
                    return Err(CadError::InvalidInput(
                        "a named-view patch needs a before or after row".into(),
                    ));
                }
            }
        }
        Ok(())
    }
}
/// Undo/redo stacks with an approximate budget on retained undo entries.
///
/// The newest undo entry is retained even if it exceeds the budget. The byte
/// estimate is not a total heap measurement: nested geometry allocations,
/// spare collection capacity, redo entries and a pending drawing step are not
/// fully accounted for.
pub struct History {
    pub memory_budget_bytes: usize,
    pub(crate) undo: VecDeque<DrawingHistoryStep>,
    pub(crate) redo: Vec<DrawingHistoryStep>,
    pub(crate) pending: Option<PendingDrawing>,
    pub(crate) used_bytes: usize,
}
impl Default for History {
    fn default() -> Self {
        History::new(16 * 1024 * 1024)
    }
}
