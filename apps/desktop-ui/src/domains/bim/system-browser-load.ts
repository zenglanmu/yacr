// The System Browser's bounded, paged row loader.
//
// One pure async function over the host's `cad_bim_query` wire: it asks only
// for the MEP categories the browser can show, so the 1000-row bound and the
// host's `total` both describe the MEP set (a document with thousands of
// walls/doors can no longer push every duct out of the loaded window and fake
// an empty browser). Every page request carries the previous answer's own
// `offset + limit` window, so a malformed row that `parseBimQueryAnswer` skips
// cannot make the next offset repeat the end of the previous page. Rows are
// de-duplicated by `bimRowKey`.
//
// The answer's databaseId/revision must stay the same across pages; a change
// mid-pagination is reported as `stale` (the caller can refresh) instead of
// mixing two document revisions. The loader never retries behind the caller's
// back and never invents rows.
import {
  BIM_PAGE_SIZE,
  BIM_PAYLOAD_INVALID,
  BIM_QUERY_COMMAND,
  bimRefusal,
  buildBimQuery,
  emptyBimFilter,
  parseBimQueryAnswer,
  reasonText,
  bimRowKey,
} from '../../bim/bim-query.ts';
import type { BimRow, Invoke } from '../../bim/bim-query.ts';
import { SYSTEM_BROWSER_CATEGORIES } from './system-browser-model.ts';

/** Most MEP rows one browser panel loads; beyond this the count is reported. */
export const MAX_SYSTEM_BROWSER_ROWS = 1000;

export type SystemBrowserLoadPhase =
  | 'ready'
  | 'empty'
  | 'unsupported'
  | 'waiting'
  | 'error'
  | 'stale';

export interface SystemBrowserLoadResult {
  readonly phase: SystemBrowserLoadPhase;
  readonly rows: readonly BimRow[];
  readonly total: number;
  readonly truncated: boolean;
  readonly reason: string | null;
}

export interface SystemBrowserLoadOptions {
  readonly maxRows?: number;
  readonly pageSize?: number;
  /** Checked before each request and after each await; true stops the load. */
  readonly isCancelled?: () => boolean;
}

const CANCELLED: SystemBrowserLoadResult = Object.freeze({
  phase: 'empty', rows: Object.freeze([]), total: 0, truncated: false, reason: null,
});

function failure(phase: SystemBrowserLoadPhase, reason: string): SystemBrowserLoadResult {
  return Object.freeze({ phase, rows: Object.freeze([]), total: 0, truncated: false, reason });
}

export async function loadSystemBrowserRows(
  invoke: Invoke,
  options: SystemBrowserLoadOptions = {},
): Promise<SystemBrowserLoadResult> {
  const maxRows = Math.max(1, options.maxRows ?? MAX_SYSTEM_BROWSER_ROWS);
  const pageSize = Math.max(1, options.pageSize ?? BIM_PAGE_SIZE);
  const isCancelled = options.isCancelled ?? (() => false);
  const filter = { ...emptyBimFilter(), categories: [...SYSTEM_BROWSER_CATEGORIES] };
  const rows: BimRow[] = [];
  const seen = new Set<string>();
  let offset = 0;
  let total = 0;
  let databaseId: number | null | undefined;
  let revision: number | null | undefined;
  let first = true;
  try {
    while (rows.length < maxRows) {
      if (isCancelled()) return CANCELLED;
      const answer = await invoke(BIM_QUERY_COMMAND, {
        ...buildBimQuery(filter, offset, pageSize),
      });
      if (isCancelled()) return CANCELLED;
      const parsed = parseBimQueryAnswer(answer);
      if (!parsed) return failure('error', BIM_PAYLOAD_INVALID);
      if (first) {
        databaseId = parsed.databaseId;
        revision = parsed.revision;
        first = false;
      } else if (parsed.databaseId !== databaseId || parsed.revision !== revision) {
        return failure('stale', 'bim.stale');
      }
      total = parsed.total;
      for (const row of parsed.rows) {
        const key = bimRowKey(row);
        if (seen.has(key)) continue;
        seen.add(key);
        rows.push(row);
        if (rows.length >= maxRows) break;
      }
      const next = parsed.offset + parsed.limit;
      if (parsed.rows.length === 0 || parsed.limit <= 0 || next <= offset || rows.length >= total) break;
      offset = next;
    }
    return Object.freeze({
      phase: rows.length === 0 ? 'empty' : 'ready',
      rows: Object.freeze(rows),
      total,
      truncated: total > rows.length,
      reason: null,
    });
  } catch (error) {
    const reason = reasonText(error);
    const refusal = bimRefusal(reason);
    return failure(
      refusal === 'unsupported' ? 'unsupported' : refusal === 'waiting' ? 'waiting' : 'error',
      reason,
    );
  }
}
