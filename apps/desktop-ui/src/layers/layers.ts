// The layers palette's model: the wire contract, its normalisation and the
// single-flight mutation state machine.
//
// Pure data + IPC only (no JSX, no React, no DOM), so the contract is unit
// testable without a window — the same shape `properties.mjs` and `options.mjs`
// use for the other editor surfaces.
//
// The host owns the layer table. This module never writes the DWG layer table and
// never touches a `databaseVisible` flag: `cad_set_layer_visible` is a
// **session-only temporary override**, `cad_restore_layers` drops every override,
// and `cad_set_active_layer` picks the layer new entities are drawn on.
//
// The frozen wire shape (Rust side) and the IPC types live in `layers-wire.ts`;
// the row model, the read/override wrappers and the empty state sit beside it.
// This file owns the store and the four real layer-table writes.
//
// Three consequences this module is built around:
//
//  * `accepted: true` means **queued, not applied**, so a success re-reads
//    `cad_layers()` only after the next tick — reading inside the same turn would
//    hand back the pre-mutation rows.
//  * A refusal **throws** (`layer.unknown: …`, `layer.no_document: …`,
//    `unsupported_on_surface_mode: …`). The rows are kept and the raw reason is
//    reported; nothing is retried behind the user's back.
//  * `cad_layers()` throws `cad_waiting` before a session exists. That is "not
//    ready", **not** an empty drawing: showing `layers.empty` ("No layers") there
//    would claim a drawing with no layers, so it is its own state.
//
// No drawing open answers `{ layers: [], active: null, overridden: 0 }`, and that
// empty answer is what the panel renders — no row is ever invented here.

import type { Invoke, LayerAck, LayerRow, LayersAnswer, LayersState } from './layers-wire.ts';
import { isWaitingError, reasonText } from './layers-model.ts';
import {
  aciValue, flagValue, percentValue, readHostStatusError, refreshLayers, restoreLayers, rgbValue,
  sendAck, sendCadCommand, setActiveLayer, setLayerVisible, validName,
} from './layers-commands.ts';
import {
  layerVpBaseline, layerVpRowConfirms, removeViewportOverridesCommand, vpFreezeCommand,
  vpThawAllCommands,
} from './layer-vp-actions.ts';
import type { LayerVpAction, LayerVpRemoveScope } from './layer-vp-actions.ts';
import { EMPTY_LAYERS_STATE, nextTick } from './layers-state.ts';
import type { LayersStoreOptions } from './layers-state.ts';

export type {
  Invoke, InvokeArgs, LayerAck, LayerColor, LayerRow, LayersAnswer, LayersError, LayersPhase,
  LayersReadResult, LayersState,
} from './layers-wire.ts';
export { WAITING_CODE } from './layers-wire.ts';
export type { LayerTone } from './layers-model.ts';
export {
  CAD_COMMAND, CAD_STATUS_COMMAND,
  LAYERS_COMMAND, RESTORE_LAYERS_COMMAND, SET_ACTIVE_LAYER_COMMAND, SET_LAYER_VISIBLE_COMMAND,
  readHostStatusError, refreshLayers, restoreLayers, sendCadCommand, setActiveLayer, setLayerVisible,
} from './layers-commands.ts';
export {
  EMPTY_LAYERS_ANSWER, ackAdmitted, errorCode, filterLayers, isLayersCommand, isWaitingError,
  layerNameHash, layerNamePattern, layerTone, nextFocusIndex, overrideCount, parseLayerColor, parseLayersAnswer,
  visibleLayers,
} from './layers-model.ts';
export type { LayersStoreOptions } from './layers-state.ts';
export { EMPTY_LAYERS_STATE, LAYER_READ_DELAY_MS, nextTick } from './layers-state.ts';

