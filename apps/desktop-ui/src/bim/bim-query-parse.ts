// Parsing the host's `cad_bim_query` answer (rows, facets and the summary).
import { BIM_PAGE_SIZE } from './bim-query-types.ts';
import type {
  BimFacet, BimObjectRef, BimPropertySummaryEntry, BimQueryAnswer, BimRow, BimSource, BimSummary,
} from './bim-query-types.ts';
import { countOf, recordOf, safeNumber, textOrNull } from './bim-query-values.ts';

// ----------------------------------------------------------------- parsing ---

/** One row's `object` identity, or `null` when it cannot be addressed. */
function parseObject(value: unknown): BimObjectRef | null {
  const fields = recordOf(value);
  if (!fields) return null;
  if (fields.kind === 'entity') {
    const entityId = safeNumber(fields.entityId);
    return entityId !== null && entityId >= 0 ? { kind: 'entity', entityId } : null;
  }
  if (fields.kind === 'source') {
    const connector = textOrNull(fields.connector);
    const documentId = textOrNull(fields.documentId);
    const id = textOrNull(fields.id);
    if (!connector || !documentId || !id) return null;
    return { kind: 'source', connector, documentId, id };
  }
  return null;
}

/** The row's provenance block, or `null` when it names no connector. */
function parseSource(value: unknown): BimSource | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const connector = textOrNull(fields.connector);
  if (!connector) return null;
  return {
    connector,
    documentId: textOrNull(fields.documentId),
    id: textOrNull(fields.id),
    nativeId: textOrNull(fields.nativeId),
  };
}

/** The row's `entityIds`: every safe non-negative integer, de-duplicated. */
function parseEntityIds(value: unknown): number[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<number>();
  const ids: number[] = [];
  for (const raw of value) {
    const id = safeNumber(raw);
    if (id === null || id < 0 || seen.has(id)) continue;
    seen.add(id);
    ids.push(id);
  }
  return ids;
}

function parsePropertySummary(value: unknown): BimPropertySummaryEntry[] {
  if (!Array.isArray(value)) return [];
  const entries: BimPropertySummaryEntry[] = [];
  for (const raw of value) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const name = textOrNull(fields.name);
    if (!name) continue;
    entries.push({ name, count: countOf(fields.count, 0) });
  }
  return entries;
}

function parseRow(value: unknown): BimRow | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const object = parseObject(fields.object);
  if (!object) return null;
  return {
    object,
    entityIds: parseEntityIds(fields.entityIds),
    category: textOrNull(fields.category),
    name: textOrNull(fields.name),
    levelName: textOrNull(fields.levelName),
    typeName: textOrNull(fields.typeName),
    materialName: textOrNull(fields.materialName),
    source: parseSource(fields.source),
    evidence: textOrNull(fields.evidence),
    propertySummary: parsePropertySummary(fields.propertySummary),
  };
}

/**
 * Parse one `cad_bim_query` answer, or `null` when the payload is unusable.
 *
 * `null` is a **contract failure** the store reports (`bim.read_failed`), never
 * an empty page: an answer with no `rows` array cannot be read as "no rows",
 * because that would turn a broken reply into a successful empty filter. The
 * same holds for the nested `summary` block: an answer without it is not the
 * frozen one-command shape (and an empty summary would wrongly read as "this
 * document has no BIM data"). Individual malformed rows are skipped (a row with
 * no addressable object is not rendered), which is the same choice the layers
 * palette makes for a row with no name.
 */
export function parseBimQueryAnswer(value: unknown): BimQueryAnswer | null {
  const fields = recordOf(value);
  if (!fields) return null;
  if (!Array.isArray(fields.rows)) return null;
  const total = safeNumber(fields.total);
  if (total === null || total < 0) return null;
  const summary = parseBimSummary(fields.summary);
  if (!summary) return null;
  const rows: BimRow[] = [];
  for (const raw of fields.rows) {
    const row = parseRow(raw);
    if (row) rows.push(row);
  }
  return {
    databaseId: safeNumber(fields.databaseId),
    revision: safeNumber(fields.revision),
    total,
    offset: countOf(fields.offset, 0),
    limit: countOf(fields.limit, BIM_PAGE_SIZE),
    stale: fields.stale === true,
    rows,
    summary,
  };
}

function parseFacets(value: unknown): BimFacet[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<string>();
  const facets: BimFacet[] = [];
  for (const raw of value) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const key = textOrNull(fields.key);
    if (!key || seen.has(key)) continue;
    seen.add(key);
    facets.push({ key, name: textOrNull(fields.name), count: countOf(fields.count, 0) });
  }
  return facets;
}

/**
 * Parse the `summary` block of one query answer, or `null` when it is unusable.
 *
 * The four facet lists are the host's own lists; a missing list is an empty
 * group, not a fabricated one. The block's own `total` is documented (it equals
 * the answer's `total`), so a block without it is not the frozen shape.
 */
export function parseBimSummary(value: unknown): BimSummary | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const total = safeNumber(fields.total);
  if (total === null || total < 0) return null;
  return {
    total,
    byCategory: parseFacets(fields.byCategory),
    byLevel: parseFacets(fields.byLevel),
    byType: parseFacets(fields.byType),
    byMaterial: parseFacets(fields.byMaterial),
  };
}

/** The stable key one row is rendered (and paginated) under. */
export function bimRowKey(row: BimRow): string {
  const object = row.object;
  return object.kind === 'source'
    ? `source:${object.connector}:${object.documentId}:${object.id}`
    : `entity:${object.entityId}`;
}

/** The entity ids a row selects (deduplicated, safe integers only). */
export function bimSelectionIds(row: BimRow | null | undefined): number[] {
  return parseEntityIds(row?.entityIds);
}
