// AutoCAD 2024 Purge dialog model (pure data + helpers, no React/DOM).
//
// The host's PURGE command (`crates/cad-app/src/app_drawing/purge_named.rs`)
// clears exactly four unused named-object categories: Layers, Block definitions,
// Text styles and Linetypes. Bare `PURGE` is a chrome-local selector that opens
// this dialog; the typed `PURGE <KIND>` command line stays the host's
// (`ARGUMENT_COMMANDS.PURGE`: `LAYER|BLOCK|STYLE|LINETYPE`). The dialog submits
// one explicit `PURGE <KIND>` per purged category and never a bare `PURGE`, so a
// submit can never reopen the dialog by accident.
//
// Everything else the AutoCAD 2024 dialog shows is not modelled by this host
// (per-item candidates/counts, preview, options, unnamed objects, and the
// non-purgeable query). Those rows are explicit disabled placeholders; the host
// remains the authority for what is unused and for every refusal.

/** The two AutoCAD 2024 Purge views, in the official tab order. */
export type PurgeTabId = 'purgeable' | 'nonPurgeable';

/** One view tab. */
export interface PurgeTab {
  readonly id: PurgeTabId;
  readonly labelKey: string;
}

/** The official tab order: Purgeable Items, then Find Non-Purgeable Items. */
export const PURGE_TABS: readonly PurgeTab[] = Object.freeze([
  Object.freeze({ id: 'purgeable', labelKey: 'purge.tab.purgeable' }),
  Object.freeze({ id: 'nonPurgeable', labelKey: 'purge.tab.non_purgeable' }),
]);

/**
 * The host's per-category PURGE argument for the four modelled named-object
 * types. `PURGE <KIND>` is the only write path the dialog uses.
 */
export type PurgeKind = 'BLOCK' | 'LAYER' | 'LINETYPE' | 'STYLE';

/** One object-type row of the `Named Items Not Used` tree. */
export interface PurgeTypeRow {
  /** Stable row id (also the React key). */
  readonly key: string;
  /** Catalog key naming the row (scanned by the i18n checker). */
  readonly labelKey: string;
  /** The host PURGE argument this row submits, or `null` when unmodelled. */
  readonly kind: PurgeKind | null;
  readonly status: 'modeled' | 'unmodeled';
}

/**
 * The official AutoCAD 2024 tree order (fifteen types).
 *
 * Four rows are modelled and checkable: Blocks (`PURGE BLOCK`), Layers
 * (`PURGE LAYER`), Linetypes (`PURGE LINETYPE`) and Text styles
 * (`PURGE STYLE`). The other eleven keep the official order as disabled
 * placeholders: the host has no purge path for them.
 */
export const PURGE_TYPE_ROWS: readonly PurgeTypeRow[] = Object.freeze([
  Object.freeze({ key: 'blocks', labelKey: 'purge.type.blocks', kind: 'BLOCK', status: 'modeled' }),
  Object.freeze({ key: 'detail_view_style', labelKey: 'purge.type.detail_view_style', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'dimension_styles', labelKey: 'purge.type.dimension_styles', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'groups', labelKey: 'purge.type.groups', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'layers', labelKey: 'purge.type.layers', kind: 'LAYER', status: 'modeled' }),
  Object.freeze({ key: 'linetypes', labelKey: 'purge.type.linetypes', kind: 'LINETYPE', status: 'modeled' }),
  Object.freeze({ key: 'materials', labelKey: 'purge.type.materials', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'mline_styles', labelKey: 'purge.type.mline_styles', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'multileader_styles', labelKey: 'purge.type.multileader_styles', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'plot_styles', labelKey: 'purge.type.plot_styles', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'section_view_style', labelKey: 'purge.type.section_view_style', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'shapes', labelKey: 'purge.type.shapes', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'table_styles', labelKey: 'purge.type.table_styles', kind: null, status: 'unmodeled' }),
  Object.freeze({ key: 'text_styles', labelKey: 'purge.type.text_styles', kind: 'STYLE', status: 'modeled' }),
  Object.freeze({ key: 'visual_styles', labelKey: 'purge.type.visual_styles', kind: null, status: 'unmodeled' }),
]);

