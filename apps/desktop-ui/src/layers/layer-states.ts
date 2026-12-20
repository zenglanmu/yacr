// The Layer States Manager's wire contract, normalisation and typed
// `LAYERSTATE …` command builders.
//
// The host owns the bounded named-layer-state store (`crates/cad-app/
// src/layer_states.rs`, cap 32). This module is a view plus a command writer:
// it reads the structured `cad_layer_states` host read and sends one
// `LAYERSTATE SAVE|UPDATE|RENAME|RESTORE|DELETE …` line through the one shared
// command funnel, so every write keeps the host's own `layerstate.*` reasons.
//
// The snapshot contains layer attributes, the active layer and temporary
// visibility overrides, and it is saved with the drawing: the host writes the
// store into `.ymodel` `document.json` → `variables.layer_states` on save and
// restores it on open. Nothing here invents a state or converts a refusal into
// success.
//
// `Update` is the typed `LAYERSTATE UPDATE <name> [DESCRIPTION …] [MASK …]`
// option: the host requires the selected state to exist, re-captures the
// current layer table and appends the snapshot as the newest one, keeping or
// replacing its description/restore mask. `Rename` is
// `LAYERSTATE RENAME <old> <new>` (in place, order and metadata kept).
// [`confirmLayerStateUpdate`] and [`confirmLayerStateRename`] check the host's
// read-back instead of trusting the queued write.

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
  /** Stored raw `91` restore mask; absent means the full mask. */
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
 * * `real` — dispatches a real host write: `New...` focuses the inline form that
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
 * The official `Layer properties to restore` order (11 checkboxes). Bit `i`
 * (`1 << i`) of the stored restore mask corresponds to entry `i`; the manager
 * shows and edits those bits, while `LAYERSTATE RESTORE` still applies the
 * whole snapshot (per-property gating is not modelled).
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

/**
 * Normalise one `cad_layer_states` answer.
 *
 * The host is the authority: rows without a usable non-empty name or a
 * non-negative integer layer count are dropped instead of invented, repeated
 * names keep their first occurrence, and the cap is the host's own number (or
 * `0` when absent/malformed). The optional metadata block keeps the documented
 * defaults when a legacy/partial answer omits it; a present malformed field
 * drops the row rather than inventing a value. `states` is always a fresh array.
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
    const restoreMask = fields.restoreMask === undefined ? LAYER_STATE_MASK_ALL : fields.restoreMask;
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
    states.push({ name, layerCount, description, restoreMask, spaceRaw, layers });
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

/** Whether bit `index` (0..10, matching the 11 property labels) is set in `mask`. */
export function layerStateMaskHasBit(mask: number, index: number): boolean {
  if (!isInt32(mask) || !Number.isInteger(index) || index < 0 || index >= LAYER_STATE_PROPERTY_COUNT) {
    return false;
  }
  return ((mask >> index) & 1) === 1;
}

/**
 * Toggle bit `index` of a stored restore mask, preserving the other 31 bits and
 * returning a signed 32-bit integer (the wire/store spelling of `i32`).
 */
