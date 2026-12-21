// Per-viewport layer row actions: availability, VPLAYER command lines and the
// `cad_layers` read-back confirmation.
//
// The host models the per-viewport **freeze** override map
// (`PaperViewport::layer_overrides`) through `VPLAYER FREEZE|THAW <layer>
// [<index>]` and `VPLAYER REMOVEOVERRIDES [ALL|[<index>]]`. This build's layer
// row only reports the drawing-wide boolean `viewportOverridden` (frozen in at
// least one paper viewport of any layout); the other per-viewport attribute
// columns (colour, linetype, lineweight, transparency, plot style) are **not**
// modelled, and the Layer Properties Manager columns stay disabled placeholders.
//
// The typed `VPLAYER` grammar splits on whitespace and does not unquote, and a
// layer name may not contain `"` or `,` (the `cad-db` name grammar), so a name
// is sent as one raw token: wrapping it in quotes would make every name
// unknown. A name that cannot form one token (whitespace/control characters, or
// a leading `[` / trailing `]` that the parser reads as an index) is refused
// here and the row menu disables that entry with the catalog's name reason.
//
// Nothing here invokes the host or writes state: the palette's callbacks and the
// layer store consume these pure builders/predicates.
import type { CadStatus } from '../cad/cad-status.ts';
import type { CadActiveSpace } from '../cad/drawing-status.ts';
import type { LayerRow } from './layers-wire.ts';

/** The three real per-viewport row actions (plus the two remove scopes). */
export type LayerVpAction = 'freeze' | 'thaw_all' | 'remove';
export type LayerVpRemoveScope = 'current' | 'all';

/** The facts the availability/command rules read from the live host status. */
export interface LayerVpContext {
  /** Whether a drawing is open. */
  readonly documentOpen: boolean;
  /** The session's active space; an older host's omission reads model space. */
  readonly activeSpace: CadActiveSpace;
  /** The active paper layout's viewport count (`cad_status.layouts[]`). */
  readonly layoutViewportCount: number;
  /**
   * Whether the active layout has a live current viewport
   * (`cad_status.viewport` is present, i.e. the `CVPORT` marker names a real
   * viewport of the active layout).
   */
  readonly liveViewport: boolean;
  /**
   * The zero-based active viewport index from the live `CVPORT` system variable,
   * or `null` when the host does not report it (the command then keeps the
   * host's own active-viewport rule instead of guessing an index).
   */
  readonly cvportIndex: number | null;
}

const MODEL_SPACE: CadActiveSpace = Object.freeze({ kind: 'model' });

/** The disabled-by-default context (no document / model space). */
export const EMPTY_LAYER_VP_CONTEXT: LayerVpContext = Object.freeze({
  documentOpen: false,
  activeSpace: MODEL_SPACE,
  layoutViewportCount: 0,
  liveViewport: false,
  cvportIndex: null,
});

function nonNegativeIndex(value: unknown): number | null {
  const number = typeof value === 'string' ? Number(value.trim()) : value;
  return typeof number === 'number' && Number.isSafeInteger(number) && number >= 0 ? number : null;
}

/** Project the live `cad_status` facts the viewport row actions gate on. */
export function layerVpContextFrom(
  status: Partial<CadStatus> | null | undefined,
  documentOpen: boolean,
): LayerVpContext {
  if (!documentOpen) return EMPTY_LAYER_VP_CONTEXT;
  const active = status?.activeSpace;
  let activeSpace: CadActiveSpace = MODEL_SPACE;
  if (active !== undefined && active !== null) {
    if (active.kind === 'model') activeSpace = active;
    else if (active.kind === 'paper' && Number.isSafeInteger(active.id) && active.id >= 0) {
      activeSpace = active;
    }
  }
  if (activeSpace.kind !== 'paper') {
    return {
      documentOpen: true,
      activeSpace,
      layoutViewportCount: 0,
      liveViewport: false,
      cvportIndex: null,
    };
  }
  const layouts = status?.layouts;
  const layout = Array.isArray(layouts)
    ? layouts.find(row => row.id === activeSpace.id)
    : undefined;
  const layoutViewportCount = layout ? Math.max(0, Math.trunc(layout.viewportCount)) : 0;
  const viewport = status?.viewport;
  const liveViewport = layoutViewportCount > 0 && viewport !== undefined && viewport !== null;
  let cvportIndex: number | null = null;
  if (liveViewport) {
    const variables = status?.systemVariables;
    const rows = Array.isArray(variables) ? variables : [];
    const cvport = rows.find(row => row.name === 'CVPORT');
    const oneBased = cvport ? nonNegativeIndex(cvport.value ?? null) : null;
    // `CVPORT` is one-based on the wire; the layout index below it is zero-based.
    if (oneBased !== null && oneBased >= 1 && oneBased <= layoutViewportCount) {
      cvportIndex = oneBased - 1;
    }
  }
  return { documentOpen: true, activeSpace, layoutViewportCount, liveViewport, cvportIndex };
}

/**
 * The layer-name token the typed `VPLAYER` line can carry, or `null`.
 *
 * The host's typed VPLAYER parser splits the argument on whitespace, rejects a
 * token that starts with `[` or ends with `]` (the optional viewport-index
 * position), and resolves the remaining token against the layer table
 * case-insensitively. `"` and `,` are illegal in layer names already; quoting
 * is not part of this grammar.
 */
