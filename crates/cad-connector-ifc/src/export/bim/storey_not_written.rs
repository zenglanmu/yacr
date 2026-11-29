#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable conversion code: an element names a storey the writer could not
/// place it in; it stays in the building.
pub const STOREY_NOT_WRITTEN: &str = "export.ifc.bim.storey_not_written";
/// Stable conversion code: a category token is not a concrete IFC4 product
/// class this writer declares; the element is written as a proxy.
pub const CATEGORY_NOT_WRITTEN: &str = "export.ifc.bim.category_not_written";
/// Stable conversion code: a type definition has no writable `IfcTypeObject`
/// class; the element is written without a type.
pub const TYPE_NOT_WRITTEN: &str = "export.ifc.bim.type_not_written";
/// Stable conversion code: a material reference does not resolve to a material
/// definition, or the written class cannot carry one; the element is written
/// without a material.
pub const MATERIAL_NOT_WRITTEN: &str = "export.ifc.bim.material_not_written";
/// Stable conversion code: one or more BIM property values are not written as
/// declared (aggregated into one entry).
pub const PROPERTY_NOT_WRITTEN: &str = "export.ifc.bim.property_not_written";
/// Stable conversion code: heuristic property sets were skipped.
pub const UNVERIFIED_SKIPPED: &str = "export.ifc.bim.unverified_skipped";
/// Stable conversion code: a source `GlobalId` is not valid IFC; a derived id
/// was written instead.
pub const GLOBAL_ID_INVALID: &str = "export.ifc.bim.global_id_invalid";
/// Stable conversion code: a source `GlobalId` is already used by another
/// written record; a derived id was written instead.
pub const GLOBAL_ID_COLLISION: &str = "export.ifc.bim.global_id_collision";
/// Stable conversion code: relation edges of one kind are not written (the plan
/// API has no expression for them, or an extra edge conflicts with the one
/// already chosen). One entry per kind, with the count.
pub const RELATION_NOT_WRITTEN: &str = "export.ifc.bim.relation_not_written";
/// Stable conversion code: relation edges name an endpoint this export did not
/// write; those edges are skipped. One entry per kind, with the count.
pub const RELATION_ENDPOINT_MISSING: &str = "export.ifc.bim.relation_endpoint_missing";
/// Whether property sets the document marks as heuristic are written.
///
/// Defaults to `false`: a guessed value would be read back as if the author had
/// declared it. Set through [`super::super::IfcExporter::with_bim_policy`], never a
/// global constant, so callers state the decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BimExportPolicy {
    /// Write [`BimEvidence::Heuristic`] property sets (default: skip + report).
    pub include_unverified: bool,
}
/// The concrete IFC4 product classes this writer will name as an element class.
///
/// Every entry was checked against the IFC4 EXPRESS registry that
/// `ifc-lite-core` 28.3.0 carries (`entity_info_for_schema`): declared, not
/// abstract, and a subtype of `IfcProduct`/`IfcElement` (`IfcSpace` is a
/// spatial element, aggregated under the storey instead of contained).
/// Anything else is an explicit `IfcBuildingElementProxy` fallback.
pub(crate) const BIM_CATEGORIES: &[&str] = &[
    "IfcAirTerminal",
    "IfcAirTerminalBox",
    "IfcBeam",
    "IfcBeamStandardCase",
    "IfcBuildingElementPart",
    "IfcBuildingElementProxy",
    "IfcCableCarrierFitting",
    "IfcCableCarrierSegment",
    "IfcCableFitting",
    "IfcCableSegment",
    "IfcChimney",
    "IfcCivilElement",
    "IfcColumn",
    "IfcColumnStandardCase",
    "IfcCovering",
    "IfcCurtainWall",
    "IfcDistributionControlElement",
    "IfcDistributionElement",
    "IfcDistributionFlowElement",
    "IfcDoor",
    "IfcDoorStandardCase",
    "IfcDuctFitting",
    "IfcDuctSegment",
    "IfcElectricAppliance",
    "IfcElementAssembly",
    "IfcEnergyConversionDevice",
    "IfcFlowController",
    "IfcFlowFitting",
    "IfcFlowMovingDevice",
    "IfcFlowSegment",
    "IfcFlowStorageDevice",
    "IfcFlowTerminal",
    "IfcFlowTreatmentDevice",
    "IfcFooting",
    "IfcFurnishingElement",
    "IfcFurniture",
    "IfcGeographicElement",
    "IfcLightFixture",
    "IfcMember",
    "IfcMemberStandardCase",
    "IfcOutlet",
    "IfcPile",
    "IfcPipeFitting",
    "IfcPipeSegment",
    "IfcPlate",
    "IfcPlateStandardCase",
    "IfcRailing",
    "IfcRamp",
    "IfcRampFlight",
    "IfcRoof",
    "IfcSanitaryTerminal",
    "IfcShadingDevice",
    "IfcSlab",
    "IfcSlabElementedCase",
    "IfcSlabStandardCase",
    "IfcSpace",
    "IfcStair",
    "IfcStairFlight",
    "IfcSystemFurnitureElement",
    "IfcTransportElement",
    "IfcWall",
    "IfcWallElementedCase",
    "IfcWallStandardCase",
    "IfcWindow",
    "IfcWindowStandardCase",
];
/// The type class each category may be typed by (ADR-0042 D10 white list).
///
/// `(<type class>, <element category>)`. The `*StandardCase` / `*ElementedCase`
/// aliases resolve to their base type, which is exactly what
/// `ifc-lite-export`'s `type_class_for` asks for. A category outside this table
/// gets no type at all.
pub(crate) const BIM_TYPE_CLASSES: &[(&str, &str)] = &[
    ("IfcBeamType", "IfcBeam"),
    ("IfcBeamType", "IfcBeamStandardCase"),
    ("IfcColumnType", "IfcColumn"),
    ("IfcColumnType", "IfcColumnStandardCase"),
    ("IfcCoveringType", "IfcCovering"),
    ("IfcDoorType", "IfcDoor"),
    ("IfcDoorType", "IfcDoorStandardCase"),
    ("IfcMemberType", "IfcMember"),
    ("IfcMemberType", "IfcMemberStandardCase"),
    ("IfcPlateType", "IfcPlate"),
    ("IfcPlateType", "IfcPlateStandardCase"),
    ("IfcRailingType", "IfcRailing"),
    ("IfcRoofType", "IfcRoof"),
    ("IfcSlabType", "IfcSlab"),
    ("IfcSlabType", "IfcSlabElementedCase"),
    ("IfcSlabType", "IfcSlabStandardCase"),
    ("IfcSpaceType", "IfcSpace"),
    ("IfcStairType", "IfcStair"),
    ("IfcWallType", "IfcWall"),
    ("IfcWallType", "IfcWallElementedCase"),
    ("IfcWallType", "IfcWallStandardCase"),
    ("IfcWindowType", "IfcWindow"),
    ("IfcWindowType", "IfcWindowStandardCase"),
];
/// The concrete category spelling for a token, case-insensitively.
///
/// Case is normalised (`IFCWALL` → `IfcWall`); nothing else is inferred.
pub(crate) fn category_token(raw: &str) -> Option<&'static str> {
    let raw = raw.trim();
    BIM_CATEGORIES
        .iter()
        .copied()
        .find(|category| category.eq_ignore_ascii_case(raw))
}
/// The type class a category may be typed by.
pub(crate) fn type_class_for(category: &str) -> Option<&'static str> {
    BIM_TYPE_CLASSES
        .iter()
        .find(|(_, element)| element.eq_ignore_ascii_case(category))
        .map(|(type_class, _)| *type_class)
}
/// The class a type is written with: the declared class when it is the one the
/// category takes, else the derived `<Category>Type`; `None` when the category
/// has no whitelisted type or the declared class is inconsistent.
pub(crate) fn writable_type_class(category: &str, declared: Option<&str>) -> Option<&'static str> {
    let expected = type_class_for(category)?;
    match declared {
        None => Some(expected),
        Some(raw) => {
            let canonical = BIM_TYPE_CLASSES
                .iter()
                .map(|(type_class, _)| *type_class)
                .find(|type_class| type_class.eq_ignore_ascii_case(raw.trim()))?;
            (canonical == expected).then_some(canonical)
        }
    }
}
/// Conversion counts, one aggregated entry per non-zero kind.
#[derive(Default)]
pub(crate) struct Counts {
    pub(crate) storeys: usize,
    pub(crate) categories: usize,
    pub(crate) types: usize,
    pub(crate) properties: usize,
    pub(crate) materials: usize,
    pub(crate) unverified: usize,
    pub(crate) global_id_invalid: usize,
    pub(crate) global_id_collisions: usize,
    /// Relation edges not written, by kind token (ADR-0042 D10).
    pub(crate) relation_not_written: BTreeMap<String, usize>,
    /// Relation edges skipped for a missing endpoint, by kind token.
    pub(crate) relation_endpoint_missing: BTreeMap<String, usize>,
}
impl Counts {
    pub(crate) fn entries(&self) -> Vec<CompatEntry> {
        let mut entries = Vec::new();
        let mut push = |count: usize, code: &str, message: String| {
            if count == 0 {
                return;
            }
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: code.to_string(),
                message,
            });
        };
        push(
            self.storeys,
            STOREY_NOT_WRITTEN,
            format!(
                "{count} element(s) reference a storey that is not a level definition; \
                 they are written in the building instead",
                count = self.storeys
            ),
        );
        push(
            self.categories,
            CATEGORY_NOT_WRITTEN,
            format!(
                "{count} element category token(s) are not a concrete IFC4 product class this \
                 writer declares; those elements are written as IfcBuildingElementProxy",
                count = self.categories
            ),
        );
        push(
            self.types,
            TYPE_NOT_WRITTEN,
            format!(
                "{count} BIM type definition(s) have no writable IfcTypeObject class (the \
                 category is not in the derived-type table, or the declared class does not \
                 match it); those elements are written without a type",
                count = self.types
            ),
        );
        push(
            self.properties,
            PROPERTY_NOT_WRITTEN,
            format!(
                "{count} BIM property value(s) are not written as declared (an explicit null, a \
                 unit this writer cannot convert, or a measure type the value does not satisfy); \
                 no value is relabelled",
                count = self.properties
            ),
        );
        push(
            self.materials,
            MATERIAL_NOT_WRITTEN,
            format!(
                "{count} element material reference(s) are not written: the reference does not \
                 resolve to a material definition, or the element's class cannot carry a material \
                 in IFC4",
                count = self.materials
            ),
        );
        push(
            self.unverified,
            UNVERIFIED_SKIPPED,
            format!(
                "{count} property set(s) marked `heuristic` are not written: an IFC file cannot \
                 say the value is unverified (set the BIM export policy to include them)",
                count = self.unverified
            ),
        );
        push(
            self.global_id_invalid,
            GLOBAL_ID_INVALID,
            format!(
                "{count} source GlobalId(s) are not a valid 22-character IFC GlobalId; a \
                 deterministic id was written instead",
                count = self.global_id_invalid
            ),
        );
        push(
            self.global_id_collisions,
            GLOBAL_ID_COLLISION,
            format!(
                "{count} source GlobalId(s) are already used by another written record; a \
                 deterministic id was written instead",
                count = self.global_id_collisions
            ),
        );
        // One entry per relation kind: the count plus the kind's own token. A
        // kind that was fully written never invents an entry.
        for (kind, count) in &self.relation_not_written {
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: RELATION_NOT_WRITTEN.to_string(),
                message: format!(
                    "{count} relation edge(s) of kind `{kind}` are not written: the export \
                     plan can express one spatial container and one nesting host per object \
                     (IfcRelContainedInSpatialStructure / IfcRelNests) and nothing else, so \
                     the edge is reported rather than faked into either",
                ),
            });
        }
        for (kind, count) in &self.relation_endpoint_missing {
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: RELATION_ENDPOINT_MISSING.to_string(),
                message: format!(
                    "{count} relation edge(s) of kind `{kind}` are skipped: an endpoint is \
                     not an object this export writes (it has no geometry row, or it was \
                     not written); no endpoint is invented",
                ),
            });
        }
        entries
    }
}
/// One level row, copied out so the definition table is not borrowed while the
/// plan is built.
pub(crate) struct LevelRow {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) elevation: Option<f64>,
    pub(crate) source_id: Option<String>,
    /// The `(connector, document_id, id)` key a relation endpoint uses, when
    /// the source declared both halves.
    pub(crate) key: Option<BimKey>,
}
/// One type row (same reason).
pub(crate) struct TypeRow {
    pub(crate) name: String,
    pub(crate) class: Option<String>,
    pub(crate) category: Option<String>,
    pub(crate) psets: Vec<BimPropertySet>,
    pub(crate) evidence: BimEvidence,
    pub(crate) source_id: Option<String>,
}
/// A type that will be created by the first user written in the disposition
/// order.
pub(crate) struct TypePlan {
    pub(crate) global_id: GlobalId,
    pub(crate) class: IfcClass,
    pub(crate) name: String,
    pub(crate) psets: Vec<NewPropertySet>,
    /// The meshes that name this type, in mesh order. The one written first in
    /// the disposition order creates it (see `type_creators`).
    pub(crate) users: Vec<usize>,
}
/// A storey's GlobalId, keyed by definition id.
pub(crate) type Storeys = BTreeMap<String, GlobalId>;