export function toggleLayerStateMaskBit(mask: number, index: number): number {
  if (!isInt32(mask) || !Number.isInteger(index) || index < 0 || index >= LAYER_STATE_PROPERTY_COUNT) {
    return mask;
  }
  return (mask ^ (1 << index)) | 0;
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

/**
 * The real `Update` write:
 * `LAYERSTATE UPDATE "<name>" DESCRIPTION "<text>" MASK <mask>`.
 *
 * The host requires the state to exist, re-captures the current layer table and
 * appends it as the newest snapshot; the description/mask are written as given.
 */
export function layerStateUpdateCommand(
  name: unknown,
  description: unknown,
  restoreMask: unknown,
): string | null {
  const state = stateNameToken(name);
  const note = normalizeLayerStateDescription(description);
  if (state === null || note === null || !isInt32(restoreMask)) return null;
  return `${LAYERSTATE_COMMAND} UPDATE ${quotedToken(state)}${metadataSuffix(note, restoreMask)}`;
}

/**
 * The real `Rename` write: `LAYERSTATE RENAME "<old>" "<new>"`.
 *
 * Both names are quoted so spaces survive the two-token grammar. Names with
 * control characters or double quotes cannot be carried and return `null`.
 */
export function layerStateRenameCommand(oldName: unknown, newName: unknown): string | null {
  const oldToken = stateNameToken(oldName);
  const nextToken = stateNameToken(newName);
  if (oldToken === null || nextToken === null) return null;
  return `${LAYERSTATE_COMMAND} RENAME ${quotedToken(oldToken)} ${quotedToken(nextToken)}`;
}

/** One parsed `layerstate.exported:` / `layerstate.imported:` status line. */
export type LayerStateFileStatus =
  | { readonly kind: 'exported'; readonly name: string; readonly path: string; readonly bytes: number }
  | { readonly kind: 'imported'; readonly name: string; readonly path: string; readonly replace: boolean };

/**
 * Parse the host's own post-write status line (never the command ack). Any
 * malformed or partial JSON is `null`.
 */
export function parseLayerStateFileStatus(text: unknown): LayerStateFileStatus | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  const exportedPrefix = 'layerstate.exported: ';
  const importedPrefix = 'layerstate.imported: ';
  const exported = trimmed.startsWith(exportedPrefix);
  const imported = trimmed.startsWith(importedPrefix);
  if (!exported && !imported) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(trimmed.slice((exported ? exportedPrefix : importedPrefix).length));
  } catch {
    return null;
  }
  const fields = recordOf(parsed);
  if (!fields || typeof fields.name !== 'string' || typeof fields.path !== 'string') return null;
  if (exported) {
    const bytes = fields.bytes;
    if (typeof bytes !== 'number' || !Number.isSafeInteger(bytes) || bytes < 0) return null;
    return { kind: 'exported', name: fields.name, path: fields.path, bytes };
  }
  if (typeof fields.replace !== 'boolean') return null;
  return { kind: 'imported', name: fields.name, path: fields.path, replace: fields.replace };
}

/** Confirm an export status names the selected state and the exact path. */
export function confirmLayerStateExportStatus(
  text: unknown,
  name: unknown,
  path: unknown,
): { readonly kind: 'ok'; readonly bytes: number } | { readonly kind: 'none' } {
  const status = parseLayerStateFileStatus(text);
  if (!status || status.kind !== 'exported') return { kind: 'none' };
  if (status.name !== fileStateName(name) || status.path !== lasPath(path)) return { kind: 'none' };
  return { kind: 'ok', bytes: status.bytes };
}

/** Confirm an import status names the requested path and replace flag. */
export function confirmLayerStateImportStatus(
  text: unknown,
  path: unknown,
  replace: boolean,
): { readonly kind: 'ok'; readonly name: string } | { readonly kind: 'none' } {
  const status = parseLayerStateFileStatus(text);
  if (!status || status.kind !== 'imported') return { kind: 'none' };
  if (status.path !== lasPath(path) || status.replace !== replace) return { kind: 'none' };
  return { kind: 'ok', name: status.name };
}

/** The result of checking one import read-back against the host answer. */
export type LayerStateImportVerdict =
  | { readonly kind: 'ok'; readonly layerCount: number }
  | { readonly kind: 'conflict' }
  | { readonly kind: 'missing' }
  | { readonly kind: 'not_newest'; readonly layerCount: number };

/**
 * Check one import read-back: the state must be listed as the newest row
 * (import appends/re-appends it), and a non-REPLACE import must not have found
 * a pre-existing state under the same name.
 */
export function confirmLayerStateImport(
  before: LayerStatesAnswer,
  after: LayerStatesAnswer,
  name: unknown,
  replace: boolean,
): LayerStateImportVerdict {
  const row = findLayerStateRow(after, name);
  if (!row) return { kind: 'missing' };
  if (!replace && findLayerStateRow(before, name)) return { kind: 'conflict' };
  const newest = after.states[after.states.length - 1];
  if (!newest || newest.name !== row.name) return { kind: 'not_newest', layerCount: row.layerCount };
  return { kind: 'ok', layerCount: row.layerCount };
}

