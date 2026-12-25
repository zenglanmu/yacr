//! Tier predicate for persisted configuration descriptions (`.ymodel` minor 82).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The writer omits an empty description, so a row carrying a non-empty
//! `description` string is the only evidence of the tier.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any configuration row carries a non-empty `description`
    /// (`tables/configurations.json`, minor 82).
    pub fn has_config_descriptions(&self) -> bool {
        self.tables
            .get(TableKind::Configurations)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    row.get("description")
                        .and_then(|value| value.as_str())
                        .is_some_and(|text| !text.is_empty())
                })
            })
    }
}
