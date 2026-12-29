// Split out of `layer-states.ts` (piece 2) to keep both files within the 500-line gate.
import { refreshLayers } from './layers-commands.ts';
import type { LayerRow as LiveLayerRow } from './layers-wire.ts';


/** The request-carrying host read for the saved layer states. */
export const LAYER_STATES_COMMAND = 'cad_layer_states';

/** The typed command selector the panel's writes use. */
export const LAYERSTATE_COMMAND = 'LAYERSTATE';

/**
 * Tauri IPC arguments, the subset of `@tauri-apps/api`'s `InvokeArgs` this
 * module sends. Declared here so the typed `invoke` stays assignable.
 */
export type InvokeArgs = Record<string, unknown> | Uint8Array | number[] | ArrayBuffer;

/** The typed IPC call this module needs (`invoke` satisfies it). */
export type Invoke = (command: string, args?: InvokeArgs) => Promise<unknown>;

/** The documented default restore-property mask: all eleven bits (`0x7FF`). */
export const LAYER_STATE_MASK_ALL = 0x7ff;

/** The number of `Layer properties to restore` bits the manager exposes. */
export const LAYER_STATE_PROPERTY_COUNT = 11;

/** One captured layer row of a saved state, as the host's answer describes it. */
export interface LayerStateLayerRow {
  readonly layerId: number;
  /** The open drawing's current layer name, or `null` when the layer is gone. */
  readonly name: string | null;
  readonly off: boolean;
  readonly frozen: boolean;
  readonly frozenInNewViewport: boolean;
  readonly locked: boolean;
  readonly xrefDependent: boolean;
  readonly plottable: boolean;
  readonly colorAci: number | null;
  readonly colorRgb: readonly [number, number, number];
  readonly linetype: string;
  /** Raw DXF group-370 value: `-1` ByLayer, `-3` default, else 1/100 mm. */
  readonly lineweight: number;
  readonly opacity: number;
  readonly plotStyle: string | null;
}

/** One saved layer state as the host's answer describes it. */
export interface LayerStateRow {
  /** Stored state name (trimmed by the host; unique case-insensitively). */
  readonly name: string;
  /** How many layer rows the snapshot captured. */
  readonly layerCount: number;
  /** Stored description; absent on a legacy/partial answer means the default. */
  readonly description?: string;
  /**
   * Stored raw `91` restore mask. Absent on an older host that reports no mask:
   * the UI shows all properties checked (the full mask) but sends only the
   * older host's plain restore instead of the `RESTORE MASK` form.
   */
  readonly restoreMask?: number;
  /** Raw `290` space value; absent means 0. Never interpreted as a layout. */
  readonly spaceRaw?: number;
  /** Captured layer attributes; absent on a legacy/partial answer means none. */
  readonly layers?: readonly LayerStateLayerRow[];
}

/** One normalised `cad_layer_states` answer. */
export interface LayerStatesAnswer {
  readonly states: readonly LayerStateRow[];
  /** The host's cap (32 for the bounded named-state store). */
  readonly cap: number;
}

/** The three write actions the dialog can dispatch. */
export type LayerStateAction = 'save' | 'restore' | 'delete';

/** The Layer States Manager's list-side button identifiers, in official order. */
export type LayerStateManagerActionId =
  | 'new' | 'update' | 'edit' | 'rename' | 'delete' | 'import' | 'export';

/**
 * How much of one button this build really does.
 *
 * * `real` — dispatches a real host write: `New...` opens the naming dialog that
 *   saves through `LAYERSTATE SAVE <name>`, `Update` re-saves the current layer
 *   table under the selected name (the host replaces that snapshot), `Delete`
 *   uses the two-step confirmation and `LAYERSTATE DELETE <name>`, `Export...`
 *   runs `LAYERSTATE EXPORT <name> <path.las>`, and `Import...` runs
 *   `LAYERSTATE IMPORT <path.las> [REPLACE]`.
 * * `shell` — opens the read-only Edit Layer State dialog showing the state's
 *   real metadata and captured layer table; it never writes.
 * * `pending` — disabled button whose `pendingKey` names the precise missing
 *   host capability; it never produces a command or a fake success.
 */
