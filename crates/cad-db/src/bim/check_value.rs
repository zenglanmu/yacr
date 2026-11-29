#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn check_value(what: &str, value: &BimValue) -> Result<(), BimError> {
    match value {
        // A text value may legitimately be empty; only its length is bounded.
        BimValue::Text(text) => check_text(&format!("{what}.value"), text, true),
        BimValue::Real {
            value,
            ifc_type,
            unit,
        } => {
            if !value.is_finite() {
                return Err(BimError::invalid(format!(
                    "{what}.value: a real property must be finite"
                )));
            }
            check_opt_text(&format!("{what}.ifc_type"), ifc_type.as_ref())?;
            check_opt_text(&format!("{what}.unit"), unit.as_ref())
        }
        BimValue::Integer(_) | BimValue::Bool(_) | BimValue::Null => Ok(()),
    }
}
/// Check one element's own shape and per-element budgets (no cross-references).
pub fn validate_element(element: &BimElement) -> Result<(), BimError> {
    check_opt_text("bim.category", element.category.as_ref())?;
    check_opt_text("bim.name", element.name.as_ref())?;
    check_source("bim", &element.source)?;
    check_opt_text("bim.level", element.level.as_ref())?;
    check_opt_text("bim.type", element.element_type.as_ref())?;
    check_opt_text("bim.material", element.material.as_ref())?;
    check_psets("bim", &element.psets)
}
/// Check one definition row's own shape and budgets (no cross-references).
pub fn validate_definition(row: &BimDefinition) -> Result<(), BimError> {
    let kind = row.kind();
    let id = row.id();
    check_text("definition.id", id, false)?;
    if !id.starts_with(kind.id_prefix()) || id.len() == kind.id_prefix().len() {
        return Err(BimError::invalid(format!(
            "definition.id: {id:?} does not name a {} definition (expected {}{{…}})",
            kind.as_str(),
            kind.id_prefix()
        )));
    }
    match row {
        BimDefinition::Level {
            name,
            elevation,
            source,
            ..
        } => {
            check_text("level.name", name, false)?;
            if let Some(elevation) = elevation {
                if !elevation.is_finite() {
                    return Err(BimError::invalid(
                        "level.elevation: a level elevation must be finite",
                    ));
                }
            }
            check_source("level", source)
        }
        BimDefinition::Type {
            name,
            class,
            category,
            psets,
            source,
            ..
        } => {
            check_text("type.name", name, false)?;
            check_opt_text("type.class", class.as_ref())?;
            check_opt_text("type.category", category.as_ref())?;
            check_psets("type", psets)?;
            check_source("type", source)
        }
        BimDefinition::Material { name, source, .. } => {
            check_text("material.name", name, false)?;
            check_source("material", source)
        }
    }
}
/// Check a whole document's BIM state: budgets, shapes and element references.
///
/// This is the builder's `finish()` gate. A reference to a missing definition
/// (or to one of the wrong kind) is [`BIM_DANGLING_REFERENCE`]: the element would
/// otherwise name a level that does not exist, which no reader can repair.
pub fn validate(
    definitions: &BimDefinitions,
    elements: &BTreeMap<EntityId, BimElement>,
) -> Result<(), BimError> {
    if definitions.len() > BIM_MAX_DEFINITIONS {
        return Err(BimError::budget(format!(
            "{} definition rows exceeds the {BIM_MAX_DEFINITIONS} budget",
            definitions.len()
        )));
    }
    for row in definitions.iter() {
        validate_definition(row)?;
    }
    let encoded = crate::snapshot::bim::definitions_encoded_len(definitions)
        .map_err(|error| BimError::invalid(error.detail))?;
    if encoded > BIM_MAX_DEFINITION_BYTES {
        return Err(BimError::budget(format!(
            "the definition table encodes to {encoded} bytes, over the \
             {BIM_MAX_DEFINITION_BYTES}-byte budget"
        )));
    }
    for (entity, element) in elements {
        validate_element(element)?;
        for (field, reference, expected) in [
            ("level", element.level.as_deref(), BimDefinitionKind::Level),
            (
                "type",
                element.element_type.as_deref(),
                BimDefinitionKind::Type,
            ),
            (
                "material",
                element.material.as_deref(),
                BimDefinitionKind::Material,
            ),
        ] {
            let Some(reference) = reference else {
                continue;
            };
            match definitions.get(reference) {
                Some(row) if row.kind() == expected => {}
                Some(row) => {
                    return Err(BimError::dangling(format!(
                        "entity {} {field} {reference:?} names a {} definition, not a {}",
                        entity.0,
                        row.kind().as_str(),
                        expected.as_str()
                    )))
                }
                None => {
                    return Err(BimError::dangling(format!(
                        "entity {} {field} {reference:?} is not in tables/bim-definitions.json",
                        entity.0
                    )))
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Builder path.
//
// These two methods live here, not in `builder.rs`, because that file is at the
// 1000-line gate (ADR-0042 risk 6): the builder exposes its `database`/`errors`
// fields crate-wide and this module owns the BIM side of the import contract.
// ---------------------------------------------------------------------------
impl crate::DrawingDatabaseBuilder {
    /// Record one element's BIM data (ADR-0042 D2).
    ///
    /// The entity must already have been inserted (mirroring
    /// [`Self::set_entity_render_attributes`]): BIM data for an id no element row
    /// owns could never be written, and dropping it would be a silent loss.
    ///
    /// Cross-references (`level`/`type`/`material`) are checked at
    /// [`Self::finish`], so an importer may set elements before or after the
    /// definition table; only the finished document must be consistent.
    pub fn set_entity_bim(
        &mut self,
        id: cad_domain::EntityId,
        bim: BimElement,
    ) -> cad_domain::CadResult<()> {
        if !self.database.entities.contains_key(&id) {
            return Err(cad_domain::CadError::InvalidInput(format!(
                "{BIM_INVALID}: bim for unknown entity {id:?}"
            )));
        }
        validate_element(&bim).map_err(to_cad_error)?;
        self.database.bim_elements.insert(id, bim);
        Ok(())
    }

    /// Replace the shared BIM definition table (ADR-0042 D3).
    ///
    /// Every row is shape-checked here; the count/encoded-size budgets and the
    /// element references are checked once at [`Self::finish`], where the whole
    /// document exists. Nothing is truncated: an over-budget table is refused.
    pub fn set_bim_definitions(
        &mut self,
        definitions: BimDefinitions,
    ) -> cad_domain::CadResult<()> {
        for row in &definitions {
            validate_definition(row).map_err(to_cad_error)?;
        }
        self.database.bim_definitions = definitions;
        Ok(())
    }
}
/// Check a whole document's BIM state, including the relation table.
///
/// The builder's `finish()` gate calls this. It is a thin composition so the
/// call site in `builder.rs` (a file at the 1000-line gate) stays one line.
pub fn validate_all(database: &crate::DrawingDatabase) -> Result<(), BimError> {
    validate(&database.bim_definitions, &database.bim_elements)?;
    relations::validate_relations(&database.bim_relations)
}
pub(crate) fn to_cad_error(error: BimError) -> cad_domain::CadError {
    cad_domain::CadError::InvalidInput(error.to_string())
}
