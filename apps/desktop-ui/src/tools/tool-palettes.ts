// The Tool Palettes' display model, the two read-only tool dialogs' models, and
// the in-memory mirror of the palette's View Options preference.
//
// Three facts live here and nowhere else:
//
//   * **What the View Options dialog offers.** The reference dialog carries three
//     controls — `Image size` (a stepped slider), `View style` (`Icon only`,
//     `Icon with text`, `List view`) and `Apply to` (`Current Palette`,
//     `All Palettes`) — plus `OK`/`Cancel`. This module owns those three lists,
//     their order and their sizes, so the dialog is a projection and the tests can
//     pin the reference shape without mounting React.
//   * **How the choice survives.** The view style, image size and `Apply to`
//     target are a host-backed user preference: the root `toolPalettesView` leaf
//     of the host's `preference.json`, read through `cad_settings` and written
//     through `cad_set_setting` (see `tools/tool-palettes-prefs.ts`). The store
//     below is only the live mirror the palette draws from; it is seeded from the
//     host snapshot, and nothing is written to `localStorage`, `sessionStorage`,
//     `indexedDB` or the drawing. An older host whose snapshot omits the field
//     keeps the module default for the session and says so in the OK tooltip.
//   * **What the two read-only dialogs may show.** A tool's name is the real
//     `cad_status.blocks` name of the selected row; its colour and linetype are
//     the real session `currentProperties` an INSERT will use. Everything else in
//     the reference dialogs (tool image, description, per-tool property
//     overrides, the Command group, flyout shapes) has no model in this build and
//     is reported as absent rather than filled with a plausible value.
//
// `List view` is the one view style that keeps the shared `BlockList` (name,
// member count, base point, the Insert control): the reference style list has no
// separate `Details` column view, so the palette does not invent a fourth mode —
// the list rows already carry those columns.
import type { BlockRow } from '../classic/classic-rows.ts';

/** The reference `View style` radio list, in the order the dialog shows it. */
export type ToolPalettesViewStyle = 'iconOnly' | 'iconWithText' | 'list';

/** Every view style, in the reference dialog's order. */
export const TOOL_PALETTES_VIEW_STYLES: readonly ToolPalettesViewStyle[] = Object.freeze([
  'iconOnly',
  'iconWithText',
  'list',
]);

/** The reference `Image size` slider's three stops. */
export type ToolPalettesImageSize = 'small' | 'medium' | 'large';

/** Every image-size stop, smallest first (the slider's direction). */
export const TOOL_PALETTES_IMAGE_SIZES: readonly ToolPalettesImageSize[] = Object.freeze([
  'small',
  'medium',
  'large',
]);

/**
 * The glyph box each stop draws, in CSS px.
 *
 * This is the number that makes the setting real: the icon views draw the block
 * glyph at exactly this size and the tile grows with it. `List view` shows no
 * images at all (the reference list rows are text), which is why the size has no
 * effect on the rows; the preview still shows the chosen image size.
 */
export const TOOL_PALETTES_ICON_PX: Readonly<Record<ToolPalettesImageSize, number>> = Object.freeze({
  small: 16,
  medium: 24,
  large: 32,
});

/** The reference `Apply to` values. */
export type ToolPalettesApplyTo = 'currentPalette' | 'allPalettes';

/** Every `Apply to` value, in the reference combo's order. */
export const TOOL_PALETTES_APPLY_TO: readonly ToolPalettesApplyTo[] = Object.freeze([
  'currentPalette',
  'allPalettes',
]);

/**
 * How many palettes this build's float owns: one (`Blocks`).
 *
 * It is written down because `Apply to` asks a question this build answers
 * trivially — with a single palette, "all palettes" and "current palette" name
 * the same palette; the dialog keeps both values real rather than implying a
 * palette-group model that does not exist.
 */
export const TOOL_PALETTES_PALETTE_COUNT = 1;

/** One complete view-options state. */
export interface ToolPalettesViewState {
  readonly style: ToolPalettesViewStyle;
  readonly size: ToolPalettesImageSize;
  readonly applyTo: ToolPalettesApplyTo;
}