export type LayerStateManagerActionKind = 'real' | 'shell' | 'pending';

/** One list-side Layer States Manager button. */
export interface LayerStateManagerAction {
  readonly id: LayerStateManagerActionId;
  /** i18n key for the official button label. */
  readonly labelKey: string;
  /** What this build really does for the button. */
  readonly kind: LayerStateManagerActionKind;
  /**
   * i18n key for the honest pending sentence (`shell`/`pending`), or `null` for
   * a `real` action.
   */
  readonly pendingKey: string | null;
}

/**
 * The official button order recorded from the Layer States Manager reference
 * (Name / Space / Same as DWG / Description columns, buttons
 * `New... / Update / Edit... / Rename / Delete / Import... / Export...`):
 * New..., Update, Edit..., Rename, Delete, Import..., Export...
 */
export const LAYER_STATE_MANAGER_ACTIONS: readonly LayerStateManagerAction[] = [
  { id: 'new', labelKey: 'layers.states.new', kind: 'real', pendingKey: null },
  { id: 'update', labelKey: 'layers.states.update', kind: 'real', pendingKey: null },
  { id: 'edit', labelKey: 'layers.states.edit', kind: 'shell', pendingKey: null },
  { id: 'rename', labelKey: 'layers.states.rename', kind: 'real', pendingKey: null },
  { id: 'delete', labelKey: 'layers.states.delete', kind: 'real', pendingKey: null },
  { id: 'import', labelKey: 'layers.states.import', kind: 'real', pendingKey: null },
  { id: 'export', labelKey: 'layers.states.export', kind: 'real', pendingKey: null },
];

/**
 * The official `Layer properties to restore` order (11 checkboxes). The bits are
 * the documented restore-property mask values, **not** the display order:
 * `LAYER_STATE_PROPERTY_BITS[index]` is the bit entry `index` controls. The
 * manager shows and edits those bits and `LAYERSTATE RESTORE` applies only the
 * checked ones; unchecked properties keep their current value.
 */
export const LAYER_STATE_PROPERTY_LABEL_KEYS: readonly string[] = [
  'layers.states.prop.on_off',
  'layers.states.prop.frozen',
  'layers.states.prop.visibility',
  'layers.states.prop.locked',
  'layers.states.prop.plot',
  'layers.states.prop.color',
  'layers.states.prop.linetype',
  'layers.states.prop.lineweight',
  'layers.states.prop.transparency',
  'layers.states.prop.plot_style',
  'layers.states.prop.new_vp_frozen',
];

/**
 * The restore-mask bit for each entry of [`LAYER_STATE_PROPERTY_LABEL_KEYS`] in
 * the same order: On/Off `0x001`, Frozen `0x002`, current-VP visibility
 * `0x200`, Locked `0x004`, Plot `0x008`, Color `0x020`, Linetype `0x040`,
 * Lineweight `0x080`, Transparency `0x400`, Plot style `0x100`, New-VP frozen
 * `0x010`. The current-VP visibility bit is stored verbatim, but a captured
 * layer-state row has no per-viewport visibility, so restoring it applies
 * nothing.
 */
export const LAYER_STATE_PROPERTY_BITS: readonly number[] = [
  0x001, 0x002, 0x200, 0x004, 0x008, 0x020, 0x040, 0x080, 0x400, 0x100, 0x010,
];

/** The official `Restore options` order (2 checkboxes); both stay disabled pending. */
export const LAYER_STATE_RESTORE_OPTION_LABEL_KEYS: readonly string[] = [
  'layers.states.turn_off_missing',
  'layers.states.viewport_overrides',
];

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

function isInt32(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value)
    && value >= -2147483648 && value <= 2147483647;
}

