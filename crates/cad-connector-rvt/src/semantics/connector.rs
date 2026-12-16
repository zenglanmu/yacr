#![allow(unused_imports, unused_macros)]
use super::*;

/// The connector id every RVT BIM row carries.
pub const CONNECTOR: &str = "rvt";
/// Feet per metre divider: Revit elevations are feet, the database stores metres.
pub(crate) const FEET_TO_METRES: f64 = 0.3048;
/// Reading losses, aggregated per stable diagnostic code.
///
/// A pure [`map_model`] cannot record diagnostics itself; the counters travel
/// with the result and [`RvtSemantics::record`] turns each non-zero one into
/// one `import.rvt.bim.*` diagnostic.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SemanticsCounts {
    /// Building elements whose `global_ids.elements[i]` entry was missing or
    /// unusable; `source.id` is `None` and `native_id` is the ElementId.
    pub source_id_missing: usize,
    /// Elements whose `storey_index` names no storey in `building_storeys`.
    pub storey_unresolved: usize,
    /// Elements with a Revit type but an element name that is not `Family:Type`,
    /// so no honest type name exists.
    pub type_name_missing: usize,
    /// `material_index` names no material, or the material has no name.
    pub material_unresolved: usize,
    /// Property values with no [`BimValue`] form (enumerated, list, unknown
    /// logical, non-finite real). Counted, never flattened.
    pub property_value_unsupported: usize,
    /// `IfcEntity::Aggregate` records whose parts were not grouped (Phase 3).
    pub aggregates_not_grouped: usize,
    /// The sum of those aggregates' `parts` lengths.
    pub aggregate_parts: usize,
    /// A row/property/string exceeded a `cad_db::BIM_*` budget and was dropped;
    /// every reference to a dropped definition is left `None`.
    pub budget_exceeded: usize,
}
/// The BIM result of one `IfcModel`, aligned to `model.entities`.
#[derive(Debug, Clone, Default)]
pub struct RvtSemantics {
    definitions: BimDefinitions,
    /// One entry per `model.entities` index: the element's BIM block, or `None`
    /// for a record that is not a geometry-bearing building element. The GLB's
    /// `extras.entityIndex` indexes straight into this vector.
    elements: Vec<Option<BimElement>>,
    counts: SemanticsCounts,
}
impl RvtSemantics {
    /// The BIM block of one `model.entities` index, if that record is a
    /// building element.
    ///
    /// `entity_index` is the GLB node's `extras.entityIndex`; `None` (no extras)
    /// resolves to `None`, never to a guessed element.
    pub fn element_for_index(&self, entity_index: Option<usize>) -> Option<&BimElement> {
        self.elements.get(entity_index?)?.as_ref()
    }

    /// Take the shared definition table for the builder (which owns it until
    /// `finish`).
    pub fn take_definitions(&mut self) -> BimDefinitions {
        std::mem::take(&mut self.definitions)
    }

    /// The shared definition table as mapped so far.
    pub fn definitions(&self) -> &BimDefinitions {
        &self.definitions
    }

    /// The counters, for diagnostics and contract tests.
    pub fn counts(&self) -> &SemanticsCounts {
        &self.counts
    }

    /// Whether the document holds no BIM data at all: no element got a BIM
    /// block and no definition row exists (a family metadata import has
    /// definitions but no elements, so it is not empty).
    pub fn is_empty(&self) -> bool {
        !self.elements.iter().any(Option::is_some) && self.definitions.is_empty()
    }

    /// Map family `PartAtom` metadata into definitions on this result
    /// (keeping any element blocks already mapped from the project model).
    pub(crate) fn add_family(&mut self, family: &crate::family::FamilyMetadata) {
        super::family::map_family(&mut self.definitions, &mut self.counts, family);
    }

    /// Definitions only, from one family's `PartAtom` metadata.
    pub fn from_family(family: &crate::family::FamilyMetadata) -> RvtSemantics {
        let mut semantics = RvtSemantics::default();
        semantics.add_family(family);
        semantics
    }

