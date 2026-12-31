impl<'a> ImporterBuilder<'a> {
    /// Build one field row from a TEXT/MTEXT host's single `_text` container.
    ///
    /// The children are taken in the FIELD object's `child_fields` list order
    /// (`%<\_FldIdx N>%` order), not in handle order, following acadrust 0.7.0;
    /// a container without a list uses its owned children in handle order.
    /// Refuses anything outside the modeled shape: no child fields, a list that
    /// does not name every owned child, a nested container/child, a child with
    /// no stored FIELD object, or a template whose markers do not name the
    /// children in order. The cached display text must reconstruct exactly
    /// from the template and the children's cached values.
    fn model_field_row(
        doc: &acadrust::CadDocument,
        container: acadrust::Handle,
        mtext: bool,
        cached_text: &str,
    ) -> Result<cad_domain::FieldRow, String> {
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
        for child in &kids {
            if child.evaluator == "_text" {
                return Err("nested _text field containers are not modeled".to_string());
            }
            if doc.fields.values().any(|field| field.owner == child.handle) {
                return Err("nested child fields are not modeled".to_string());
            }
            let Some(acadrust::objects::ObjectType::Field(stored)) = doc.objects.get(&child.handle)
            else {
                return Err("a child field has no stored FIELD object".to_string());
            };
            let display = cached_field_value(doc, child.handle)
                .ok_or_else(|| "a child field has no cached display value".to_string())?;
            fields.push(cad_domain::FieldSpan {
                start: 0,
                end: 0,
                evaluator: child.evaluator.clone(),
                code: child.code.clone(),
                format: stored.pre2007_format().to_string(),
                evaluation_option: stored.evaluation_option,
                display,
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
        Ok(row)
    }

    /// Report fields attached to a TEXT/MTEXT/ATTRIB/ATTDEF host.
    ///
    /// `cached_text` is the source's cached display string, which the caller
    /// stores verbatim as the static text. The return value is the `Partial`
    /// verdict to merge into that host's completeness; `None` means the host has
    /// no field objects and no diagnostic is produced.
    pub(crate) fn field_text_host(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        cached_text: &str,
    ) -> Option<Completeness> {
        let entry = self.field_index.host(handle)?;
        let mut malformed = entry.malformed.clone();
        let spans_match = entry.containers.len() != 1
            || acadrust::fields::field_spans(self.acad, handle, cached_text).is_some();
        if !spans_match {
            malformed.insert("cached display text does not match the field template".to_string());
        }
        let model_host = kind == "TEXT" || kind == "MTEXT";
        let mut modeled = false;
        if model_host && spans_match && entry.containers.len() == 1 && malformed.is_empty() {
            match Self::model_field_row(
                self.acad,
                entry.containers[0],
                kind == "MTEXT",
                cached_text,
            ) {
                Ok(row) => {
                    self.pending_field_rows.insert(handle.value(), row);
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

    /// Report fields referenced by a TABLE's cell contents.
    ///
    /// Table cells name their FIELD object directly through `field_handle`, so
    /// the owner chain is not needed there; dangling handles and a table field
    /// list that names handles no cell references are malformed.
    pub(crate) fn field_table_host(
        &mut self,
        table: &acadrust::entities::Table,
    ) -> Option<Completeness> {
        let mut cell_handles: Vec<acadrust::Handle> = Vec::new();
        let mut field_cells = 0usize;
        for row in &table.rows {
            for cell in &row.cells {
                let mut cell_has_field = false;
                for content in &cell.contents {
                    if let Some(handle) = content.field_handle {
                        cell_has_field = true;
                        cell_handles.push(handle);
                    }
                }
                if cell_has_field {
                    field_cells += 1;
                }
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

        let first =
            self.field_tally
                .record_host("TABLE", table.common.handle, &all_handles, field_cells);
        if first {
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
}
