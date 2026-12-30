// The BIM schedule tray's pure model.
//
// A schedule in this build is a **grouped projection of the same
// `cad_bim_query` answer** the browse panel reads: the host's own facet summary
// says how many components declare each category / level / type / material, and
// pressing one group asks the same query for just those components. Nothing is
// derived from geometry and nothing is invented: a group with no facet in the
// host answer simply does not exist, and a row field the host sent as `null`
// stays `null` (the view renders the catalog's "unset" sentence).
//
// Pure data + functions only (no React, no DOM), so `test/bim-schedule.test.ts`
// can pin the sorting, the single-group filter and the unset handling without a
// renderer.
import type {
  BimFacet,
  BimFacetGroupKind,
  BimFilter,
  BimPhase,
  BimRow,
  BimSummary,
} from '../../bim/bim-query.ts';
import { bimRowView, sortBimFacets } from '../../bim/bim-view.ts';
import type { BimFieldView, BimRowView } from '../../bim/bim-view.ts';
import { emptyBimFilter } from '../../bim/bim-query.ts';

/** The fields a schedule can group by, in the panel's fixed order. */
export const SCHEDULE_GROUPS: readonly BimFacetGroupKind[] = Object.freeze([
  'category',
  'level',
  'type',
  'material',
]);

/** One group row: the host facet plus its already-sorted position. */
export interface ScheduleGroup {
  readonly kind: BimFacetGroupKind;
  readonly key: string;
  /** The host's display name, or `null` when it only sent a key. */
  readonly name: string | null;
  readonly count: number;
}

/**
 * One schedule row: the shared row view plus the field the active group shows.
 *
 * The row keeps every shared field (name, level, type, material, entity ids) so
 * a table can show a stable set of columns and the group drill-down only changes
 * which facet is applied, not what a row means.
 */
export interface ScheduleRow {
  readonly key: string;
  readonly view: BimRowView;
  readonly group: BimFieldView;
  readonly entityIds: readonly number[];
}

/**
 * The one visible state of the Schedules panel.
 *
 * `no-document` is not inferred from an empty answer: the host answers a query
 * with no open document as an empty page, so only the shell's document fact can
 * tell "no drawing" from "a drawing with no BIM data". `loading` is the first
 * read (a later filter refresh keeps the rows on screen and stays `ready`);
 * `error` is reserved for a failure with nothing left to show — a failed refresh
 * keeps the old rows and still surfaces its error beside them. Staleness is a
 * flag on the shown page, not a separate phase, so it can accompany `ready`,
 * `empty` or `filtered-empty`.
 */
export type SchedulePanelPhase =
  | 'no-document'
  | 'loading'
  | 'unsupported'
  | 'waiting'
  | 'error'
  | 'empty'
  | 'filtered-empty'
  | 'ready';

/** Decide which panel state the current store snapshot is in. */
export function schedulePanelPhase(input: {
  readonly documentOpen: boolean;
  readonly phase: BimPhase;
  readonly page: { readonly stale: boolean } | null;
  readonly summary: BimSummary | null;
  readonly rows: readonly unknown[];
}): SchedulePanelPhase {
  if (!input.documentOpen) return 'no-document';
  if (input.phase === 'unsupported') return 'unsupported';
  if (input.phase === 'waiting') return 'waiting';
  if ((input.phase === 'idle' || input.phase === 'loading') && input.page === null) return 'loading';
  if (input.phase === 'error' && input.summary === null && input.rows.length === 0) return 'error';
  if (input.phase === 'empty') return 'empty';
  if (input.phase === 'filtered-empty') return 'filtered-empty';
  return 'ready';
}

/** The catalog key of one group field (shared with the browse panel's chips). */
export function scheduleGroupLabelKey(kind: BimFacetGroupKind): string {
  switch (kind) {
    case 'category': return 'bim.facet.category';
    case 'level': return 'bim.facet.level';
    case 'type': return 'bim.facet.type';
    case 'material': return 'bim.facet.material';
  }
}

/** The host facet list for one field, biggest first (empty when absent). */
export function scheduleGroups(
  summary: BimSummary | null | undefined,
  kind: BimFacetGroupKind,
): ScheduleGroup[] {
  if (!summary) return [];
  const facets: readonly BimFacet[] = kind === 'category'
    ? summary.byCategory
    : kind === 'level'
      ? summary.byLevel
      : kind === 'type'
        ? summary.byType
        : summary.byMaterial;
  return sortBimFacets(facets).map(facet => ({
    kind,
    key: facet.key,
    name: facet.name,
    count: facet.count,
  }));
}

/** The one facet key currently applied in `kind`, or `null`. */
export function scheduleActiveKey(
  filter: BimFilter | null | undefined,
  kind: BimFacetGroupKind,
): string | null {
  if (!filter) return null;
  const keys = filter[kind === 'category'
    ? 'categories'
    : kind === 'level'
      ? 'levels'
      : kind === 'type'
        ? 'types'
        : 'materials'];
  return keys.length === 1 ? keys[0] : null;
}

