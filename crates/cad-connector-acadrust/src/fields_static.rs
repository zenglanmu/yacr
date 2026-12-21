//! Field host import accounting (`AcDbField`).
//!
//! A `TEXT`/`MTEXT` host whose field wiring is one `_text` container with
//! direct, non-nested children is imported as a `tables/fields.json` row: the
//! template, each child's evaluator/code/format/evaluation option and the
//! cached display spans. Its cached display text is kept verbatim (fields are
//! never evaluated during import) and the host stays `Partial`, because
//! automatic update is not modeled: only an explicit `UPDATEFIELD` evaluates
//! the supported AcVar Date/Document-summary subset.
//!
//! `ATTRIB`/`ATTDEF` and TABLE-cell fields are still static-only: they keep
//! the cached display text, report `import.field_static` and downgrade the
//! host to `Partial` without writing a field row.
//!
//! Unknown evaluators and broken field wiring (a dangling handle, a missing
//! `_text` container, or a cached display that no longer matches the template)
//! get their own stable diagnostics instead of being folded into the plain
//! static notice. The report is aggregated once per import so a drawing with
//! many field hosts cannot flood the diagnostics list.

use super::*;

pub(crate) const FIELD_STATIC_CODE: &str = "import.field_static";
pub(crate) const FIELD_MODELED_CODE: &str = "import.field_modeled";
pub(crate) const FIELD_UNKNOWN_CODE: &str = "import.field_unknown";
pub(crate) const FIELD_MALFORMED_CODE: &str = "import.field_malformed";
pub(crate) const FIELD_STATIC_REASON: &str =
    "field display kept as static text; fields are not modeled, evaluated or updated";
pub(crate) const FIELD_UNKNOWN_REASON: &str = "field evaluator is unknown";
pub(crate) const FIELD_MALFORMED_REASON: &str = "field object wiring is malformed";
pub(crate) const FIELD_MODELED_REASON: &str =
    "field definitions imported into the field table; cached display text kept until UPDATEFIELD";

const SAMPLE_CAP: usize = 6;

/// The evaluator families the acadrust field engine knows how to parse. This is
/// only used to separate "an evaluator we did not recognize" from the ordinary
/// static-import case; no evaluator is ever run here.
fn known_evaluator(evaluator: &str) -> bool {
    evaluator == "_text"
        || evaluator.starts_with("AcVar")
        || evaluator == "AcDiesel"
        || evaluator == "AcExpr"
        || evaluator.starts_with("AcObjProp")
        || evaluator.starts_with("AcSm")
        || evaluator == "AcCount"
        || evaluator == "AcCount2"
}

fn evaluator_label(evaluator: &str) -> String {
    if evaluator.is_empty() {
        "<empty>".to_string()
    } else {
        evaluator.to_string()
    }
}

/// Owner of a field or other object, following the same owner chain the
/// acadrust field engine walks. The `fields` map is checked first because a
/// field definition carries its owner directly.
fn owner_of(doc: &acadrust::CadDocument, handle: acadrust::Handle) -> Option<acadrust::Handle> {
    if let Some(definition) = doc.fields.get(&handle) {
        return Some(definition.owner);
    }
    doc.object_owner(handle)
}

/// Walk a field's owner chain up to the entity (or object) that hosts it.
fn host_of(doc: &acadrust::CadDocument, field: acadrust::Handle) -> Option<acadrust::Handle> {
    let mut current = field;
    for _ in 0..16 {
        let owner = owner_of(doc, current)?;
        if owner.is_null() {
            return None;
        }
        if owner_of(doc, owner).is_none() {
            return Some(owner);
        }
        current = owner;
    }
    None
}

/// Field objects whose owner chain ends at one host.
#[derive(Clone, Default)]
pub(crate) struct FieldHostEntry {
    /// Every field object attributed to the host, in source-handle order.
    handles: Vec<acadrust::Handle>,
    /// Handles whose evaluator is the `_text` template container.
    containers: Vec<acadrust::Handle>,
    /// Evaluator ids this build does not recognize, deduplicated per host.
    unknown_evaluators: BTreeSet<String>,
    /// Structural problems found while indexing (not including a display-text
    /// mismatch, which is host-specific and checked while converting).
    malformed: BTreeSet<String>,
}

