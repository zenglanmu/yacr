// The Layer States Manager's wire contract, normalisation and typed
// `LAYERSTATE …` command builders.
//
// The host owns the session-only named-layer-state store (`crates/cad-app/
// src/layer_states.rs`, cap 32). This module is a view plus a command writer:
// it reads the structured `cad_layer_states` host read and sends one
// `LAYERSTATE SAVE|RESTORE|DELETE <name>` line through the one shared command
// funnel, so every write keeps the host's own `layerstate.*` reasons.
//
// The snapshot contains layer attributes, the active layer and temporary
// visibility overrides; it is session-only (no DWG persistence). Nothing here
// invents a state or converts a refusal into success.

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
  /** The host's cap (32 for the current bounded session store). */
  readonly cap: number;
}

/** The three write actions the dialog can dispatch. */
export type LayerStateAction = 'save' | 'restore' | 'delete';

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

/** Whether a host error sentence is a layer-state refusal worth showing in the dialog. */
export function isLayerStateError(text: unknown): boolean {
  if (typeof text !== 'string') return false;
  const lower = text.toLowerCase();
  return lower.startsWith('layerstate.') || lower.startsWith('layerstate:')
    || lower.startsWith('layerstate ') || lower.includes('layerstate.')
    || lower.includes('unsupported-runtime: layerstates');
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
