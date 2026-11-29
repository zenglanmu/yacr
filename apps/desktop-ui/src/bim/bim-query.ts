// The BIM browse panel's wire model: the one `cad_bim_query` contract
// (ADR-0042 Phase 3), its normalisation and the pure filter → request mapping.
//
// Pure data + functions only (no React, no JSX, no DOM), the same shape
// `layers/layers.ts` and `fonts/fonts.ts` use: the panel's behaviour is unit
// testable without a window.
//
// # Wire shape (frozen by the host lane)
//
//   cad_bim_query  { filter, offset, limit }
//     filter: {
//       categories: [string], levels: [string], types: [string], materials: [string],
//       property: null | { pset, property, op: "eq" | "ne" | "contains",
//                          value: { kind: "text" | "real" | "integer" | "bool", value } },
//       evidence: null | "declared" | "heuristic"
//     }
//
//   cad_bim_query -> { databaseId, revision, total, offset, limit, stale,
//                      rows: [{ object, entityIds, category, name, levelName,
//                               typeName, materialName, source, evidence,
//                               propertySummary: [{ name, count }] }],
//                      summary: { total, byCategory, byLevel, byType, byMaterial } }
//                      // each facet: { key, name, count }
//                      // one round trip answers both; summary.total === total
//
// # Three rules this module is built around
//
//  * **Nothing is invented.** A facet value the host did not send is not added;
//    the panel's chips are exactly the host's list. A row field the host sent as
//    `null` stays `null` here — the view layer renders the catalog's "unset"
//    label, never an empty cell or the word `null`.
//  * **A refusal is not an empty answer.** `unsupported-runtime: bimQuery` (a
//    `dom-canvas` carrier with no BIM query channel) and `cad_waiting` (no
//    session yet) are distinct from `{ total: 0 }`. [`bimRefusal`] owns that
//    classification; the panel renders each state differently.
//  * **The request is built from what the user chose.** Facet keys are trimmed
//    and de-duplicated but never re-spelled or case-folded: they are the host's
//    own facet keys. The property value's kind is inferred once, here, so the
//    form and the wire can never disagree.

export type {
  BimEvidence, BimFacet, BimFacetGroupKind, BimFilter, BimObjectRef, BimPhase, BimPropertyFilter,
  BimPropertyOp, BimPropertySummaryEntry, BimQueryAnswer, BimQueryPayload, BimRow, BimSource,
  BimSummary, BimValue, BimValueKind, Invoke, InvokeArgs,
} from './bim-query-types.ts';
export type { BimPageInfo } from './bim-query-filter.ts';
export type { BimPropertyDraft } from './bim-query-values.ts';
export type { BimRefusal } from './bim-query-filter.ts';
export {
  BIM_PAGE_SIZE, BIM_PAYLOAD_INVALID, BIM_QUERY_COMMAND, BIM_UNSUPPORTED_MARKER, BIM_WAITING_CODE,
} from './bim-query-types.ts';
export {
  EMPTY_BIM_FILTER, EMPTY_BIM_PROPERTY_DRAFT, bimDraftValueKind, bimEvidenceKey, bimOperatorKey,
  bimPropertyDraft, bimValueKindKey, buildBimPropertyFilter, emptyBimFilter, facetTerms,
  inferBimValue, parseBimPropertyFilter, textOrNull,
} from './bim-query-values.ts';
export {
  bimFacetActive, bimFilterActive, bimFilterCount, bimPageInfo, bimRefusal, buildBimQuery,
  groupList, isBimStaleRefusal, nextPageOffset, previousPageOffset, reasonText, sameBimFilter,
  toggleBimFacet,
} from './bim-query-filter.ts';
export {
  bimRowKey, bimSelectionIds, parseBimQueryAnswer, parseBimSummary,
} from './bim-query-parse.ts';
