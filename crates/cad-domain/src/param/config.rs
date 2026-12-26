//! Named parameter configurations: sparse overrides and suppression (ADR-0043
//! P1).
//!
//! A configuration is a **named overlay** on the document's base parameter
//! table, never a second authority:
//!
//! * `overrides` maps a base `seq` to a replacement expression (the row's name,
//!   kind and unit stay the base row's);
//! * `suppressed` removes base sequences from the effective table;
//! * `parent` names another configuration whose overrides/suppression are
//!   applied first (child wins).
//! * `description` is free-form metadata saved with the configuration; it never
//!   affects evaluation, overrides, suppression or the active selection.
//!
//! Resolving the active configuration produces a plain [`ParamTable`], so the
//! evaluator, the slot bindings and every caller keep using the same pure
//! functions. The **base** table remains the authoritative stored data; an
//! overlay is derived and is never written back.
//!
//! # Suppression semantics (declared, not inferred)
//!
//! A suppressed parameter is absent from the effective table. Therefore:
//!
//! * another parameter that references it makes the configuration invalid
//!   (`param.unknown_reference`) — a configuration cannot silently change an
//!   expression's meaning;
//! * an **element binding** that references it is not a configuration error: the
//!   element is blocked (`param.suppressed`) and keeps its last-good geometry,
//!   exactly like a geometry-construction failure (D6 second tier).
//!
//! This mirrors SolidWorks' "suppressed feature produces no new geometry"
//! without pretending the binding never existed.

use std::collections::{BTreeMap, BTreeSet};

use super::{evaluate_table, Expr, ParamError, ParamRow, ParamSeq, ParamTable};

/// Two configurations form a parent cycle.
pub const PARAM_CONFIG_CYCLE: &str = "param.config_cycle";
/// A configuration or parent name does not exist.
pub const PARAM_UNKNOWN_CONFIG: &str = "param.unknown_config";
/// The active configuration overrides or suppresses the parameter a value edit
/// targets; editing the base row would not change the derived value.
pub const PARAM_CONFIG_OVERRIDE: &str = "param.config_override";
/// An element binding references a suppressed parameter; the element keeps its
/// last-good geometry (second tier, like `param.blocked`).
pub const PARAM_SUPPRESSED: &str = "param.suppressed";
/// A configuration cannot be deleted while it is the active selection.
pub const PARAM_CONFIG_ACTIVE: &str = "param.config_active";
/// A configuration cannot be deleted while another configuration names it as
/// its parent.
pub const PARAM_CONFIG_HAS_CHILDREN: &str = "param.config_has_children";
/// A configuration description is malformed: it carries a control character or
/// exceeds the UTF-8 byte budget. Free-form metadata, never an evaluation input.
pub const PARAM_CONFIG_DESCRIPTION: &str = "param.config_description";
/// Most UTF-8 bytes a configuration description may occupy.
pub const PARAM_MAX_CONFIG_DESCRIPTION_BYTES: usize = 256;

/// One named configuration overlay.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamConfig {
    pub name: String,
    pub parent: Option<String>,
    /// Free-form description (missing/empty means "no description").
    pub description: String,
    pub overrides: BTreeMap<ParamSeq, Expr>,
    pub suppressed: BTreeSet<ParamSeq>,
}

impl ParamConfig {
    pub fn new(name: impl Into<String>) -> Result<Self, ParamError> {
        let name = name.into();
        validate_name(&name)?;
        Ok(Self {
            name,
            parent: None,
            description: String::new(),
            overrides: BTreeMap::new(),
            suppressed: BTreeSet::new(),
        })
    }

    pub fn with_parent(mut self, parent: impl Into<String>) -> Result<Self, ParamError> {
        let parent = parent.into();
        validate_name(&parent)?;
        self.parent = Some(parent);
        Ok(self)
    }