/** The palette store the component subscribes to (`useSyncExternalStore`). */
export interface LayersStore {
  /** The current published state (the component's render input). */
  getState(): LayersState;
  /** Subscribe to state replacements; the returned function unsubscribes. */
  subscribe(listener: () => void): () => void;
  /** Read `cad_layers` (never throws: failures become the state's own `error`). */
  load(): Promise<void>;
  /** Turn one layer's effective visibility on or off (a session-only override). */
  setVisible(name: string, visible: boolean): Promise<LayerAck>;
  /** Drop every temporary visibility override. */
  restore(): Promise<LayerAck>;
  /** Make one layer the layer new entities are drawn on. */
  setActive(name: string): Promise<LayerAck>;
  /** Create a new layer-table entry. */
  createLayer(name: string): Promise<LayerAck>;
  /** Rename the layer currently named `layer` to `name`. */
  renameLayer(layer: string, name: string): Promise<LayerAck>;
  /** Delete the layer currently named `layer`. */
  deleteLayer(layer: string): Promise<LayerAck>;
  /**
   * Write one stored attribute of the layer named `layer`.
   *
   * `value` is the host's own grammar for `key` (`lineweight` = 1/100 mm,
   * `transparency` = percent transparent); a row's own projected value can be
   * sent back unchanged.
   */
  setProperty(layer: string, key: string, value: string): Promise<LayerAck>;
  /**
   * `VP Freeze Layer` for the active paper viewport (`VPLAYER FREEZE <layer>
   * [<index>]`). The write is confirmed only by the re-read `cad_layers` row
   * (`viewportOverridden: true` with unchanged global flags); a host refusal is
   * reported verbatim.
   */
  freezeInViewport(name: string, index: number | null): Promise<LayerAck>;
  /**
   * `VP Thaw Layer in All Viewports`: one `VPLAYER THAW <layer> [<i>]` per
   * viewport of the active paper layout. Confirmed by the re-read row
   * (`viewportOverridden: false`, global flags unchanged).
   */
  thawInViewports(name: string, viewportCount: number): Promise<LayerAck>;
  /**
   * `Remove Viewport Overrides For`: `VPLAYER REMOVEOVERRIDES [ALL|[<index>]]`
   * clears every layer's override map in the chosen scope of the active layout;
   * `name` is the row whose re-read confirmation the menu shows.
   */
  removeViewportOverrides(name: string, scope: LayerVpRemoveScope, index: number | null): Promise<LayerAck>;
}

/** Creates a new layer-table entry. */
export const CREATE_LAYER_COMMAND = 'cad_create_layer';
/** Renames an existing layer-table entry. */
export const RENAME_LAYER_COMMAND = 'cad_rename_layer';
/** Deletes a layer-table entry. */
export const DELETE_LAYER_COMMAND = 'cad_delete_layer';
/** Writes one stored attribute of a layer (colour, flags, linetype, …). */
export const SET_LAYER_PROPERTY_COMMAND = 'cad_set_layer_property';

/**
 * Create a new layer-table entry.
 *
 * An empty name is refused locally (`{kind:'invalid'}`, no IPC): the database
 * would refuse it too, but sending a request whose only possible answer is
 * `layer.name_empty` wastes the host's queue slot. Every other validation (the
 * illegal character set, uniqueness, trimming) stays the host's, so its reason
 * arrives unchanged.
 */
export function createLayer(invoke: Invoke, name: unknown): Promise<LayerAck> {
  if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, CREATE_LAYER_COMMAND, { name });
}

/**
 * Rename the layer currently named `layer` to `name`.
 *
 * Both fields are required: `layer` addresses the row the panel has, `name` is
 * the new name. The host resolves `layer` against the drawing's own table, so a
 * stale row is an explicit `layer.unknown` refusal rather than a write to the
 * wrong layer.
 */
export function renameLayer(invoke: Invoke, layer: unknown, name: unknown): Promise<LayerAck> {
  if (!validName(layer) || !validName(name)) return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, RENAME_LAYER_COMMAND, { layer, name });
}

/**
 * Delete the layer currently named `layer`.
 *
 * The host refuses the default layer `0` (`layer.default_undeletable`) and any
 * layer that still contains objects (`layer.in_use`); nothing is deleted here.
 */
export function deleteLayer(invoke: Invoke, layer: unknown): Promise<LayerAck> {
  if (!validName(layer)) return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, DELETE_LAYER_COMMAND, { layer });
}

