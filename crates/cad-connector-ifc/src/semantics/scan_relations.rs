#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn scan_relations(content: &[u8], decoder: &mut EntityDecoder<'_>) -> Relations {
    let mut relations = Relations::default();
    let mut scanner = EntityScanner::new(content);
    while let Some((id, type_name, start, end)) = scanner.next_entity() {
        if !is_wanted_relation(type_name) {
            continue;
        }
        let Ok(entity) = decoder.decode_at_with_id(id, start, end) else {
            continue;
        };
        match entity.ifc_type.as_str() {
            "IFCRELAGGREGATES" => {
                let parent = entity.get_ref(slot::IfcRelAggregates::RELATING_OBJECT.index());
                let children = entity.get_refs(slot::IfcRelAggregates::RELATED_OBJECTS.index());
                if let (Some(parent), Some(children)) = (parent, children) {
                    // Store child -> parent: the level walk goes up from the
                    // product (or its containing space) to a storey.
                    for child in children {
                        relations.ancestors.entry(child).or_default().push(parent);
                    }
                }
            }
            "IFCRELCONTAINEDINSPATIALSTRUCTURE" => {
                let structure = entity
                    .get_ref(slot::IfcRelContainedInSpatialStructure::RELATING_STRUCTURE.index());
                let elements = entity
                    .get_refs(slot::IfcRelContainedInSpatialStructure::RELATED_ELEMENTS.index());
                if let (Some(structure), Some(elements)) = (structure, elements) {
                    for element in elements {
                        // The first containment wins: a second relation for one
                        // element is malformed, and picking the file's first is
                        // deterministic (never a silent merge of two levels).
                        relations.containment.entry(element).or_insert(structure);
                        // The upward walk also needs this edge: a wall contained
                        // in an IfcSpace must still reach the space's own storey.
                        relations
                            .ancestors
                            .entry(element)
                            .or_default()
                            .push(structure);
                    }
                }
            }
            "IFCRELDEFINESBYTYPE" => {
                let relating = entity.get_ref(slot::IfcRelDefinesByType::RELATING_TYPE.index());
                let objects = entity.get_refs(slot::IfcRelDefinesByType::RELATED_OBJECTS.index());
                if let (Some(relating), Some(objects)) = (relating, objects) {
                    for object in objects {
                        relations.types.entry(object).or_insert(relating);
                    }
                }
            }
            "IFCRELDEFINESBYPROPERTIES" => {
                let definitions = entity.get_refs(
                    slot::IfcRelDefinesByProperties::RELATING_PROPERTY_DEFINITION.index(),
                );
                let objects =
                    entity.get_refs(slot::IfcRelDefinesByProperties::RELATED_OBJECTS.index());
                if let (Some(definitions), Some(objects)) = (definitions, objects) {
                    for object in objects {
                        relations
                            .properties
                            .entry(object)
                            .or_default()
                            .extend(definitions.iter().copied());
                    }
                }
            }
            "IFCRELASSOCIATESMATERIAL" => {
                let material =
                    entity.get_ref(slot::IfcRelAssociatesMaterial::RELATING_MATERIAL.index());
                let objects =
                    entity.get_refs(slot::IfcRelAssociatesMaterial::RELATED_OBJECTS.index());
                if let (Some(material), Some(objects)) = (material, objects) {
                    for object in objects {
                        relations.materials.entry(object).or_insert(material);
                    }
                }
            }
            _ => {}
        }
    }
    relations
}
/// The one cheap gate before decoding: only these keywords carry BIM relations.
pub(crate) fn is_wanted_relation(type_name: &str) -> bool {
    type_name.eq_ignore_ascii_case("IFCRELAGGREGATES")
        || type_name.eq_ignore_ascii_case("IFCRELCONTAINEDINSPATIALSTRUCTURE")
        || type_name.eq_ignore_ascii_case("IFCRELDEFINESBYTYPE")
        || type_name.eq_ignore_ascii_case("IFCRELDEFINESBYPROPERTIES")
        || type_name.eq_ignore_ascii_case("IFCRELASSOCIATESMATERIAL")
}
/// The `IfcProject.GlobalId`, when the file has a readable project.
pub(crate) fn project_global_id(decoder: &mut EntityDecoder<'_>) -> Option<String> {
    let project = decoder.project_id()?;
    let entity = decoder.decode_by_id(project).ok()?;
    non_empty(entity.get_string(slot::IfcProject::GLOBAL_ID.index())).map(str::to_string)
}