/**
 * The state the palette opens with when the user has never chosen one and when
 * the stored preference is cleared (the host's documented default). The
 * reference dialog does not document a default in text, so this build keeps the
 * middle size and `iconWithText`, the values the palette already shipped with.
 */
export const TOOL_PALETTES_VIEW_DEFAULT: ToolPalettesViewState = Object.freeze({
  style: 'iconWithText',
  size: 'medium',
  applyTo: 'currentPalette',
});

let state: ToolPalettesViewState = TOOL_PALETTES_VIEW_DEFAULT;
const LISTENERS = new Set<() => void>();

function publish(next: ToolPalettesViewState): void {
  state = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The applied view state (referentially stable until something changes). */
export function toolPalettesViewSnapshot(): ToolPalettesViewState {
  return state;
}

/** Subscribe to view-state changes (the `useSyncExternalStore` contract). */
export function subscribeToolPalettesView(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[], fallback: T): T {
  return typeof value === 'string' && (allowed as readonly string[]).includes(value) ? value as T : fallback;
}

/**
 * Coerce anything into a complete state.
 *
 * A field the caller got wrong falls back to its default on its own: a bad
 * `style` must not also reset a size the user just picked.
 */
export function normalizeViewState(value: unknown): ToolPalettesViewState {
  const fields = (value !== null && typeof value === 'object' ? value : {}) as Record<string, unknown>;
  return Object.freeze({
    style: oneOf(fields.style, TOOL_PALETTES_VIEW_STYLES, TOOL_PALETTES_VIEW_DEFAULT.style),
    size: oneOf(fields.size, TOOL_PALETTES_IMAGE_SIZES, TOOL_PALETTES_VIEW_DEFAULT.size),
    applyTo: oneOf(fields.applyTo, TOOL_PALETTES_APPLY_TO, TOOL_PALETTES_VIEW_DEFAULT.applyTo),
  });
}

/**
 * Apply one state (normalized first).
 *
 * A state that names exactly what is already applied publishes nothing, so a
 * repeat `OK` with an unchanged draft does not wake every subscriber.
 */
export function setToolPalettesView(next: unknown): void {
  const normalized = normalizeViewState(next);
  if (normalized.style === state.style
    && normalized.size === state.size
    && normalized.applyTo === state.applyTo) {
    return;
  }
  publish(normalized);
}

/** The `cad_set_setting` key and persisted root leaf of the view preference. */
export const TOOL_PALETTES_VIEW_SETTING_KEY = 'toolPalettesView';

function oneOfExact<T extends string>(value: unknown, allowed: readonly T[]): T | null {
  return typeof value === 'string' && (allowed as readonly string[]).includes(value)
    ? value as T
    : null;
}

/**
 * Strictly parse the host preference value (`cad_settings.toolPalettesView` or
 * a persisted leaf): exactly `style`, `size` and `applyTo`, each one of the
 * three closed token sets. Anything else — a missing field, an extra field, a
 * wrong type, an unknown token — is `null`, never partially filled or clamped.
 */
export function parseToolPalettesViewSetting(value: unknown): ToolPalettesViewState | null {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return null;
  const fields = value as Record<string, unknown>;
  const keys = Object.keys(fields);
  if (keys.length !== 3 || !keys.includes('style') || !keys.includes('size')
    || !keys.includes('applyTo')) {
    return null;
  }
  const style = oneOfExact(fields.style, TOOL_PALETTES_VIEW_STYLES);
  const size = oneOfExact(fields.size, TOOL_PALETTES_IMAGE_SIZES);
  const applyTo = oneOfExact(fields.applyTo, TOOL_PALETTES_APPLY_TO);
  if (style === null || size === null || applyTo === null) return null;
  return Object.freeze({ style, size, applyTo });
}

/** The JSON-text payload sent to `cad_set_setting` for `toolPalettesView`. */
export function toolPalettesViewSettingPayload(view: ToolPalettesViewState): string {
  const normalized = normalizeViewState(view);
  return JSON.stringify({
    style: normalized.style,
    size: normalized.size,
    applyTo: normalized.applyTo,
  });
}

/** Whether two view states name the same choice (the read-back comparison). */
export function toolPalettesViewEquals(a: ToolPalettesViewState, b: ToolPalettesViewState): boolean {
  return a.style === b.style && a.size === b.size && a.applyTo === b.applyTo;
}

/** Back to the default state (the test reset; the host clear also resets it). */
export function resetToolPalettesView(): void {
  if (state === TOOL_PALETTES_VIEW_DEFAULT) return;
  publish(TOOL_PALETTES_VIEW_DEFAULT);
}

// ---------------------------------------------------------------------------
// The dialog's draft: what OK writes, and what Cancel throws away.
//
// The dialog never writes the store while it is open. `OK` hands the draft
// (`viewOptionsOk`) to the host writer (`tools/tool-palettes-prefs.ts`); only a
// confirmed host commit updates the store, and a refused commit closes nothing.
// `Cancel` and Escape close without publishing, which is the whole rollback —
// there is nothing to undo because nothing was applied or written.
// `viewOptionsCancel` exists as the named no-op so the cancel path is asserted
// rather than assumed.
// ---------------------------------------------------------------------------

/**
 * The draft the dialog edits: the applied state coerced into the three closed
 * lists, so a malformed seed cannot leave the slider or the labels without a
 * real stop (the valid case is still a fresh copy of the applied state).
 */
export function viewOptionsDraft(applied: ToolPalettesViewState): ToolPalettesViewState {
  return normalizeViewState(applied);
}

/** Whether the draft differs from what is currently applied (OK is meaningful). */
export function viewOptionsDirty(
  draft: ToolPalettesViewState,
  applied: ToolPalettesViewState,
): boolean {
  return draft.style !== applied.style
    || draft.size !== applied.size
    || draft.applyTo !== applied.applyTo;
}

/** What `OK` submits: the draft, normalized against the three closed lists. */
export function viewOptionsOk(draft: ToolPalettesViewState): ToolPalettesViewState {
  return normalizeViewState(draft);
}

/** `Cancel` (and Escape): drop the draft. The applied state is already untouched. */
export function viewOptionsCancel(): void {
  // Intentionally empty: the dialog holds the only draft, so discarding it is
  // unmounting the dialog. Keeping the name makes the cancel path explicit.
}

// ---------------------------------------------------------------------------
// The layout facts the components read instead of re-deriving them.
// ---------------------------------------------------------------------------

/** The glyph size the icon views draw at, in CSS px. */
export function toolPalettesIconPx(view: ToolPalettesViewState): number {
  return TOOL_PALETTES_ICON_PX[view.size] ?? TOOL_PALETTES_ICON_PX.medium;
}

/** Whether tiles print the block name (`Icon only` is the one style that does not). */
export function toolPalettesShowsText(view: ToolPalettesViewState): boolean {
  return view.style !== 'iconOnly';
}

/** Whether the palette renders the shared `BlockList` rows instead of a tile grid. */
export function toolPalettesIsList(view: ToolPalettesViewState): boolean {
  return view.style === 'list';
}

/**
 * The minimum tile width for one stop: the glyph box plus the padding a labelled
 * tile needs. Icon-only tiles need no label allowance, so they stay square.
 */
export function toolPalettesTileMinWidthPx(view: ToolPalettesViewState): number {
  const icon = toolPalettesIconPx(view);
  return toolPalettesShowsText(view) ? icon + 48 : icon + 20;
}

/**
 * The base point as the palette prints it (`12, 0, 0`), or `null` when absent.
 *
 * Same rule as the shared `BlockList`'s own formatter (integers bare, everything
 * else at six decimals) so the tile strip's metadata and the list rows cannot
 * print one point two ways. A point that is not three numbers is `null`, never a
 * shortened guess.
 */
export function formatToolPoint(point: readonly [number, number, number] | null | undefined): string | null {
  if (!Array.isArray(point) || point.length !== 3) return null;
  return point
    .map(value => (Number.isInteger(value) ? String(value) : value.toFixed(6)))
    .join(', ');
}

// ---------------------------------------------------------------------------
// Insert admission — the same three reasons `BlockList` disables its own Insert
// with, expressed as keys so the tile action bar reuses the sentences instead of
// growing a second wording.
// ---------------------------------------------------------------------------

/** The i18n key naming why an insert cannot start, or `null` when it can. */
export type ToolAdmissionReasonKey =
  | 'classicinsert.refusal.no_document'
  | 'classicinsert.refusal.busy'
  | 'classicinsert.refusal.no_metadata';

/** One row's insert admission. */
export interface ToolAdmission {
  readonly enabled: boolean;
  readonly reasonKey: ToolAdmissionReasonKey | null;
}

/** What the session and the row itself say about starting INSERT right now. */
export interface ToolAdmissionInput {
  readonly documentOpen: boolean;
  readonly loading: boolean;
  readonly toolActive: boolean;
  readonly insertable: boolean;
}

/**
 * The one admission rule, in the order the reasons are checked: a session that
 * cannot insert at all first, then a row whose stored name/base point is
 * missing. A row without a name is never announced as "busy".
 */
export function toolAdmission(input: ToolAdmissionInput): ToolAdmission {
  if (!input.documentOpen) return { enabled: false, reasonKey: 'classicinsert.refusal.no_document' };
  if (input.loading || input.toolActive) return { enabled: false, reasonKey: 'classicinsert.refusal.busy' };
  if (!input.insertable) return { enabled: false, reasonKey: 'classicinsert.refusal.no_metadata' };
  return { enabled: true, reasonKey: null };
}

// ---------------------------------------------------------------------------
// The Blocks body's empty state. A drawing that is still loading is not an
// empty drawing, and a session with no drawing open is not a drawing with no
// blocks; each case uses an existing catalog sentence rather than inventing a
// new key. `loading` wins over `documentOpen` because while a load is in flight
// the block list cannot be called complete either way.
// ---------------------------------------------------------------------------

/** Which existing catalog sentence the empty Blocks body prints. */
export type ToolPalettesEmptyState = 'loading' | 'noDocument' | 'empty';

/** The existing catalog key for each empty-state case. */
export const TOOL_PALETTES_EMPTY_KEYS: Readonly<Record<ToolPalettesEmptyState, string>> = Object.freeze({
  loading: 'field.loading',
  noDocument: 'toolpalettes.tool_properties.no_document',
  empty: 'toolpalettes.empty',
});

/** Classify a session with no block row to list, using the session facts only. */
export function toolPalettesEmptyState(input: {
  readonly documentOpen: boolean;
  readonly loading: boolean;
}): ToolPalettesEmptyState {
  if (input.loading) return 'loading';
  if (!input.documentOpen) return 'noDocument';
  return 'empty';
}

/** The catalog key the empty Blocks body prints: loading, no drawing, or no blocks. */
export function toolPalettesEmptyStateKey(input: {
  readonly documentOpen: boolean;
  readonly loading: boolean;
}): string {
  return TOOL_PALETTES_EMPTY_KEYS[toolPalettesEmptyState(input)];
}

/** The action bar's own selection: the row the palette last pointed at, or none. */
export function selectedBlockRow(
  rows: readonly BlockRow[],
  name: string | null,
): BlockRow | null {
  if (name === null) return null;
  return rows.find(row => row.name === name) ?? null;
}

// ---------------------------------------------------------------------------
// Tool Properties (read-only shell).
// ---------------------------------------------------------------------------

/** The status slice the Tool Properties shell reads; nothing else is consulted. */
export interface ToolPropertiesStatus {
  readonly currentProperties?: {
    readonly colorAci?: number;
    readonly linetype?: string;
  } | null;
}

/** What the shell shows; `null` means "the host reported nothing", never zero. */
export interface ToolPropertiesModel {
  /** The selected block tool's stored name, or `null` when no tool is selected. */
  readonly name: string | null;
  /** The session colour an INSERT will use (`0`/`256` are the symbols). */
  readonly colorAci: number | null;
  /** The session linetype token, e.g. `ByLayer` or a table name. */
  readonly linetype: string | null;
  /** Whether a drawing is open at all (the shell's own empty state). */
  readonly hasDocument: boolean;
}

function readColorAci(value: unknown): number | null {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= 256
    ? value
    : null;
}

function readToken(value: unknown): string | null {
  return typeof value === 'string' && value.trim().length > 0 ? value : null;
}

/**
 * Project the selected tool and the session defaults the next INSERT uses.
 *
 * The colour and linetype are real (`cad_status.currentProperties`): a block tool
 * in this build arms INSERT with the current settings, so those two rows are a
 * projection of behaviour, not a decoration. Layer, image and description have no
 * field here on purpose — see `ToolPalettesToolPropertiesDialog`.
 */
export function toolPropertiesModel(
  status: ToolPropertiesStatus | null | undefined,
  toolName: string | null,
  hasDocument: boolean,
): ToolPropertiesModel {
  const current = status?.currentProperties ?? null;
  return {
    name: readToken(toolName),
    colorAci: readColorAci(current?.colorAci),
    linetype: readToken(current?.linetype),
    hasDocument,
  };
}

// ---------------------------------------------------------------------------
// Flyout Options (read-only shell).
// ---------------------------------------------------------------------------

/** One shape a tool's flyout could offer. */
export interface ToolPalettesFlyoutShape {
  readonly id: string;
  readonly labelKey: string;
}

/**
 * The shapes this build's tools can put on a flyout: none.
 *
 * Every tool the palette owns is a block tool that arms `INSERT` directly, and
 * the host has no per-tool command flyout, so the reference dialog's checked
 * "Available shapes" list has no data behind it here. The list is exported (and
 * asserted empty) so the dialog cannot quietly grow invented shapes.
 */
export const TOOL_PALETTES_FLYOUT_SHAPES: readonly ToolPalettesFlyoutShape[] = Object.freeze([]);

// ---------------------------------------------------------------------------
// The palette's menu (the reference right-click menu, plus the two tool dialogs
// this build really opens). `opens: null` is a disabled pending entry: the
// reference has the item, this build has no model behind it.
// ---------------------------------------------------------------------------

/** Which dialog a menu entry opens. */
export type ToolPalettesDialogId = 'viewOptions' | 'toolProperties' | 'flyoutOptions';

/** One palette menu entry. */
export interface ToolPalettesMenuItem {
  readonly id: string;
  readonly labelKey: string;
  /** The dialog this entry opens, or `null` for a pending (disabled) entry. */
  readonly opens: ToolPalettesDialogId | null;
}

/** The menu, in the order it renders. */
export const TOOL_PALETTES_MENU: readonly ToolPalettesMenuItem[] = Object.freeze([
  { id: 'allowDocking', labelKey: 'toolpalettes.menu.allow_docking', opens: null },
  { id: 'autoHide', labelKey: 'toolpalettes.menu.auto_hide', opens: null },
  { id: 'transparency', labelKey: 'toolpalettes.menu.transparency', opens: null },
  { id: 'viewOptions', labelKey: 'toolpalettes.view_options', opens: 'viewOptions' },
  { id: 'toolProperties', labelKey: 'toolpalettes.menu.tool_properties', opens: 'toolProperties' },
  { id: 'flyoutOptions', labelKey: 'toolpalettes.menu.flyout_options', opens: 'flyoutOptions' },
  { id: 'sortBy', labelKey: 'toolpalettes.menu.sort_by', opens: null },
  { id: 'customizeCommands', labelKey: 'toolpalettes.menu.customize_commands', opens: null },
  { id: 'customizePalettes', labelKey: 'toolpalettes.menu.customize_palettes', opens: null },
]);

/** The entries that open a real dialog (the rest are disabled pending rows). */
export function toolPalettesMenuRealEntries(): readonly ToolPalettesMenuItem[] {
  return TOOL_PALETTES_MENU.filter(item => item.opens !== null);
}