    /// Write every reading loss, and the status-ceiling note, onto the import's
    /// report channel.
    ///
    /// Counts are aggregated per stable code, the way the geometry lane reports
    /// its own drops, so a hostile file cannot turn one import into thousands of
    /// diagnostics. This never changes the geometry verdict: an RVT import is
    /// already `Partial` for preview geometry, and a document with no BIM gets
    /// no BIM diagnostic at all.
    pub(crate) fn record(&self, import: &mut MeshImport) {
        if self.is_empty() {
            return;
        }
        let counts = &self.counts;
        if counts.source_id_missing > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_SOURCE_ID_MISSING.into(),
                    message: format!(
                        "{} Revit building element(s) carry no IFC GlobalId in the export; their \
                         BIM source id is empty and only the Revit ElementId (native id) is \
                         stored, so they can be grouped only by their own EntityId",
                        counts.source_id_missing
                    ),
                },
                Some(format!(
                    "{} Revit element(s) had no GlobalId for their BIM source",
                    counts.source_id_missing
                )),
            );
        }
        if counts.storey_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_STOREY_UNRESOLVED.into(),
                    message: format!(
                        "{} Revit building element(s) name a storey index that is out of range \
                         for the exported storey list (or a storey with no name); their level is \
                         left empty rather than pointed at an invented storey",
                        counts.storey_unresolved
                    ),
                },
                Some(format!(
                    "{} Revit element(s) had an unresolvable storey",
                    counts.storey_unresolved
                )),
            );
        }
        if counts.type_name_missing > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_TYPE_NAME_MISSING.into(),
                    message: format!(
                        "{} Revit building element(s) have a type but a name that is not \
                         `Family:Type`; no type definition is created, because the type's name \
                         cannot be read without guessing",
                        counts.type_name_missing
                    ),
                },
                Some(format!(
                    "{} Revit type name(s) could not be read from the element name",
                    counts.type_name_missing
                )),
            );
        }
        if counts.material_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_MATERIAL_UNRESOLVED.into(),
                    message: format!(
                        "{} Revit building element(s) name a material index that is out of range \
                         or a material with no name; their material is left empty",
                        counts.material_unresolved
                    ),
                },
                Some(format!(
                    "{} Revit material reference(s) could not be resolved",
                    counts.material_unresolved
                )),
            );
        }
        if counts.property_value_unsupported > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED.into(),
                    message: format!(
                        "{} Revit property value(s) are enumerated, list-valued, an unknown \
                         logical or a non-finite real; the BIM value model cannot represent them, \
                         so they were counted and left out, not flattened into strings",
                        counts.property_value_unsupported
                    ),
                },
                Some(format!(
                    "{} Revit property value(s) had no BIM value representation",
                    counts.property_value_unsupported
                )),
            );
        }
        if counts.aggregates_not_grouped > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_AGGREGATE_PARTS_NOT_GROUPED.into(),
                    message: format!(
                        "{} Revit aggregate record(s) decompose elements into {} part(s) \
                         (`IfcEntity::Aggregate`); the parts stay as their own BIM elements \
                         (grouping is Phase 3, ADR-0042 D8)",
                        counts.aggregates_not_grouped, counts.aggregate_parts
                    ),
                },
                Some(format!(
                    "{} Revit aggregate(s) with {} part(s) were not grouped",
                    counts.aggregates_not_grouped, counts.aggregate_parts
                )),
            );
        }
        if counts.budget_exceeded > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_BUDGET_EXCEEDED.into(),
                    message: format!(
                        "{} RVT BIM row(s)/property(ies)/string(s) exceeded a cad-db BIM_* \
                         budget and were dropped; every element reference to a dropped \
                         definition is empty, so the document holds no dangling \
                         level/type/material reference",
                        counts.budget_exceeded
                    ),
                },
                Some(format!(
                    "{} RVT BIM row(s) exceeded a cad-db budget and were dropped",
                    counts.budget_exceeded
                )),
            );
        }
        import.record(
            Diagnostic {
                object: None,
                code: DIAG_BIM_UNVERIFIED.into(),
                message: "RVT BIM semantics (category/name/source/level/type/material/property \
                          sets) are read from rvt 0.29.0's IfcModel of the file (or, for a \
                          family, its PartAtom type table), not from the intermediate GLB; the \
                          mapping is a code contract — no real Revit project has been verified, \
                          and rvt's own output must not be used for measurement or coordination"
                    .into(),
            },
            None,
        );
    }
}
/// Map one exported [`IfcModel`] into shared definitions and per-element blocks.
pub fn map_model(model: &IfcModel) -> RvtSemantics {
    // `rvt` writes an element's own set as the element's `property_set` and
    // every further declared set as a later `ElementPropertySet` record; both
    // describe the same element and both belong in its `bim.psets`.
    let mut further_psets: BTreeMap<usize, Vec<&PropertySet>> = BTreeMap::new();
    for entity in &model.entities {
        if let IfcEntity::ElementPropertySet { element, set } = entity {
            further_psets.entry(*element).or_default().push(set);
        }
    }
    let mut semantics = RvtSemantics {
        definitions: BimDefinitions::new(),
        elements: Vec::with_capacity(model.entities.len()),
        counts: SemanticsCounts::default(),
    };
    for (index, entity) in model.entities.iter().enumerate() {
        semantics.elements.push(map_entity(
            index,
            entity,
            model,
            further_psets.get(&index).map(Vec::as_slice).unwrap_or(&[]),
            &mut semantics.definitions,
            &mut semantics.counts,
        ));
    }
    semantics
}
/// One `model.entities` entry: a BIM block for a building element, `None` for
/// every other variant (whose own BIM-relevant content is counted here).
pub(crate) fn map_entity(
    index: usize,
    entity: &IfcEntity,
    model: &IfcModel,
    further_psets: &[&PropertySet],
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
) -> Option<BimElement> {
    let IfcEntity::BuildingElement {
        ifc_type,
        name,
        type_guid,
        storey_index,
        material_index,
        property_set,
        ..
    } = entity
    else {
        if let IfcEntity::Aggregate { parts, .. } = entity {
            // ADR-0042 D8: the parts are elements of their own in this phase.
            counts.aggregates_not_grouped += 1;
            counts.aggregate_parts += parts.len();
        }
        return None;
    };

    let category = normalize_ifc_category(ifc_type);
    let name = bounded(name, counts);
    let global_id = model
        .global_ids
        .elements
        .get(&index)
        .and_then(|global_id| bounded(global_id, counts));
    if global_id.is_none() {
        counts.source_id_missing += 1;
    }
    let native_id = bounded_opt(type_guid.as_deref(), counts);
    let element_id = native_id.as_deref().and_then(|tag| tag.parse::<u32>().ok());

    let level = resolve_level(model, *storey_index, definitions, counts);
    let element_type = resolve_type(
        model,
        element_id,
        name.as_deref(),
        category.as_deref(),
        definitions,
        counts,
    );
    let material = resolve_material(model, *material_index, definitions, counts);

    let mut psets = Vec::new();
    if let Some(set) = property_set {
        if let Some(set) = convert_pset(set, counts) {
            psets.push(set);
        }
    }
    for set in further_psets {
        if psets.len() >= BIM_MAX_PSETS_PER_ELEMENT {
            counts.budget_exceeded += 1;
            continue;
        }
        if let Some(set) = convert_pset(set, counts) {
            psets.push(set);
        }
    }

    Some(BimElement {
        category,
        name,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            // The document's `Unique Document GUID` changes on every save
            // (upstream), so it is provenance at best and never an identity.
            document_id: None,
            id: global_id,
            native_id,
        },
        level,
        element_type,
        material,
        psets,
        evidence: BimEvidence::Declared,
    })
}

