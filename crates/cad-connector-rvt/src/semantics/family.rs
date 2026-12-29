//! Family `PartAtom` metadata -> shared BIM definition rows.
//!
//! Each named family type becomes one [`BimDefinition::Type`] row under
//! `type:rvt-family:<family>:<type>` (with a deterministic `#<index>` suffix
//! when that id is already taken). The row's psets carry what the `PartAtom`
//! declared:
//!
//! * `"Family"`: `Name`, `Categories`, and `OmniClass`/`Taxonomies` when present;
//! * `"Revit Type Parameters"`: one `BimValue::Text` per named parameter, with
//!   the value exactly as Revit printed it;
//! * `"Revit Type Parameter Metadata"`: `<name>.displayName`,
//!   `<name>.typeOfParameter`, `<name>.units`, `<name>.kind` for each non-empty
//!   metadata attribute.
//!
//! Every `cad_db::BIM_*` budget is respected through the same helpers the
//! project mapping uses; an over-budget row/property/string increments
//! [`SemanticsCounts::budget_exceeded`] instead of dropping silently or
//! panicking.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::family::{FamilyMetadata, FamilyParameter, FamilyType};

/// Map family metadata into `definitions`, accumulating loss counters.
pub(crate) fn map_family(
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
    family: &FamilyMetadata,
) {
    let Some(family_name) = bounded(&family.name, counts) else {
        // The family name is part of every row id and every pset; without a
        // budgeted name no row can be formed honestly.
        for _ in &family.types {
            counts.budget_exceeded += 1;
        }
        return;
    };
    // The first non-empty category or taxonomy label (falling back to the
    // taxonomy term) is the type's category. Categories are tried first so a
    // file that declares both keeps the existing category mapping unchanged.
    let category = family
        .categories
        .iter()
        .map(String::as_str)
        .chain(family.taxonomies.iter().flat_map(|taxonomy| {
            [
                (!taxonomy.label.trim().is_empty()).then_some(taxonomy.label.as_str()),
                Some(taxonomy.term.as_str()),
            ]
            .into_iter()
            .flatten()
        }))
        .find(|term| !term.trim().is_empty())
        .and_then(|term| bounded(term, counts));
    for (index, family_type) in family.types.iter().enumerate() {
        map_family_type(
            definitions,
            counts,
            family,
            &family_name,
            category.as_deref(),
            index,
            family_type,
        );
    }
}

fn map_family_type(
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
    family: &FamilyMetadata,
    family_name: &str,
    category: Option<&str>,
    index: usize,
    family_type: &FamilyType,
) {
    let Some(type_name) = bounded(&family_type.name, counts) else {
        return;
    };
    let base = format!("type:{CONNECTOR}-family:{family_name}:{type_name}");
    let Some(id) = family_type_id(definitions, &base, index, counts) else {
        return;
    };
    if id.len() > BIM_MAX_STRING_BYTES {
        counts.budget_exceeded += 1;
        return;
    }

    let mut psets = Vec::new();
    let family_pset = family_property_set(counts, family, family_name);
    if !family_pset.properties.is_empty() {
        psets.push(family_pset);
    }
    let parameters_pset = parameters_property_set(counts, family_type);
    if !parameters_pset.properties.is_empty() {
        psets.push(parameters_pset);
    }
    let metadata_pset = metadata_property_set(counts, family_type);
    if !metadata_pset.properties.is_empty() {
        psets.push(metadata_pset);
    }
    if psets.len() > BIM_MAX_PSETS_PER_ELEMENT {
        counts.budget_exceeded += psets.len() - BIM_MAX_PSETS_PER_ELEMENT;
        psets.truncate(BIM_MAX_PSETS_PER_ELEMENT);
    }

    let source_id = bounded(&format!("{family_name}:{type_name}"), counts);
    let row = BimDefinition::Type {
        id: id.clone(),
        name: type_name,
        class: Some("FamilyType".to_string()),
        category: category.map(str::to_string),
        psets,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: None,
            id: source_id,
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, counts, row);
}

