#![allow(unused_imports, unused_macros)]
use super::*;

/// Most terms one [`BimFilter`] may carry (ADR-0042 D11).
///
/// Terms are the entries of `categories`/`levels`/`types`/`materials` plus one
/// for `property`. `evidence` is a single predicate, not a term.
pub const BIM_MAX_FILTER_TERMS: usize = 64;
/// Stable marker of a filter that exceeds [`BIM_MAX_FILTER_TERMS`].
pub const BIM_FILTER_TOO_MANY_TERMS: &str = "bim.filter.too_many_terms";
pub(crate) static EMPTY_ENTITIES: BTreeSet<EntityId> = BTreeSet::new();
/// ASCII case folding used for category and definition-name matching.
///
/// Only ASCII is folded: this is a comparison convenience, not Unicode case
/// mapping, and it never rewrites the stored spelling.
pub(crate) fn fold(value: &str) -> String {
    value.to_ascii_lowercase()
}

// ------------------------------------------------------------- scalar values ---
/// An `f64` with a total order, so it can key a `BTreeMap`.
///
/// BIM reals are validated finite at import (`cad_db`), so the interesting
/// cases are `-0.0` and equality. Ordering is [`f64::total_cmp`]; equality is
/// that ordering's equality, and hashing normalises `-0.0` to `0.0`.
#[derive(Debug, Clone, Copy)]
pub struct BimReal(f64);
impl BimReal {
    /// Wrap a real for use in a filter value or an index key.
    pub fn new(value: f64) -> BimReal {
        BimReal(value)
    }

    /// The wrapped value.
    pub fn get(self) -> f64 {
        self.0
    }
}
impl PartialEq for BimReal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for BimReal {}
impl PartialOrd for BimReal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for BimReal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}
impl Hash for BimReal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // `-0.0 == 0.0` numerically; one hash for both keeps the map honest.
        let bits = if self.0 == 0.0 {
            0.0f64.to_bits()
        } else {
            self.0.to_bits()
        };
        bits.hash(state);
    }
}
/// The sortable, hashable projection of a [`BimValue`] used by the index.
///
/// [`BimValue::Null`] has no projection (a null is "no value", not a value to
/// group by) and is therefore never indexed. Variant order is an implementation
/// detail; only determinism is promised.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BimScalar {
    Bool(bool),
    Integer(i64),
    Real(BimReal),
    Text(String),
}
impl BimScalar {
    /// A real value.
    pub fn real(value: f64) -> BimScalar {
        BimScalar::Real(BimReal::new(value))
    }

    /// A text value.
    pub fn text(value: impl Into<String>) -> BimScalar {
        BimScalar::Text(value.into())
    }

    /// Project a stored property value; `None` for [`BimValue::Null`].
    pub fn from_value(value: &BimValue) -> Option<BimScalar> {
        match value {
            BimValue::Text(text) => Some(BimScalar::Text(text.clone())),
            BimValue::Real { value, .. } => Some(BimScalar::Real(BimReal::new(*value))),
            BimValue::Integer(value) => Some(BimScalar::Integer(*value)),
            BimValue::Bool(value) => Some(BimScalar::Bool(*value)),
            BimValue::Null => None,
        }
    }

    /// The value as a number, when it is one.
    pub fn numeric(&self) -> Option<f64> {
        match self {
            BimScalar::Integer(value) => Some(*value as f64),
            BimScalar::Real(value) => Some(value.get()),
            BimScalar::Bool(_) | BimScalar::Text(_) => None,
        }
    }
}

