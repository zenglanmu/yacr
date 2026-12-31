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

/// Whether a definition is a copy a table content object owns. acadrust 0.7.0
/// saves a TABLE's cell fields as copies owned by the companion TABLECONTENT
/// object; those copies mirror the entity's own fields and must not be indexed
/// as a second `_text` container on the table.
fn table_content_field_copy(doc: &acadrust::CadDocument, handle: acadrust::Handle) -> bool {
    let mut current = handle;
    for _ in 0..8 {
        let Some(definition) = doc.fields.get(&current) else {
            return false;
        };
        let owner = definition.owner;
        if matches!(
            doc.objects.get(&owner),
            Some(acadrust::objects::ObjectType::TableContent(_))
        ) {
            return true;
        }
        current = owner;
    }
    false
}

/// Walk a field's owner chain up to the entity (or object) that hosts it.
///
/// A nested child field (an `AcExpr` field's operand, its own operand, …)
/// adds one owner hop per nesting level, so the walk is bounded by the
/// modeled nesting cap plus the dictionary/container links (16 + 4 = 20; the
/// bound is 32 to leave room for the field dictionary and its XDictionary).
fn host_of(doc: &acadrust::CadDocument, field: acadrust::Handle) -> Option<acadrust::Handle> {
    let mut current = field;
    for _ in 0..32 {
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
            if table_content_field_copy(doc, handle) {
                continue;
            }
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

/// Direct child fields of one field object, in acadrust 0.7.0's
/// `%<\_FldIdx N>%` order.
///
/// The FIELD object's own `child_fields` list decides the order and membership
/// when it is non-empty, whatever the children's handles are; the list stops at
/// the first handle that is not a child of `parent`, so a damaged list cannot
/// borrow another field. A field with no list falls back to its owned field
/// definitions in handle order — the same rule as upstream `child_fields`.
fn field_children(doc: &acadrust::CadDocument, handle: acadrust::Handle) -> Vec<acadrust::Handle> {
    if handle.is_null() {
        return Vec::new();
    }
    if let Some(acadrust::objects::ObjectType::Field(field)) = doc.objects.get(&handle) {
        if !field.child_fields.is_empty() {
            return field
                .child_fields
                .iter()
                .map_while(|child| {
                    doc.fields
                        .get(child)
                        .filter(|definition| definition.owner == handle)
                        .map(|_| *child)
                })
                .collect();
        }
    }
    let mut owned: Vec<acadrust::Handle> = doc
        .fields
        .iter()
        .filter(|(_, def)| def.owner == handle)
        .map(|(child, _)| *child)
        .collect();
    owned.sort_by_key(|child| child.value());
    owned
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

/// The cached values of a `_text` container's direct children, in the FIELD
/// child list order (`%<\_FldIdx N>%` order, not handle order).
fn cached_children(
    doc: &acadrust::CadDocument,
    container: &acadrust::document::FieldDef,
) -> Vec<String> {
    field_children(doc, container.handle)
        .into_iter()
        .map(|child| cached_field_value(doc, child).unwrap_or_default())
        .collect()
}

/// Fill a `_text` template with cached child values. This mirrors the template
/// substitution the field engine uses, but takes only cached values and never
/// evaluates a child. Inline `%<\_FldIdx N>%` markers are resolved against the
/// child list order by the shared upstream-semantics helper.
fn fill_cached_template(template: &str, shown: &[String]) -> Option<String> {
    crate::field_eval::fill_field_template(template, shown, false)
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
    modeled_other_hosts: usize,
    modeled_other_fields: usize,
    table_cells: usize,
    seen_hosts: BTreeSet<u64>,
    seen_fields: BTreeSet<u64>,
    unknown: BTreeMap<String, usize>,
    malformed: BTreeMap<String, usize>,
    sample_hosts: Vec<String>,
    sample_modeled: Vec<String>,
    sample_modeled_other: Vec<String>,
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
        if kind != "TEXT" && kind != "MTEXT" {
            self.modeled_other_hosts += 1;
            self.modeled_other_fields += fields.len();
            if self.sample_modeled_other.len() < SAMPLE_CAP {
                self.sample_modeled_other.push(format!(
                    "{kind} 0x{:X} ({} field object{})",
                    handle.value(),
                    fields.len(),
                    if fields.len() == 1 { "" } else { "s" }
                ));
            }
            return;
        }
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
                     is kept; UPDATEFIELD evaluates the supported AcVar Date, Document summary, \
                     AnnotationScale, AcExpr and AcDiesel fields on demand (automatic update is \
                     not modeled)",
                    self.modeled_hosts, self.modeled_fields
                ),
            });
        }
        if self.modeled_other_hosts > 0 {
            let mut samples = self.sample_modeled_other.join(", ");
            if self.modeled_other_hosts > self.sample_modeled_other.len() {
                samples.push_str(&format!(
                    "; {} more host(s)",
                    self.modeled_other_hosts - self.sample_modeled_other.len()
                ));
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: FIELD_MODELED_CODE.to_string(),
                message: format!(
                    "{} TABLE-cell/ATTDEF/ATTRIB host(s) carry {} field object(s) ({samples}); \
                     their field definitions were imported into the field table and their cached \
                     display text is kept; UPDATEFIELD evaluates the supported AcVar \
                     Date/Document summary/AnnotationScale, AcExpr and AcDiesel fields on demand \
                     (automatic update is not modeled)",
                    self.modeled_other_hosts, self.modeled_other_fields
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
