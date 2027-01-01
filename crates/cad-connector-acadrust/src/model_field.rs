/// The result of modeling one host's field row: the row plus the
/// `%<\_ObjIdx N>%` references whose target entity ids are resolved after every
/// source entity has an imported id.
pub(crate) struct ModeledFieldRow {
    pub(crate) row: cad_domain::FieldRow,
    pub(crate) pending: crate::field_eval::PendingFieldObjectRefs,
}

impl<'a> ImporterBuilder<'a> {
    /// Build one field row from a host's single `_text` container.
    ///
    /// The children are taken in the FIELD object's `child_fields` list order
    /// (`%<\_FldIdx N>%` order), not in handle order, following acadrust 0.7.0;
    /// a container without a list uses its owned children in handle order.
    /// A direct child may carry nested children (an `AcExpr` field's operand
    /// fields, their own operands, …): they are modeled recursively into
    /// `FieldSpan::children` with the same child-list rule, bounded to
    /// [`cad_domain::MAX_FIELD_NESTING_DEPTH`] levels and
    /// [`cad_domain::MAX_FIELDS_PER_HOST`] entries counted across the row.
    /// Refuses anything outside the modeled shape: no child fields, a list that
    /// does not name every owned child, a nested `_text` container, a field
    /// with no stored FIELD object or cached display, an over-deep/over-count
    /// nested tree, or a template whose markers do not name the children in
    /// order. The cached display text must reconstruct exactly from the
    /// template and the children's cached values.
    fn model_field_row(
        doc: &acadrust::CadDocument,
        container: acadrust::Handle,
        mtext: bool,
        cached_text: &str,
    ) -> Result<ModeledFieldRow, String> {
        let definition = doc
            .fields
            .get(&container)
            .ok_or_else(|| "the _text container definition is missing".to_string())?;
        let child_handles = field_children(doc, container);
        if child_handles.is_empty() {
            return Err("the _text container has no child fields".to_string());
        }
        let owned_count = doc
            .fields
            .values()
            .filter(|field| field.owner == container)
            .count();
        let mut listed: Vec<u64> = child_handles.iter().map(|handle| handle.value()).collect();
        listed.sort_unstable();
        listed.dedup();
        if child_handles.len() != owned_count || listed.len() != child_handles.len() {
            return Err(
                "the _text container's FIELD child list does not name every owned child field \
                 exactly once"
                    .to_string(),
            );
        }
        let mut kids: Vec<&acadrust::document::FieldDef> = Vec::with_capacity(child_handles.len());
        for handle in &child_handles {
            let child = doc
                .fields
                .get(handle)
                .ok_or_else(|| "a child field in the FIELD list has no definition".to_string())?;
            kids.push(child);
        }
        let mut fields = Vec::with_capacity(kids.len());
        let mut nested_total = kids.len();
        let mut pending = crate::field_eval::PendingFieldObjectRefs::default();
        for (position, child) in kids.iter().enumerate() {
            if child.evaluator == "_text" {
                return Err("nested _text field containers are not modeled".to_string());
            }
            let Some(acadrust::objects::ObjectType::Field(stored)) = doc.objects.get(&child.handle)
            else {
                return Err("a child field has no stored FIELD object".to_string());
            };
            let display = cached_field_value(doc, child.handle)
                .ok_or_else(|| "a child field has no cached display value".to_string())?;
            let mut path = vec![position];
            Self::collect_object_refs(doc, child, &path, &mut pending);
            let children = Self::nested_field_children(
                doc,
                child.handle,
                1,
                &mut nested_total,
                &mut path,
                &mut pending,
            )?;
            fields.push(cad_domain::FieldSpan {
                start: 0,
                end: 0,
                evaluator: child.evaluator.clone(),
                code: child.code.clone(),
                format: stored.pre2007_format().to_string(),
                evaluation_option: stored.evaluation_option,
                display,
                children,
                object_refs: Vec::new(),
            });
        }
        // The entity id is filled in by the caller once the host is pushed; a
        // temporary non-zero id satisfies the row's structural gate.
        let row = cad_domain::FieldRow::from_parts(
            cad_domain::EntityId(1),
            definition.code.clone(),
            mtext,
            fields,
        )?;
        if !row.validate_against_text(cached_text) {
            return Err("cached display text does not match the field template".to_string());
        }
        Ok(ModeledFieldRow { row, pending })
    }