// ------------------------------------------------------------------- filters ---
/// Which comparison a [`BimPropertyFilter`] performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BimPropertyOp {
    /// Numeric values compare numerically (`Real` and `Integer` cross-compare);
    /// `Bool` and `Text` compare exactly.
    Eq,
    /// The negation of [`Self::Eq`] **for elements that declare the property**.
    Ne,
    /// Substring match for `Text`; never true for a non-text value.
    Contains,
}
impl BimPropertyOp {
    pub(crate) fn matches(self, indexed: &BimScalar, wanted: &BimScalar) -> bool {
        match self {
            BimPropertyOp::Eq => scalar_eq(indexed, wanted),
            BimPropertyOp::Ne => !scalar_eq(indexed, wanted),
            BimPropertyOp::Contains => match (indexed, wanted) {
                (BimScalar::Text(haystack), BimScalar::Text(needle)) => {
                    haystack.contains(needle.as_str())
                }
                _ => false,
            },
        }
    }
}
pub(crate) fn scalar_eq(indexed: &BimScalar, wanted: &BimScalar) -> bool {
    match (indexed, wanted) {
        (BimScalar::Integer(left), BimScalar::Integer(right)) => left == right,
        (BimScalar::Real(left), BimScalar::Real(right)) => left.get() == right.get(),
        (BimScalar::Bool(left), BimScalar::Bool(right)) => left == right,
        (BimScalar::Text(left), BimScalar::Text(right)) => left == right,
        // A real and an integer compare as numbers (`0.2` vs `0`, `2.0` vs `2`).
        (left, right) if left.numeric().is_some() && right.numeric().is_some() => {
            left.numeric() == right.numeric()
        }
        _ => false,
    }
}
/// One property predicate: `(pset, property, op, value)`.
///
/// `pset` and `property` are exact names; `value` is compared by
/// [`BimPropertyOp`]. Only elements that declare the property are candidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BimPropertyFilter {
    /// Property-set name (`Pset_WallCommon`, a DGN Item Type, …).
    pub pset: String,
    /// Property name inside that set.
    pub property: String,
    /// The comparison.
    pub op: BimPropertyOp,
    /// The value compared against each stored projection.
    pub value: BimScalar,
}
impl BimPropertyFilter {
    /// Build a predicate.
    pub fn new(
        pset: impl Into<String>,
        property: impl Into<String>,
        op: BimPropertyOp,
        value: BimScalar,
    ) -> BimPropertyFilter {
        BimPropertyFilter {
            pset: pset.into(),
            property: property.into(),
            op,
            value,
        }
    }
}
/// What to return from the BIM rows.
///
/// Facets are **ANDed**; terms inside one facet are **ORed**. Category terms and
/// definition display names are ASCII-case-insensitive; definition ids are
/// matched verbatim. `levels`/`types`/`materials` accept either the composite
/// definition id or its display name (both are tried, any hit counts).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BimFilter {
    /// Category tokens (`IfcWall`, …).
    pub categories: Vec<String>,
    /// Level definition ids or display names.
    pub levels: Vec<String>,
    /// Type definition ids or display names.
    pub types: Vec<String>,
    /// Material definition ids or display names.
    pub materials: Vec<String>,
    /// One property predicate.
    pub property: Option<BimPropertyFilter>,
    /// Restrict to elements whose BIM evidence is this one.
    pub evidence: Option<BimEvidence>,
}
impl BimFilter {
    /// A filter that selects every element with BIM data.
    pub fn new() -> BimFilter {
        BimFilter::default()
    }

    /// Whether any facet or predicate is set.
    pub fn is_empty(&self) -> bool {
        self.categories.is_empty()
            && self.levels.is_empty()
            && self.types.is_empty()
            && self.materials.is_empty()
            && self.property.is_none()
            && self.evidence.is_none()
    }

    /// How many terms the term budget counts (see [`BIM_MAX_FILTER_TERMS`]).
    pub fn term_count(&self) -> usize {
        self.categories.len()
            + self.levels.len()
            + self.types.len()
            + self.materials.len()
            + usize::from(self.property.is_some())
    }

    /// Refuse a filter over [`BIM_MAX_FILTER_TERMS`]; never truncate.
    pub fn validate(&self) -> CadResult<()> {
        let terms = self.term_count();
        if terms > BIM_MAX_FILTER_TERMS {
            return Err(CadError::InvalidInput(format!(
                "{BIM_FILTER_TOO_MANY_TERMS}: {terms} terms exceeds the \
                 {BIM_MAX_FILTER_TERMS}-term budget"
            )));
        }
        Ok(())
    }
}