/**
 * Write one stored attribute of the layer currently named `layer`.
 *
 * All three fields are required: `layer` addresses the row the panel has, `key` is
 * one of the host's writable layer keys and `value` is that key's grammar in the
 * **host's** units (`lineweight` = 1/100 mm, `transparency` = percent
 * transparent). Nothing is normalised or converted here: a row's own projected
 * value can be sent back unchanged, and anything the grammar refuses comes back as
 * the host's reason (`layer.property.unsupported`, `layer.property.value`,
 * `layer.linetype_missing`).
 *
 * An empty layer name, key or value is refused locally (`{kind:'invalid'}`, no
 * IPC): no key in the grammar accepts an empty value, and sending a request whose
 * only possible answer is a refusal wastes the host's queue slot.
 */
export function setLayerProperty(
  invoke: Invoke,
  layer: unknown,
  key: unknown,
  value: unknown,
): Promise<LayerAck> {
  if (!validName(layer) || !validName(key)) return Promise.resolve({ kind: 'invalid' });
  if (typeof value !== 'string' || value.trim() === '') return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, SET_LAYER_PROPERTY_COMMAND, { layer, key, value });
}

/**
 * Build the palette's store over one `invoke`.
 *
 * The store is a plain object, not a hook, so its behaviour (single flight, error
 * retention, re-read after every admitted mutation) is testable without React. The
 * component subscribes through `useSyncExternalStore`.
 *
 * Rules, in one place:
 *  * **Single flight** — a second mutation while one is in flight is refused
 *    locally (`{kind:'busy'}`, no IPC, no queue). The window covers the queued
 *    mutation **and** its read-back, so a fast double click cannot slip a second
 *    override in between. The buttons are disabled while `busy`; this is the
 *    keyboard/auto-repeat backstop rather than the UI's only guard.
 *  * **Never optimistic** — an admitted mutation only re-reads `cad_layers()`; the
 *    rows always come from the host's own answer.
 *  * **Bounded read-back** — a queued write is read once after ~two host frames;
 *    if the projection still does not show it (a tick that began before the write
 *    landed), one follow-up read closes the window. Two reads, never a poll loop.
 *  * **Keep the last good list** — a refused mutation or a failed re-read leaves
 *    the rows untouched and records the raw reason.
 *  * **Reads are serialised** — two reads never interleave, so the newest answer
 *    always wins and a document change during a read still gets its own read.
 */