function parseLayerStateLayerRow(value: unknown): LayerStateLayerRow | null {
  const fields = recordOf(value);
  if (!fields) return null;
  const layerId = fields.layerId;
  if (typeof layerId !== 'number' || !Number.isSafeInteger(layerId) || layerId < 0) return null;
  let name: string | null = null;
  const rawName = fields.name;
  if (rawName !== null && rawName !== undefined) {
    if (typeof rawName !== 'string') return null;
    name = rawName;
  }
  const bool = (raw: unknown): boolean | null => (typeof raw === 'boolean' ? raw : null);
  const off = bool(fields.off);
  const frozen = bool(fields.frozen);
  const frozenInNewViewport = bool(fields.frozenInNewViewport);
  const locked = bool(fields.locked);
  const xrefDependent = bool(fields.xrefDependent);
  const plottable = bool(fields.plottable);
  if (
    off === null || frozen === null || frozenInNewViewport === null || locked === null
    || xrefDependent === null || plottable === null
  ) {
    return null;
  }
  let colorAci: number | null = null;
  const rawAci = fields.colorAci;
  if (rawAci !== null && rawAci !== undefined) {
    if (
      typeof rawAci !== 'number' || !Number.isInteger(rawAci)
      || rawAci < 0 || rawAci > 255
    ) {
      return null;
    }
    colorAci = rawAci;
  }
  if (!Array.isArray(fields.colorRgb) || fields.colorRgb.length !== 3) return null;
  const channel = (raw: unknown): number | null => (
    typeof raw === 'number' && Number.isInteger(raw) && raw >= 0 && raw <= 255 ? raw : null
  );
  const red = channel(fields.colorRgb[0]);
  const green = channel(fields.colorRgb[1]);
  const blue = channel(fields.colorRgb[2]);
  if (red === null || green === null || blue === null) return null;
  const linetype = fields.linetype;
  if (typeof linetype !== 'string') return null;
  const lineweight = fields.lineweight;
  if (!isInt32(lineweight)) return null;
  const opacity = fields.opacity;
  if (typeof opacity !== 'number' || !Number.isFinite(opacity)
    || opacity < 0 || opacity > 1) return null;
  let plotStyle: string | null = null;
  if (fields.plotStyle !== null && fields.plotStyle !== undefined) {
    if (typeof fields.plotStyle !== 'string') return null;
    plotStyle = fields.plotStyle;
  }
  return {
    layerId,
    name,
    off,
    frozen,
    frozenInNewViewport,
    locked,
    xrefDependent,
    plottable,
    colorAci,
    colorRgb: [red, green, blue] as const,
    linetype,
    lineweight,
    opacity,
    plotStyle,
  };
}

/** Rows whose host answer omitted `restoreMask` (legacy host shape). */
const LEGACY_MASK_ROWS = new WeakSet<LayerStateRow>();

/**
 * Whether the host answer that produced this row reported a restore mask.
 *
 * A legacy answer that omits the field still normalises to the full mask
 * ([`LAYER_STATE_MASK_ALL`], the documented default), but the dialog must not
 * send that host the new `RESTORE ... MASK` form: it falls back to the plain
 * full-snapshot restore (or reports that only-all is supported).
 */
export function layerStateRowReportsMask(row: LayerStateRow): boolean {
  return !LEGACY_MASK_ROWS.has(row);
}

/**
 * Normalise one `cad_layer_states` answer.
 *
 * The host is the authority: rows without a usable non-empty name or a
 * non-negative integer layer count are dropped instead of invented, repeated
 * names keep their first occurrence, and the cap is the host's own number (or
 * `0` when absent/malformed). The optional metadata block keeps the documented
 * defaults when a legacy/partial answer omits it (`restoreMask` defaults to the
 * full mask, tracked with [`layerStateRowReportsMask`] so the dialog can tell
 * an older host apart); a present malformed field drops the row rather than
 * inventing a value. `states` is always a fresh array.
 */
