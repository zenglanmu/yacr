// The BIM query wire contract: phases, filters, rows and the answer shape.
/** The Tauri IPC arguments this module sends. */
export type InvokeArgs = Record<string, unknown> | Uint8Array | number[] | ArrayBuffer;

/** The typed IPC call the store needs (`invoke` satisfies it). */
export type Invoke = (command: string, args?: InvokeArgs) => Promise<unknown>;

/** The query command: one filtered, paged page of logical BIM components. */
export const BIM_QUERY_COMMAND = 'cad_bim_query';

/**
 * The fixed page size. The panel has one size, so "next page" is always one
 * `limit` further and a wire that answers a different `limit` cannot desync the
 * offset: the answer's own `limit` is what the next request uses.
 */
export const BIM_PAGE_SIZE = 100;

/**
 * The stable refusal of a carrier with no BIM query channel.
 *
 * A `dom-canvas` carrier (browser, Android WebView on the wasm session, X11)
 * answers `unsupported-runtime: bimQuery` — never an empty table that would read
 * as "this drawing has no BIM data".
 */
export const BIM_UNSUPPORTED_MARKER = 'unsupported-runtime: bimQuery';

/** The host's "no session yet" code: a loading state, never an empty answer. */
export const BIM_WAITING_CODE = 'cad_waiting';

/**
 * The stable reason the store reports for an unreadable answer.
 *
 * A payload that is not the documented shape is a contract failure; it is never
 * folded into an empty page (which would read as "no BIM data").
 */
export const BIM_PAYLOAD_INVALID = 'bim.invalid_payload';

/**
 * The result area's states.
 *
 * `filtered-empty` and `empty` are deliberately separate: one says "the filter
 * matched nothing", the other "this drawing has no BIM data". `unsupported` and
 * `waiting` are not empty states at all — they mean the panel never got an
 * answer it could show.
 */
export type BimPhase =
  | 'idle'
  | 'loading'
  | 'ready'
  | 'empty'
  | 'filtered-empty'
  | 'waiting'
  | 'unsupported'
  | 'error';

/** The closed set of property-value kinds the wire accepts. */
export type BimValueKind = 'text' | 'real' | 'integer' | 'bool';

/** One typed property value as `cad_bim_query` carries it. */
export interface BimValue {
  readonly kind: BimValueKind;
  readonly value: string | number | boolean;
}

/** The three property comparison operators. */
export type BimPropertyOp = 'eq' | 'ne' | 'contains';

/** One `(pset, property) op value` filter. */
export interface BimPropertyFilter {
  readonly pset: string;
  readonly property: string;
  readonly op: BimPropertyOp;
  readonly value: BimValue;
}

/** The persisted evidence token a row can carry. */
export type BimEvidence = 'declared' | 'heuristic';

/**
 * The filter the query carries.
 *
 * The arrays are **ANDed** by the host (one term each) and the panel sends the
 * host's own facet keys. `evidence` is modelled because the wire has it, but the
 * panel's first version exposes only the four facet groups and the property
 * filter; it always sends `null` there.
 */
export interface BimFilter {
  readonly categories: readonly string[];
  readonly levels: readonly string[];
  readonly types: readonly string[];
  readonly materials: readonly string[];
  readonly property: BimPropertyFilter | null;
  readonly evidence: BimEvidence | null;
}

/** The request body the query command takes. */
export interface BimQueryPayload {
  readonly filter: BimFilter;
  readonly offset: number;
  readonly limit: number;
}

/** The facet groups the summary answer carries, in the panel's order. */
export type BimFacetGroupKind = 'category' | 'level' | 'type' | 'material';

/**
 * One logical component's identity: the persisted source key when the element
 * declared one, otherwise the element's own id.
 */
export type BimObjectRef =
  | {
    readonly kind: 'source';
    readonly connector: string;
    readonly documentId: string;
    readonly id: string;
  }
  | { readonly kind: 'entity'; readonly entityId: number };

/** Where one component came from (the row's provenance block). */
export interface BimSource {
  readonly connector: string;
  /** The source document's own identifier, when it had one. */
  readonly documentId: string | null;
  /** The element's identifier inside that document, when it had one. */
  readonly id: string | null;
  readonly nativeId: string | null;
}

/** One `Pset (count)` summary entry. */
export interface BimPropertySummaryEntry {
  readonly name: string;
  readonly count: number;
}

/** One logical component as `cad_bim_query` describes it. */
export interface BimRow {
  readonly object: BimObjectRef;
  /** Every geometry row of this component (one entry for a single-mesh wall). */
  readonly entityIds: readonly number[];
  readonly category: string | null;
  readonly name: string | null;
  readonly levelName: string | null;
  readonly typeName: string | null;
  readonly materialName: string | null;
  readonly source: BimSource | null;
  /** `declared`/`heuristic`, or any other host token (shown verbatim). */
  readonly evidence: string | null;
  readonly propertySummary: readonly BimPropertySummaryEntry[];
}

/** One parsed `cad_bim_query` answer: the page and the facet summary together. */
export interface BimQueryAnswer {
  readonly databaseId: number | null;
  readonly revision: number | null;
  readonly total: number;
  readonly offset: number;
  readonly limit: number;
  /** The host says the document changed after this answer was built. */
  readonly stale: boolean;
  readonly rows: readonly BimRow[];
  /** Counts over the same filtered set (`summary.total === total`). */
  readonly summary: BimSummary;
}

/** One facet entry: the host's key, its display name (or `null`) and its count. */
export interface BimFacet {
  readonly key: string;
  readonly name: string | null;
  readonly count: number;
}

/** The four facet lists of one summary answer. */
export interface BimSummary {
  readonly total: number;
  readonly byCategory: readonly BimFacet[];
  readonly byLevel: readonly BimFacet[];
  readonly byType: readonly BimFacet[];
  readonly byMaterial: readonly BimFacet[];
}
