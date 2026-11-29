// The BIM filter model: request building, facet toggles, paging and refusals.
import { BIM_PAGE_SIZE } from './bim-query-types.ts';
import type { BimFacetGroupKind, BimFilter, BimQueryPayload } from './bim-query-types.ts';
import { countOf, facetTerms, parseBimPropertyFilter } from './bim-query-values.ts';

export function buildBimQuery(
  filter: BimFilter | null | undefined,
  offset = 0,
  limit = BIM_PAGE_SIZE,
): BimQueryPayload {
  const property = parseBimPropertyFilter(filter?.property);
  const evidence = filter?.evidence === 'declared' || filter?.evidence === 'heuristic'
    ? filter.evidence
    : null;
  return {
    filter: {
      categories: facetTerms(filter?.categories),
      levels: facetTerms(filter?.levels),
      types: facetTerms(filter?.types),
      materials: facetTerms(filter?.materials),
      property,
      evidence,
    },
    offset: countOf(offset, 0),
    limit: countOf(limit, BIM_PAGE_SIZE),
  };
}

/** Whether any facet, property or evidence term is set. */
export function bimFilterActive(filter: BimFilter | null | undefined): boolean {
  if (!filter) return false;
  return filter.categories.length > 0
    || filter.levels.length > 0
    || filter.types.length > 0
    || filter.materials.length > 0
    || filter.property !== null
    || filter.evidence !== null;
}

/** How many terms the filter carries (one per facet value plus the property). */
export function bimFilterCount(filter: BimFilter | null | undefined): number {
  if (!filter) return 0;
  return facetTerms(filter.categories).length
    + facetTerms(filter.levels).length
    + facetTerms(filter.types).length
    + facetTerms(filter.materials).length
    + (filter.property ? 1 : 0)
    + (filter.evidence ? 1 : 0);
}

/** Whether one facet key is selected in its group. */
export function bimFacetActive(
  filter: BimFilter | null | undefined,
  group: BimFacetGroupKind,
  key: unknown,
): boolean {
  if (!filter || typeof key !== 'string') return false;
  const list = groupList(filter, group);
  return list.includes(key);
}

/** The selected keys of one facet group. */
export function groupList(filter: BimFilter, group: BimFacetGroupKind): readonly string[] {
  switch (group) {
    case 'category': return filter.categories;
    case 'level': return filter.levels;
    case 'type': return filter.types;
    case 'material': return filter.materials;
  }
}

/** The filter with one facet key added or removed (the panel's core press). */
export function toggleBimFacet(
  filter: BimFilter,
  group: BimFacetGroupKind,
  key: unknown,
): BimFilter {
  if (typeof key !== 'string' || key.trim().length === 0) return filter;
  const list = groupList(filter, group);
  const next = list.includes(key) ? list.filter(entry => entry !== key) : [...list, key];
  switch (group) {
    case 'category': return { ...filter, categories: next };
    case 'level': return { ...filter, levels: next };
    case 'type': return { ...filter, types: next };
    case 'material': return { ...filter, materials: next };
  }
}

/** Structural equality for two filters (order-sensitive within a facet group). */
export function sameBimFilter(a: BimFilter | null | undefined, b: BimFilter | null | undefined): boolean {
  const left = buildBimQuery(a).filter;
  const right = buildBimQuery(b).filter;
  return JSON.stringify(left) === JSON.stringify(right);
}

// ------------------------------------------------------------------- pages ---

/** One page's placement, derived from the host's total/offset/limit. */
export interface BimPageInfo {
  /** 1-based page number, or `0` when there is nothing to show. */
  readonly page: number;
  /** Number of pages, or `0` when there is nothing to show. */
  readonly pages: number;
  /** 1-based index of the first visible row, or `0` for an empty range. */
  readonly first: number;
  /** 1-based index of the last visible row, or `0` for an empty range. */
  readonly last: number;
  readonly total: number;
  readonly hasPrev: boolean;
  readonly hasNext: boolean;
}

