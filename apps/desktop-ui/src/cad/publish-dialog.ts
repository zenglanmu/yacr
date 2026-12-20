// Publish Sheets dialog model (pure data, no React/DOM).
//
// Bare `PUBLISH` opens this sheet picker in the chrome. The list is the host's
// real `cad_status.layouts` (the paper-space layouts of the open drawing; the
// reserved model row is never a sheet). The dialog lets the user check the
// layouts to publish, reorder them (the order is the PDF page order), select
// all or clear, and choose one `.pdf` destination. It only builds the typed
// line `PUBLISH PDF <path.pdf> [layout...]` and submits it through the one
// command funnel; the host owns validation, rendering, the atomic write and
// every named refusal (`publish.*`, `unsupported-runtime: publish`).
import type { CadLayoutTab } from './drawing-status.ts';

/** One paper-space layout row the dialog can publish, from `cad_status.layouts`. */
export interface PublishLayoutRow {
  readonly id: number;
  readonly name: string;
  readonly viewportCount: number;
  /** The stored paper-size name, or `null` when the host reported no page setup. */
  readonly paperName: string | null;
}

/** One rendered sheet row: its publish state and 1-based order when selected. */
export interface PublishSheetRow extends PublishLayoutRow {
  readonly checked: boolean;
  readonly order: number | null;
}

/** A status-like object carrying the host's layout tabs. */
export interface PublishStatusLike {
  readonly layouts?: readonly CadLayoutTab[];
}

/**
 * Whether typed text is the bare Publish Sheets dialog selector.
 *
 * Only exactly one token (whitespace-trimmed, case-insensitive) `PUBLISH`
 * matches. `-PUBLISH`, `AUTOPUBLISH` and every argument form
 * (`PUBLISH PDF ...`, `PUBLISH DSD ...`) stay router lines.
 */
export function isPublishDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'PUBLISH';
}

/**
 * Project the host's `cad_status.layouts` onto publishable paper sheets.
 *
 * The host's layout tabs already exclude the reserved model row; the defensive
 * `id !== 0` filter keeps a model row from ever becoming a page even if an
 * older carrier sends one. Empty layouts are listed (the host owns the
 * `publish.empty_layout` refusal), so the user sees what the drawing really
 * has rather than a pruned list.
 */
export function publishLayoutsOf(
  status: PublishStatusLike | null | undefined,
): readonly PublishLayoutRow[] {
  const layouts = status?.layouts;
  const list = Array.isArray(layouts) ? layouts : [];
  return list
    .filter(layout => layout.id !== 0)
    .map(layout => ({
      id: layout.id,
      name: layout.name,
      viewportCount: layout.viewportCount,
      paperName: layout.paper?.name ?? null,
    }));
}

/** The default selection: every paper layout in status order. */
export function publishDefaultSelection(rows: readonly PublishLayoutRow[]): readonly number[] {
  return rows.map(row => row.id);
}

/** Toggle one layout; a newly checked layout is appended to the publish order. */
export function togglePublishSelection(
  selected: readonly number[],
  id: number,
): readonly number[] {
  return selected.includes(id)
    ? selected.filter(candidate => candidate !== id)
    : [...selected, id];
}

/**
 * Move one selected layout one step earlier (`-1`) or later (`+1`) in the
 * publish order. An unselected id or a move past either end is unchanged.
 */
export function movePublishSelection(
  selected: readonly number[],
  id: number,
  direction: -1 | 1,
): readonly number[] {
  const index = selected.indexOf(id);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= selected.length) return [...selected];
  const next = [...selected];
  const swap = next[target];
  next[target] = next[index];
  next[index] = swap;
  return next;
}

/**
 * The rows in the dialog's visible order: selected layouts first in publish
 * order, then the unchecked layouts in status order. A stale selected id that
 * the current status no longer reports is ignored (never guessed into a row).
 */
export function publishSheetRows(
  rows: readonly PublishLayoutRow[],
  selected: readonly number[],
): readonly PublishSheetRow[] {
  const byId = new Map(rows.map(row => [row.id, row]));
  const orderedSelected: PublishSheetRow[] = [];
  const seen = new Set<number>();
  for (const id of selected) {
    if (seen.has(id)) continue;
    const row = byId.get(id);
    if (!row) continue;
    seen.add(id);
    orderedSelected.push({ ...row, checked: true, order: orderedSelected.length + 1 });
  }
  const unchecked: PublishSheetRow[] = rows
    .filter(row => !seen.has(row.id))
    .map(row => ({ ...row, checked: false, order: null }));
  return [...orderedSelected, ...unchecked];
}

/** Whether `path` is one destination path ending in `.pdf` (case-insensitive). */
export function publishPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.pdf');
}

/** One quote-aware command token, or `null` when the value cannot be spelled. */
function publishToken(value: string): string | null {
  if (value === '') return null;
  if (/[\u0000-\u001f\u007f-\u009f"]/.test(value)) return null;
  return /\s/.test(value) ? `"${value}"` : value;
}

/**
 * The typed `PUBLISH PDF <path.pdf> [layout...]` line, or `null` outside the
 * dialog's grammar.
 *
 * The path and every layout name are kept with their typed case. A value with
 * whitespace is double-quoted (the host parser is quote-aware); a value with a
 * control character or a double quote cannot be spelled unambiguously and is
 * refused here instead of being mangled. The selected order is the page order.
 * An empty selection returns `null`: the dialog publishes only the sheets the
 * user checked, and never silently falls back to "all layouts". Checking every
 * listed layout in status order is the host's existing "all non-empty paper
 * layouts" form (`PUBLISH PDF <path>` with no layout argument), so empty
 * layouts are skipped instead of being refused as an explicit selection.
 */
export function publishCommand(
  path: string,
  rows: readonly PublishLayoutRow[],
  selected: readonly number[],
): string | null {
  const trimmed = path.trim();
  if (!publishPathValid(trimmed)) return null;
  if (selected.length === 0) return null;
  if (new Set(selected).size !== selected.length) return null;
  const pathToken = publishToken(trimmed);
  if (pathToken === null) return null;
  const byId = new Map(rows.map(row => [row.id, row]));
  if (
    selected.length === rows.length
    && rows.every((row, index) => selected[index] === row.id)
  ) {
    return `PUBLISH PDF ${pathToken}`;
  }
  const layoutTokens: string[] = [];
  for (const id of selected) {
    const row = byId.get(id);
    if (!row) return null;
    const token = publishToken(row.name);
    if (token === null) return null;
    layoutTokens.push(token);
  }
  return `PUBLISH PDF ${pathToken} ${layoutTokens.join(' ')}`;
}