// --------------------------------------------------------------------- rows ---
/// One property set in a row's summary: its name and property count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BimPropertyCount {
    /// Property-set name.
    pub name: String,
    /// How many properties the set holds.
    pub count: usize,
}
/// One logical component (one [`BimKey`]) as a query row.
///
/// `entity_ids` is every geometry row that maps to this component, sorted.
/// `category`/`name`/`source`/`evidence`/`property_summary` come from the
/// representative element — the lowest [`EntityId`] of the group — so the row is
/// deterministic when segments repeat the same metadata. `*_name` fields are
/// the referenced definition's display name; a document built through
/// `DrawingDatabaseBuilder` cannot hold a dangling reference, so `None` means
/// the element simply has no such facet.
#[derive(Debug, Clone, PartialEq)]
pub struct BimRow {
    /// The component identity this row aggregates over.
    pub object: BimKey,
    /// Every geometry row of the component, ascending.
    pub entity_ids: Vec<EntityId>,
    /// The element category token, as declared.
    pub category: Option<String>,
    /// The element display name, as declared.
    pub name: Option<String>,
    /// The referenced level's display name.
    pub level_name: Option<String>,
    /// The referenced type's display name.
    pub type_name: Option<String>,
    /// The referenced material's display name.
    pub material_name: Option<String>,
    /// The representative element's source provenance.
    pub source: BimSource,
    /// The representative element's evidence.
    pub evidence: BimEvidence,
    /// The representative element's property sets, in declared order.
    pub property_summary: Vec<BimPropertyCount>,
}
/// One bucket of a [`BimSummary`].
///
/// `key` is the grouping key (folded category token, or definition id) and
/// `name` the display spelling (the lexicographically smallest declared spelling
/// for a category, the definition name otherwise).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BimFacetCount {
    /// Grouping key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Components in the bucket.
    pub count: usize,
}
/// Counts over the filtered components.
///
/// Counting goes through [`BimKey`], so a source element split into several
/// geometry rows counts once. `total` counts every matched component;
/// `by_category`/`by_level`/`by_type`/`by_material` only count components that
/// actually declare that facet. No "unknown" bucket is fabricated (ADR-0042 D1),
/// so the facet counts may sum to less than `total`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BimSummary {
    /// Matched components.
    pub total: usize,
    /// Components per category token.
    pub by_category: Vec<BimFacetCount>,
    /// Components per level definition id.
    pub by_level: Vec<BimFacetCount>,
    /// Components per type definition id.
    pub by_type: Vec<BimFacetCount>,
    /// Components per material definition id.
    pub by_material: Vec<BimFacetCount>,
}

// -------------------------------------------------------------------- index ---
/// Per-facet definition table: ids, display names and the keys referencing each.
#[derive(Debug, Clone, Default)]
pub(crate) struct Facet {
    pub(crate) keys_by_id: BTreeMap<String, BTreeSet<BimKey>>,
    names: BTreeMap<String, String>,
    ids_by_name: BTreeMap<String, BTreeSet<String>>,
}
impl Facet {
    pub(crate) fn insert_definition(&mut self, id: &str, name: &str) {
        self.names.insert(id.to_string(), name.to_string());
        self.ids_by_name
            .entry(fold(name))
            .or_default()
            .insert(id.to_string());
    }

    pub(crate) fn name(&self, id: &str) -> Option<&str> {
        self.names.get(id).map(String::as_str)
    }

    /// Resolve filter terms to definition ids. Both the id and the folded
    /// display name are tried for every term; any hit counts.
    pub(crate) fn resolve_ids(&self, terms: &[String]) -> BTreeSet<String> {
        let mut ids = BTreeSet::new();
        for term in terms {
            if self.names.contains_key(term) {
                ids.insert(term.clone());
            }
            if let Some(found) = self.ids_by_name.get(&fold(term)) {
                ids.extend(found.iter().cloned());
            }
        }
        ids
    }

    pub(crate) fn keys_of_ids(&self, ids: &BTreeSet<String>) -> BTreeSet<BimKey> {
        let mut keys = BTreeSet::new();
        for id in ids {
            if let Some(found) = self.keys_by_id.get(id) {
                keys.extend(found.iter().cloned());
            }
        }
        keys
    }
}
/// One component's representative metadata plus every geometry row.
#[derive(Debug, Clone)]
pub(crate) struct BimGroup {
    pub(crate) category: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) source: BimSource,
    pub(crate) level: Option<String>,
    pub(crate) element_type: Option<String>,
    pub(crate) material: Option<String>,
    pub(crate) evidence: BimEvidence,
    pub(crate) psets: Vec<BimPropertySet>,
    pub(crate) entities: BTreeSet<EntityId>,
}
/// The revision-bound BIM index (ADR-0042 D11).
///
/// Built by [`BimIndex::build`] over a [`DrawingDatabase`]; `QueryService`
/// caches it per `(DatabaseId, Revision)`.
#[derive(Debug)]
pub struct BimIndex {
    pub(crate) built_at: (DatabaseId, Revision),
    pub(crate) groups: BTreeMap<BimKey, BimGroup>,
    pub(crate) by_category: BTreeMap<String, BTreeSet<BimKey>>,
    pub(crate) levels: Facet,
    pub(crate) types: Facet,
    pub(crate) materials: Facet,
    pub(crate) by_property: BTreeMap<(String, String), BTreeMap<BimScalar, BTreeSet<BimKey>>>,
    pub(crate) by_evidence: BTreeMap<BimEvidence, BTreeSet<BimKey>>,
}