    /// Record the `%<\_ObjIdx N>%` references of one `AcExpr` field whose
    /// `table(...)` operand names a `TABLE` of the source document. The handle
    /// is resolved to its imported entity id once every entity has an id;
    /// anything else (a missing referenced-object entry, a non-`TABLE` target,
    /// a handle with no source entity) is an issue, never a guessed table.
    fn collect_object_refs(
        doc: &acadrust::CadDocument,
        definition: &acadrust::document::FieldDef,
        path: &[usize],
        pending: &mut crate::field_eval::PendingFieldObjectRefs,
    ) {
        if definition.evaluator != "AcExpr" {
            return;
        }
        for index in crate::field_eval::table_object_indices(&definition.code) {
            if index >= cad_domain::MAX_FIELD_OBJECT_REFS {
                pending.issues.push(format!(
                    "an AcExpr table reference names %<\\_ObjIdx {index}>%, outside the \
                     {}-entry object-reference cap",
                    cad_domain::MAX_FIELD_OBJECT_REFS
                ));
                continue;
            }
            let Some(handle) = definition.objects.get(index) else {
                pending.issues.push(format!(
                    "an AcExpr table reference names %<\\_ObjIdx {index}>% but the FIELD's \
                     referenced-object list has only {} entry(ies)",
                    definition.objects.len()
                ));
                continue;
            };
            match doc.get_entity(*handle) {
                Some(acadrust::EntityType::Table(_)) => {
                    pending.entries.push((path.to_vec(), index, handle.value()));
                }
                Some(_) => pending.issues.push(format!(
                    "the object 0x{:X} named by %<\\_ObjIdx {index}>% in an AcExpr table \
                     reference is not a TABLE",
                    handle.value()
                )),
                None => pending.issues.push(format!(
                    "the object 0x{:X} named by %<\\_ObjIdx {index}>% in an AcExpr table \
                     reference does not resolve to a source entity",
                    handle.value()
                )),
            }
        }
    }

    /// Recursively model the nested child fields of one field object (an
    /// `AcExpr` field's operand fields and their own operands).
    ///
    /// `depth` is the 1-based nesting level of the returned children; `total`
    /// already counts the row's direct children and is advanced for every
    /// nested entry, so the row's total field-entry cap is enforced while the
    /// tree is built. The child order follows the FIELD object's `child_fields`
    /// list (`%<\_FldIdx N>%` order) and the list must name every owned child
    /// exactly once, the same rule the container's direct children follow. No
    /// evaluator is run; each child keeps the stored evaluator/code/format/
    /// evaluation option and cached display.
    fn nested_field_children(
        doc: &acadrust::CadDocument,
        parent: acadrust::Handle,
        depth: usize,
        total: &mut usize,
        path: &mut Vec<usize>,
        pending: &mut crate::field_eval::PendingFieldObjectRefs,
    ) -> Result<Vec<cad_domain::FieldChild>, String> {
        if depth > cad_domain::MAX_FIELD_NESTING_DEPTH {
            return Err(format!(
                "nested child fields are deeper than the {}-level cap",
                cad_domain::MAX_FIELD_NESTING_DEPTH
            ));
        }
        let child_handles = field_children(doc, parent);
        if child_handles.is_empty() {
            return Ok(Vec::new());
        }
        let owned_count = doc
            .fields
            .values()
            .filter(|field| field.owner == parent)
            .count();
        let mut listed: Vec<u64> = child_handles.iter().map(|handle| handle.value()).collect();
        listed.sort_unstable();
        listed.dedup();
        if child_handles.len() != owned_count || listed.len() != child_handles.len() {
            return Err(
                "a field's child list does not name every owned nested field exactly once"
                    .to_string(),
            );
        }
        let mut children = Vec::with_capacity(child_handles.len());
        for (position, handle) in child_handles.iter().enumerate() {
            *total = total.saturating_add(1);
            if *total > cad_domain::MAX_FIELDS_PER_HOST {
                return Err(format!(
                    "nested child fields exceed the {} field-entry cap (direct and nested \
                     children counted together)",
                    cad_domain::MAX_FIELDS_PER_HOST
                ));
            }
            let child = doc.fields.get(handle).ok_or_else(|| {
                "a nested child field in the FIELD list has no definition".to_string()
            })?;
            if child.evaluator == "_text" {
                return Err(
                    "nested _text field containers are not modeled (a nested child uses the \
                     _text container evaluator)"
                        .to_string(),
                );
            }
            let Some(acadrust::objects::ObjectType::Field(stored)) = doc.objects.get(handle) else {
                return Err("a nested child field has no stored FIELD object".to_string());
            };
            let display = cached_field_value(doc, *handle)
                .ok_or_else(|| "a nested child field has no cached display value".to_string())?;
            path.push(position);
            Self::collect_object_refs(doc, child, path, pending);
            let grandchildren =
                Self::nested_field_children(doc, *handle, depth + 1, total, path, pending)?;
            path.pop();
            children.push(cad_domain::FieldChild {
                evaluator: child.evaluator.clone(),
                code: child.code.clone(),
                format: stored.pre2007_format().to_string(),
                evaluation_option: stored.evaluation_option,
                display,
                children: grandchildren,
                object_refs: Vec::new(),
            });
        }
        Ok(children)
    }