export function layerVpNameToken(name: unknown): string | null {
  if (typeof name !== 'string' || name.length === 0) return null;
  if (/\s/.test(name)) return null;
  if (/[\u0000-\u001f\u007f]/.test(name)) return null;
  if (name.startsWith('[') || name.endsWith(']')) return null;
  return name;
}

/** The catalog key explaining why every per-viewport row action is unavailable. */
export type LayerVpUnavailableKey =
  | 'layers.menu.vp_unavailable.no_document'
  | 'layers.menu.vp_unavailable.model_space'
  | 'layers.menu.vp_unavailable.no_viewport'
  | 'layers.menu.vp_unavailable.name';

/**
 * Why the viewport actions cannot run on this row right now, or `null` when
 * they can. `busy` is the menu's own write lock and is applied by the caller
 * (busy real writes disable without a pending sentence, like the other row
 * writes).
 */
export function layerVpUnavailableReason(
  layer: Pick<LayerRow, 'name'>,
  context: LayerVpContext,
): LayerVpUnavailableKey | null {
  if (!context.documentOpen) return 'layers.menu.vp_unavailable.no_document';
  if (context.activeSpace.kind !== 'paper') return 'layers.menu.vp_unavailable.model_space';
  if (!context.liveViewport || context.layoutViewportCount <= 0) {
    return 'layers.menu.vp_unavailable.no_viewport';
  }
  if (layerVpNameToken(layer.name) === null) return 'layers.menu.vp_unavailable.name';
  return null;
}

function indexSuffix(index: number | null): string {
  return index !== null && Number.isSafeInteger(index) && index >= 0 ? ` [${index}]` : '';
}

/** `VPLAYER FREEZE <layer> [<index>]`, or `null` when the name is not addressable. */
export function vpFreezeCommand(name: string, index: number | null): string | null {
  const token = layerVpNameToken(name);
  return token === null ? null : `VPLAYER FREEZE ${token}${indexSuffix(index)}`;
}

/** `VPLAYER THAW <layer> [<index>]`, or `null` when the name is not addressable. */
export function vpThawCommand(name: string, index: number | null): string | null {
  const token = layerVpNameToken(name);
  return token === null ? null : `VPLAYER THAW ${token}${indexSuffix(index)}`;
}

/**
 * One `VPLAYER THAW <layer> [<i>]` per viewport of the active layout: the
 * host's `VPLAYER` only targets the active paper layout, so "in all viewports"
 * is every viewport of that layout (one transaction each).
 */
export function vpThawAllCommands(name: string, viewportCount: number): readonly string[] | null {
  const token = layerVpNameToken(name);
  if (token === null) return null;
  const count = Number.isSafeInteger(viewportCount) ? viewportCount : 0;
  if (count < 1) return null;
  const commands: string[] = [];
  for (let index = 0; index < count; index += 1) {
    commands.push(`VPLAYER THAW ${token} [${index}]`);
  }
  return Object.freeze(commands);
}

/**
 * `VPLAYER REMOVEOVERRIDES ALL` or `VPLAYER REMOVEOVERRIDES [<index>]` (or the
 * bare active-viewport form when the host did not report `CVPORT`).
 */
export function removeViewportOverridesCommand(
  scope: LayerVpRemoveScope,
  index: number | null,
): string | null {
  if (scope === 'all') return 'VPLAYER REMOVEOVERRIDES ALL';
  if (scope !== 'current') return null;
  if (index !== null && (!Number.isSafeInteger(index) || index < 0)) return null;
  return `VPLAYER REMOVEOVERRIDES${indexSuffix(index)}`;
}

/** The pre-command facts the `cad_layers` read-back must keep (or flip). */
export interface LayerVpBaseline {
  readonly visible: boolean;
  readonly databaseVisible: boolean;
  readonly frozen: boolean;
  readonly off: boolean;
  readonly viewportOverridden: boolean;
}

export function layerVpBaseline(row: LayerRow): LayerVpBaseline {
  return Object.freeze({
    visible: row.visible === true,
    databaseVisible: row.databaseVisible === true,
    frozen: row.frozen === true,
    off: row.off === true,
    viewportOverridden: row.viewportOverridden === true,
  });
}

function sameGlobalFlags(row: LayerRow, baseline: LayerVpBaseline): boolean {
  return row.visible === baseline.visible
    && row.databaseVisible === baseline.databaseVisible
    && row.frozen === baseline.frozen
    && row.off === baseline.off;
}

/**
 * Whether a fresh `cad_layers` answer confirms one per-viewport row action.
 *
 * * `freeze` expects `viewportOverridden: true`; `thaw_all` and `remove` expect
 *   `false`.
 * * The row's global `visible` / `databaseVisible` / `frozen` / `off` flags
 *   must equal the pre-command baseline: a VPLAYER write touches only the
 *   viewport override map, never the global layer table.
 * * A missing row is never a confirmation.
 *
 * `viewportOverridden` is the drawing-wide "frozen in at least one viewport"
 * fact, so a layer still frozen in another layout cannot show `false` after a
 * thaw/remove of the active layout; the caller reports that as unconfirmed
 * instead of claiming success.
 */
export function layerVpRowConfirms(
  action: LayerVpAction,
  baseline: LayerVpBaseline,
  rows: readonly LayerRow[],
  name: string,
): boolean {
  const row = rows.find(entry => entry.name === name);
  if (!row) return false;
  if (!sameGlobalFlags(row, baseline)) return false;
  const expected = action === 'freeze';
  return (row.viewportOverridden === true) === expected;
}