// ---------------------------------------------------------------------------
// Levels.
// ---------------------------------------------------------------------------
pub(crate) fn resolve_level(
    model: &IfcModel,
    storey_index: Option<usize>,
    definitions: &mut BimDefinitions,
    counts: &mut SemanticsCounts,
) -> Option<String> {
    let index = storey_index?;
    let Some(storey) = model.building_storeys.get(index) else {
        counts.storey_unresolved += 1;
        return None;
    };
    let Some(name) = bounded(&storey.name, counts) else {
        counts.storey_unresolved += 1;
        return None;
    };
    // A Level's own GlobalId is the only stable per-storey identity the export
    // carries; a file without one keeps the name as the key.
    let global_id = model
        .global_ids
        .storeys
        .get(&index)
        .and_then(|global_id| bounded(global_id, counts));
    let key = global_id.clone().unwrap_or_else(|| name.clone());
    let elevation = storey
        .elevation_feet
        .is_finite()
        .then_some(storey.elevation_feet * FEET_TO_METRES);

    let id = level_id(definitions, index, &key, elevation);
    if definitions.get(&id).is_some() {
        return Some(id);
    }
    let row = BimDefinition::Level {
        id: id.clone(),
        name,
        elevation,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: None,
            id: Some(key.to_string()),
            native_id: Some(index.to_string()),
        },
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, counts, row).then_some(id)
}
