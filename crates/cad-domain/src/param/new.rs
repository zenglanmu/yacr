#![allow(unused_imports, unused_macros)]
use super::*;

impl ParamBindings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_entries(
        entries: impl IntoIterator<Item = (String, Expr)>,
    ) -> Result<Self, ParamError> {
        let mut bindings = Self::new();
        for (slot, expr) in entries {
            bindings.insert(slot, expr)?;
        }
        Ok(bindings)
    }

    pub fn insert(&mut self, slot: impl Into<String>, expr: Expr) -> Result<(), ParamError> {
        let slot = slot.into();
        if slot.trim().is_empty() {
            return Err(invalid("a parameter binding has an empty slot name"));
        }
        if slot.len() > PARAM_MAX_NAME_BYTES {
            return Err(invalid(format!(
                "binding slot {slot:?} is {} bytes, over the {PARAM_MAX_NAME_BYTES}-byte budget",
                slot.len()
            )));
        }
        expr.validate_shape()?;
        if !self.entries.contains_key(&slot) && self.entries.len() >= PARAM_MAX_BINDINGS {
            return Err(ParamError::new(
                PARAM_BUDGET_EXCEEDED,
                format!("an element may bind at most {PARAM_MAX_BINDINGS} slots"),
            ));
        }
        self.entries.insert(slot, expr);
        Ok(())
    }

    pub fn remove(&mut self, slot: &str) -> Option<Expr> {
        self.entries.remove(slot)
    }

    pub fn get(&self, slot: &str) -> Option<&Expr> {
        self.entries.get(slot)
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, &Expr)> {
        self.entries
            .iter()
            .map(|(slot, expr)| (slot.as_str(), expr))
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Resolve every bound slot against evaluated parameters.
    ///
    /// Unknown slots and kind mismatches are static failures (D6 first tier):
    /// the caller must refuse the whole commit instead of committing a partial
    /// binding.
    pub fn resolve(
        &self,
        type_key: &str,
        values: &ParamValues,
    ) -> Result<BTreeMap<String, f64>, ParamError> {
        let mut resolved = BTreeMap::new();
        for (slot, expr) in self.entries() {
            let spec = param_slot(type_key, slot).ok_or_else(|| {
                ParamError::new(
                    PARAM_UNKNOWN_SLOT,
                    format!("{type_key} does not register the slot {slot:?}"),
                )
            })?;
            let value = resolve(expr, spec.kind, values)?;
            resolved.insert(slot.to_string(), value);
        }
        Ok(resolved)
    }
}

// Table evaluation.
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Visit {
    Grey,
    Black,
}
/// Evaluate every parameter in dependency order (D5).
///
/// * A reference cycle is [`PARAM_CYCLE`] — including a row referencing itself.
/// * A dangling reference is [`PARAM_UNKNOWN_REFERENCE`].
/// * A reference chain deeper than [`PARAM_MAX_REF_CHAIN`] is a budget refusal
///   rather than a stack overflow.
///
/// The result is deterministic: the traversal starts from ascending sequences
/// and each row's expression is a pure function of the values it references.
pub fn evaluate_table(table: &ParamTable) -> Result<ParamValues, ParamError> {
    let mut values = ParamValues::default();
    let mut state: BTreeMap<ParamSeq, Visit> = BTreeMap::new();
    for seq in table.seqs() {
        visit(seq, table, &mut values, &mut state, 0)?;
    }
    Ok(values)
}
pub(crate) fn visit(
    seq: ParamSeq,
    table: &ParamTable,
    values: &mut ParamValues,
    state: &mut BTreeMap<ParamSeq, Visit>,
    depth: usize,
) -> Result<ParamValue, ParamError> {
    if let Some(Visit::Black) = state.get(&seq) {
        return values.get(seq).ok_or_else(|| unknown_reference(seq));
    }
    if let Some(Visit::Grey) = state.get(&seq) {
        return Err(ParamError::new(
            PARAM_CYCLE,
            format!("parameter sequence {} is part of a reference cycle", seq.0),
        ));
    }
    if depth > PARAM_MAX_REF_CHAIN {
        return Err(ParamError::new(
            PARAM_BUDGET_EXCEEDED,
            format!(
                "the reference chain exceeded {PARAM_MAX_REF_CHAIN} links at sequence {}",
                seq.0
            ),
        ));
    }
    let row = table
        .get(seq)
        .ok_or_else(|| unknown_reference(seq))?
        .clone();
    state.insert(seq, Visit::Grey);
    // Evaluate references first so `values` is complete for `resolve`.
    let mut refs = BTreeSet::new();
    row.expr.references(&mut refs);
    for referenced in refs {
        visit(referenced, table, values, state, depth + 1)?;
    }
    let value = resolve(&row.expr, row.kind, values)?;
    let evaluated = ParamValue {
        value,
        kind: row.kind,
    };
    values.entries.insert(seq, evaluated);
    state.insert(seq, Visit::Black);
    Ok(evaluated)
}
/// The parameters transitively affected by `changed` (including `changed`).
///
/// Used to bound a commit to the reference closure instead of re-evaluating the
/// document. Deterministic (ascending sequences).
pub fn affected_params(table: &ParamTable, changed: &BTreeSet<ParamSeq>) -> BTreeSet<ParamSeq> {
    let mut reverse: BTreeMap<ParamSeq, BTreeSet<ParamSeq>> = BTreeMap::new();
    for row in table.rows() {
        let mut refs = BTreeSet::new();
        row.expr.references(&mut refs);
        for referenced in refs {
            reverse.entry(referenced).or_default().insert(row.seq);
        }
    }
    let mut affected = changed.clone();
    let mut frontier: Vec<ParamSeq> = changed.iter().copied().collect();
    while let Some(seq) = frontier.pop() {
        if let Some(dependents) = reverse.get(&seq) {
            for dependent in dependents {
                if affected.insert(*dependent) {
                    frontier.push(*dependent);
                }
            }
        }
    }
    affected
}
/// The elements whose bindings reference any affected parameter.
///
/// `directly_changed` names elements whose binding block itself changed; they
/// are always included. Exceeding [`PARAM_MAX_AFFECTED`] is a refusal, never a
/// partial evaluation.
pub fn affected_entities(
    bindings: &BTreeMap<EntityId, ParamBindings>,
    affected: &BTreeSet<ParamSeq>,
    directly_changed: &BTreeSet<EntityId>,
) -> Result<BTreeSet<EntityId>, ParamError> {
    let mut entities: BTreeSet<EntityId> = directly_changed.clone();
    for (id, binding) in bindings {
        if entities.contains(id) {
            continue;
        }
        let mut refs = BTreeSet::new();
        for (_, expr) in binding.entries() {
            expr.references(&mut refs);
        }
        if refs.iter().any(|seq| affected.contains(seq)) {
            entities.insert(*id);
        }
        if entities.len() > PARAM_MAX_AFFECTED {
            return Err(ParamError::new(
                PARAM_BUDGET_EXCEEDED,
                format!("the parameter closure exceeds {PARAM_MAX_AFFECTED} elements"),
            ));
        }
    }
    Ok(entities)
}
