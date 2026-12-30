// Pure model for grouping BIM Properties selection rows by parameter set.
//
// The host emits dynamic PSet rows in the shared `Bim` group with a stable key
// (`bim.pset.{set}.{property}`) and a source-data label composed as
// `{pset}.{property}` (for example `Identity Data.Category`). The Properties
// palette renders those rows under the pset name so the panel reads like the
// reference's parameter-set sections without changing the host row data.
//
// Everything here is plain data: no React, no DOM, no imports and no I/O. The
// input rows are returned by reference, never copied or rewritten. Non-pset
// rows keep their original group, order and position; a pset's rows stay
// contiguous at the group position where that pset first appears.

/** The minimal selection-row fields the pset grouping reads. */
export interface BimPsetRowLike {
  readonly key: string;
  /** Source-data label `{pset}.{property}` on dynamic PSet rows. */
  readonly label?: string | null;
  readonly group: string;
}

/** One host selection group (`groupSelectionRows` output fits). */
export interface BimPsetSelectionGroup<T extends BimPsetRowLike> {
  readonly group: string;
  readonly rows: readonly T[];
}

/** One rendered block inside a host group: plain rows or one pset's rows. */
export interface BimPropertyBlock<T extends BimPsetRowLike> {
  /** PSet heading text; `null` for non-pset rows in the group's own order. */
  readonly pset: string | null;
  readonly rows: readonly T[];
}

/** One host group split into ordered plain/pset blocks. */
export interface BimPropertyGroup<T extends BimPsetRowLike> {
  readonly group: string;
  readonly blocks: readonly BimPropertyBlock<T>[];
}

/** The pset prefix before the label's first `.`, or `null` when absent. */
export function bimPsetTitle(row: {
  readonly key?: string;
  readonly label?: string | null;
}): string | null {
  const label = row.label;
  if (typeof label !== 'string') return null;
  const dot = label.indexOf('.');
  if (dot <= 0) return null;
  const title = label.slice(0, dot);
  return title.trim() === '' ? null : title;
}

/** Whether a row is a dynamic PSet row (key prefix or dotted source label). */
export function isBimPsetRow(row: {
  readonly key: string;
  readonly label?: string | null;
}): boolean {
  return row.key.startsWith('bim.pset.')
    || (typeof row.label === 'string' && row.label.includes('.'));
}

function groupRowsByField<T extends BimPsetRowLike>(
  rows: readonly T[],
): readonly BimPsetSelectionGroup<T>[] {
  const order: string[] = [];
  const buckets = new Map<string, T[]>();
  for (const row of rows) {
    const existing = buckets.get(row.group);
    if (existing !== undefined) {
      existing.push(row);
      continue;
    }
    buckets.set(row.group, [row]);
    order.push(row.group);
  }
  return order.map(group => ({ group, rows: buckets.get(group) ?? [] }));
}

function isGroupInput<T extends BimPsetRowLike>(
  input: readonly BimPsetSelectionGroup<T>[] | readonly T[],
): input is readonly BimPsetSelectionGroup<T>[] {
  const first: unknown = input[0];
  return typeof first === 'object'
    && first !== null
    && Array.isArray((first as { readonly rows?: unknown }).rows);
}

interface MutableBlock<T> {
  readonly pset: string | null;
  readonly rows: T[];
}

/**
 * Group rows by parameter set inside each host group.
 *
 * Accepts either the existing `groupSelectionRows` output or a plain row list
 * (which is bucketed by `row.group` in first-seen order, matching
 * `groupSelectionRows`). Pset rows are identified by `bim.pset.*` key or a
 * dotted label; the heading is the label prefix before the first `.`.
 *
 * Rules, in output order:
 * * host groups keep their input order and their `group` key;
 * * non-pset rows keep their original position and relative order, and
 *   contiguous non-pset runs form one `pset: null` block;
 * * each pset name gets one block at the position of its first row, with all
 *   of that pset's rows in original order (same pset never splits);
 * * a pset row without a usable label (no dot / empty prefix) stays with the
 *   non-pset rows of its original group;
 * * empty groups are dropped; every emitted block has at least one row.
 */
export function groupBimPsetRows<T extends BimPsetRowLike>(
  input: readonly BimPsetSelectionGroup<T>[] | readonly T[],
): readonly BimPropertyGroup<T>[] {
  if (input.length === 0) return [];
  const groups = isGroupInput(input) ? input : groupRowsByField(input);
  const out: BimPropertyGroup<T>[] = [];
  for (const group of groups) {
    if (group.rows.length === 0) continue;
    const blocks: MutableBlock<T>[] = [];
    const psetBlocks = new Map<string, MutableBlock<T>>();
    for (const row of group.rows) {
      const title = bimPsetTitle(row);
      if (title === null) {
        const last = blocks[blocks.length - 1];
        if (last !== undefined && last.pset === null) {
          last.rows.push(row);
        } else {
          blocks.push({ pset: null, rows: [row] });
        }
        continue;
      }
      const existing = psetBlocks.get(title);
      if (existing !== undefined) {
        existing.rows.push(row);
      } else {
        const block: MutableBlock<T> = { pset: title, rows: [row] };
        blocks.push(block);
        psetBlocks.set(title, block);
      }
    }
    out.push({ group: group.group, blocks });
  }
  return out;
}
