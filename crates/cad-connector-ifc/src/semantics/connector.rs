#![allow(unused_imports, unused_macros)]
use super::*;

/// The connector id every IFC BIM source row carries.
pub const CONNECTOR: &str = "ifc";
/// Deepest spatial/aggregate walk before a storey is declared unresolved.
///
/// The value is ADR-0042 D7's "最多向上 16 层": at most sixteen parent edges. A
/// cyclic or unreasonably deep chain is reported, never followed forever.
pub(crate) const MAX_STOREY_WALK_DEPTH: usize = 16;
/// Why a relations scan ended without a storey (for the diagnostic count).
#[derive(Default)]
pub(crate) struct Stats {
    pub(crate) source_id_missing: usize,
    pub(crate) storey_unresolved: usize,
    pub(crate) elevation_unresolved: usize,
    pub(crate) type_unresolved: usize,
    pub(crate) material_unresolved: usize,
    pub(crate) property_set_unsupported: usize,
    pub(crate) property_value_unsupported: usize,
    /// `IfcElementQuantity` sets stored as property sets (lossless count).
    pub(crate) quantity_sets_stored: usize,
    /// Quantity sets/entries that could not be read and were left out.
    pub(crate) quantity_not_stored: usize,
    /// Structural edges skipped because an endpoint had no readable GlobalId.
    relation_endpoint_missing: usize,
    /// The structural relation table was refused at `BIM_MAX_RELATIONS`.
    relation_budget_exceeded: bool,
    pub(crate) budget_exceeded: usize,
}
/// The relation edges one scan pass collects.
///
/// Every map is keyed by IFC step id. A malformed file can name the same child
/// from several parents or point a cycle; the readers below bound their walks
/// and dedupe with a visited set, so the scan never recurses on file input.
#[derive(Default)]
pub(crate) struct Relations {
    /// `IfcRelAggregates`, inverted for an upward walk: child -> parent
    /// object definitions.
    pub(crate) ancestors: BTreeMap<u32, Vec<u32>>,
    /// `IfcRelContainedInSpatialStructure`: element -> relating structure.
    pub(crate) containment: BTreeMap<u32, u32>,
    /// `IfcRelDefinesByType`: occurrence -> relating type object.
    pub(crate) types: BTreeMap<u32, u32>,
    /// `IfcRelDefinesByProperties`: object (occurrence or type) -> property definitions.
    pub(crate) properties: BTreeMap<u32, Vec<u32>>,
    /// `IfcRelAssociatesMaterial`: object -> relating material definition.
    pub(crate) materials: BTreeMap<u32, u32>,
}
/// The BIM result of one IFC import.
pub(crate) struct IfcSemantics {
    pub(crate) definitions: BimDefinitions,
    /// Structural edges (`tables/bim-relations.json`), empty when the file
    /// declares none or the table was refused at its row budget.
    relations: BimRelations,
    /// One logical BIM block per geometry-bearing IFC product, keyed by step id.
    elements: BTreeMap<u32, BimElement>,
    pub(crate) stats: Stats,
    /// Whether any relation-level data (level/type/material/pset) was stored.
    ///
    /// A product that only gains `source` + `category` does not set this: those
    /// fields are the entity's own class and root id, not a relation reading, and
    /// a geometry-only IFC keeps its existing completeness verdict.
    pub(crate) relations_stored: bool,
}
impl IfcSemantics {
    /// Read the file's BIM relations for `products` (geometry-bearing step ids).
    ///
    /// `length_scale` is metres per file length unit when the project declared a
    /// usable one; `None` leaves storey elevations unconverted and reported,
    /// exactly like the geometry path's honest drawing-unit behaviour.
    pub(crate) fn scan(
        content: &[u8],
        decoder: &mut EntityDecoder<'_>,
        products: &[u32],
        length_scale: Option<f64>,
    ) -> IfcSemantics {
        let relations = scan_relations(content, decoder);
        let units = decoder
            .project_id()
            .map(|project| ProjectUnits::resolve(decoder, project))
            .unwrap_or_default();

        let mut semantics = IfcSemantics {
            definitions: BimDefinitions::new(),
            relations: BimRelations::new(),
            elements: BTreeMap::new(),
            stats: Stats::default(),
            relations_stored: false,
        };
        let document_id = match project_global_id(decoder) {
            Some(id) if id.len() <= BIM_MAX_STRING_BYTES => Some(id),
            Some(_) => {
                // An over-budget document id would make every definition id
                // invalid; count it and fall back to the `-` key component.
                semantics.stats.budget_exceeded += 1;
                None
            }
            None => None,
        };
        // The structural edges are a separate bounded table; they reuse the
        // project GlobalId as the endpoint document id. A refused table stores
        // nothing and reports its own loss rather than truncating.
        let relation_scan = relations::collect(content, decoder, document_id.as_deref());
        semantics.relations = relation_scan.relations;
        semantics.stats.relation_endpoint_missing = relation_scan.endpoint_missing;
        semantics.stats.relation_budget_exceeded = relation_scan.budget_exceeded;
        for &product_id in products {
            let Ok(product) = decoder.decode_by_id(product_id) else {
                continue;
            };
            let Some(element) = build_element(
                &product,
                &relations,
                &document_id,
                length_scale,
                decoder,
                &units,
                &mut semantics,
            ) else {
                continue;
            };
            semantics.elements.insert(product_id, element);
        }
        semantics
    }