export function createLayersStore(invoke: Invoke, { wait = nextTick }: LayersStoreOptions = {}): LayersStore {
  let state: LayersState = EMPTY_LAYERS_STATE;
  let busy = false;
  let reading: Promise<void> | null = null;
  const listeners = new Set<() => void>();

  function publish(next: LayersState): void {
    state = { ...next };
    for (const listener of [...listeners]) listener();
  }

  const getState = (): LayersState => state;

  function subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => { listeners.delete(listener); };
  }

  function applyAnswer(answer: LayersAnswer): void {
    publish({
      ...state,
      phase: answer.layers.length > 0 ? 'ready' : 'empty',
      layers: answer.layers,
      active: answer.active,
      overridden: answer.overridden,
      error: null,
    });
  }

  function failRead(reason: string): void {
    if (isWaitingError(reason)) {
      // No session (yet). The rows described a session that is not answering, so
      // they are dropped rather than shown as if they were current — and this is
      // a state, not an error: there is nothing for the user to fix.
      publish({ ...state, phase: 'waiting', layers: [], active: null, overridden: 0, error: null });
      return;
    }
    publish({
      ...state,
      phase: state.layers.length > 0 ? 'ready' : 'error',
      error: { kind: 'read', reason },
    });
  }

  async function read(retry = true): Promise<void> {
    try {
      if (state.phase === 'idle') publish({ ...state, phase: 'loading' });
      const result = await refreshLayers(invoke);
      if (result.kind !== 'ok') {
        failRead(result.reason);
        // `cad_waiting` is usually the one-frame window before the host's first
        // mirror, so a single follow-up read (and only one) keeps the panel from
        // sitting in "not ready" until the user asks again.
        if (retry && isWaitingError(result.reason)) {
          await wait();
          await read(false);
        }
        return;
      }
      applyAnswer(result);
    } catch (error) {
      // A listener (or an unexpected answer) blew up: never leave the panel
      // stuck in `loading` — report it through the same read-failure path.
      failRead(reasonText(error));
    }
  }

  function load(): Promise<void> {
    // The very first read starts in this turn (so the skeleton is published with
    // the same call that asks the host); later reads wait for the one in flight.
    reading = reading ? reading.then(() => read(), () => read()) : read();
    return reading;
  }

  /** Whether one row of the current projection shows `name` as `visible`. */
  function showsVisibility(name: string, visible: boolean): boolean {
    const row = state.layers.find(layer => layer.name === name);
    return row ? row.visible === visible : false;
  }

  /** Whether the current projection has a row named `name` (host names are trimmed). */
  function hasLayer(name: string): boolean {
    const needle = name.trim();
    return state.layers.some(layer => layer.name === needle);
  }

  /**
   * Whether the current projection already shows `key = value` on `layer`.
   *
   * This is **not** a validator: it only decides whether one more read-back is
   * worth it (the documented two-frame window). It therefore compares the values
   * the host itself projects (`LayerRow`), normalising the spellings the grammar
   * accepts; a spelling it cannot interpret answers "not shown yet", which costs
   * one extra read and never a wrong claim.
   */
  function showsProperty(layer: string, key: string, value: string): boolean {
    const row = state.layers.find(entry => entry.name === layer.trim());
    if (!row) return false;
    const wanted = value.trim();
    switch (key) {
      case 'off':
      case 'frozen':
      case 'locked':
      case 'plottable': {
        const flag = flagValue(wanted);
        return flag !== null && row[key] === flag;
      }
      case 'color': {
        const aci = aciValue(wanted);
        if (aci !== null) return row.color.aci === aci;
        const rgb = rgbValue(wanted);
        return rgb !== null && row.color.rgb === rgb;
      }
      case 'linetype':
        return row.linetype.toLowerCase() === wanted.toLowerCase();
      case 'lineweight':
        return row.lineweight.toLowerCase() === wanted.toLowerCase();
      case 'transparency': {
        const percent = percentValue(wanted);
        return percent !== null && row.transparency === percent;
      }
      default:
        // An unknown key cannot be interpreted here. The write was still admitted
        // (the host decides), so no extra read is claimed to be necessary.
        return true;
    }
  }

  // The wire senders, under their own names so the store actions below
  // (`createLayer` …) can never be mistaken for the module-level helpers.
  const createLayerRequest = (name: string): Promise<LayerAck> => createLayer(invoke, name);
  const renameLayerRequest = (layer: string, name: string): Promise<LayerAck> =>
    renameLayer(invoke, layer, name);
  const deleteLayerRequest = (layer: string): Promise<LayerAck> => deleteLayer(invoke, layer);
  const setPropertyRequest = (layer: string, key: string, value: string): Promise<LayerAck> =>
    setLayerProperty(invoke, layer, key, value);

  async function mutate(send: () => Promise<LayerAck>, applied?: () => boolean): Promise<LayerAck> {
    if (busy) return { kind: 'busy' };
    busy = true;
    // The previous message belongs to the previous attempt: clear it as the new
    // one goes out, so a stale error never sits above a fresh state.
    publish({ ...state, busy: true, error: null });
    const result = await send();
    if (result.kind !== 'ok') {
      busy = false;
      // `busy`/`invalid` are refused before the send (single flight, name check),
      // so the reachable failure here is the host's own reason; naming the kind
      // otherwise keeps the panel honest instead of showing an empty note.
      const reason = result.kind === 'error' ? result.reason : result.kind;
      publish({ ...state, busy: false, error: { kind: 'mutation', reason } });
      return result;
    }
    // Queued, not applied: let the host run it, then read the host's own answer.
    await wait();
    await load();
    // A tick that began before the write landed would still show the old rows.
    // One follow-up read (and only one) closes that window; after it, whatever
    // the host says stands.
    if (typeof applied === 'function' && !applied()) {
      await wait();
      await load();
    }
    busy = false;
    publish({ ...state, busy: false });
    return { kind: 'ok' };
  }

  /**
   * Run one per-viewport row action as real `VPLAYER` command line(s).
   *
   * Same single-flight and never-optimistic rules as [`mutate`], plus the two
   * facts a queued `cad_command` does not carry: the command's semantic refusal
   * lives in the host's `cad_status.error` (read after the owner tick), and
   * success is only the re-read `cad_layers` row showing the expected
   * `viewportOverridden` with its global flags unchanged. A failed read-back
   * with no host error is reported as the local `vp.unconfirmed` code, never as
   * success.
   */
  async function runViewportCommand(
    action: LayerVpAction,
    name: string,
    commands: readonly string[],
  ): Promise<LayerAck> {
    if (busy) return { kind: 'busy' };
    const before = state.layers.find(layer => layer.name === name);
    if (!before) return { kind: 'invalid' };
    const baseline = layerVpBaseline(before);
    busy = true;
    publish({ ...state, busy: true, error: null });
    const priorError = await readHostStatusError(invoke);
    let hostError = '';
    for (const command of commands) {
      const ack = await sendCadCommand(invoke, command);
      if (ack.kind !== 'ok') {
        await wait();
        await load();
        busy = false;
        if (ack.kind === 'error') {
          publish({ ...state, busy: false, error: { kind: 'mutation', reason: ack.reason } });
        } else {
          publish({ ...state, busy: false });
        }
        return ack;
      }
      await wait();
      const error = await readHostStatusError(invoke);
      if (error !== '' && error !== priorError) {
        hostError = error;
        break;
      }
    }
    await load();
    if (hostError === '' && !layerVpRowConfirms(action, baseline, state.layers, name)) {
      await wait();
      await load();
    }
    const confirmed = hostError === '' && layerVpRowConfirms(action, baseline, state.layers, name);
    busy = false;
    if (!confirmed) {
      const reason = hostError !== '' ? hostError : 'vp.unconfirmed';
      publish({ ...state, busy: false, error: { kind: 'mutation', reason } });
      return { kind: 'error', reason };
    }
    publish({ ...state, busy: false });
    return { kind: 'ok' };
  }

  return {
    getState,
    subscribe,
    load,
    setVisible(name: string, visible: boolean): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => setLayerVisible(invoke, name, visible),
        () => showsVisibility(name, visible === true),
      );
    },
    restore(): Promise<LayerAck> {
      return mutate(
        () => restoreLayers(invoke),
        () => state.overridden === 0,
      );
    },
    setActive(name: string): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => setActiveLayer(invoke, name),
        () => state.active === name,
      );
    },
    createLayer(name: string): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => createLayerRequest(name),
        () => hasLayer(name),
      );
    },
    renameLayer(layer: string, name: string): Promise<LayerAck> {
      if (!validName(layer) || !validName(name)) return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => renameLayerRequest(layer, name),
        // The new name resolves and the old one is gone: a half-applied rename is
        // not a state the database can produce, so both halves are required.
        () => hasLayer(name) && !hasLayer(layer),
      );
    },
    deleteLayer(layer: string): Promise<LayerAck> {
      if (!validName(layer)) return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => deleteLayerRequest(layer),
        () => !hasLayer(layer),
      );
    },
    setProperty(layer: string, key: string, value: string): Promise<LayerAck> {
      if (!validName(layer) || !validName(key)) return Promise.resolve({ kind: 'invalid' });
      if (typeof value !== 'string' || value.trim() === '') return Promise.resolve({ kind: 'invalid' });
      return mutate(
        () => setPropertyRequest(layer, key, value),
        () => showsProperty(layer, key, value),
      );
    },
    freezeInViewport(name: string, index: number | null): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      const command = vpFreezeCommand(name, index);
      if (command === null) return Promise.resolve({ kind: 'invalid' });
      return runViewportCommand('freeze', name, [command]);
    },
    thawInViewports(name: string, viewportCount: number): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      const commands = vpThawAllCommands(name, viewportCount);
      if (commands === null) return Promise.resolve({ kind: 'invalid' });
      return runViewportCommand('thaw_all', name, commands);
    },
    removeViewportOverrides(
      name: string,
      scope: LayerVpRemoveScope,
      index: number | null,
    ): Promise<LayerAck> {
      if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
      const command = removeViewportOverridesCommand(scope, index);
      if (command === null) return Promise.resolve({ kind: 'invalid' });
      return runViewportCommand('remove', name, [command]);
    },
  };
}