/// Host-handle index of every field definition in the parsed drawing.
#[derive(Default)]
pub(crate) struct FieldIndex {
    hosts: HashMap<u64, FieldHostEntry>,
    unresolved: usize,
}

impl FieldIndex {
    pub(crate) fn build(doc: &acadrust::CadDocument) -> Self {
        let mut index = FieldIndex::default();
        if doc.fields.is_empty() {
            return index;
        }
        let mut definitions: Vec<(acadrust::Handle, &acadrust::document::FieldDef)> = doc
            .fields
            .iter()
            .map(|(handle, def)| (*handle, def))
            .collect();
        definitions.sort_by_key(|(handle, _)| handle.value());
        // A stored FIELD object with no field definition cannot be linked to a
        // host or classified; count it as malformed wiring instead of ignoring it.
        for (handle, object) in &doc.objects {
            if matches!(object, acadrust::objects::ObjectType::Field(_))
                && !doc.fields.contains_key(handle)
            {
                index.unresolved += 1;
            }
        }
        for (handle, definition) in definitions {
            let Some(host) = host_of(doc, handle) else {
                index.unresolved += 1;
                continue;
            };
            let entry = index.hosts.entry(host.value()).or_default();
            entry.handles.push(handle);
            if definition.evaluator == "_text" {
                entry.containers.push(handle);
            } else if !known_evaluator(&definition.evaluator) {
                entry
                    .unknown_evaluators
                    .insert(evaluator_label(&definition.evaluator));
            }
        }
        for entry in index.hosts.values_mut() {
            entry.handles.sort_by_key(|handle| handle.value());
            entry.containers.sort_by_key(|handle| handle.value());
            if entry.containers.is_empty() {
                entry
                    .malformed
                    .insert("no _text field container".to_string());
            } else if entry.containers.len() > 1 {
                entry
                    .malformed
                    .insert("multiple _text field containers".to_string());
            }
        }
        index
    }

    pub(crate) fn host(&self, handle: acadrust::Handle) -> Option<FieldHostEntry> {
        self.hosts.get(&handle.value()).cloned()
    }

    pub(crate) fn unresolved(&self) -> usize {
        self.unresolved
    }
}

/// Direct child fields of one field object: the explicit `child_fields` list
/// plus any definition owned by it (the reference application records both).
fn field_children(doc: &acadrust::CadDocument, handle: acadrust::Handle) -> Vec<acadrust::Handle> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(acadrust::objects::ObjectType::Field(field)) = doc.objects.get(&handle) {
        for child in &field.child_fields {
            if seen.insert(child.value()) {
                out.push(*child);
            }
        }
    }
    let mut owned: Vec<acadrust::Handle> = doc
        .fields
        .iter()
        .filter(|(_, def)| def.owner == handle)
        .map(|(child, _)| *child)
        .collect();
    owned.sort_by_key(|child| child.value());
    for child in owned {
        if seen.insert(child.value()) {
            out.push(child);
        }
    }
    out
}

/// The cached display value stored on one field object (no evaluation).
fn cached_field_value(doc: &acadrust::CadDocument, handle: acadrust::Handle) -> Option<String> {
    match doc.objects.get(&handle) {
        Some(acadrust::objects::ObjectType::Field(stored)) => {
            let shown = stored.value.display();
            Some(if shown.is_empty() {
                stored.value_string.clone()
            } else {
                shown.to_string()
            })
        }
        _ => None,
    }
}

/// The cached values of a `_text` container's direct children, in handle order.
fn cached_children(
    doc: &acadrust::CadDocument,
    container: &acadrust::document::FieldDef,
) -> Vec<String> {
    let mut kids: Vec<&acadrust::document::FieldDef> = doc
        .fields
        .values()
        .filter(|field| field.owner == container.handle)
        .collect();
    kids.sort_by_key(|field| field.handle.value());
    kids.into_iter()
        .map(|child| cached_field_value(doc, child.handle).unwrap_or_default())
        .collect()
}

