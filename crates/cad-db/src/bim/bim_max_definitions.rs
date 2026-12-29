#![allow(unused_imports, unused_macros)]
use super::*;

/// Most rows `tables/bim-definitions.json` may hold (ADR-0042 D3).
pub const BIM_MAX_DEFINITIONS: usize = 100_000;
/// Most bytes the encoded definition table may occupy (ADR-0042 D3).
pub const BIM_MAX_DEFINITION_BYTES: usize = 32 * 1024 * 1024;
/// Most property sets one element may carry (ADR-0042 D7).
pub const BIM_MAX_PSETS_PER_ELEMENT: usize = 64;
/// Most properties one property set may carry (ADR-0042 D7).
pub const BIM_MAX_PROPERTIES_PER_SET: usize = 256;
/// Longest single string a `bim` block or definition row may carry (ADR-0042 D7).
pub const BIM_MAX_STRING_BYTES: usize = 4 * 1024;
/// A BIM block or definition row whose shape is not representable.
pub const BIM_INVALID: &str = "ymodel.bim.invalid";
/// A BIM row set exceeds a budget; nothing was truncated.
pub const BIM_BUDGET_EXCEEDED: &str = "ymodel.bim.budget_exceeded";
/// An element points at a definition that is not in the table.
pub const BIM_DANGLING_REFERENCE: &str = "ymodel.bim.dangling_reference";
/// How the BIM data was obtained (ADR-0042 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BimEvidence {
    /// The source file stated it (a real `IfcPropertySet`, an Item Type, …).
    Declared,
    /// A heuristic produced it; only ever with an explicit import option.
    Heuristic,
}
impl BimEvidence {
    /// The persisted spelling. Part of the format.
    pub const fn as_str(self) -> &'static str {
        match self {
            BimEvidence::Declared => "declared",
            BimEvidence::Heuristic => "heuristic",
        }
    }

    /// Parse the persisted spelling; an unknown tag is a malformed document.
    pub fn parse(value: &str) -> Option<BimEvidence> {
        match value {
            "declared" => Some(BimEvidence::Declared),
            "heuristic" => Some(BimEvidence::Heuristic),
            _ => None,
        }
    }
}
/// One BIM property value.
///
/// Deliberately closed (ADR-0042 D2): IFC complex/enumerated/bounded values and
/// quantities are **not** flattened into [`Self::Text`] here. The importer
/// counts them and reports `*.bim.property_value_unsupported` instead; a value
/// stored here is a value the source actually declared in that form.
///
/// `ifc_type` and `unit` are carried on [`Self::Real`] only: they describe the
/// measure (for example `IfcPositiveLengthMeasure` / `m`) and are meaningless on
/// a boolean.
#[derive(Debug, Clone, PartialEq)]
pub enum BimValue {
    /// A string value, as declared.
    Text(String),
    /// A real number, with its optional IFC measure type and unit token.
    Real {
        value: f64,
        ifc_type: Option<String>,
        unit: Option<String>,
    },
    /// An integer value, as declared.
    Integer(i64),
    /// A boolean value, as declared.
    Bool(bool),
    /// An explicit null value (a property whose source value was null).
    Null,
}
/// One named property inside a set.
#[derive(Debug, Clone, PartialEq)]
pub struct BimProperty {
    pub name: String,
    pub value: BimValue,
}
/// One property set (`Pset_WallCommon`, a Revit type PSet, DGN Item Type, …).
#[derive(Debug, Clone, PartialEq)]
pub struct BimPropertySet {
    pub name: String,
    pub properties: Vec<BimProperty>,
}
/// Where an element's BIM data came from (ADR-0042 D5).
///
/// The source identifier is **not** an identity: RVT's document GUID changes on
/// every save and an IFC `GlobalId` is unique only inside its file, so nothing
/// here promises cross-file merging. `document_id`/`id` are provenance and the
/// grouping key inside one import batch.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BimSource {
    /// Connector id (`"ifc"`, `"rvt"`, `"dgn"`). Never empty for a real source.
    pub connector: String,
    /// The source document's own identifier, when it has one.
    pub document_id: Option<String>,
    /// The element's identifier inside that document (`GlobalId`, …).
    pub id: Option<String>,
    /// The source-native id (`Tag`, a Revit element id, …) for diagnostics.
    pub native_id: Option<String>,
}
/// The logical component a set of geometry rows belongs to (ADR-0042 D5).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BimKey {
    /// `(connector, document_id, id)` when both source strings exist.
    Source {
        connector: String,
        document_id: String,
        id: String,
    },
    /// No usable source identifier: the element itself is the component.
    Entity(EntityId),
}
/// The BIM block of one element row (ADR-0042 D2).
#[derive(Debug, Clone, PartialEq)]
pub struct BimElement {
    /// The IFC entity spelling / RVT `ifc_type` / an explicitly tagged DGN
    /// category. An open token, never a table (D3).
    pub category: Option<String>,
    /// The element's display name, when the source gave one.
    pub name: Option<String>,
    /// Provenance and the grouping key.
    pub source: BimSource,
    /// Reference to a `level` definition row.
    pub level: Option<String>,
    /// Reference to a `type` definition row. Persisted as `"type"`, which is a
    /// Rust keyword, hence the field name.
    pub element_type: Option<String>,
    /// Reference to a `material` definition row.
    pub material: Option<String>,
    /// Inline property sets. Inline (not a definition) because they describe
    /// this instance and are not shared (D4).
    pub psets: Vec<BimPropertySet>,
    /// How the data was obtained.
    pub evidence: BimEvidence,
}
impl BimElement {
    /// The logical-component key of this element (ADR-0042 D5).
    pub fn key(&self, entity: EntityId) -> BimKey {
        match (&self.source.document_id, &self.source.id) {
            (Some(document_id), Some(id)) if !document_id.is_empty() && !id.is_empty() => {
                BimKey::Source {
                    connector: self.source.connector.clone(),
                    document_id: document_id.clone(),
                    id: id.clone(),
                }
            }
            _ => BimKey::Entity(entity),
        }
    }

