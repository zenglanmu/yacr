// The palette's read and session-override IPC wrappers (the layer-table writes
// live in `layers.ts` next to the store they feed).
import type { Invoke, InvokeArgs, LayerAck, LayersReadResult } from './layers-wire.ts';
import { RGB_PATTERN, ackAdmitted, parseLayersAnswer, reasonText, recordOf } from './layers-model.ts';

/** Reads the layer table plus the session's temporary overrides. */
export const LAYERS_COMMAND = 'cad_layers';
/** The one generic command queue (`VPLAYER ...` row actions ride it). */
export const CAD_COMMAND = 'cad_command';
/** The host status snapshot, read only for its `error` after a queued command. */
export const CAD_STATUS_COMMAND = 'cad_status';
/** One temporary visibility override (never a write to the layer table). */
export const SET_LAYER_VISIBLE_COMMAND = 'cad_set_layer_visible';
/** Drops every temporary override at once. */
export const RESTORE_LAYERS_COMMAND = 'cad_restore_layers';
/** Picks the layer new entities are drawn on. */
export const SET_ACTIVE_LAYER_COMMAND = 'cad_set_active_layer';

function ackReason(ack: unknown): string {
  const fields = recordOf(ack);
  const error = fields?.error;
  if (typeof error === 'string' && error) return error;
  return 'CAD_COMMAND_NOT_ACCEPTED';
}

export async function sendAck(invoke: Invoke, command: string, args: InvokeArgs | undefined): Promise<LayerAck> {
  try {
    const ack = await invoke(command, args);
    return ackAdmitted(ack) ? { kind: 'ok' } : { kind: 'error', reason: ackReason(ack) };
  } catch (error) {
    return { kind: 'error', reason: reasonText(error) };
  }
}

/**
 * Queue one typed command line (`VPLAYER FREEZE ...`). The answer is admission
 * only; the caller re-reads the authoritative rows/error after the owner tick.
 */
export function sendCadCommand(invoke: Invoke, command: string): Promise<LayerAck> {
  return sendAck(invoke, CAD_COMMAND, { command });
}

/**
 * The host's live `cad_status.error` sentence, or `''` when there is none.
 * A failed `cad_status` read is "not reported" (`''`), never a fabricated
 * refusal: the caller still has the `cad_layers` read-back as its evidence.
 */
export async function readHostStatusError(invoke: Invoke): Promise<string> {
  try {
    const error = recordOf(await invoke(CAD_STATUS_COMMAND))?.error;
    return typeof error === 'string' ? error : '';
  } catch {
    return '';
  }
}

export function validName(name: unknown): name is string {
  return typeof name === 'string' && name.length > 0;
}

/** The boolean a layer flag's value spells, or `null` when it spells none. */
export function flagValue(value: string): boolean | null {
  if (value === 'true' || value === '1') return true;
  if (value === 'false' || value === '0') return false;
  return null;
}

/** The ACI index `aci:<n>` names (`1..=255`), or `null`. */
export function aciValue(value: string): number | null {
  const match = /^aci:(\d+)$/i.exec(value);
  if (!match) return null;
  const index = Number(match[1]);
  return Number.isSafeInteger(index) && index >= 1 && index <= 255 ? index : null;
}

/**
 * The `#rrggbb` a colour value resolves to (`#RRGGBB`, `rgb:#RRGGBB` or
 * `r,g,b`), or `null` when it is not one of those spellings.
 *
 * Used only by [`showsProperty`]'s read-back check; the authoritative parse is the
 * host's.
 */
export function rgbValue(value: string): string | null {
  const explicit = /^rgb:(.*)$/i.exec(value);
  const body = (explicit ? explicit[1] : value).trim();
  const hex = RGB_PATTERN.test(body) ? body.toLowerCase() : null;
  if (hex !== null) return hex;
  const parts = body.split(',').map(part => part.trim());
  if (parts.length !== 3) return null;
  const channels: string[] = [];
  for (const part of parts) {
    if (!/^\d{1,3}$/.test(part)) return null;
    const channel = Number(part);
    if (channel > 255) return null;
    channels.push(channel.toString(16).padStart(2, '0'));
  }
  return `#${channels.join('')}`;
}

/** The canonical percent string a transparency value spells, or `null`. */
export function percentValue(value: string): string | null {
  if (!/^\d{1,3}$/.test(value)) return null;
  const percent = Number(value);
  return percent <= 100 ? String(percent) : null;
}

/**
 * Read the layer table. Never throws: a failure is a `{kind:'error'}` result so a
 * caller can keep the rows it already shows and report the real reason.
 */
export async function refreshLayers(invoke: Invoke): Promise<LayersReadResult> {
  try {
    const answer = await invoke(LAYERS_COMMAND);
    return { kind: 'ok', ...parseLayersAnswer(answer) };
  } catch (error) {
    return { kind: 'error', reason: reasonText(error) };
  }
}

/** Turn one layer's effective visibility on or off (a session-only override). */
export function setLayerVisible(invoke: Invoke, name: unknown, visible: unknown): Promise<LayerAck> {
  if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, SET_LAYER_VISIBLE_COMMAND, { name, visible: visible === true });
}

/** Drop every temporary visibility override. */
export function restoreLayers(invoke: Invoke): Promise<LayerAck> {
  return sendAck(invoke, RESTORE_LAYERS_COMMAND, undefined);
}

/** Make one layer the layer new entities are drawn on. */
export function setActiveLayer(invoke: Invoke, name: unknown): Promise<LayerAck> {
  if (!validName(name)) return Promise.resolve({ kind: 'invalid' });
  return sendAck(invoke, SET_ACTIVE_LAYER_COMMAND, { name });
}