// ---------------------------------------------------------------------------
// Per-product element.
// ---------------------------------------------------------------------------
pub(crate) fn build_element(
    product: &DecodedEntity,
    relations: &Relations,
    document_id: &Option<String>,
    length_scale: Option<f64>,
    decoder: &mut EntityDecoder<'_>,
    units: &ProjectUnits,
    semantics: &mut IfcSemantics,
) -> Option<BimElement> {
    // `IfcRoot.GlobalId` / `Name` are the same slots on every root subtype (0/2).
    let global_id = bounded_text(
        product.get_string(slot::IfcRoot::GLOBAL_ID.index()),
        &mut semantics.stats,
    );
    if global_id.is_none() {
        semantics.stats.source_id_missing += 1;
    }
    let name = bounded_text(
        product.get_string(slot::IfcRoot::NAME.index()),
        &mut semantics.stats,
    );
    // Only an IfcElement carries Tag at attribute 7. An IfcSpatialElement's slot 7
    // is LongName, so reading it by number would invent a native id.
    let native_id = if product.ifc_type.is_subtype_of(IfcType::IfcElement) {
        bounded_text(
            product.get_string(slot::IfcElement::TAG.index()),
            &mut semantics.stats,
        )
    } else {
        None
    };

    let category = product.ifc_type.name().to_string();
    let level = resolve_level(
        product.id,
        relations,
        decoder,
        length_scale,
        document_id,
        &mut semantics.definitions,
        &mut semantics.stats,
    );
    let element_type = resolve_type(
        product,
        &category,
        relations,
        decoder,
        document_id,
        units,
        &mut semantics.definitions,
        &mut semantics.stats,
    );
    let material = resolve_material(
        product.id,
        relations,
        decoder,
        document_id,
        &mut semantics.definitions,
        &mut semantics.stats,
    );
    let psets = collect_element_psets(product.id, relations, decoder, units, &mut semantics.stats);

    if level.is_some() || element_type.is_some() || material.is_some() || !psets.is_empty() {
        semantics.relations_stored = true;
    }

    Some(BimElement {
        category: Some(category),
        name,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: document_id.clone(),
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
// Levels (IfcBuildingStorey).
// ---------------------------------------------------------------------------
pub(crate) fn resolve_level(
    product_id: u32,
    relations: &Relations,
    decoder: &mut EntityDecoder<'_>,
    length_scale: Option<f64>,
    document_id: &Option<String>,
    definitions: &mut BimDefinitions,
    stats: &mut Stats,
) -> Option<String> {
    // A product reaches its storey either through containment or, in an
    // aggregate-authored model, through `IfcRelAggregates` parents.
    let mut starts = Vec::new();
    let mut related = false;
    if let Some(structure) = relations.containment.get(&product_id) {
        related = true;
        starts.push((*structure, 0usize));
    }
    if relations.ancestors.contains_key(&product_id) {
        related = true;
        starts.push((product_id, 0usize));
    }
    if !related {
        // No spatial or aggregate relation was declared at all: there is nothing
        // to resolve, and no loss to report.
        return None;
    }

    let mut queue: VecDeque<(u32, usize)> = starts.into();
    let mut visited = BTreeSet::new();
    while let Some((node, depth)) = queue.pop_front() {
        if !visited.insert(node) {
            // A cycle: the node was already walked on this product's chain.
            continue;
        }
        match decoder.decode_by_id(node) {
            Ok(entity) if entity.ifc_type == IfcType::IfcBuildingStorey => {
                return storey_definition(&entity, length_scale, document_id, definitions, stats);
            }
            Ok(_) => {}
            // The relation named a record that does not decode: the chain is
            // broken, which is a reported loss rather than a silent `None`.
            Err(_) => continue,
        }
        if let Some(parents) = relations.ancestors.get(&node) {
            for parent in parents {
                // "最多向上 16 层": a chain that would need a seventeenth edge is
                // not followed. If it held the storey, the product is reported
                // unresolved rather than walked forever.
                if depth < MAX_STOREY_WALK_DEPTH {
                    queue.push_back((*parent, depth + 1));
                }
            }
        }
    }
    stats.storey_unresolved += 1;
    None
}
pub(crate) fn storey_definition(
    storey: &DecodedEntity,
    length_scale: Option<f64>,
    document_id: &Option<String>,
    definitions: &mut BimDefinitions,
    stats: &mut Stats,
) -> Option<String> {
    let name = bounded_text(storey.get_string(slot::IfcRoot::NAME.index()), stats);
    let Some(name) = name else {
        stats.storey_unresolved += 1;
        return None;
    };
    let global_id = bounded_text(storey.get_string(slot::IfcRoot::GLOBAL_ID.index()), stats);
    let key = source_key(global_id.as_deref(), storey.id);
    let id = definition_id("level", document_id.as_deref(), &key);
    if definitions.get(&id).is_some() {
        return Some(id);
    }
    let elevation = match storey.get_float(slot::IfcBuildingStorey::ELEVATION.index()) {
        Some(raw) if !raw.is_finite() => {
            // `cad_db` refuses a non-finite elevation as invalid; drop the
            // elevation, not the whole import.
            stats.elevation_unresolved += 1;
            None
        }
        Some(raw) => match length_scale {
            Some(scale) => Some(raw * scale),
            None => {
                // No usable length unit: the file's raw number is not metres, so
                // it is not written as an elevation.
                stats.elevation_unresolved += 1;
                None
            }
        },
        None => None,
    };
    let row = BimDefinition::Level {
        id: id.clone(),
        name,
        elevation,
        source: definition_source(document_id, &key),
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, stats, row).then_some(id)
}

// ---------------------------------------------------------------------------
// Types (IfcTypeObject family).
// ---------------------------------------------------------------------------
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_type(
    occurrence: &DecodedEntity,
    occurrence_category: &str,
    relations: &Relations,
    decoder: &mut EntityDecoder<'_>,
    document_id: &Option<String>,
    units: &ProjectUnits,
    definitions: &mut BimDefinitions,
    stats: &mut Stats,
) -> Option<String> {
    let type_id = relations.types.get(&occurrence.id)?;
    let Ok(entity) = decoder.decode_by_id(*type_id) else {
        stats.type_unresolved += 1;
        return None;
    };
    if !entity.ifc_type.is_subtype_of(IfcType::IfcTypeObject) {
        stats.type_unresolved += 1;
        return None;
    }
    let Some(name) = bounded_text(entity.get_string(slot::IfcTypeObject::NAME.index()), stats)
    else {
        stats.type_unresolved += 1;
        return None;
    };
    let global_id = bounded_text(entity.get_string(slot::IfcRoot::GLOBAL_ID.index()), stats);
    let key = source_key(global_id.as_deref(), entity.id);
    let id = definition_id("type", document_id.as_deref(), &key);
    if definitions.get(&id).is_some() {
        return Some(id);
    }

    // Type property sets are declared both by `IfcTypeObject.HasPropertySets` and
    // by an `IfcRelDefinesByProperties` whose related object is the type.
    let mut pset_refs = entity
        .get_refs(slot::IfcTypeObject::HAS_PROPERTY_SETS.index())
        .unwrap_or_default();
    if let Some(defined) = relations.properties.get(&entity.id) {
        pset_refs.extend(defined.iter().copied());
    }
    let psets = collect_psets(pset_refs, decoder, units, stats);

    let row = BimDefinition::Type {
        id: id.clone(),
        name,
        class: Some(entity.ifc_type.name().to_string()),
        category: Some(occurrence_category.to_string()),
        psets,
        source: definition_source(document_id, &key),
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, stats, row).then_some(id)
}

// ---------------------------------------------------------------------------
// Materials.
// ---------------------------------------------------------------------------
pub(crate) fn resolve_material(
    product_id: u32,
    relations: &Relations,
    decoder: &mut EntityDecoder<'_>,
    document_id: &Option<String>,
    definitions: &mut BimDefinitions,
    stats: &mut Stats,
) -> Option<String> {
    let material_id = relations.materials.get(&product_id)?;
    let Ok(entity) = decoder.decode_by_id(*material_id) else {
        stats.material_unresolved += 1;
        return None;
    };
    // Only a direct `IfcMaterial` is read. A layer set, profile set or usage is a
    // different shape; picking one layer out of it would be a guess (D1).
    if entity.ifc_type != IfcType::IfcMaterial {
        stats.material_unresolved += 1;
        return None;
    }
    let Some(name) = bounded_text(entity.get_string(slot::IfcMaterial::NAME.index()), stats) else {
        stats.material_unresolved += 1;
        return None;
    };
    // `IfcMaterial` is not an `IfcRoot` and has no GlobalId; its step id is the
    // file-local identity the reader can reproduce.
    let key = format!("#{}", entity.id);
    let id = definition_id("material", document_id.as_deref(), &key);
    if definitions.get(&id).is_some() {
        return Some(id);
    }
    let row = BimDefinition::Material {
        id: id.clone(),
        name,
        source: BimSource {
            connector: CONNECTOR.to_string(),
            document_id: document_id.clone(),
            id: Some(key),
            native_id: None,
        },
        evidence: BimEvidence::Declared,
    };
    insert_definition(definitions, stats, row).then_some(id)
}

// ---------------------------------------------------------------------------
// Sharing helpers.
// ---------------------------------------------------------------------------
pub(crate) fn definition_id(kind: &str, document_id: Option<&str>, key: &str) -> String {
    // The document token is `-` when the file has no readable project GlobalId;
    // it is a key component, not a claim about the document's name.
    format!("{kind}:{CONNECTOR}:{}:{key}", document_id.unwrap_or("-"))
}