    /// Replace this configuration's parent link; `None` clears it.
    ///
    /// The parent name follows the same token rules as
    /// [`ParamConfig::with_parent`] (non-empty, within the byte budget,
    /// `param.invalid_value` otherwise). Naming the configuration itself is
    /// refused with [`PARAM_CONFIG_CYCLE`]: the link would make the row its own
    /// ancestor, which the table's validation would reject anyway. Whether the
    /// parent exists and whether a longer parent chain closes a loop are
    /// table-level checks ([`ParamConfigTable::validate`]); this setter never
    /// inspects other rows.
    ///
    /// On a refusal the stored parent is left untouched.
    pub fn set_parent(&mut self, parent: Option<String>) -> Result<(), ParamError> {
        if let Some(parent) = &parent {
            validate_name(parent)?;
            if parent == &self.name {
                return Err(ParamError::new(
                    PARAM_CONFIG_CYCLE,
                    format!("configuration {:?} is part of a parent cycle", self.name),
                ));
            }
        }
        self.parent = parent;
        Ok(())
    }

    /// Replace the stored description; surrounding whitespace is trimmed and an
    /// empty text clears it.
    ///
    /// A description is metadata and never changes evaluation. A control
    /// character (newline, tab, …) is refused before trimming, so a multi-line
    /// value cannot slip in through surrounding whitespace; the trimmed UTF-8
    /// byte length is capped at [`PARAM_MAX_CONFIG_DESCRIPTION_BYTES`]. Both
    /// refusals carry [`PARAM_CONFIG_DESCRIPTION`].
    pub fn set_description(&mut self, text: &str) -> Result<(), ParamError> {
        if text.chars().any(char::is_control) {
            return Err(ParamError::new(
                PARAM_CONFIG_DESCRIPTION,
                "a configuration description must not contain control characters",
            ));
        }
        let trimmed = text.trim();
        validate_description(trimmed)?;
        self.description = trimmed.to_string();
        Ok(())
    }

    pub fn set_override(&mut self, seq: ParamSeq, expr: Expr) -> Result<(), ParamError> {
        expr.validate_shape()?;
        self.overrides.insert(seq, expr);
        Ok(())
    }

    /// Remove the stored override for `seq`.
    ///
    /// Returns `true` when an override was removed and `false` when the
    /// configuration carried none for that sequence (a no-op, never an error).
    /// Whether `seq` names a base row is a table-level check
    /// ([`ParamConfig::validate`]), not a property of this setter.
    pub fn clear_override(&mut self, seq: ParamSeq) -> bool {
        self.overrides.remove(&seq).is_some()
    }

    /// Mark `seq` as suppressed in this configuration.
    ///
    /// Suppressing an already suppressed sequence is a no-op. An override
    /// stored for the same sequence is **kept**: the two entries coexist and
    /// [`resolve_active`] lets suppression win within one configuration (the
    /// sequence leaves the effective table). Calling [`ParamConfig::unsuppress`]
    /// later makes that stored override effective again; clearing the override
    /// while the suppression remains leaves the sequence suppressed.
    pub fn suppress(&mut self, seq: ParamSeq) {
        self.suppressed.insert(seq);
    }

    /// Remove the stored suppression for `seq`.
    ///
    /// Returns `true` when a suppression was removed and `false` when the
    /// configuration did not suppress that sequence (a no-op, never an error).
    /// Overrides are untouched: a configuration that both overrides and
    /// suppresses `seq` keeps its override stored, and after this call the
    /// override becomes effective again. Whether `seq` names a base row is a
    /// table-level check ([`ParamConfig::validate`]), not a property of this
    /// setter.
    pub fn unsuppress(&mut self, seq: ParamSeq) -> bool {
        self.suppressed.remove(&seq)
    }

    /// Structural validation against the base table (parent existence is a
    /// table-level check; this checks names and expression shapes).
    pub fn validate(&self, base: &ParamTable) -> Result<(), ParamError> {
        validate_name(&self.name)?;
        validate_description(&self.description)?;
        if let Some(parent) = &self.parent {
            validate_name(parent)?;
        }
        for (seq, expr) in &self.overrides {
            expr.validate_shape()?;
            if base.get(*seq).is_none() {
                return Err(ParamError::new(
                    super::PARAM_UNKNOWN_REFERENCE,
                    format!(
                        "configuration {:?} overrides parameter sequence {}, which does not exist",
                        self.name, seq.0
                    ),
                ));
            }
        }
        for seq in &self.suppressed {
            if base.get(*seq).is_none() {
                return Err(ParamError::new(
                    super::PARAM_UNKNOWN_REFERENCE,
                    format!(
                        "configuration {:?} suppresses parameter sequence {}, which does not exist",
                        self.name, seq.0
                    ),
                ));
            }
        }
        Ok(())
    }
}