/// `base`, or `base#<index>` (then higher deterministic suffixes) when the id
/// is already taken.
fn family_type_id(
    definitions: &BimDefinitions,
    base: &str,
    index: usize,
    counts: &mut SemanticsCounts,
) -> Option<String> {
    if definitions.get(base).is_none() {
        return Some(base.to_string());
    }
    counts.budget_exceeded += 1;
    let mut suffix = index;
    loop {
        let candidate = format!("{base}#{suffix}");
        if definitions.get(&candidate).is_none() {
            return Some(candidate);
        }
        suffix = suffix.checked_add(1)?;
    }
}

fn family_property_set(
    counts: &mut SemanticsCounts,
    family: &FamilyMetadata,
    family_name: &str,
) -> BimPropertySet {
    let mut properties = Vec::new();
    push_text(&mut properties, counts, "Name", family_name, false);
    if !family.categories.is_empty() {
        push_text(
            &mut properties,
            counts,
            "Categories",
            &family.categories.join(", "),
            false,
        );
    }
    if let Some(omniclass) = family.omniclass.as_deref() {
        push_text(&mut properties, counts, "OmniClass", omniclass, false);
    }
    if !family.taxonomies.is_empty() {
        let joined = family
            .taxonomies
            .iter()
            .map(|taxonomy| {
                if taxonomy.label.is_empty() {
                    taxonomy.term.clone()
                } else {
                    format!("{}: {}", taxonomy.term, taxonomy.label)
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
        push_text(&mut properties, counts, "Taxonomies", &joined, false);
    }
    BimPropertySet {
        name: "Family".to_string(),
        properties,
    }
}

fn parameters_property_set(
    counts: &mut SemanticsCounts,
    family_type: &FamilyType,
) -> BimPropertySet {
    let mut properties = Vec::new();
    for parameter in &family_type.parameters {
        let Some(name) = parameter_name(parameter) else {
            continue;
        };
        push_text(&mut properties, counts, name, &parameter.value, true);
    }
    BimPropertySet {
        name: "Revit Type Parameters".to_string(),
        properties,
    }
}

fn metadata_property_set(counts: &mut SemanticsCounts, family_type: &FamilyType) -> BimPropertySet {
    let mut properties = Vec::new();
    for parameter in &family_type.parameters {
        let Some(name) = parameter_name(parameter) else {
            continue;
        };
        for (suffix, value) in [
            ("displayName", parameter.display_name.as_deref()),
            ("typeOfParameter", parameter.type_of_parameter.as_deref()),
            ("units", parameter.units.as_deref()),
            ("kind", parameter.kind.as_deref()),
        ] {
            let Some(value) = value else {
                continue;
            };
            if value.trim().is_empty() {
                continue;
            }
            push_text(
                &mut properties,
                counts,
                &format!("{name}.{suffix}"),
                value,
                false,
            );
        }
    }
    BimPropertySet {
        name: "Revit Type Parameter Metadata".to_string(),
        properties,
    }
}

fn parameter_name(parameter: &FamilyParameter) -> Option<&str> {
    let name = parameter.name.trim();
    if !name.is_empty() {
        return Some(name);
    }
    let display_name = parameter.display_name.as_deref()?.trim();
    (!display_name.is_empty()).then_some(display_name)
}

/// Push one text property, respecting the per-set property and per-string
/// budgets. `allow_empty_value` is true for Revit-printed parameter values,
/// which may legitimately be blank.
fn push_text(
    properties: &mut Vec<BimProperty>,
    counts: &mut SemanticsCounts,
    name: &str,
    value: &str,
    allow_empty_value: bool,
) {
    if properties.len() >= BIM_MAX_PROPERTIES_PER_SET {
        counts.budget_exceeded += 1;
        return;
    }
    let Some(name) = bounded(name, counts) else {
        return;
    };
    // Keep a Revit-printed value verbatim; only non-value fields are trimmed.
    let stored = if allow_empty_value {
        value
    } else {
        value.trim()
    };
    if stored.is_empty() && !allow_empty_value {
        return;
    }
    if stored.len() > BIM_MAX_STRING_BYTES {
        counts.budget_exceeded += 1;
        return;
    }
    properties.push(BimProperty {
        name,
        value: BimValue::Text(stored.to_string()),
    });
}