    /// One inline property value, or `None` when the set/name is absent.
    ///
    /// Read-only: the write paths validate and replace the same slot through
    /// [`BimPropertySet`], so a caller never mutates a row through this view.
    pub fn pset_value(&self, set: &str, name: &str) -> Option<&BimValue> {
        self.psets
            .iter()
            .find(|candidate| candidate.name == set)?
            .properties
            .iter()
            .find(|property| property.name == name)
            .map(|property| &property.value)
    }

    /// One inline text property, when it is a `Text` value.
    pub fn pset_text(&self, set: &str, name: &str) -> Option<&str> {
        match self.pset_value(set, name)? {
            BimValue::Text(text) => Some(text.as_str()),
            _ => None,
        }
    }

    /// One inline real property, when it is a `Real` value.
    pub fn pset_real(&self, set: &str, name: &str) -> Option<f64> {
        match self.pset_value(set, name)? {
            BimValue::Real { value, .. } => Some(*value),
            _ => None,
        }
    }
}
/// Which shared definition table a row belongs to (ADR-0042 D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BimDefinitionKind {
    /// A building storey.
    Level,
    /// An element type (`IfcWallType`, a Revit family:type, …).
    Type,
    /// A material.
    Material,
}
impl BimDefinitionKind {
    /// The persisted `kind` tag and the id prefix. Part of the format.
    pub const fn as_str(self) -> &'static str {
        match self {
            BimDefinitionKind::Level => "level",
            BimDefinitionKind::Type => "type",
            BimDefinitionKind::Material => "material",
        }
    }

    /// Parse the persisted tag; unknown tags are a malformed document.
    pub fn parse(value: &str) -> Option<BimDefinitionKind> {
        match value {
            "level" => Some(BimDefinitionKind::Level),
            "type" => Some(BimDefinitionKind::Type),
            "material" => Some(BimDefinitionKind::Material),
            _ => None,
        }
    }

    /// The prefix every id of this kind must carry (`"level:"`, …).
    pub const fn id_prefix(self) -> &'static str {
        match self {
            BimDefinitionKind::Level => "level:",
            BimDefinitionKind::Type => "type:",
            BimDefinitionKind::Material => "material:",
        }
    }
}
/// One shared definition row (ADR-0042 D3).
///
/// The id is a readable composite string (`level:ifc:<doc>:<id>`), not a
/// [`cad_domain::ymodel::PersistentId`]: it is a document-local directory key,
/// and the element's `level`/`type`/`material` fields reference it verbatim.
#[derive(Debug, Clone, PartialEq)]
pub enum BimDefinition {
    /// A storey.
    Level {
        id: String,
        name: String,
        /// Elevation in document units when the source declared one.
        elevation: Option<f64>,
        source: BimSource,
        evidence: BimEvidence,
    },
    /// An element type.
    Type {
        id: String,
        name: String,
        /// The source type object's class (`IfcWallType`, …).
        class: Option<String>,
        /// The element category the type applies to, when declared.
        category: Option<String>,
        psets: Vec<BimPropertySet>,
        source: BimSource,
        evidence: BimEvidence,
    },
    /// A material.
    Material {
        id: String,
        name: String,
        source: BimSource,
        evidence: BimEvidence,
    },
}
impl BimDefinition {
    /// The composite id elements reference.
    pub fn id(&self) -> &str {
        match self {
            BimDefinition::Level { id, .. }
            | BimDefinition::Type { id, .. }
            | BimDefinition::Material { id, .. } => id,
        }
    }

