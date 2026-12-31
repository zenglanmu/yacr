//! Dynamic-block visibility attachment for [`ImporterBuilder`].
//!
//! Split out of `builder.rs` to keep that file inside the 1000-line gate.
//! The code is moved verbatim; no behavior changed.

use crate::*;

impl<'a> ImporterBuilder<'a> {
    /// Attach a dynamic visibility descriptor to an imported block, when the
    /// source carries an `AcDbBlockVisibilityParameter` for its definition.
    ///
    /// The descriptor is optional: a block with no visibility parameter is left
    /// untouched. A parameter that cannot be mapped exactly (dangling member
    /// handles, or an active state that cannot be resolved from the members'
    /// visibility flags) is recorded with a stable `Partial` reason and an
    /// explicit diagnostic; the active state is never guessed.
    pub(crate) fn record_dynamic_visibility(
        &mut self,
        def_handle: acadrust::Handle,
        id: BlockId,
        member_ids: &BTreeMap<u64, EntityId>,
        member_visible: &BTreeMap<u64, bool>,
    ) {
        let Some(param) = self.acad.block_visibility_param_for_def(def_handle) else {
            return;
        };
        self.attach_dynamic_visibility(id, param, member_ids, member_visible);
    }

    /// Attach a dynamic visibility descriptor resolved through an INSERT.
    ///
    /// A real evaluated dynamic block stores the visibility parameter on the
    /// dynamic *definition*, reachable from the INSERT through an
    /// `AcDbBlockRepresentationData` object. The INSERT expands the block record
    /// it references (the evaluated anonymous block), whose members the
    /// parameter governs, so the descriptor is mapped against that block's
    /// members. Blocks are always read before entity space, so the member maps
    /// are available here.
    pub(crate) fn record_insert_dynamic_visibility(&mut self, insert: &acadrust::entities::Insert) {
        let insert_handle = insert.common.handle;
        let Some((_def_block, param)) = self.acad.dynamic_visibility_for_insert(insert_handle)
        else {
            return;
        };
        let Some(id) = self.block_ids.get(&insert.block_name).copied() else {
            return;
        };
        // Resolve with an immutable borrow of the stored member maps, then
        // release it before recording (which needs `&mut self`).
        let mapped = {
            let (Some(member_ids), Some(member_visible)) = (
                self.block_member_ids.get(&id),
                self.block_member_visible.get(&id),
            ) else {
                return;
            };
            map_visibility(param, member_ids, member_visible)
        };
        self.attach_mapped(id, mapped);
    }

    /// Project the read-only scalar dynamic parameters of a block definition.
    ///
    /// Direct dynamic definitions are resolved from their own block record.
    /// Evaluated anonymous blocks (`*U...`) are resolved back to the original
    /// dynamic definition through acadrust's `dynamic_block_definition` (the
    /// `AcDbBlockRepBTag` record). The visibility parameter is skipped because
    /// it already has the separate `DynamicBlockVisibility` descriptor; the
    /// visibility mapping itself is untouched.
    pub(crate) fn record_dynamic_parameters(
        &mut self,
        source_block: acadrust::Handle,
        id: BlockId,
        source_name: &str,
    ) {
        let definition = if self.acad.is_dynamic_block(source_block) {
            Some(source_block)
        } else if source_name.starts_with("*U") {
            self.acad.dynamic_block_definition(source_block)
        } else {
            None
        };
        if let Some(definition) = definition {
            self.attach_dynamic_parameters(definition, id);
        }
    }

    /// Resolve read-only dynamic parameters through an evaluated block
    /// reference, mirroring [`Self::record_insert_dynamic_visibility`].
    ///
    /// This covers a saved anonymous representation whose dynamic definition
    /// is reachable only through the INSERT's `AcDbBlockRepresentationData`
    /// object. A direct reference to the dynamic definition itself is already
    /// handled by the block loop.
    pub(crate) fn record_insert_dynamic_parameters(&mut self, insert: &acadrust::entities::Insert) {
        let insert_handle = insert.common.handle;
        let Some(definition) = self.acad.dynamic_definition_for_insert(insert_handle) else {
            return;
        };
        let Some(id) = self.block_ids.get(&insert.block_name).copied() else {
            return;
        };
        // The referenced block row must already exist for the descriptor to
        // attach. A nested INSERT processed before its target block's turn is
        // skipped here; the block loop will project the target itself.
        if !self.block_member_ids.contains_key(&id) {
            return;
        }
        let referenced = self
            .acad
            .block_records
            .iter()
            .find(|record| record.name == insert.block_name)
            .map(|record| record.handle);
        if referenced == Some(definition) && self.acad.is_dynamic_block(definition) {
            return;
        }
        self.attach_dynamic_parameters(definition, id);
    }

