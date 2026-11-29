#![allow(unused_imports, unused_macros)]
use super::*;

/// The `cad_bim_query` answer: the page **and** the same filter's summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BimQueryResponse {
    /// The database the page was answered from; `0` when no document is open.
    pub database_id: u64,
    /// The database revision the page is bound to; `0` when no document is open.
    pub revision: u64,
    /// Matched components (not rows of the current page).
    pub total: usize,
    /// The window the caller asked for.
    pub offset: usize,
    /// The window the caller asked for (`0` = total only, per `QueryPage`).
    pub limit: usize,
    /// The page's rows.
    pub rows: Vec<BimRowWire>,
    /// Always `false` on a successful answer: a query bound to another document
    /// is [`BIM_STALE`], an error, never a successful page flagged stale.
    pub stale: bool,
    /// Counts over the same filtered components as `total`, in one round trip.
    ///
    /// The block is the former summary command's answer, unchanged in shape. Its
    /// own `total` is the same fact as this response's `total`
    /// (`summary.total == total`): both count the **whole** filtered set, not the
    /// current page.
    pub summary: BimSummaryWire,
}
/// One bucket of a summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BimFacetCountWire {
    /// Grouping key (folded category token, or definition id).
    pub key: String,
    /// Display spelling.
    pub name: String,
    /// Components in the bucket.
    pub count: usize,
}
impl BimFacetCountWire {
    /// Project one backend bucket.
    pub fn from_count(count: &BimFacetCount) -> BimFacetCountWire {
        BimFacetCountWire {
            key: count.key.clone(),
            name: count.name.clone(),
            count: count.count,
        }
    }
}
/// Counts over the filtered components.
///
/// Counting goes through the component key, so one source element split into
/// several geometry rows counts once. Facets only count components that declare
/// them, so they may sum to less than [`Self::total`] (no "unknown" bucket is
/// fabricated).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BimSummaryWire {
    /// Matched components.
    pub total: usize,
    /// Components per category token.
    pub by_category: Vec<BimFacetCountWire>,
    /// Components per level definition.
    pub by_level: Vec<BimFacetCountWire>,
    /// Components per type definition.
    pub by_type: Vec<BimFacetCountWire>,
    /// Components per material definition.
    pub by_material: Vec<BimFacetCountWire>,
}
impl BimSummaryWire {
    /// Project a backend summary.
    pub fn from_summary(summary: &BimSummary) -> BimSummaryWire {
        BimSummaryWire {
            total: summary.total,
            by_category: summary
                .by_category
                .iter()
                .map(BimFacetCountWire::from_count)
                .collect(),
            by_level: summary
                .by_level
                .iter()
                .map(BimFacetCountWire::from_count)
                .collect(),
            by_type: summary
                .by_type
                .iter()
                .map(BimFacetCountWire::from_count)
                .collect(),
            by_material: summary
                .by_material
                .iter()
                .map(BimFacetCountWire::from_count)
                .collect(),
        }
    }
}

// ----------------------------------------------------------------- conversion ---
/// A database id on the wire.
///
/// Ids are minted from a monotonic counter; the `u64` wire type is the
/// frontend's `number` and is far wider than any id this build mints. The `0`
/// answer means "no document is open".
pub(crate) fn wire_id(id: u128) -> u64 {
    id as u64
}
pub(crate) fn wire_database(database: Option<DatabaseId>) -> u64 {
    database.map(|id| wire_id(id.0)).unwrap_or(0)
}
/// Build the `cad_bim_query` answer from one backend page and its summary.
///
/// The summary block is the same filtered set's counts. A no-document host answers
/// the default (empty) summary alongside the empty page: nothing was counted
/// because nothing is open, which is the `QueryPage` contract rather than a
/// fabricated zero-component document.
pub fn query_response(
    page: QueryPage<BimRow>,
    summary: &BimSummary,
    database: Option<DatabaseId>,
) -> BimQueryResponse {
    BimQueryResponse {
        database_id: wire_database(database),
        revision: page.request.revision.0,
        total: page.total,
        offset: page.request.offset,
        limit: page.request.limit,
        rows: page.rows.iter().map(BimRowWire::from_row).collect(),
        // A stale document is the backend's `StaleResult` error, not a page.
        stale: false,
        summary: BimSummaryWire::from_summary(summary),
    }
}