export function parseLayerStatesAnswer(answer: unknown): LayerStatesAnswer {
  const source = recordOf(answer);
  const rawStates = Array.isArray(source?.states) ? source.states : [];
  const seen = new Set<string>();
  const states: LayerStateRow[] = [];
  for (const raw of rawStates) {
    const fields = recordOf(raw);
    if (!fields) continue;
    const name = typeof fields.name === 'string' ? fields.name.trim() : '';
    if (!name || seen.has(name)) continue;
    const layerCount = typeof fields.layerCount === 'number'
      && Number.isSafeInteger(fields.layerCount) && fields.layerCount >= 0
      ? fields.layerCount
      : null;
    if (layerCount === null) continue;
    const description = fields.description === undefined ? '' : fields.description;
    if (typeof description !== 'string') continue;
    // An older host that omits the mask restores the whole snapshot: normalise
    // to the documented full mask but remember the field was not reported.
    const maskReported = fields.restoreMask !== undefined;
    const restoreMask = maskReported ? fields.restoreMask : LAYER_STATE_MASK_ALL;
    if (!isInt32(restoreMask)) continue;
    const rawSpace = fields.spaceRaw === undefined ? 0 : fields.spaceRaw;
    if (rawSpace !== 0 && rawSpace !== 1) continue;
    const spaceRaw: 0 | 1 = rawSpace === 1 ? 1 : 0;
    let layers: LayerStateLayerRow[] = [];
    if (fields.layers !== undefined) {
      if (!Array.isArray(fields.layers)) continue;
      const parsed: LayerStateLayerRow[] = [];
      let malformed = false;
      for (const rawLayer of fields.layers) {
        const layer = parseLayerStateLayerRow(rawLayer);
        if (!layer) {
          malformed = true;
          break;
        }
        parsed.push(layer);
      }
      if (malformed) continue;
      layers = parsed;
    }
    seen.add(name);
    const stateRow: LayerStateRow = {
      name,
      layerCount,
      description,
      restoreMask,
      spaceRaw,
      layers,
    };
    if (!maskReported) LEGACY_MASK_ROWS.add(stateRow);
    states.push(stateRow);
  }
  const rawCap = source?.cap;
  const cap = typeof rawCap === 'number' && Number.isSafeInteger(rawCap) && rawCap >= 0 ? rawCap : 0;
  return { states, cap };
}

/** Read `cad_layer_states`; a refusal is thrown with the host's verbatim reason. */
export async function readLayerStates(invoke: Invoke): Promise<LayerStatesAnswer> {
  return parseLayerStatesAnswer(await invoke(LAYER_STATES_COMMAND));
}

/**
 * The `LAYERSTATE <ACTION> <name>` line for one state action, or `null` when a
 * name cannot be carried by the typed command grammar.
 *
 * Names are trimmed; empty names and names carrying a newline/control character
 * are refused locally because the command line is one line. Spaces are kept
 * verbatim: the host parser takes the whole trimmed remainder as the name.
 */
export function layerStateCommand(action: LayerStateAction, name: unknown): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (!trimmed || /[\u0000-\u001f\u007f]/.test(trimmed)) return null;
  if (action === 'save') return `${LAYERSTATE_COMMAND} SAVE ${trimmed}`;
  if (action === 'restore') return `${LAYERSTATE_COMMAND} RESTORE ${trimmed}`;
  if (action === 'delete') return `${LAYERSTATE_COMMAND} DELETE ${trimmed}`;
  return null;
}

/**
 * The real mask-carrying restore line:
 * `LAYERSTATE RESTORE "<name>" MASK <mask>`.
 *
 * The host applies only the checked properties and writes the supplied mask
 * back to the state (preserving unknown upper bits). `null` means the name or
 * mask cannot be carried by the typed grammar; an older host whose answer has
 * no restore mask must keep using the plain [`layerStateCommand`] restore.
 */
export function layerStateRestoreCommand(name: unknown, restoreMask: unknown): string | null {
  const state = stateNameToken(name);
  if (state === null || !isInt32(restoreMask)) return null;
  return `${LAYERSTATE_COMMAND} RESTORE ${quotedToken(state)} MASK ${restoreMask}`;
}