    /// Report (and model) fields attached to a TEXT/MTEXT/ATTRIB/ATTDEF host.
    ///
    /// `cached_text` is the source's cached display string, which the caller
    /// stores verbatim as the static text. The return value is the `Partial`
    /// verdict to merge into that host's completeness; `None` means the host has
    /// no field objects and no diagnostic is produced.
    ///
    /// `TEXT`/`MTEXT`/`ATTDEF` model a row on the entity itself. `ATTRIB` models
    /// a pending row that `push_entity` attaches to the owning INSERT at the
    /// attribute's index; the field row lives on the INSERT, not on a separate
    /// entity.
    pub(crate) fn field_text_host(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        cached_text: &str,
    ) -> Option<Completeness> {
        self.field_text_host_impl(kind, handle, cached_text, true)
    }

    /// Report fields on a host that has no modeled location (an orphan ATTRIB
    /// drawn as plain TEXT): static text, no row.
    pub(crate) fn field_static_host(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        cached_text: &str,
    ) -> Option<Completeness> {
        self.field_text_host_impl(kind, handle, cached_text, false)
    }

    fn field_text_host_impl(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        cached_text: &str,
        allow_model: bool,
    ) -> Option<Completeness> {
        let entry = self.field_index.host(handle)?;
        let mut malformed = entry.malformed.clone();
        let spans_match = entry.containers.len() != 1
            || acadrust::fields::field_spans(self.acad, handle, cached_text).is_some();
        if !spans_match {
            malformed.insert("cached display text does not match the field template".to_string());
        }
        let model_host = allow_model && matches!(kind, "TEXT" | "MTEXT" | "ATTDEF" | "ATTRIB");
        let mut modeled = false;
        if model_host && spans_match && entry.containers.len() == 1 && malformed.is_empty() {
            match Self::model_field_row(
                self.acad,
                entry.containers[0],
                kind == "MTEXT",
                cached_text,
            ) {
                Ok(modeled_row) => {
                    let ModeledFieldRow { row, pending } = modeled_row;
                    let row = if kind == "ATTDEF" {
                        row.with_host(cad_domain::FieldHostKind::AttributeDefinition)
                    } else {
                        row
                    };
                    self.pending_field_rows
                        .insert(handle.value(), (row, pending));
                    self.field_tally
                        .record_modeled(kind, handle, &entry.handles);
                    modeled = true;
                }
                Err(note) => {
                    malformed.insert(note);
                }
            }
        }
        let mut reasons = vec![if modeled {
            FIELD_MODELED_REASON.to_string()
        } else {
            FIELD_STATIC_REASON.to_string()
        }];
        let first = if modeled {
            false
        } else {
            self.field_tally
                .record_host(kind, handle, &entry.handles, 0)
        };
        if first || modeled {
            for evaluator in &entry.unknown_evaluators {
                self.field_tally.record_unknown(evaluator, handle);
            }
            for note in &malformed {
                self.field_tally.record_malformed(note, Some(handle));
            }
        }
        if !entry.unknown_evaluators.is_empty() {
            reasons.push(FIELD_UNKNOWN_REASON.to_string());
        }
        if !malformed.is_empty() {
            reasons.push(FIELD_MALFORMED_REASON.to_string());
        }
        Some(Completeness::Partial(reasons))
    }

