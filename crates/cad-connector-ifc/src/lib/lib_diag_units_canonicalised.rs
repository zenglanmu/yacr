#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: the declared length unit was canonicalised to metres.
pub const DIAG_UNITS_CANONICALISED: &str = "import.ifc.units_canonicalised";
/// Stable diagnostic code: the declared length unit could not be resolved.
pub const DIAG_UNITS_UNKNOWN: &str = "import.ifc.units_unknown";
/// Stable refusal code: the declared length unit has no usable metre factor.
pub const UNITS_REFUSED: &str = "import.ifc.units_refused";
/// Stable diagnostic code: one product's geometry could not be built.
pub const DIAG_ELEMENT_FAILED: &str = "import.ifc.element_failed";
/// Stable diagnostic code: one product produced no triangle.
pub const DIAG_ELEMENT_EMPTY: &str = "import.ifc.element_empty";
/// Stable diagnostic code: a degenerate triangle was dropped.
pub const DIAG_DEGENERATE_TRIANGLE: &str = "import.ifc.degenerate_triangle";
/// Stable diagnostic code: a mesh was stored without normals.
pub const DIAG_NORMALS_DROPPED: &str = "import.ifc.normals_dropped";
/// Stable diagnostic code: an opening/CSG operation failed.
pub const DIAG_CSG_FAILURE: &str = "import.ifc.csg_failure";
/// Stable diagnostic code: `IfcStyledItem` colours/materials are not imported.
pub const DIAG_STYLE_NOT_IMPORTED: &str = "import.ifc.style_not_imported";
/// Stable diagnostic code: an opening is not referenced by any host.
pub const DIAG_OPENING_WITHOUT_HOST: &str = "import.ifc.opening_without_host";
/// Stable diagnostic code: a geometry record could not be decoded.
pub const DIAG_ENTITY_UNDECODABLE: &str = "import.ifc.entity_undecodable";
/// Stable diagnostic code: a geometry reference above the u32 index range was
/// refused by the router's content dedup.
pub const DIAG_CONTENT_HASH_DROP: &str = "import.ifc.content_hash_drop";
/// Stable diagnostic code: one representation item had no processor or failed.
pub const DIAG_ITEM_UNSUPPORTED: &str = "import.ifc.item_unsupported";
/// Stable refusal code: the file has no geometry-bearing IFC product.
pub const NO_GEOMETRY_PRODUCTS: &str = "import.ifc.no_geometry_products";
/// Stable refusal code: every geometry-bearing product failed to mesh.
pub const ALL_ELEMENTS_FAILED: &str = "import.ifc.all_elements_failed";

// ---------------------------------------------------------------------------
// BIM semantics (ADR-0042 D7).
//
// The second pass reads the file's own relations, types and property sets. It
// never invents a value: an unsupported shape is counted under a stable code and
// left out, and the import stays `Partial`.
// ---------------------------------------------------------------------------
/// Stable diagnostic code: a product has no `IfcRoot.GlobalId`.
pub const DIAG_BIM_SOURCE_ID_MISSING: &str = "import.ifc.bim.source_id_missing";
/// Stable diagnostic code: an element's spatial/aggregate chain has no storey.
pub const DIAG_BIM_STOREY_UNRESOLVED: &str = "import.ifc.bim.storey_unresolved";
/// Stable diagnostic code: a storey elevation cannot be converted to metres.
pub const DIAG_BIM_ELEVATION_UNRESOLVED: &str = "import.ifc.bim.elevation_unresolved";
/// Stable diagnostic code: an `IfcRelDefinesByType` target is not usable.
pub const DIAG_BIM_TYPE_UNRESOLVED: &str = "import.ifc.bim.type_unresolved";
/// Stable diagnostic code: an `IfcRelAssociatesMaterial` target is not usable.
pub const DIAG_BIM_MATERIAL_UNRESOLVED: &str = "import.ifc.bim.material_unresolved";
/// Stable diagnostic code: a property definition is not an `IfcPropertySet`.
pub const DIAG_BIM_PROPERTY_SET_UNSUPPORTED: &str = "import.ifc.bim.property_set_unsupported";
/// Stable diagnostic code: a property/value shape has no `BimValue` form.
pub const DIAG_BIM_PROPERTY_VALUE_UNSUPPORTED: &str = "import.ifc.bim.property_value_unsupported";
/// Stable diagnostic code: an `IfcElementQuantity` (or one of its entries) could
/// not be read and was left out.
///
/// Phase 3 stored quantities as property sets, so this code no longer means
/// "quantities are unsupported": it fires only on a real parse failure (an
/// unknown physical-quantity entity such as `IfcPhysicalComplexQuantity`, a
/// missing name, or an invalid/non-finite value). A set that *was* stored is
/// reported by [`DIAG_BIM_QUANTITY_SET_STORED`].
pub const DIAG_BIM_QUANTITY_SET_NOT_STORED: &str = "import.ifc.bim.quantity_set_not_stored";
/// Stable diagnostic code (lossless): `IfcElementQuantity` sets were stored as
/// property sets under their own source name (`Qto_*`).
pub const DIAG_BIM_QUANTITY_SET_STORED: &str = "import.ifc.bim.quantity_set_stored";
/// Stable diagnostic code: a structural relation edge has an endpoint with no
/// readable `IfcRoot.GlobalId` and was not stored.
pub const DIAG_BIM_RELATION_ENDPOINT_MISSING: &str = "import.ifc.bim.relation_endpoint_missing";
/// Stable diagnostic code: the structural relation table exceeded
/// [`cad_db::BIM_MAX_RELATIONS`] and was refused, not truncated.
pub const DIAG_BIM_RELATION_BUDGET_EXCEEDED: &str = "import.ifc.bim.relation_budget_exceeded";
/// Stable diagnostic code: a BIM row was dropped at a `cad_db::BIM_*` budget.
pub const DIAG_BIM_BUDGET_EXCEEDED: &str = "import.ifc.bim.budget_exceeded";
/// The IFC entity `type_key` reported in capabilities and stored rows.
pub const IFC_MESH_TYPE_KEY: &str = "IfcTessellatedMesh";
/// The IFC import adapter.
#[derive(Default)]
pub struct IfcImporter;
impl IfcImporter {
    pub fn new() -> Self {
        Self
    }
}
/// One geometry-bearing product scheduled for meshing.
pub(crate) struct Job {
    pub(crate) entity: ifc_lite_core::DecodedEntity,
}
impl Job {
    pub(crate) fn label(&self) -> String {
        format!("{} #{}", self.entity.ifc_type.as_str(), self.entity.id)
    }
}
/// How the project's declared length unit resolved.
#[derive(Clone, Copy)]
pub(crate) enum Units {
    /// Metres per file unit, finite and positive.
    Canonical(f64),
    /// A declared conversion factor is not a usable number.
    Refused,
    /// No project, or the unit chain did not decode.
    Unknown,
}
/// Counters shared by the per-element conversion.
#[derive(Default)]
pub(crate) struct Stats {
    pub(crate) failed: usize,
    pub(crate) empty: usize,
    pub(crate) first_failure: Option<String>,
}
impl Stats {
    pub(crate) fn note_failure(&mut self, label: &str, reason: String) {
        self.failed += 1;
        if self.first_failure.is_none() {
            self.first_failure = Some(format!("{label}: {reason}"));
        }
    }
}