    /// Which table row kind this is.
    pub const fn kind(&self) -> BimDefinitionKind {
        match self {
            BimDefinition::Level { .. } => BimDefinitionKind::Level,
            BimDefinition::Type { .. } => BimDefinitionKind::Type,
            BimDefinition::Material { .. } => BimDefinitionKind::Material,
        }
    }
}
/// `tables/bim-definitions.json`: the shared rows, keyed by their composite id.
///
/// A map, not a vector, so the writer is deterministic and a duplicate id is a
/// refusal at [`Self::insert`] rather than two rows the reader has to choose
/// between. Empty for every document without BIM data, and the writer emits no
/// table at all then (which is what keeps such a document at minor 4/5).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BimDefinitions {
    rows: BTreeMap<String, BimDefinition>,
}
impl BimDefinitions {
    /// An empty table.
    pub fn new() -> BimDefinitions {
        BimDefinitions::default()
    }

    /// Insert one row.
    ///
    /// A duplicate id is refused: two `level:` rows with one id would make the
    /// elements that reference it ambiguous, and the writer cannot merge them.
    pub fn insert(&mut self, row: BimDefinition) -> Result<(), BimError> {
        let id = row.id().to_string();
        if self.rows.contains_key(&id) {
            return Err(BimError::invalid(format!("duplicate definition id {id:?}")));
        }
        self.rows.insert(id, row);
        Ok(())
    }

    /// Insert a row or replace the row with the same composite id.
    ///
    /// Returns `true` when an existing row was replaced and `false` when the
    /// row is new. The table stays keyed by [`BimDefinition::id`]; callers
    /// validate the whole table (shape, budgets and element references) on the
    /// write path, exactly like [`Self::insert`] through the builder.
    pub fn upsert(&mut self, row: BimDefinition) -> Result<bool, BimError> {
        let id = row.id().to_string();
        let replaced = self.rows.insert(id, row).is_some();
        Ok(replaced)
    }

    /// The row with this composite id.
    pub fn get(&self, id: &str) -> Option<&BimDefinition> {
        self.rows.get(id)
    }