/**
 * Apply one group facet (and only that facet) to a fresh filter.
 *
 * A schedule drill-down is deliberately **single-field**: pressing "Walls" asks
 * for every component whose category is `wall`, not for the previous filter with
 * a category ANDed on. `key: null` is the "all components" row and returns the
 * empty filter. The property and evidence filters are cleared with the facets so
 * a later press cannot silently keep a stale comparison the pager cannot show.
 */
export function scheduleFilter(
  kind: BimFacetGroupKind,
  key: string | null,
): BimFilter {
  if (key === null) return emptyBimFilter();
  return {
    categories: kind === 'category' ? [key] : [],
    levels: kind === 'level' ? [key] : [],
    types: kind === 'type' ? [key] : [],
    materials: kind === 'material' ? [key] : [],
    property: null,
    evidence: null,
  };
}

/**
 * Project one page into schedule rows for the active group.
 *
 * The group field is the row's own value for that facet (`category`, `level`,
 * `type` or `material`); the table prints the shared "unset" sentence when the
 * host sent none. A row that carries no entity id is still listed (a schedule is
 * a report), but its select action is disabled by the component.
 */
export function scheduleRows(
  rows: readonly BimRow[] | null | undefined,
  kind: BimFacetGroupKind,
): ScheduleRow[] {
  return (Array.isArray(rows) ? rows : []).map(row => {
    const view = bimRowView(row);
    const group = kind === 'category'
      ? view.category
      : kind === 'level'
        ? view.level
        : kind === 'type'
          ? view.type
          : view.material;
    return {
      key: view.key,
      view,
      group,
      entityIds: row.entityIds,
    };
  });
}

/**
 * Whether a typed destination is inside the `BIMEXPORT` path grammar.
 *
 * The path is one opaque tail (it may contain spaces) ending in `.csv`; control
 * characters and an empty path are refused locally. Every semantic refusal
 * (missing directory, unwritable carrier, empty document) stays the host's.
 */
export function bimExportPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.csv');
}

/**
 * The typed `BIMEXPORT <path.csv>` line, or `null` outside the grammar.
 *
 * The tail keeps the spelling the user typed (the command-text table preserves
 * the `BIMEXPORT` path tail), so a case-sensitive filesystem path is not
 * upper-cased on the way to the host.
 */
export function bimExportCommand(path: string): string | null {
  const trimmed = path.trim();
  return bimExportPathValid(trimmed) ? `BIMEXPORT ${trimmed}` : null;
}

/**
 * Whether the Schedules panel's Export action may dispatch one line.
 *
 * A drawing must be open, the host must admit `BIMEXPORT`, the document must
 * have at least one BIM component (the export is document-wide, not the current
 * group) and the destination must be inside the path grammar. When this is
 * false the button is disabled instead of firing a line that can only fail.
 */
export function bimExportReady(input: {
  readonly path: string;
  readonly documentOpen: boolean;
  readonly commandAdmitted: boolean;
  readonly componentTotal: number | null;
}): boolean {
  return input.documentOpen
    && input.commandAdmitted
    && input.componentTotal !== null
    && input.componentTotal > 0
    && bimExportCommand(input.path) !== null;
}

/** A finite typed paper coordinate, or `null` for an empty/non-finite value. */
function finitePaperCoordinate(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * The typed `BIMTABLE <x> <y>` line, or `null` outside the finite-coordinate
 * grammar.
 *
 * This only builds the line; whether a paper sheet is active, whether the
 * document has BIM components and whether the table fits stay host decisions
 * (`drawing.no_sheet` / `drawing.tables.*` refusals), so nothing is clamped
 * here. The command writes a **static snapshot** of the BIM rows onto the
 * sheet: it creates no BIM row and no table object, and nothing updates it
 * after the BIM data changes.
 */
export function bimTableCommand(x: string | number, y: string | number): string | null {
  const px = finitePaperCoordinate(x);
  const py = finitePaperCoordinate(y);
  return px === null || py === null ? null : `BIMTABLE ${px} ${py}`;
}

/**
 * Whether the Schedules panel's paper-table action may dispatch one line.
 *
 * A drawing must be open, a paper sheet must be active, the host must admit
 * `BIMTABLE`, the document must have at least one BIM component (the table
 * lists the whole document, not just the current drill-down) and both paper
 * coordinates must be finite. When this is false the button is disabled
 * instead of firing a line that can only fail; a host refusal is still shown
 * verbatim through the one command funnel.
 */
export function bimTableReady(input: {
  readonly x: string | number;
  readonly y: string | number;
  readonly documentOpen: boolean;
  readonly paperSpace: boolean;
  readonly commandAdmitted: boolean;
  readonly componentTotal: number | null;
}): boolean {
  return input.documentOpen
    && input.paperSpace
    && input.commandAdmitted
    && input.componentTotal !== null
    && input.componentTotal > 0
    && bimTableCommand(input.x, input.y) !== null;
}