/** Trim and validate a state name carried by a quoted command token. */
function stateNameToken(name: unknown): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (!trimmed || /[\u0000-\u001f\u007f"]/.test(trimmed)) return null;
  return trimmed;
}

/** Trim and validate a state name in the quoted two-token EXPORT grammar. */
function fileStateName(name: unknown): string | null {
  return stateNameToken(name);
}

/**
 * Normalise an edited description for the quoted `DESCRIPTION "<text>"` token.
 *
 * Empty (after trim) is the documented default and is written as `""`.
 * Control characters and double quotes are refused locally because the typed
 * line is one line and the quoted-token grammar has no escape spelling.
 */
export function normalizeLayerStateDescription(description: unknown): string | null {
  if (typeof description !== 'string') return null;
  if (/[\u0000-\u001f\u007f"]/.test(description)) return null;
  return description.trim();
}

/**
 * Whether the bit for property label `index` (0..10, official display order)
 * is set in `mask`. The bit comes from [`LAYER_STATE_PROPERTY_BITS`], not the
 * display index.
 */
export function layerStateMaskHasBit(mask: number, index: number): boolean {
  if (!isInt32(mask) || !Number.isInteger(index) || index < 0 || index >= LAYER_STATE_PROPERTY_COUNT) {
    return false;
  }
  const bit = LAYER_STATE_PROPERTY_BITS[index] ?? 0;
  return (mask & bit) === bit;
}

/**
 * Toggle the bit for property label `index` of a stored restore mask,
 * preserving the other 31 bits and returning a signed 32-bit integer (the
 * wire/store spelling of `i32`).
 */
export function toggleLayerStateMaskBit(mask: number, index: number): number {
  if (!isInt32(mask) || !Number.isInteger(index) || index < 0 || index >= LAYER_STATE_PROPERTY_COUNT) {
    return mask;
  }
  const bit = LAYER_STATE_PROPERTY_BITS[index] ?? 0;
  return (mask ^ bit) | 0;
}

/** The bits of `mask` outside the 11 exposed properties (`0` when none). */
export function layerStateMaskUnknownBits(mask: number): number {
  if (!isInt32(mask)) return 0;
  return ((mask & ~LAYER_STATE_MASK_ALL) | 0);
}

/** Trim and validate a `.las` path (NUL/control characters and quotes refused). */
function lasPath(path: unknown): string | null {
  if (typeof path !== 'string') return null;
  const trimmed = path.trim();
  if (!trimmed || /[\u0000-\u001f\u007f"]/.test(trimmed)) return null;
  return /\.las$/i.test(trimmed) ? trimmed : null;
}

function quotedToken(token: string): string {
  return `"${token}"`;
}

/**
 * The `LAYERSTATE EXPORT "<name>" "<path.las>"` line, or `null` when the name
 * or path cannot be carried by the quoted two-token grammar.
 */
export function layerStateExportCommand(name: unknown, path: unknown): string | null {
  const state = fileStateName(name);
  const destination = lasPath(path);
  if (state === null || destination === null) return null;
  return `${LAYERSTATE_COMMAND} EXPORT ${quotedToken(state)} ${quotedToken(destination)}`;
}

/**
 * The `LAYERSTATE IMPORT "<path.las>" [REPLACE]` line, or `null` when the path
 * is empty/control-bearing or does not end in `.las`.
 */
export function layerStateImportCommand(path: unknown, replace: boolean): string | null {
  const source = lasPath(path);
  if (source === null) return null;
  return `${LAYERSTATE_COMMAND} IMPORT ${quotedToken(source)}${replace ? ' REPLACE' : ''}`;
}

function metadataSuffix(description: string, restoreMask: number): string {
  return ` DESCRIPTION ${quotedToken(description)} MASK ${restoreMask}`;
}

/**
 * The real `New` write with metadata:
 * `LAYERSTATE SAVE "<name>" DESCRIPTION "<text>" MASK <mask>`.
 *
 * `null` means the name, description or mask cannot be carried by the typed
 * grammar; nothing is silently dropped.
 */
export function layerStateSaveCommand(
  name: unknown,
  description: unknown,
  restoreMask: unknown,
): string | null {
  const state = stateNameToken(name);
  const note = normalizeLayerStateDescription(description);
  if (state === null || note === null || !isInt32(restoreMask)) return null;
  return `${LAYERSTATE_COMMAND} SAVE ${quotedToken(state)}${metadataSuffix(note, restoreMask)}`;
}
export { LEGACY_MASK_ROWS, fileStateName, isInt32, lasPath, metadataSuffix, parseLayerStateLayerRow, quotedToken, recordOf, stateNameToken };
