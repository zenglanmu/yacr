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

/** One row's visible label plus its full source name for tooltips. */
export interface BimPsetParameterLabel {
  /** Text to render under the pset heading, or `null` when the row has no source label. */
  readonly display: string | null;
  /** Full source label kept for the tooltip/accessible name, or `null` when absent. */
  readonly full: string | null;
}

/**
 * The local collapse state: a set of `group + NUL + pset` keys currently
 * collapsed. It is transient UI state only — nothing here persists it, and a
 * missing key means expanded (the default).
 */
export type BimPsetCollapsedState = ReadonlySet<string>;

/** Shared initial state: every pset section starts expanded. */
export const EMPTY_BIM_PSET_COLLAPSED: BimPsetCollapsedState = new Set<string>();

/**
 * Unique collapse key for one pset block: the same pset name in two host
 * groups toggles independently, and a NUL separator keeps names that contain
 * punctuation from colliding.
 */
export function bimPsetCollapseKey(group: string, pset: string): string {
  return `${group}\u0000${pset}`;
}

/** Whether the pset block is currently collapsed (default: expanded). */
export function bimPsetIsCollapsed(
  state: BimPsetCollapsedState,
  group: string,
  pset: string,
): boolean {
  return state.has(bimPsetCollapseKey(group, pset));
}

/**
 * Return a new state with the pset block collapsed/expanded as asked. The
 * input state is never mutated and an unchanged request returns it as-is.
 */
export function bimPsetSetCollapsed(
  state: BimPsetCollapsedState,
  group: string,
  pset: string,
  collapsed: boolean,
): BimPsetCollapsedState {
  const key = bimPsetCollapseKey(group, pset);
  if (state.has(key) === collapsed) return state;
  const next = new Set(state);
  if (collapsed) next.add(key);
  else next.delete(key);
  return next;
}

/** Toggle one pset block's collapsed state, leaving every other block alone. */
export function bimPsetToggleCollapsed(
  state: BimPsetCollapsedState,
  group: string,
  pset: string,
): BimPsetCollapsedState {
  const key = bimPsetCollapseKey(group, pset);
  return bimPsetSetCollapsed(state, group, pset, !state.has(key));
}

function bimPsetIdPart(text: string): string {
  let out = '';
  for (const ch of text) {
    const code = ch.codePointAt(0) ?? 0;
    out += /^[A-Za-z0-9]$/.test(ch) ? ch : `-${code.toString(16)}-`;
  }
  return out;
}

/**
 * Deterministic DOM id for one pset parameter list, derived from the host
 * group, the pset name and its block index. Every character outside
 * `[A-Za-z0-9]` is hex-encoded with `-...-`, so the result contains no
 * whitespace, quotes or other id-breaking characters and distinct inputs map
 * to distinct ids.
 */
export function bimPsetSectionId(
  group: string,
  pset: string,
  index: number,
): string {
  const safeIndex = Number.isInteger(index) && index >= 0 ? index : 0;
  const groupPart = bimPsetIdPart(group) || 'group';
  const psetPart = bimPsetIdPart(pset) || 'pset';
  return `bim-dock-pset-${groupPart}-${psetPart}-${safeIndex}`;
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

/**
 * Split a row's `{pset}.{property}` source label for display inside its pset
 * block. The label shows only `{property}` when it starts with the owning
 * pset name plus `.` and the remainder is non-empty; the full source label is
 * kept unchanged for the tooltip. Only the first matching prefix is removed,
 * so `Pset.A.B` under `Pset` shows `A.B` with full `Pset.A.B`. Missing labels,
 * no-dot labels, labels of another pset, empty remainders and non-pset rows
 * (`pset` null/undefined/empty) come back unchanged.
 */
export function psetParameterLabel(
  row: unknown,
  pset: string | null | undefined,
): BimPsetParameterLabel {
  const raw = typeof row === 'object' && row !== null
    ? (row as { readonly label?: unknown }).label
    : undefined;
  const label = typeof raw === 'string' ? raw : null;
  if (label === null) return { display: null, full: null };
  if (typeof pset !== 'string' || pset === '') return { display: label, full: label };
  const prefix = `${pset}.`;
  if (!label.startsWith(prefix)) return { display: label, full: label };
  const rest = label.slice(prefix.length);
  if (rest.length === 0) return { display: label, full: label };
  return { display: rest, full: label };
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