/** The modelled rows only, in tree order. */
export const PURGE_MODELED_ROWS: readonly PurgeTypeRow[] = Object.freeze(
  PURGE_TYPE_ROWS.filter(row => row.kind !== null),
);

/** The four modelled categories, in tree order. */
export const PURGE_MODELED_KINDS: readonly PurgeKind[] = Object.freeze(
  PURGE_MODELED_ROWS.map(row => row.kind as PurgeKind),
);

/** One disabled placeholder checkbox row (Options / Purge Unnamed Objects). */
export interface PurgePendingRow {
  readonly key: string;
  readonly labelKey: string;
}

/** The official `Options` group, both unmodelled. */
export const PURGE_OPTIONS_ROWS: readonly PurgePendingRow[] = Object.freeze([
  Object.freeze({ key: 'confirm_each', labelKey: 'purge.options.confirm_each' }),
  Object.freeze({ key: 'nested', labelKey: 'purge.options.nested' }),
]);

/** The official `Purge Unnamed Objects` group, all three unmodelled. */
export const PURGE_UNNAMED_ROWS: readonly PurgePendingRow[] = Object.freeze([
  Object.freeze({ key: 'zero_length', labelKey: 'purge.unnamed.zero_length' }),
  Object.freeze({ key: 'empty_text', labelKey: 'purge.unnamed.empty_text' }),
  Object.freeze({ key: 'orphaned', labelKey: 'purge.unnamed.orphaned' }),
]);

/**
 * Whether typed text is the bare `PURGE` dialog selector.
 *
 * Strict whole-token match (trim + upper-case): `PURGE LAYER` stays the host's
 * typed-argument command, and near names (`PURGEAECDATA`, `-PURGE`) are not
 * intercepted here.
 */
export function isPurgeDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'PURGE';
}

/** Normalize a checked set/array to the modelled kinds, in tree order. */
function purgeCheckedKinds(checked: ReadonlySet<string> | readonly string[] | null | undefined): PurgeKind[] {
  const present = new Set<string>(checked ?? []);
  return PURGE_MODELED_KINDS.filter(kind => present.has(kind));
}

/**
 * The exact per-category command lines for the checked categories, in tree
 * order. An empty or unknown-only selection yields no line.
 */
export function purgeCheckedCommands(
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): string[] {
  return purgeCheckedKinds(checked).map(kind => `PURGE ${kind}`);
}

/**
 * The four lines `Purge All` submits (tree order). Deliberately never the bare
 * `PURGE`: that is the chrome-local dialog selector and would reopen this
 * dialog instead of cleaning anything.
 */
export function purgeAllCommands(): string[] {
  return PURGE_MODELED_KINDS.map(kind => `PURGE ${kind}`);
}

/** How many of the four modelled categories are checked. */
export function purgeCheckedCount(
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): number {
  return purgeCheckedKinds(checked).length;
}

/** The `All items` root checkbox state: none, some (indeterminate), or all. */
export function purgeRootCheckState(
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
): 'none' | 'partial' | 'all' {
  const count = purgeCheckedCount(checked);
  if (count === 0) return 'none';
  return count === PURGE_MODELED_KINDS.length ? 'all' : 'partial';
}

/** Whether `Purge Checked Items` has work and a drawing to act on. */
export function purgeCheckedAllowed(
  checked: ReadonlySet<string> | readonly string[] | null | undefined,
  documentOpen: boolean,
  busy: boolean,
): boolean {
  return documentOpen && !busy && purgeCheckedCount(checked) > 0;
}

/** Whether `Purge All` has a drawing to act on and is not already submitting. */
export function purgeAllAllowed(documentOpen: boolean, busy: boolean): boolean {
  return documentOpen && !busy;
}