/// Fill a `_text` template with cached child values. This mirrors the template
/// substitution the field engine uses, but takes only cached values and never
/// evaluates a child.
fn fill_cached_template(template: &str, shown: &[String]) -> Option<String> {
    let mut out = String::new();
    let mut rest = template;
    while let Some(position) = rest.find("%<\\_FldIdx ") {
        out.push_str(&rest[..position]);
        let after = &rest[position + 11..];
        let end = after.find(">%")?;
        let index: usize = after[..end].trim().parse().ok()?;
        out.push_str(shown.get(index)?);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Some(out)
}

/// The cached display text for a TABLE cell field, reconstructed from the
/// field tree's cached values without evaluating it. `None` means the field
/// template is malformed (a marker names no cached child).
pub(crate) fn cached_cell_field_display(
    doc: &acadrust::CadDocument,
    field: acadrust::Handle,
) -> Option<String> {
    let definition = doc.fields.get(&field)?;
    if definition.evaluator == "_text" {
        let shown = cached_children(doc, definition);
        fill_cached_template(&definition.code, &shown)
    } else {
        cached_field_value(doc, field)
    }
}

/// One import's aggregated field accounting.
#[derive(Default)]
pub(crate) struct FieldStaticTally {
    hosts: usize,
    fields: usize,
    modeled_hosts: usize,
    modeled_fields: usize,
    table_cells: usize,
    seen_hosts: BTreeSet<u64>,
    seen_fields: BTreeSet<u64>,
    unknown: BTreeMap<String, usize>,
    malformed: BTreeMap<String, usize>,
    sample_hosts: Vec<String>,
    sample_modeled: Vec<String>,
    sample_unknown: Vec<String>,
    sample_malformed: Vec<String>,
}

impl FieldStaticTally {
    fn record_modeled(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        fields: &[acadrust::Handle],
    ) {
        self.modeled_hosts += 1;
        self.modeled_fields += fields.len();
        if self.sample_modeled.len() < SAMPLE_CAP {
            self.sample_modeled.push(format!(
                "{kind} 0x{:X} ({} field object{})",
                handle.value(),
                fields.len(),
                if fields.len() == 1 { "" } else { "s" }
            ));
        }
    }

    fn record_host(
        &mut self,
        kind: &str,
        handle: acadrust::Handle,
        fields: &[acadrust::Handle],
        table_cells: usize,
    ) -> bool {
        if !self.seen_hosts.insert(handle.value()) {
            return false;
        }
        self.hosts += 1;
        self.table_cells += table_cells;
        let mut newly_counted = 0usize;
        for field in fields {
            if self.seen_fields.insert(field.value()) {
                newly_counted += 1;
            }
        }
        self.fields += newly_counted;
        if self.sample_hosts.len() < SAMPLE_CAP {
            self.sample_hosts.push(format!(
                "{kind} 0x{:X} ({} field object{})",
                handle.value(),
                fields.len(),
                if fields.len() == 1 { "" } else { "s" }
            ));
        }
        true
    }

    fn record_unknown(&mut self, evaluator: &str, handle: acadrust::Handle) {
        *self.unknown.entry(evaluator.to_string()).or_insert(0) += 1;
        if self.sample_unknown.len() < SAMPLE_CAP {
            self.sample_unknown
                .push(format!("{evaluator} @ 0x{:X}", handle.value()));
        }
    }

    fn record_malformed(&mut self, note: &str, handle: Option<acadrust::Handle>) {
        *self.malformed.entry(note.to_string()).or_insert(0) += 1;
        if self.sample_malformed.len() < SAMPLE_CAP {
            match handle {
                Some(handle) => self
                    .sample_malformed
                    .push(format!("{note} @ 0x{:X}", handle.value())),
                None => self.sample_malformed.push(note.to_string()),
            }
        }
    }

    pub(crate) fn emit(self, diagnostics: &mut Vec<Diagnostic>) {
        if self.modeled_hosts > 0 {
            let mut samples = self.sample_modeled.join(", ");
            if self.modeled_hosts > self.sample_modeled.len() {
                samples.push_str(&format!(
                    "; {} more host(s)",
                    self.modeled_hosts - self.sample_modeled.len()
                ));
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: FIELD_MODELED_CODE.to_string(),
                message: format!(
                    "{} TEXT/MTEXT host(s) carry {} field object(s) ({samples}); their field \
                     definitions were imported into the field table and their cached display text \
                     is kept; UPDATEFIELD evaluates the supported AcVar Date and Document \
                     summary fields on demand (automatic update is not modeled)",
                    self.modeled_hosts, self.modeled_fields
                ),
            });
        }
        if self.hosts > 0 {
            let mut samples = self.sample_hosts.join(", ");
            if self.hosts > self.sample_hosts.len() {
                samples.push_str(&format!(
                    "; {} more host(s)",
                    self.hosts - self.sample_hosts.len()
                ));
            }
            let cells = if self.table_cells > 0 {
                format!(" covering {} field-bearing table cell(s)", self.table_cells)
            } else {
                String::new()
            };
            diagnostics.push(Diagnostic {
                object: None,
                code: FIELD_STATIC_CODE.to_string(),
                message: format!(
                    "{} host(s) carry {} field object(s){cells} ({samples}); their cached display \
                     text is kept as static text; fields are not modeled, evaluated or updated",
                    self.hosts, self.fields
                ),
            });
        }
        if !self.unknown.is_empty() {
            let total: usize = self.unknown.values().sum();
            let mut names: Vec<String> = self
                .unknown
                .iter()
                .take(SAMPLE_CAP)
                .map(|(name, count)| format!("{name} x{count}"))
                .collect();
            if self.unknown.len() > SAMPLE_CAP {
                names.push("…".to_string());
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: FIELD_UNKNOWN_CODE.to_string(),
                message: format!(
                    "{total} field host(s) reference evaluator(s) this build does not recognize \
                     ({}); the cached display text is kept as static text and no evaluation is \
                     attempted; e.g. {}",
                    names.join(", "),
                    self.sample_unknown.join(", ")
                ),
            });
        }
        if !self.malformed.is_empty() {
            let total: usize = self.malformed.values().sum();
            let mut notes: Vec<String> = self
                .malformed
                .iter()
                .take(SAMPLE_CAP)
                .map(|(note, count)| format!("{note} x{count}"))
                .collect();
            if self.malformed.len() > SAMPLE_CAP {
                notes.push("…".to_string());
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: FIELD_MALFORMED_CODE.to_string(),
                message: format!(
                    "{total} malformed field wiring issue(s) ({}); the cached display text is kept \
                     as static text and no field structure is invented; e.g. {}",
                    notes.join(", "),
                    self.sample_malformed.join(", ")
                ),
            });
        }
    }
}

impl<'a> ImporterBuilder<'a> {
    /// Build one field row from a TEXT/MTEXT host's single `_text` container.
    ///
    /// Refuses anything outside the modeled shape: no child fields, a nested
    /// container/child, a child with no stored FIELD object, or a template
    /// whose markers do not name the children in order. The cached display
    /// text must reconstruct exactly from the template and the children's
    /// cached values.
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
        let mut kids: Vec<&acadrust::document::FieldDef> = doc
            .fields
            .values()
            .filter(|field| field.owner == container)
            .collect();
        kids.sort_by_key(|field| field.handle.value());
        if kids.is_empty() {
            return Err("the _text container has no child fields".to_string());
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
        if first {
            for evaluator in &entry.unknown_evaluators {
                self.field_tally.record_unknown(evaluator, handle);
            }
            for note in &malformed {
                self.field_tally.record_malformed(note, Some(handle));
            }
        } else if modeled {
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
        if listed
            .iter()
            .any(|handle| !cell_set.contains(&handle.value()))
        {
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
