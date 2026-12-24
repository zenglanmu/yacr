// Pure selection projection for the mechanical FeatureManager design tree.
//
// The host's `cad_status.selection` block is the only source of selected object
// ids: a single selected object carries an `id` property row whose value is the
// entity id decimal string. A multi selection's `id` row is mixed (no value), so
// it yields no ids here instead of inventing one.
//
// A tree row can share its target id with other rows — an applied feature row
// projects the same target id as its body. The selected row is therefore picked
// by a deterministic kind priority, and a feature row is never matched
// automatically; only an explicit click/keyboard choice keeps that feature row
// highlighted while its target still belongs to the current selection.
//
// No React, DOM, IPC or storage here.

import type { MechanicalRow } from './tree.ts';

/** The structurally readable part of a validated selection slice. */
export interface TreeSelectionSlice {
  readonly count?: unknown;
  readonly rows?: unknown;
}

/** Kinds that reliably map a selected entity id back to one tree row. */
const MATCH_KIND_ORDER: readonly string[] = [
  'component',
  'body',
  'sketch',
  'mate',
  'weldment',
];

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/** The stable row key shared with the tree rows' `data-row-key`. */
export function mechanicalRowKey(row: MechanicalRow): string {
  switch (row.kind) {
    case 'feature': return `feature:${row.id}:${row.order ?? 0}`;
    case 'component': return `component:${row.id}`;
    case 'mate': return `mate:${row.id}`;
    case 'sketch': return `sketch:${row.id}`;
    case 'weldment': return `weldment:${row.token}:${row.id}`;
    case 'cutlist': return `cutlist:${row.id}`;
    case 'body': return `body:${row.id}`;
    default: return `${row.kind}:${row.id}`;
  }
}

/** The real entity ids a row projects: its own id plus sketch members. */
export function mechanicalRowTargetIds(row: MechanicalRow): number[] {
  const ids: number[] = [];
  const add = (value: unknown): void => {
    if (typeof value !== 'number' || !Number.isSafeInteger(value) || value < 0) return;
    if (!ids.includes(value)) ids.push(value);
  };
  add(row.id);
  if (Array.isArray(row.members)) {
    for (const member of row.members) add(member);
  }
  return ids;
}

/**
 * Parse the selected entity ids from the selection block's `id` row(s).
 *
 * Only a positive integer `count` together with a decimal `id` value counts;
 * absent, mixed (`value: null`) or non-numeric ids stay empty. Nothing is
 * synthesised for a multi selection whose id row is mixed.
 */
export function selectedEntityIds(
  selection: TreeSelectionSlice | null | undefined,
): number[] {
  if (!selection || typeof selection !== 'object') return [];
  const count = selection.count;
  if (typeof count !== 'number' || !Number.isSafeInteger(count) || count <= 0) return [];
  const rawRows = selection.rows;
  if (!Array.isArray(rawRows)) return [];
  const ids: number[] = [];
  for (const raw of rawRows) {
    const row = recordOf(raw);
    if (row === null || row.key !== 'id') continue;
    if (typeof row.value !== 'string' || !/^[0-9]+$/.test(row.value)) continue;
    const parsed = Number(row.value);
    if (!Number.isSafeInteger(parsed) || parsed < 0) continue;
    if (!ids.includes(parsed)) ids.push(parsed);
  }
  return ids;
}

/**
 * The row key the tree should highlight for the current selection, or `null`.
 *
 * `localKey` is the row the user just clicked or activated. It wins only while
 * that row still exists and shares at least one real target id with the current
 * selection, so clicking a feature row does not jump to the body row that
 * carries the same target id. Without a usable local key, reliable kinds are
 * checked in order (component → body → sketch → mate → weldment); a feature row
 * is never selected automatically.
 */
export function selectedTreeRowKey(
  rows: readonly MechanicalRow[],
  selection: TreeSelectionSlice | null | undefined,
  localKey: string | null = null,
): string | null {
  const selectedIds = selectedEntityIds(selection);
  if (selectedIds.length === 0) return null;
  const list: readonly MechanicalRow[] = Array.isArray(rows) ? rows : [];
  const wanted = new Set(selectedIds);
  const matches = (row: MechanicalRow): boolean =>
    mechanicalRowTargetIds(row).some(id => wanted.has(id));

  if (typeof localKey === 'string' && localKey !== '') {
    const localRow = list.find(row => mechanicalRowKey(row) === localKey);
    if (localRow !== undefined && matches(localRow)) return localKey;
  }

  for (const kind of MATCH_KIND_ORDER) {
    for (const row of list) {
      if (row.kind !== kind) continue;
      if (matches(row)) return mechanicalRowKey(row);
    }
  }
  return null;
}
