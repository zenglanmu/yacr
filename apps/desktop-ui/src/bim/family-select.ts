// Selecting every drawing instance of one imported BIM family type.
//
// The panel asks the same `cad_bim_query` channel the browse/schedule panels
// read, filtered to one type id, pages through the answer (bounded), collects
// every geometry row's entity ids (de-duplicated, first-seen order) and then
// sends one `cad_select_entities` request. Nothing is selected locally: a
// resolved promise is an acknowledgement and the next status poll is the real
// selection. A refusal is returned verbatim as `{kind:'error', reason}`.
import {
  BIM_PAYLOAD_INVALID,
  BIM_QUERY_COMMAND,
  buildBimQuery,
  parseBimQueryAnswer,
  reasonText,
} from './bim-query.ts';
import type { BimFilter, Invoke } from './bim-query.ts';
import { selectBimEntities } from './selection.ts';

/** One page asks for up to this many components (the host may cap lower). */
export const FAMILY_QUERY_LIMIT = 1000;

/** The hard page cap; more remaining components refuse explicitly. */
export const FAMILY_QUERY_MAX_PAGES = 20;

/** The local reason when a type has no selectable drawing instances. */
export const FAMILY_NO_INSTANCES = 'bim.family.no_instances';

/** The local reason when the page cap is reached before `total`. */
export const FAMILY_SELECTION_TRUNCATED = 'bim.family.selection_truncated';

/** The outcome of one family-type selection request. */
export type BimFamilySelectResult =
  | { readonly kind: 'ok'; readonly count: number }
  | { readonly kind: 'error'; readonly reason: string };

function familyFilter(typeId: string): BimFilter {
  return {
    categories: [],
    levels: [],
    types: [typeId],
    materials: [],
    property: null,
    evidence: null,
  };
}

/**
 * Select every drawing instance of `typeId`.
 *
 * Empty results return `FAMILY_NO_INSTANCES` instead of sending an empty
 * selection; exceeding the page cap returns `FAMILY_SELECTION_TRUNCATED` instead
 * of a partial selection. Host refusals (query or selection) travel verbatim.
 */
export async function selectBimFamilyType(
  invoke: Invoke,
  typeId: string,
): Promise<BimFamilySelectResult> {
  const id = typeof typeId === 'string' ? typeId.trim() : '';
  if (id.length === 0) return { kind: 'error', reason: FAMILY_NO_INSTANCES };
  const filter = familyFilter(id);
  const ids: number[] = [];
  const seen = new Set<number>();
  let offset = 0;
  let done = false;
  for (let page = 0; page < FAMILY_QUERY_MAX_PAGES; page += 1) {
    const payload = buildBimQuery(filter, offset, FAMILY_QUERY_LIMIT);
    let raw: unknown;
    try {
      raw = await invoke(BIM_QUERY_COMMAND, { ...payload });
    } catch (error) {
      return { kind: 'error', reason: reasonText(error) };
    }
    const answer = parseBimQueryAnswer(raw);
    if (!answer) return { kind: 'error', reason: BIM_PAYLOAD_INVALID };
    for (const row of answer.rows) {
      for (const entityId of row.entityIds) {
        if (seen.has(entityId)) continue;
        seen.add(entityId);
        ids.push(entityId);
      }
    }
    if (answer.total === 0) {
      done = true;
      break;
    }
    // A well-formed page returns rows for its window; a page whose rows were all
    // malformed still advances by the answer's own page size so the loop can
    // never spin on the same offset.
    const step = answer.rows.length > 0
      ? answer.rows.length
      : (answer.limit > 0 ? answer.limit : FAMILY_QUERY_LIMIT);
    offset += step;
    if (offset >= answer.total) {
      done = true;
      break;
    }
  }
  if (!done) return { kind: 'error', reason: FAMILY_SELECTION_TRUNCATED };
  if (ids.length === 0) return { kind: 'error', reason: FAMILY_NO_INSTANCES };
  const selected = await selectBimEntities(invoke, ids);
  if (selected.kind === 'error') return { kind: 'error', reason: selected.reason };
  if (selected.kind === 'invalid') return { kind: 'error', reason: FAMILY_NO_INSTANCES };
  return { kind: 'ok', count: selected.count };
}
