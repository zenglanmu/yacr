// Split out of `layer-states.ts` (piece 3) to keep both files within the 500-line gate.
import { refreshLayers } from './layers-commands.ts';
import type { LayerRow as LiveLayerRow } from './layers-wire.ts';

import { LAYERSTATE_COMMAND, LAYER_STATES_COMMAND, LAYER_STATE_MANAGER_ACTIONS, LAYER_STATE_MASK_ALL, LAYER_STATE_PROPERTY_BITS, LAYER_STATE_PROPERTY_COUNT, LAYER_STATE_PROPERTY_LABEL_KEYS, LAYER_STATE_RESTORE_OPTION_LABEL_KEYS, LEGACY_MASK_ROWS, fileStateName, isInt32, lasPath, layerStateCommand, layerStateExportCommand, layerStateImportCommand, layerStateMaskHasBit, layerStateMaskUnknownBits, layerStateRestoreCommand, layerStateRowReportsMask, layerStateSaveCommand, metadataSuffix, normalizeLayerStateDescription, parseLayerStateLayerRow, parseLayerStatesAnswer, quotedToken, readLayerStates, recordOf, stateNameToken, toggleLayerStateMaskBit } from "./command-invoke.ts";
import type { Invoke, InvokeArgs, LayerStateAction, LayerStateLayerRow, LayerStateManagerAction, LayerStateManagerActionId, LayerStateManagerActionKind, LayerStateRow, LayerStatesAnswer } from "./command-invoke.ts";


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

/** The text of one thrown value, never empty (`unknown` fallback). */
export function reasonText(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error ?? '');
  return text || 'unknown';
}

/** Wait one tick (the dialog's read-back polling step). */
export function sleep(ms: number): Promise<void> {
  return new Promise(resolve => { setTimeout(resolve, ms); });
}

/** Read the latest host layer-state answer once, tolerating a just-queued write. */
export async function pollLayerStates(
  invoke: Invoke,
  settled: (answer: LayerStatesAnswer) => boolean,
  attempts = 5,
): Promise<LayerStatesAnswer | null> {
  let latest: LayerStatesAnswer | null = null;
  for (let attempt = 0; attempt < Math.max(1, attempts); attempt += 1) {
    await sleep(70);
    try {
      latest = await readLayerStates(invoke);
    } catch {
      latest = null;
    }
    if (latest && settled(latest)) break;
  }
  return latest;
}

/** The open drawing's own layer-row count, or `null` when `cad_layers` refuses. */
export async function liveLayerCount(invoke: Invoke): Promise<number | null> {
  const answer = await refreshLayers(invoke);
  return answer.kind === 'ok' ? answer.layers.length : null;
}

/** The result of checking one `LAYERSTATE RESTORE` against the live layer read. */
export type LayerStateRestoreVerdict =
  | {
    readonly kind: 'ok';
    readonly checked: number;
    readonly layers: number;
  }
  | {
    readonly kind: 'unverified';
    readonly checked: number;
    readonly reason: 'no_layers' | 'no_checkable_property';
  }
  | {
    readonly kind: 'property_mismatch';
    readonly layer: string;
    /** i18n key of the mismatching property label. */
    readonly propertyKey: string;
    readonly expected: string;
    readonly actual: string;
  }
  | { readonly kind: 'missing_layer'; readonly layer: string };

/** The properties the live `cad_layers` read exposes, with their label index. */
const RESTORE_CHECKABLE: readonly (readonly [number, string])[] = [
  [0, 'layers.states.prop.on_off'],
  [1, 'layers.states.prop.frozen'],
  [3, 'layers.states.prop.locked'],
  [4, 'layers.states.prop.plot'],
  [5, 'layers.states.prop.color'],
  [6, 'layers.states.prop.linetype'],
  [7, 'layers.states.prop.lineweight'],
  [8, 'layers.states.prop.transparency'],
];

/** Canonical wire spelling of a saved layer lineweight. */
function savedLineweightText(lineweight: number): string {
  if (lineweight === -1) return 'ByLayer';
  if (lineweight === -3) return 'Default';
  return String(lineweight);
}

/** Canonical `cad_layers` transparency spelling of a saved opacity. */
function savedTransparencyText(opacity: number): string {
  if (Number.isFinite(opacity) && opacity >= 0 && opacity <= 1) {
    return String(Math.round((1 - opacity) * 100));
  }
  return `opacity:${opacity}`;
}