/** The row `name` addresses in one host answer, or `null` when it is absent. */
export function findLayerStateRow(answer: LayerStatesAnswer, name: unknown): LayerStateRow | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (!trimmed) return null;
  return answer.states.find(row => row.name === trimmed) ?? null;
}

/**
 * The result of checking one `Update` read-back.
 *
 * `ok` is the only success word; every other arm is an honest failure the dialog
 * reports instead of a fabricated success.
 */
export type LayerStateUpdateVerdict =
  | { readonly kind: 'ok'; readonly layerCount: number }
  /** The host answer no longer lists the updated name at all. */
  | { readonly kind: 'missing' }
  /**
   * The name is still present but is not the newest snapshot: the host appends a
   * replaced snapshot, so this read-back predates the write (a stale mirror).
   */
  | { readonly kind: 'not_newest'; readonly layerCount: number }
  /** The snapshot kept an older layer count: the replace did not take effect. */
  | {
    readonly kind: 'count_mismatch';
    readonly layerCount: number;
    readonly expected: number;
  }
  /** The description the host kept differs from the one the dialog wrote. */
  | {
    readonly kind: 'description_mismatch';
    readonly layerCount: number;
    readonly description: string;
    readonly expected: string;
  }
  /** The restore mask the host kept differs from the one the dialog wrote. */
  | {
    readonly kind: 'mask_mismatch';
    readonly layerCount: number;
    readonly mask: number;
    readonly expected: number;
  };

/**
 * Check one `LAYERSTATE SAVE <selected>` read-back.
 *
 * Confirmation is the host's own answer, not the queued write: the state must
 * still be listed, must be the newest row (a replace re-appends it) and, when the
 * live layer-table size is known (`expectedLayerCount`), must record exactly that
 * many layer attributes — the snapshot the host just captured. A `null` expected
 * count (the layer read failed) still requires presence and newest-position; the
 * dialog then reports the count the host answered without cross-checking it.
 */
export function confirmLayerStateUpdate(
  name: unknown,
  expectedLayerCount: number | null,
  answer: LayerStatesAnswer,
  expectedDescription?: string,
  expectedRestoreMask?: number,
): LayerStateUpdateVerdict {
  const row = findLayerStateRow(answer, name);
  if (!row) return { kind: 'missing' };
  const newest = answer.states[answer.states.length - 1];
  if (!newest || newest.name !== row.name) return { kind: 'not_newest', layerCount: row.layerCount };
  if (
    typeof expectedLayerCount === 'number'
    && Number.isSafeInteger(expectedLayerCount)
    && expectedLayerCount >= 0
    && row.layerCount !== expectedLayerCount
  ) {
    return { kind: 'count_mismatch', layerCount: row.layerCount, expected: expectedLayerCount };
  }
  if (
    typeof expectedDescription === 'string'
    && (row.description ?? '') !== expectedDescription
  ) {
    return {
      kind: 'description_mismatch',
      layerCount: row.layerCount,
      description: row.description ?? '',
      expected: expectedDescription,
    };
  }
  if (
    typeof expectedRestoreMask === 'number'
    && (row.restoreMask ?? LAYER_STATE_MASK_ALL) !== expectedRestoreMask
  ) {
    return {
      kind: 'mask_mismatch',
      layerCount: row.layerCount,
      mask: row.restoreMask ?? LAYER_STATE_MASK_ALL,
      expected: expectedRestoreMask,
    };
  }
  return { kind: 'ok', layerCount: row.layerCount };
}