    /// Every row, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &BimDefinition> {
        self.rows.values()
    }

    /// How many rows the table holds.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the table is empty (and therefore not written).
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Adopt an already-unique row set (the decoder's path).
    pub(crate) fn from_rows(rows: BTreeMap<String, BimDefinition>) -> BimDefinitions {
        BimDefinitions { rows }
    }
}
impl<'a> IntoIterator for &'a BimDefinitions {
    type Item = &'a BimDefinition;
    type IntoIter = std::collections::btree_map::Values<'a, String, BimDefinition>;

    fn into_iter(self) -> Self::IntoIter {
        self.rows.values()
    }
}
/// Why BIM data could not be stored or loaded.
///
/// `marker` is the stable contract (`ymodel.bim.*`); the detail says what row or
/// field failed. Carriers report the marker, they do not parse the detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BimError {
    pub marker: &'static str,
    pub detail: String,
}
impl BimError {
    pub fn new(marker: &'static str, detail: impl Into<String>) -> BimError {
        BimError {
            marker,
            detail: detail.into(),
        }
    }

    /// A row or block whose shape is not representable.
    pub fn invalid(detail: impl Into<String>) -> BimError {
        BimError::new(BIM_INVALID, detail)
    }

    /// A budget was exceeded; nothing was truncated.
    pub fn budget(detail: impl Into<String>) -> BimError {
        BimError::new(BIM_BUDGET_EXCEEDED, detail)
    }

    /// An element references a definition that is not in the table.
    pub fn dangling(detail: impl Into<String>) -> BimError {
        BimError::new(BIM_DANGLING_REFERENCE, detail)
    }
}
impl fmt::Display for BimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.marker, self.detail)
    }
}
impl std::error::Error for BimError {}
/// Check one string against the per-string budget and the non-empty rule.
pub(crate) fn check_text(what: &str, value: &str, allow_empty: bool) -> Result<(), BimError> {
    if !allow_empty && value.trim().is_empty() {
        return Err(BimError::invalid(format!("{what}: empty")));
    }
    if value.len() > BIM_MAX_STRING_BYTES {
        return Err(BimError::budget(format!(
            "{what}: {} bytes exceeds the {BIM_MAX_STRING_BYTES}-byte string budget",
            value.len()
        )));
    }
    Ok(())
}
pub(crate) fn check_opt_text(what: &str, value: Option<&String>) -> Result<(), BimError> {
    match value {
        Some(text) => check_text(what, text, false),
        None => Ok(()),
    }
}
pub(crate) fn check_source(what: &str, source: &BimSource) -> Result<(), BimError> {
    check_text(
        &format!("{what}.source.connector"),
        &source.connector,
        false,
    )?;
    check_opt_text(
        &format!("{what}.source.document_id"),
        source.document_id.as_ref(),
    )?;
    check_opt_text(&format!("{what}.source.id"), source.id.as_ref())?;
    check_opt_text(
        &format!("{what}.source.native_id"),
        source.native_id.as_ref(),
    )
}
pub(crate) fn check_psets(what: &str, psets: &[BimPropertySet]) -> Result<(), BimError> {
    if psets.len() > BIM_MAX_PSETS_PER_ELEMENT {
        return Err(BimError::budget(format!(
            "{what}: {} property sets exceeds the {BIM_MAX_PSETS_PER_ELEMENT} budget",
            psets.len()
        )));
    }
    for (set_index, set) in psets.iter().enumerate() {
        let path = format!("{what}.psets[{set_index}]");
        check_text(&format!("{path}.name"), &set.name, false)?;
        if set.properties.len() > BIM_MAX_PROPERTIES_PER_SET {
            return Err(BimError::budget(format!(
                "{path}: {} properties exceeds the {BIM_MAX_PROPERTIES_PER_SET} budget",
                set.properties.len()
            )));
        }
        for (property_index, property) in set.properties.iter().enumerate() {
            let property_path = format!("{path}[{property_index}]");
            check_text(&format!("{property_path}.name"), &property.name, false)?;
            check_value(&property_path, &property.value)?;
        }
    }
    Ok(())
}
