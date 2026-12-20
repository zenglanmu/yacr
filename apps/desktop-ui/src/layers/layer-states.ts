// The Layer States Manager's wire contract, normalisation and typed
// `LAYERSTATE …` command builders.
//
// The host owns the bounded named-layer-state store (`crates/cad-app/
// src/layer_states.rs`, cap 32). This module is a view plus a command writer:
// it reads the structured `cad_layer_states` host read and sends one
// `LAYERSTATE SAVE|RESTORE|DELETE <name>` line through the one shared command
// funnel, so every write keeps the host's own `layerstate.*` reasons.
//
// The snapshot contains layer attributes, the active layer and temporary
// visibility overrides, and it is saved with the drawing: the host writes the
// store into `.ymodel` `document.json` → `variables.layer_states` on save and
// restores it on open. Nothing here invents a state or converts a refusal into
// success.
//
// `Update` is **not** a second command: the host's `LayerStates::save` replaces
// (case-insensitively) an existing snapshot and re-appends it as the newest one,
// so re-saving under the selected name is the real "write the current layer
// table into this state" action. [`confirmLayerStateUpdate`] checks that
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

/** One saved layer state as the host's answer describes it. */
export interface LayerStateRow {
  /** Stored state name (trimmed by the host; unique case-insensitively). */
  readonly name: string;
  /** How many layer rows the snapshot captured. */
  readonly layerCount: number;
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
 * * `shell` — opens an honest read-only shell: `Edit...` renders the Edit Layer
 *   State dialog with the state's real name and captured layer count, and every
 *   per-layer field disabled pending. The shell never writes.
 * * `pending` — disabled button whose `pendingKey` names the precise missing
 *   host capability (`Rename`); it never produces a command or a fake success.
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
  { id: 'edit', labelKey: 'layers.states.edit', kind: 'shell', pendingKey: 'layers.states.pending_edit' },
  { id: 'rename', labelKey: 'layers.states.rename', kind: 'pending', pendingKey: 'layers.states.pending_rename' },
  { id: 'delete', labelKey: 'layers.states.delete', kind: 'real', pendingKey: null },
  { id: 'import', labelKey: 'layers.states.import', kind: 'real', pendingKey: null },
  { id: 'export', labelKey: 'layers.states.export', kind: 'real', pendingKey: null },
];

/**
 * The official `Layer properties to restore` order (11 checkboxes). The host
 * `LAYERSTATE` command restores the whole snapshot at once, so the dialog
 * renders these disabled with an honest scope note — the keys only label the
 * official list.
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

/** The official `Restore options` order (2 checkboxes), also disabled. */
export const LAYER_STATE_RESTORE_OPTION_LABEL_KEYS: readonly string[] = [
  'layers.states.turn_off_missing',
  'layers.states.viewport_overrides',
];

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/**
 * Normalise one `cad_layer_states` answer.
 *
 * The host is the authority: rows without a usable non-empty name or a
 * non-negative integer layer count are dropped instead of invented, repeated
 * names keep their first occurrence, and the cap is the host's own number (or
 * `0` when absent/malformed). `states` is always a fresh array.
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
    seen.add(name);
    states.push({ name, layerCount });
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

/** Trim and validate a state name carried by a quoted file-command token. */
function fileStateName(name: unknown): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (!trimmed || /[\u0000-\u001f\u007f"]/.test(trimmed)) return null;
  return trimmed;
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

/**
 * The real `Update` write: re-save the current layer table **under the selected
 * state's own name**.
 *
 * The host's store is the replacement authority: `LayerStates::save` removes a
 * snapshot whose name matches case-insensitively and appends the new one, so the
 * updated state also becomes the newest row. Names are carried exactly like
 * [`layerStateCommand`] (trimmed, spaces kept, control characters refused), and
 * `null` means the name cannot be carried by the typed command grammar — never a
 * silently dropped write.
 */
export function updateLayerStateCommand(name: unknown): string | null {
  return layerStateCommand('save', name);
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
  return { kind: 'ok', layerCount: row.layerCount };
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