/** The result of checking one `Rename` read-back. */
export type LayerStateRenameVerdict =
  | { readonly kind: 'ok'; readonly name: string; readonly layerCount: number }
  /** The old name was not in the pre-write answer, so no rename can be confirmed. */
  | { readonly kind: 'missing_old' }
  /** The host answer does not list the new name. */
  | { readonly kind: 'missing_new' }
  /** The old name is still listed beside the new one. */
  | { readonly kind: 'old_still_listed' }
  /** The snapshot's captured layer count changed across the rename. */
  | { readonly kind: 'count_mismatch'; readonly layerCount: number; readonly expected: number }
  /** The renamed row moved in the save order (rename must be in place). */
  | { readonly kind: 'order_changed'; readonly layerCount: number }
  /** The description/mask/space metadata did not survive the rename. */
  | { readonly kind: 'metadata_mismatch'; readonly layerCount: number };

/**
 * Check one `LAYERSTATE RENAME <old> <new>` read-back.
 *
 * A real rename keeps the captured layer count and the stored metadata and only
 * changes the name **in place** at the same save-order position. A missing old
 * row, a missing new row, both rows present, a moved position or changed
 * metadata are all honest failures (never an assumed success).
 */
export function confirmLayerStateRename(
  before: LayerStatesAnswer,
  after: LayerStatesAnswer,
  oldName: unknown,
  newName: unknown,
): LayerStateRenameVerdict {
  const oldTrimmed = typeof oldName === 'string' ? oldName.trim() : '';
  const newTrimmed = typeof newName === 'string' ? newName.trim() : '';
  if (!oldTrimmed || !newTrimmed) return { kind: 'missing_old' };
  const beforeRow = before.states.find(row => row.name === oldTrimmed);
  if (!beforeRow) return { kind: 'missing_old' };
  const newRow = after.states.find(row => row.name === newTrimmed);
  if (!newRow) return { kind: 'missing_new' };
  if (oldTrimmed !== newTrimmed && after.states.some(row => row.name === oldTrimmed)) {
    return { kind: 'old_still_listed' };
  }
  if (newRow.layerCount !== beforeRow.layerCount) {
    return { kind: 'count_mismatch', layerCount: newRow.layerCount, expected: beforeRow.layerCount };
  }
  const beforeIndex = before.states.indexOf(beforeRow);
  const afterIndex = after.states.indexOf(newRow);
  if (afterIndex !== beforeIndex) {
    return { kind: 'order_changed', layerCount: newRow.layerCount };
  }
  if (
    (newRow.description ?? '') !== (beforeRow.description ?? '')
    || (newRow.restoreMask ?? LAYER_STATE_MASK_ALL)
      !== (beforeRow.restoreMask ?? LAYER_STATE_MASK_ALL)
    || (newRow.spaceRaw ?? 0) !== (beforeRow.spaceRaw ?? 0)
  ) {
    return { kind: 'metadata_mismatch', layerCount: newRow.layerCount };
  }
  return { kind: 'ok', name: newRow.name, layerCount: newRow.layerCount };
}

/** Whether a host error sentence is a layer-state refusal worth showing in the dialog. */
export function isLayerStateError(text: unknown): boolean {
  if (typeof text !== 'string') return false;
  const lower = text.toLowerCase();
  if (lower.startsWith('layerstate.exported:') || lower.startsWith('layerstate.imported:')) {
    return false;
  }
  return lower.startsWith('layerstate.') || lower.startsWith('layerstate:')
    || lower.startsWith('layerstate ') || lower.includes('layerstate.')
    || lower.includes('unsupported-runtime: layerstate');
}

/** Read the latest host answer once, tolerating a just-queued write. */
export async function readLayerStatesAfterTick(
  invoke: Invoke,
  wait: () => Promise<void>,
  attempts = 3,
): Promise<LayerStatesAnswer> {
  let lastError: unknown = null;
  for (let index = 0; index < Math.max(1, attempts); index += 1) {
    await wait();
    try {
      return await readLayerStates(invoke);
    } catch (error) {
      lastError = error;
    }
  }
  throw lastError instanceof Error ? lastError : new Error(String(lastError ?? 'unknown'));
}
