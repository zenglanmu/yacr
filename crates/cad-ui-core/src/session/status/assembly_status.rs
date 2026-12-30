//! The document assembly projection (`cad_status.assemblies[]`).

use serde::Serialize;

/// One native assembly record (`cad_status.assemblies[]`).
///
/// Projected read-only from the document's `assembly` category BIM elements in
/// ascending `EntityId` order. `name` is the stored `Identity Data/Name` text
/// with the BIM `name` as fallback; `member_count` is the stored
/// `Assembly Data/MemberCount` integer with the decimal ids of
/// `Assembly Data/Members` as fallback and `0` as the last-resort safe
/// default. A row with no non-empty stored name is skipped rather than
/// invented (malformed rows are filtered; the wire carries no count for them).
/// The block is always an array: empty without a document or when the document
/// stores no assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadAssemblyStatus {
    /// The stored assembly name (verbatim).
    pub name: String,
    /// The stored member count (`0` when the row carries a usable count).
    pub member_count: u64,
}

impl CadAssemblyStatus {
    /// Project every `assembly` category BIM element in ascending `EntityId`
    /// order. Read-only; no row is fabricated and no invalid count is trusted.
    pub(crate) fn from_database(database: &cad_db::DrawingDatabase) -> Vec<Self> {
        let mut rows: Vec<(cad_domain::EntityId, Self)> = database
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some("assembly"))
            .filter_map(|(id, element)| {
                let name = assembly_name(element)?;
                Some((
                    *id,
                    Self {
                        name,
                        member_count: assembly_member_count(element),
                    },
                ))
            })
            .collect();
        rows.sort_by_key(|(id, _)| *id);
        rows.into_iter().map(|(_, row)| row).collect()
    }
}

/// The stored display name: `Identity Data/Name` first, then the BIM `name`.
fn assembly_name(element: &cad_db::BimElement) -> Option<String> {
    if let Some(name) = element.pset_text("Identity Data", "Name") {
        if !name.is_empty() {
            return Some(name.to_string());
        }
    }
    element
        .name
        .as_deref()
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}

/// The stored member count: a non-negative `MemberCount` `Integer` wins; else
/// the decimal member ids in the `Members` list; else the safe default `0`.
fn assembly_member_count(element: &cad_db::BimElement) -> u64 {
    if let Some(cad_db::BimValue::Integer(value)) =
        element.pset_value("Assembly Data", "MemberCount")
    {
        if *value >= 0 {
            return *value as u64;
        }
    }
    element
        .pset_text("Assembly Data", "Members")
        .map(|members| {
            members
                .split(',')
                .filter(|token| token.trim().parse::<u128>().is_ok())
                .count() as u64
        })
        .unwrap_or(0)
}