fn validate_description(text: &str) -> Result<(), ParamError> {
    if text.chars().any(char::is_control) {
        return Err(ParamError::new(
            PARAM_CONFIG_DESCRIPTION,
            "a configuration description must not contain control characters",
        ));
    }
    if text.len() > PARAM_MAX_CONFIG_DESCRIPTION_BYTES {
        return Err(ParamError::new(
            PARAM_CONFIG_DESCRIPTION,
            format!(
                "configuration description is {} bytes, over the \
                 {PARAM_MAX_CONFIG_DESCRIPTION_BYTES}-byte budget",
                text.len()
            ),
        ));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<(), ParamError> {
    if name.trim().is_empty() {
        return Err(super::ParamError::new(
            super::PARAM_INVALID_VALUE,
            "a configuration name must not be empty",
        ));
    }
    if name.len() > super::PARAM_MAX_NAME_BYTES {
        return Err(super::ParamError::new(
            super::PARAM_INVALID_VALUE,
            format!(
                "configuration name is {} bytes, over the {}-byte budget",
                name.len(),
                super::PARAM_MAX_NAME_BYTES
            ),
        ));
    }
    Ok(())
}

/// Every configuration of one document, unique by name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamConfigTable {
    rows: BTreeMap<String, ParamConfig>,
}

impl ParamConfigTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, config: ParamConfig) -> Result<(), ParamError> {
        if self.rows.contains_key(&config.name) {
            return Err(ParamError::new(
                super::PARAM_DUPLICATE_NAME,
                format!("configuration {:?} already exists", config.name),
            ));
        }
        validate_name(&config.name)?;
        self.rows.insert(config.name.clone(), config);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&ParamConfig> {
        self.rows.get(name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut ParamConfig> {
        self.rows.get_mut(name)
    }

    pub fn remove(&mut self, name: &str) -> Option<ParamConfig> {
        self.rows.remove(name)
    }

    /// Rename one configuration and every child that names it as its parent.
    ///
    /// The new name is validated before anything mutates: an unknown `old`
    /// (`param.unknown_config`), a duplicate/empty `next`
    /// (`param.duplicate_name` / `param.invalid_value`) refuses the call and
    /// leaves the table exactly as it was. Renaming to the stored spelling is a
    /// no-op. Overrides and suppression are preserved, and the parent links of
    /// descendants follow the rename so the table never carries a dangling
    /// parent on success.
    pub fn rename(&mut self, old: &str, next: &str) -> Result<(), ParamError> {
        if !self.rows.contains_key(old) {
            return Err(ParamError::new(
                PARAM_UNKNOWN_CONFIG,
                format!("configuration {old:?} does not exist"),
            ));
        }
        // Renaming to the stored spelling is a no-op, not a duplicate: the row
        // already owns the name the caller asked for.
        if old == next {
            return Ok(());
        }
        // `ParamConfig::new` validates emptiness and the byte budget; the map
        // lookup refuses a name another row already owns.
        ParamConfig::new(next)?;
        if self.rows.contains_key(next) {
            return Err(ParamError::new(
                super::PARAM_DUPLICATE_NAME,
                format!("configuration {next:?} already exists"),
            ));
        }
        let mut config = self
            .rows
            .remove(old)
            .expect("the presence check above guarantees the row");
        config.name = next.to_string();
        self.rows.insert(next.to_string(), config);
        for row in self.rows.values_mut() {
            if row.parent.as_deref() == Some(old) {
                row.parent = Some(next.to_string());
            }
        }
        Ok(())
    }

    pub fn rows(&self) -> impl Iterator<Item = &ParamConfig> {
        self.rows.values()
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.rows.keys().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Validate every row against the base table and every parent link.
    pub fn validate(&self, base: &ParamTable) -> Result<(), ParamError> {
        for config in self.rows.values() {
            config.validate(base)?;
            if let Some(parent) = &config.parent {
                if !self.rows.contains_key(parent) {
                    return Err(ParamError::new(
                        PARAM_UNKNOWN_CONFIG,
                        format!(
                            "configuration {:?} names unknown parent {parent:?}",
                            config.name
                        ),
                    ));
                }
            }
        }
        // Cycle detection is part of validation, not only of resolution: an
        // unused cycle must still be refused when the table is written.
        for name in self.rows.keys() {
            self.chain(name)?;
        }
        Ok(())
    }

    /// The parent-first chain ending at `name`; a cycle is refused.
    fn chain(&self, name: &str) -> Result<Vec<&ParamConfig>, ParamError> {
        let mut chain = Vec::new();
        let mut seen = BTreeSet::new();
        let mut cursor = Some(name);
        while let Some(current) = cursor {
            if !seen.insert(current.to_string()) {
                return Err(ParamError::new(
                    PARAM_CONFIG_CYCLE,
                    format!("configuration {current:?} is part of a parent cycle"),
                ));
            }
            let config = self.rows.get(current).ok_or_else(|| {
                ParamError::new(
                    PARAM_UNKNOWN_CONFIG,
                    format!("configuration {current:?} does not exist"),
                )
            })?;
            chain.push(config);
            cursor = config.parent.as_deref();
        }
        chain.reverse();
        Ok(chain)
    }
}

/// How the active configuration relates to the base table.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigStatus {
    pub name: Option<String>,
    /// Base sequences that keep their base expression.
    pub inherited: BTreeSet<ParamSeq>,
    /// Base sequences whose expression the active chain replaces.
    pub overridden: BTreeSet<ParamSeq>,
    /// Base sequences the active chain removes.
    pub suppressed: BTreeSet<ParamSeq>,
}

/// Resolve the effective parameter table for one active configuration.
///
/// `active == None` returns a clone of the base table and an empty status (no
/// configuration is applied). A missing name, a parent cycle, an invalid
/// override or a suppression that breaks another expression is refused.
pub fn resolve_active(
    base: &ParamTable,
    configs: &ParamConfigTable,
    active: Option<&str>,
) -> Result<(ParamTable, ConfigStatus), ParamError> {
    let Some(active) = active else {
        return Ok((base.clone(), ConfigStatus::default()));
    };
    let chain = configs.chain(active)?;
    let mut effective = base.clone();
    let mut status = ConfigStatus {
        name: Some(active.to_string()),
        inherited: base.seqs().collect(),
        ..ConfigStatus::default()
    };
    for config in &chain {
        for (seq, expr) in &config.overrides {
            let row = base.get(*seq).ok_or_else(|| {
                ParamError::new(
                    super::PARAM_UNKNOWN_REFERENCE,
                    format!(
                        "configuration {:?} overrides missing parameter {}",
                        config.name, seq.0
                    ),
                )
            })?;
            let replacement = ParamRow {
                seq: row.seq,
                name: row.name.clone(),
                kind: row.kind,
                unit: row.unit,
                expr: expr.clone(),
            };
            effective.insert(replacement)?;
            status.overridden.insert(*seq);
            // A child override **re-enables** a sequence its parent suppressed:
            // the effective table has the row, so the status must not still call
            // it suppressed (the host list and the value-edit gate both read it).
            status.suppressed.remove(seq);
            status.inherited.remove(seq);
        }
        for seq in &config.suppressed {
            effective.remove(*seq);
            status.overridden.remove(seq);
            status.inherited.remove(seq);
            status.suppressed.insert(*seq);
        }
    }
    // The effective table must still be a DAG with resolvable references and
    // matching kinds; this is the configuration's static gate.
    evaluate_table(&effective)?;
    Ok((effective, status))
}

#[cfg(test)]
mod tests;
