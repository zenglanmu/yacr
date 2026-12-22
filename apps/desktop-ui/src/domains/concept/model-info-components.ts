// Pure reader for the Model Info > Components page.
//
// The rows are the drawing's real block-definition projection
// (`cad_status.blocks`): each definition contributes its stored name and its
// real member count. A definition without a stored name stays unnamed, a
// member count the host did not report stays `null`, and nothing else (no
// thumbnail, description, collection or usage count) is invented. The view
// keeps the host's order and lists every reported definition without a display
// cap; only the page's list box scrolls.
import type { CadBlockStatus } from '../../cad/cad-status-drawing.ts';

/** The host fields the Components page reads. */
export interface ModelInfoComponentsSource {
  readonly documentLabel?: string | null;
  readonly loading?: boolean;
  /** The additive `cad_status.blocks` projection; absent when not reported. */
  readonly blocks?: readonly CadBlockStatus[] | null;
}

export type ModelInfoComponentsState =
  | 'loading'
  | 'no-document'
  | 'unavailable'
  | 'empty'
  | 'rows';

/** One read-only definition row. */
export interface ModelInfoComponentsRow {
  /** Stable host-order key: only the position in the reported list. */
  readonly id: string;
  /** The stored name, trimmed; `null` when the definition has no name. */
  readonly name: string | null;
  /** The real member count, or `null` when the host value is unusable. */
  readonly memberCount: number | null;
}

export interface ModelInfoComponentsView {
  readonly state: ModelInfoComponentsState;
  readonly rows: readonly ModelInfoComponentsRow[];
  /** Number of definitions the host reported (equals `rows.length`). */
  readonly total: number;
}

function storedName(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  return trimmed === '' ? null : trimmed;
}

function reportedCount(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
    ? value
    : null;
}

function nonEmpty(value: string | null | undefined): boolean {
  return typeof value === 'string' && value.trim().length > 0;
}

const EMPTY: readonly ModelInfoComponentsRow[] = Object.freeze([]);

/**
 * Resolve the Components page from the real status.
 *
 * Order of precedence: a loading document reports `loading`; a missing
 * document label reports `no-document`; a status without the `blocks`
 * projection (host omitted it / the read failed) reports `unavailable`; an
 * empty projection reports `empty`; otherwise every definition becomes a row
 * in host order with no cap.
 */
export function modelInfoComponents(
  source: ModelInfoComponentsSource | null | undefined,
): ModelInfoComponentsView {
  if (source?.loading === true) {
    return { state: 'loading', rows: EMPTY, total: 0 };
  }
  if (!nonEmpty(source?.documentLabel)) {
    return { state: 'no-document', rows: EMPTY, total: 0 };
  }
  const blocks = source?.blocks;
  if (blocks === undefined || blocks === null || !Array.isArray(blocks)) {
    return { state: 'unavailable', rows: EMPTY, total: 0 };
  }
  const rows: ModelInfoComponentsRow[] = blocks.map((entry, index) => {
    const record = (entry ?? null) as Partial<CadBlockStatus> | null;
    return {
      id: `block-${index}`,
      name: storedName(record?.name),
      memberCount: reportedCount(record?.memberCount),
    };
  });
  return {
    state: rows.length === 0 ? 'empty' : 'rows',
    rows: rows.length === 0 ? EMPTY : Object.freeze(rows),
    total: rows.length,
  };
}