    fn attach_dynamic_parameters(&mut self, definition: acadrust::Handle, id: BlockId) {
        if self.dynamic_parameter_blocks.contains(&id) {
            return;
        }
        let visibility = self
            .acad
            .block_visibility_param_for_def(definition)
            .map(|param| param.handle);
        let mapped = crate::dynamic::map_parameters(self.acad, definition, visibility);
        if let Completeness::Partial(reasons) = &mapped.completeness {
            let detail = match &mapped.error {
                Some(error) => format!("{} ({error})", reasons.join(", ")),
                None => reasons.join(", "),
            };
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.dynamic_block_parameters".into(),
                message: format!("block {:?} dynamic parameters are partial: {}", id, detail),
            });
        }
        // No projected properties and no failure: nothing to attach, so an
        // ordinary block or a visibility-only dynamic block keeps `None`.
        if mapped.descriptor.is_empty() && mapped.error.is_none() {
            self.dynamic_parameter_blocks.insert(id);
            return;
        }
        match self
            .builder
            .set_block_dynamic_parameters(id, mapped.descriptor)
        {
            Ok(()) => {
                self.dynamic_parameter_blocks.insert(id);
            }
            Err(error) => {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.dynamic_block_parameters_failed".into(),
                    message: error.to_string(),
                });
            }
        }
    }

    /// Project the read-only dynamic properties of **one imported INSERT
    /// reference** and attach them to its entity id.
    ///
    /// Unlike [`Self::record_dynamic_parameters`] (which projects the
    /// definition's defaults onto the block), this reads acadrust's
    /// `dynamic_block_properties(definition, Some(insert))`, which overlays the
    /// reference's saved evaluation cache (per-reference values, visibility /
    /// flip / lookup state) scaled by its uniform insertion scale. Nothing is
    /// evaluated or written back: the list is informational and read-only.
    ///
    /// A reference with no dynamic definition (an ordinary block) is left
    /// untouched. A `Partial` result is recorded with its stable diagnostic
    /// code; when no property could be read (for example a non-uniformly
    /// scaled reference) no descriptor is attached rather than guessing.
    pub(crate) fn record_instance_dynamic_parameters(
        &mut self,
        insert: &acadrust::entities::Insert,
        entity: EntityId,
    ) {
        let insert_handle = insert.common.handle;
        let Some(definition) = self.acad.dynamic_definition_for_insert(insert_handle) else {
            return;
        };
        if !self.acad.is_dynamic_block(definition) {
            return;
        }
        let mapped = crate::dynamic::map_instance_parameters(self.acad, definition, insert_handle);
        if let Completeness::Partial(reasons) = &mapped.completeness {
            let detail = match &mapped.error {
                Some(error) => format!("{} ({error})", reasons.join(", ")),
                None => reasons.join(", "),
            };
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.dynamic_block_instance_parameters".into(),
                message: format!(
                    "INSERT {:?} dynamic parameters are partial: {}",
                    entity, detail
                ),
            });
        }
        // No projected properties: an ordinary graph or an unreadable cache
        // leaves the reference without an entry (the diagnostic above, when
        // any, names the reason).
        if mapped.descriptor.is_empty() {
            return;
        }
        if let Err(error) = self
            .builder
            .set_entity_dynamic_parameters(entity, mapped.descriptor)
        {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.dynamic_block_instance_parameters_failed".into(),
                message: error.to_string(),
            });
        }
    }

    /// Map a resolved parameter onto a block and record it, reporting any
    /// partial mapping as an explicit diagnostic.
    fn attach_dynamic_visibility(
        &mut self,
        id: BlockId,
        param: &acadrust::objects::BlockVisibilityParameter,
        member_ids: &BTreeMap<u64, EntityId>,
        member_visible: &BTreeMap<u64, bool>,
    ) {
        let mapped = map_visibility(param, member_ids, member_visible);
        self.attach_mapped(id, mapped);
    }

    fn attach_mapped(&mut self, id: BlockId, mapped: MappedVisibility) {
        if let Completeness::Partial(reasons) = &mapped.completeness {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.dynamic_block_visibility".into(),
                message: format!(
                    "block {:?} dynamic visibility is partial: {}",
                    id,
                    reasons.join(", ")
                ),
            });
        }
        if let Err(e) = self
            .builder
            .set_block_dynamic_visibility(id, mapped.descriptor)
        {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.dynamic_block_failed".into(),
                message: e.to_string(),
            });
        }
    }
}