    /// Report and model fields referenced by a TABLE's cell contents.
    ///
    /// Table cells name their FIELD object directly through `field_handle`, so
    /// the owner chain is not needed there; dangling handles and a table field
    /// list that names handles no cell references are malformed. A cell whose
    /// first content carries its only field handle and whose handle is a
    /// `_text` container is modeled as a row hosted by that cell
    /// (`table_cell_field_rows`); any other field shape stays static.
    pub(crate) fn field_table_host(
        &mut self,
        table: &acadrust::entities::Table,
    ) -> Option<Completeness> {
        struct CellField {
            row: usize,
            column: usize,
            handle: acadrust::Handle,
            text: String,
            field_handle_count: usize,
            first_has_field: bool,
        }
        let mut cell_handles: Vec<acadrust::Handle> = Vec::new();
        let mut cell_fields: Vec<CellField> = Vec::new();
        for (row_index, row) in table.rows.iter().enumerate() {
            for (column_index, cell) in row.cells.iter().enumerate() {
                let handles: Vec<acadrust::Handle> = cell
                    .contents
                    .iter()
                    .filter_map(|content| content.field_handle)
                    .collect();
                if handles.is_empty() {
                    continue;
                }
                cell_handles.extend(handles.iter().copied());
                let first = cell.contents.first();
                let text = first
                    .map(|content| {
                        let stored = if !content.value.formatted_value.is_empty() {
                            content.value.formatted_value.clone()
                        } else {
                            content.value.text.clone()
                        };
                        if !stored.is_empty() {
                            return stored;
                        }
                        content
                            .field_handle
                            .and_then(|handle| cached_cell_field_display(self.acad, handle))
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                cell_fields.push(CellField {
                    row: row_index,
                    column: column_index,
                    handle: handles[0],
                    text,
                    field_handle_count: handles.len(),
                    first_has_field: first.is_some_and(|content| content.field_handle.is_some()),
                });
            }
        }
        let listed = table.field_handles.clone();
        let cell_set: BTreeSet<u64> = cell_handles.iter().map(|handle| handle.value()).collect();
        let mut malformed: BTreeSet<String> = BTreeSet::new();
        let mut unknown: BTreeSet<String> = BTreeSet::new();
        if listed.iter().any(|handle| {
            !cell_set.contains(&handle.value()) && !table_content_field_copy(self.acad, *handle)
        }) {
            malformed.insert("table lists field handles no cell references".to_string());
        }

        let mut all_handles: Vec<acadrust::Handle> = Vec::new();
        let mut seen: BTreeSet<u64> = BTreeSet::new();
        for handle in cell_handles.iter().chain(listed.iter()) {
            if seen.insert(handle.value()) {
                all_handles.push(*handle);
            }
        }
        // A table may own field objects not named by a cell (older writers set
        // the FIELD owner to the table directly). Include those so they are not
        // lost from the report.
        if let Some(entry) = self.field_index.host(table.common.handle) {
            for evaluator in &entry.unknown_evaluators {
                unknown.insert(evaluator.clone());
            }
            for note in &entry.malformed {
                // A TABLE legitimately owns one `_text` container per field
                // cell, so the single-container host rule does not apply here.
                if note == "no _text field container" || note == "multiple _text field containers" {
                    continue;
                }
                malformed.insert(note.clone());
            }
            for handle in &entry.handles {
                if seen.insert(handle.value()) {
                    all_handles.push(*handle);
                }
            }
        }
        if all_handles.is_empty() {
            return None;
        }

        let mut queue = all_handles.clone();
        let mut cursor = 0usize;
        while cursor < queue.len() {
            let handle = queue[cursor];
            cursor += 1;
            match self.acad.fields.get(&handle) {
                Some(definition) => {
                    if definition.evaluator != "_text" && !known_evaluator(&definition.evaluator) {
                        unknown.insert(evaluator_label(&definition.evaluator));
                    }
                    if definition.evaluator == "_text"
                        && cached_cell_field_display(self.acad, handle).is_none()
                    {
                        malformed
                            .insert("table cell field template names no cached child".to_string());
                    }
                    for child in field_children(self.acad, handle) {
                        if seen.insert(child.value()) {
                            all_handles.push(child);
                            queue.push(child);
                        }
                    }
                }
                None => {
                    malformed.insert("cell field handle has no field object".to_string());
                }
            }
        }

        let mut modeled_any = false;
        let mut modeled_tree: BTreeSet<u64> = BTreeSet::new();
        let mut modeled_tree_handles: Vec<acadrust::Handle> = Vec::new();
        let mut unmodeled_cells = 0usize;
        for cell in &cell_fields {
            let container = self.acad.fields.get(&cell.handle);
            let modelable = cell.field_handle_count == 1
                && cell.first_has_field
                && container.is_some_and(|definition| definition.evaluator == "_text");
            if !modelable {
                unmodeled_cells += 1;
                continue;
            }
            match Self::model_field_row(self.acad, cell.handle, false, &cell.text) {
                Ok(modeled) => {
                    let ModeledFieldRow { row, pending } = modeled;
                    let row = row.with_host(cad_domain::FieldHostKind::TableCell {
                        row: cell.row,
                        column: cell.column,
                    });
                    self.pending_cell_field_rows
                        .entry(table.common.handle.value())
                        .or_default()
                        .push((row, pending));
                    let mut stack = vec![cell.handle];
                    while let Some(handle) = stack.pop() {
                        if modeled_tree.insert(handle.value()) {
                            modeled_tree_handles.push(handle);
                            stack.extend(field_children(self.acad, handle));
                        }
                    }
                    modeled_any = true;
                }
                Err(note) => {
                    malformed.insert(note);
                    unmodeled_cells += 1;
                }
            }
        }
        if modeled_any {
            self.field_tally
                .record_modeled("TABLE", table.common.handle, &modeled_tree_handles);
        }
        // A TABLE written by acadrust carries a companion copy of every cell
        // field on its TABLECONTENT object (`table.field_handles` lists those
        // copy handles after a DXF/DWG round-trip), while the cell keeps the
        // table-owned field that the modeled row was built from. Those copies
        // are not another field the user authored: exclude them from the static
        // accounting so a modeled cell is never also counted as unmodeled.
        // A cell that references the copy itself stays excluded because the
        // copy is then in `modeled_tree`.
        let unmodeled: Vec<acadrust::Handle> = all_handles
            .iter()
            .copied()
            .filter(|handle| {
                !modeled_tree.contains(&handle.value())
                    && !table_content_field_copy(self.acad, *handle)
            })
            .collect();

        let first = if unmodeled.is_empty() {
            false
        } else {
            self.field_tally
                .record_host("TABLE", table.common.handle, &unmodeled, unmodeled_cells)
        };
        if first || modeled_any {
            for evaluator in &unknown {
                self.field_tally
                    .record_unknown(evaluator, table.common.handle);
            }
            for note in &malformed {
                self.field_tally
                    .record_malformed(note, Some(table.common.handle));
            }
        }
        let mut reasons = Vec::new();
        if modeled_any {
            reasons.push(FIELD_MODELED_REASON.to_string());
        }
        if !unmodeled.is_empty() {
            reasons.push(FIELD_STATIC_REASON.to_string());
        }
        if !unknown.is_empty() {
            reasons.push(FIELD_UNKNOWN_REASON.to_string());
        }
        if !malformed.is_empty() {
            reasons.push(FIELD_MALFORMED_REASON.to_string());
        }
        if reasons.is_empty() {
            None
        } else {
            Some(Completeness::Partial(reasons))
        }
    }

    /// Emit the aggregated field diagnostics once at the end of the import.
    pub(crate) fn report_field_static(&mut self) {
        let unresolved = self.field_index.unresolved();
        if unresolved > 0 {
            for _ in 0..unresolved {
                self.field_tally
                    .record_malformed("field object has no resolvable host", None);
            }
        }
        let tally = std::mem::take(&mut self.field_tally);
        tally.emit(&mut self.diagnostics);
    }

    /// Install one modeled field row: a row with no pending object reference
    /// goes straight into the database; one with a reference waits for
    /// [`Self::flush_field_rows`], because a target entity id is only known
    /// once every source entity has been pushed. Drafting issues are collected
    /// for the one `import.field_object_ref_unsupported` report.
    pub(crate) fn install_field_row(
        &mut self,
        row: cad_domain::FieldRow,
        pending: crate::field_eval::PendingFieldObjectRefs,
    ) {
        self.field_object_ref_issues
            .extend(pending.issues.iter().cloned());
        if pending.entries.is_empty() {
            self.builder.push_field_row(row);
        } else {
            self.deferred_field_rows.push((row, pending));
        }
    }

    /// Resolve every deferred field row's `%<\_ObjIdx N>%` references now that
    /// every source entity has an imported id. A table that is a block member
    /// is not addressable; a handle that was not imported is named; either way
    /// the marker stays without an object reference, so evaluation reports
    /// `NotEvaluated` instead of addressing a guessed table.
    pub(crate) fn flush_field_rows(&mut self) {
        let block_members: BTreeSet<cad_domain::EntityId> = self
            .block_member_ids
            .values()
            .flat_map(|members| members.values().copied())
            .collect();
        let deferred = std::mem::take(&mut self.deferred_field_rows);
        for (mut row, pending) in deferred {
            let mut resolved: Vec<(Vec<usize>, usize, cad_domain::EntityId)> = Vec::new();
            for (path, index, handle) in &pending.entries {
                match self.entity_by_handle.get(handle).copied() {
                    Some(target) if block_members.contains(&target) => {
                        self.field_object_ref_issues.push(format!(
                            "the TABLE 0x{handle:X} named by %<\\_ObjIdx {index}>% is a block \
                             member; only a model/paper-space TABLE is addressable"
                        ));
                    }
                    Some(target) => resolved.push((path.clone(), *index, target)),
                    None => {
                        self.field_object_ref_issues.push(format!(
                            "the TABLE 0x{handle:X} named by %<\\_ObjIdx {index}>% was not \
                             imported as an entity"
                        ));
                    }
                }
            }
            crate::field_eval::apply_object_refs(&mut row, &resolved);
            if row.validate_structure().is_ok() {
                self.builder.push_field_row(row);
            }
        }
    }

    /// Emit the one aggregated `import.field_object_ref_unsupported` diagnostic
    /// for object references the import could not resolve to an imported
    /// model/paper-space `TABLE`.
    pub(crate) fn report_field_object_ref_issues(&mut self) {
        if self.field_object_ref_issues.is_empty() {
            return;
        }
        let issues = std::mem::take(&mut self.field_object_ref_issues);
        let mut unique: Vec<String> = Vec::new();
        for issue in &issues {
            if !unique.contains(issue) {
                unique.push(issue.clone());
            }
        }
        let total = issues.len();
        let mut samples: Vec<String> = unique.iter().take(6).cloned().collect();
        if unique.len() > 6 {
            samples.push(format!("… (+{} more)", unique.len() - 6));
        }
        self.diagnostics.push(Diagnostic {
            object: None,
            code: "import.field_object_ref_unsupported".into(),
            message: format!(
                "{total} field object reference issue(s) in AcExpr table(...) operands; the \
                 referenced object is left without an imported TABLE reference and UPDATEFIELD \
                 reports it as not evaluated (cached text kept): {}",
                samples.join("; ")
            ),
        });
    }
}