    /// Take the definition table for the builder (which owns it at `finish`).
    pub(crate) fn take_definitions(&mut self) -> BimDefinitions {
        std::mem::take(&mut self.definitions)
    }

    /// Take the structural relation table for the builder (which owns it at
    /// `finish`, where the encoded-size ceiling is enforced).
    pub(crate) fn take_relations(&mut self) -> BimRelations {
        std::mem::take(&mut self.relations)
    }

    /// The BIM block for one geometry-bearing product, when it has one.
    pub(crate) fn element(&self, product_id: u32) -> Option<&BimElement> {
        self.elements.get(&product_id)
    }

    /// Write every reading loss onto the import's own report channel.
    ///
    /// Counts are aggregated per stable code (the way the geometry lane reports
    /// its drops) so a hostile file cannot turn one import into thousands of
    /// diagnostics. Every non-zero count marks the import `Partial`.
    pub(crate) fn record(&self, import: &mut MeshImport) {
        let stats = &self.stats;
        if stats.source_id_missing > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_SOURCE_ID_MISSING.into(),
                    message: format!(
                        "{} IFC product(s) carry no IfcRoot.GlobalId; their BIM source id is \
                         empty and they can only be grouped by their own EntityId",
                        stats.source_id_missing
                    ),
                },
                Some(format!(
                    "{} IFC product(s) had no GlobalId for their BIM source",
                    stats.source_id_missing
                )),
            );
        }
        if stats.storey_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_STOREY_UNRESOLVED.into(),
                    message: format!(
                        "{} IFC product(s) name a spatial/aggregate parent chain with no usable \
                         IfcBuildingStorey (undecodable, unnamed, cyclic or deeper than \
                         {MAX_STOREY_WALK_DEPTH} levels); their level is left empty",
                        stats.storey_unresolved
                    ),
                },
                Some(format!(
                    "{} IFC product(s) had a spatial relation with no resolvable storey",
                    stats.storey_unresolved
                )),
            );
        }
        if stats.elevation_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_ELEVATION_UNRESOLVED.into(),
                    message: format!(
                        "{} IfcBuildingStorey elevation(s) could not be converted to metres \
                         because the project length unit did not resolve; the level is stored \
                         without an elevation",
                        stats.elevation_unresolved
                    ),
                },
                Some(format!(
                    "{} storey elevation(s) stayed unconverted: no usable length unit",
                    stats.elevation_unresolved
                )),
            );
        }
        if stats.type_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_TYPE_UNRESOLVED.into(),
                    message: format!(
                        "{} IfcRelDefinesByType link(s) name a type object that is missing, not \
                         an IfcTypeObject, or has no name; the element type is left empty",
                        stats.type_unresolved
                    ),
                },
                Some(format!(
                    "{} IFC type relation(s) could not be resolved",
                    stats.type_unresolved
                )),
            );
        }
        if stats.material_unresolved > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_MATERIAL_UNRESOLVED.into(),
                    message: format!(
                        "{} IfcRelAssociatesMaterial link(s) name a material that is missing, not \
                         a direct IfcMaterial, or has no name; the element material is left empty",
                        stats.material_unresolved
                    ),
                },
                Some(format!(
                    "{} IFC material relation(s) could not be resolved",
                    stats.material_unresolved
                )),
            );
        }
        if stats.property_set_unsupported > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_PROPERTY_SET_UNSUPPORTED.into(),
                    message: format!(
                        "{} IFC property definition(s) are not an IfcPropertySet (or have no \
                         usable name) and were not stored",
                        stats.property_set_unsupported
                    ),
                },
                Some(format!(
                    "{} IFC property set(s) were not representable",
                    stats.property_set_unsupported
                )),
            );
        }
        if stats.property_value_unsupported > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED.into(),
                    message: format!(
                        "{} IFC property value(s) are complex, enumerated, bounded or otherwise \
                         not representable by the BIM value model; they were counted and left \
                         out, not flattened into strings",
                        stats.property_value_unsupported
                    ),
                },
                Some(format!(
                    "{} IFC property value(s) had no BIM value representation",
                    stats.property_value_unsupported
                )),
            );
        }
        if stats.quantity_sets_stored > 0 {
            // Lossless: the quantities are in the document. This says what was
            // read (so a consumer knows `Qto_*` rows came from the file), and
            // deliberately does not mark the import `Partial` on its own.
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_QUANTITY_SET_STORED.into(),
                    message: format!(
                        "{} IfcElementQuantity set(s) were stored as property sets under their \
                         own source name, one property per quantity",
                        stats.quantity_sets_stored
                    ),
                },
                None,
            );
        }
        if stats.quantity_not_stored > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_QUANTITY_SET_NOT_STORED.into(),
                    message: format!(
                        "{} IFC quantity set(s)/quantit(ies) could not be read (unknown physical \
                         quantity entity, missing name, or an invalid/non-finite value) and were \
                         left out; nothing was invented in their place",
                        stats.quantity_not_stored
                    ),
                },
                Some(format!(
                    "{} IFC quantity set(s)/quantit(ies) could not be read",
                    stats.quantity_not_stored
                )),
            );
        }
        if stats.relation_endpoint_missing > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_RELATION_ENDPOINT_MISSING.into(),
                    message: format!(
                        "{} structural relation edge(s) name a parent or child without a \
                         readable IfcRoot.GlobalId; the edge was not stored rather than keyed \
                         by a file-local step id",
                        stats.relation_endpoint_missing
                    ),
                },
                Some(format!(
                    "{} IFC structural relation edge(s) had no GlobalId endpoint",
                    stats.relation_endpoint_missing
                )),
            );
        }
        if stats.relation_budget_exceeded {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_RELATION_BUDGET_EXCEEDED.into(),
                    message: format!(
                        "the file declares more than {} structural relations; the relation table \
                         was refused rather than truncated, so no partial edge set is stored",
                        cad_db::BIM_MAX_RELATIONS
                    ),
                },
                Some(format!(
                    "IFC structural relations exceeded the {} row budget and were not stored",
                    cad_db::BIM_MAX_RELATIONS
                )),
            );
        }
        if stats.budget_exceeded > 0 {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_BIM_BUDGET_EXCEEDED.into(),
                    message: format!(
                        "{} BIM row(s)/property(ies) exceeded a cad_db BIM_* budget and were \
                         dropped; references to a dropped definition were cleared, so the \
                         document holds no dangling level/type/material reference",
                        stats.budget_exceeded
                    ),
                },
                Some(format!(
                    "{} BIM row(s) exceeded a cad-db budget and were dropped",
                    stats.budget_exceeded
                )),
            );
        }
        if self.relations_stored {
            // The values are read from the file (Declared), but the mapping itself
            // is a code contract: no vendor IFC tool has cross-checked this import.
            import.note_partial(
                "IFC BIM semantics are read from the file's own relations and stored as \
                 contract evidence; no vendor tool cross-validation exists",
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Relation scan.
// ---------------------------------------------------------------------------