function savedColorHex(rgb: readonly number[]): string {
  return `#${rgb.slice(0, 3).map(value => value.toString(16).padStart(2, '0')).join('')}`;
}

/**
 * Check the live layer table after a restore against the saved rows and the
 * effective restore mask.
 *
 * Only the checked properties that the live `cad_layers` read exposes are
 * compared (On/Off, Frozen, Locked, Plot, Color, Linetype, Lineweight,
 * Transparency). A saved row whose layer no longer exists (`name: null`) is
 * skipped like the host does; a saved row with a live name missing from the
 * read is a `missing_layer`. When no checkable property is checked, or no
 * saved row names a live layer, the result is `unverified` — never an assumed
 * success. Current-VP visibility, plot style and new-viewport freeze are not
 * exposed by the live read.
 */
export function confirmLayerStateRestore(
  row: LayerStateRow,
  liveLayers: readonly LiveLayerRow[],
  restoreMask: number,
): LayerStateRestoreVerdict {
  const savedLayers = row.layers ?? [];
  const checkable = RESTORE_CHECKABLE.filter(([index]) => layerStateMaskHasBit(restoreMask, index));
  if (checkable.length === 0) {
    return { kind: 'unverified', checked: 0, reason: 'no_checkable_property' };
  }
  if (savedLayers.length === 0) {
    return { kind: 'unverified', checked: 0, reason: 'no_layers' };
  }
  const byName = new Map<string, LiveLayerRow>();
  for (const live of liveLayers) byName.set(live.name, live);
  let layers = 0;
  for (const saved of savedLayers) {
    if (saved.name === null) continue;
    const live = byName.get(saved.name);
    if (!live) return { kind: 'missing_layer', layer: saved.name };
    for (const [index, propertyKey] of checkable) {
      let expected: string | null = null;
      let actual: string | null = null;
      if (index === 0) {
        expected = String(saved.off); actual = String(live.off);
      } else if (index === 1) {
        expected = String(saved.frozen); actual = String(live.frozen);
      } else if (index === 3) {
        expected = String(saved.locked); actual = String(live.locked);
      } else if (index === 4) {
        expected = String(saved.plottable); actual = String(live.plottable);
      } else if (index === 5) {
        expected = `${saved.colorAci ?? 'none'}:${savedColorHex(saved.colorRgb)}`;
        actual = `${live.color.aci ?? 'none'}:${live.color.rgb.toLowerCase()}`;
      } else if (index === 6) {
        expected = saved.linetype; actual = live.linetype;
      } else if (index === 7) {
        expected = savedLineweightText(saved.lineweight); actual = live.lineweight;
      } else if (index === 8) {
        expected = savedTransparencyText(saved.opacity); actual = live.transparency;
      }
      if (expected !== null && actual !== null && expected !== actual) {
        return { kind: 'property_mismatch', layer: saved.name, propertyKey, expected, actual };
      }
    }
    layers += 1;
  }
  if (layers === 0) return { kind: 'unverified', checked: checkable.length, reason: 'no_layers' };
  return { kind: 'ok', checked: checkable.length, layers };
}

/**
 * Read the host answer and the live layer table after a restore, retrying a few
 * ticks while the change settles, and verify it. The returned `latest` is the
 * last states answer read (possibly `null` when the read failed).
 */
export async function restoreLayerStateAndConfirm(
  invoke: Invoke,
  row: LayerStateRow,
  restoreMask: number,
  attempts = 5,
): Promise<{ readonly latest: LayerStatesAnswer | null; readonly verdict: LayerStateRestoreVerdict }> {
  let latest: LayerStatesAnswer | null = null;
  let verdict: LayerStateRestoreVerdict = { kind: 'unverified', checked: 0, reason: 'no_layers' };
  for (let attempt = 0; attempt < Math.max(1, attempts); attempt += 1) {
    await new Promise<void>(resolve => { setTimeout(resolve, 70); });
    try {
      latest = await readLayerStates(invoke);
    } catch {
      // keep the previous answer; the live read below decides the verdict
    }
    const live = await refreshLayers(invoke);
    if (live.kind !== 'ok') {
      verdict = { kind: 'unverified', checked: 0, reason: 'no_layers' };
      continue;
    }
    verdict = confirmLayerStateRestore(row, live.layers, restoreMask);
    if (verdict.kind === 'ok' || verdict.kind === 'unverified') break;
  }
  return { latest, verdict };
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
export { RESTORE_CHECKABLE, savedColorHex, savedLineweightText, savedTransparencyText };