/**
 * Derive one page from the host's own numbers.
 *
 * The honest edges:
 *  * `total = 0` — no rows, no pages (`page`/`pages` are `0`, so the footer is
 *    not offered rather than showing "page 1 / 0");
 *  * `limit = 0` — the host answered a page with no capacity. Nothing is
 *    visible, there is no next page, but the total is still reported;
 *  * `offset >= total` — a stale offset after the document shrank. The range is
 *    empty and Go Previous stays available so the user can get back.
 */
export function bimPageInfo(total: unknown, offset: unknown, limit: unknown): BimPageInfo {
  const size = countOf(total, 0);
  const start = countOf(offset, 0);
  const pageSize = countOf(limit, 0);
  if (size === 0) {
    return { page: 0, pages: 0, first: 0, last: 0, total: 0, hasPrev: false, hasNext: false };
  }
  const pages = pageSize === 0 ? 1 : Math.max(1, Math.ceil(size / pageSize));
  const page = pageSize === 0 ? 1 : Math.min(pages, Math.floor(start / pageSize) + 1);
  if (pageSize === 0 || start >= size) {
    return {
      page,
      pages,
      first: 0,
      last: 0,
      total: size,
      hasPrev: start > 0,
      hasNext: false,
    };
  }
  const first = start + 1;
  const last = Math.min(size, start + pageSize);
  return {
    page,
    pages,
    first,
    last,
    total: size,
    hasPrev: start > 0,
    hasNext: start + pageSize < size,
  };
}

/** The offset of the previous page (never negative). */
export function previousPageOffset(offset: unknown, limit: unknown): number {
  const start = countOf(offset, 0);
  const pageSize = countOf(limit, 0);
  if (pageSize === 0) return 0;
  return Math.max(0, start - pageSize);
}

/** The offset of the next page, or the current offset when there is none. */
export function nextPageOffset(total: unknown, offset: unknown, limit: unknown): number {
  const info = bimPageInfo(total, offset, limit);
  const start = countOf(offset, 0);
  return info.hasNext ? start + countOf(limit, 0) : start;
}

// ------------------------------------------------------------- refusals ------

/** The three kinds a failed BIM command can be. */
export type BimRefusal = 'unsupported' | 'waiting' | 'error';

/** The raw text of an IPC failure, never empty. */
export function reasonText(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error ?? '');
  return text.trim() || 'unknown';
}

/** The `cad_waiting` spelling (with or without a detail suffix). */
const WAITING_RE = /^cad_waiting(?:\s*:|$)/;

/** The `unsupported-runtime: bimQuery` spelling (a trailing detail is allowed). */
const UNSUPPORTED_RE = /^unsupported-runtime:\s*bimQuery(?:\s*:|$)/;

/** The host's "the query is bound to another document" marker (`BIM_STALE`). */
const STALE_RE = /^bim\.stale(?:\s*:|$)/;

/**
 * Whether a refusal is the host's stale-query marker.
 *
 * `cad_bim_query` answers a successful page with `stale: false`; a page bound to
 * another document is an **error** named `bim.stale`. The panel keeps its rows
 * and turns that into the same "document changed, refresh" banner the `stale`
 * field produces, because the user's only correct reaction is the same.
 */
export function isBimStaleRefusal(reason: unknown): boolean {
  return STALE_RE.test(String(reason ?? '').trim());
}

/**
 * Classify one refusal.
 *
 * Only the two stable markers are recognised; everything else (including a
 * carrier answering `unsupported_on_surface_mode: …`) is an ordinary error whose
 * words the panel prints verbatim.
 */
export function bimRefusal(reason: unknown): BimRefusal {
  const text = String(reason ?? '').trim();
  if (UNSUPPORTED_RE.test(text)) return 'unsupported';
  if (WAITING_RE.test(text)) return 'waiting';
  return 'error';
}
