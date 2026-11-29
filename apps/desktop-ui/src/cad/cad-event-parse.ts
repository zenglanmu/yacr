// Parsing and validation of one host event frame.
import { parseCadStatus, parseCadViewOrientation } from './cad-status.ts';
import type { CadPopup } from './cad-status.ts';
import type { CadEventFrame } from './cad-event-types.ts';
import { CAD_EVENT_BACKOFF_BASE_MS, CAD_EVENT_BACKOFF_CAP_MS } from './cad-event-types.ts';

/** A non-negative safe integer, or `false` (revision/count validation). */
function isRevision(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}

/** A non-empty string field, or a loud invalid-event failure. */
function requiredText(record: Record<string, unknown>, field: string): string {
  const value = record[field];
  if (typeof value !== 'string' || value.length === 0) throw new Error('CAD_EVENT_INVALID');
  return value;
}

/** A plain JSON object, or `null` (arrays are not records). */
function plainRecord(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;
}

/** One parsed envelope: the revision is known even for an unmodelled type. */
export interface ParsedCadEvent {
  readonly revision: number;
  /** `null` for a type this build does not model (ignored, revision still advances). */
  readonly frame: CadEventFrame | null;
}

/**
 * Parse one event object.
 *
 * Throws `CAD_EVENT_INVALID` (or `CAD_STATUS_INVALID`) for a malformed event;
 * returns `frame: null` for an unrecognised `type` so a newer host can add frames
 * without breaking this build.
 */
export function parseCadEvent(value: unknown): ParsedCadEvent {
  const record = plainRecord(value);
  if (record === null) throw new Error('CAD_EVENT_INVALID');
  const revision = record.revision;
  if (!isRevision(revision)) throw new Error('CAD_EVENT_INVALID');
  const type = record.type;
  if (typeof type !== 'string') throw new Error('CAD_EVENT_INVALID');
  switch (type) {
    case 'status-changed':
      return { revision, frame: { revision, type, status: parseCadStatus(record.status) } };
    case 'cursor-changed': {
      // The volatile cadence: the same `cursorWorld` shape as the status, plus a
      // safe non-negative frame counter. A malformed frame is loud, never coerced.
      const cursorWorld = record.cursorWorld;
      const cursorValid = cursorWorld === null
        || (Array.isArray(cursorWorld)
          && cursorWorld.length === 3
          && cursorWorld.every(value => typeof value === 'number' && Number.isFinite(value)));
      if (!cursorValid || !isRevision(record.frameCount)) throw new Error('CAD_EVENT_INVALID');
      return {
        revision,
        frame: {
          revision,
          type,
          cursorWorld: cursorWorld as [number, number, number] | null,
          frameCount: record.frameCount,
          view: parseCadViewOrientation(record.view ?? null),
        },
      };
    }
    case 'command-admitted':
      return { revision, frame: { revision, type, command: requiredText(record, 'command') } };
    case 'command-rejected':
      return { revision, frame: { revision, type, command: requiredText(record, 'command'), code: requiredText(record, 'code') } };
    case 'selection-changed':
      if (!isRevision(record.count) || typeof record.empty !== 'boolean') throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, count: record.count, empty: record.empty } };
    case 'tool-step':
      if (!isRevision(record.step)) throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, tool: requiredText(record, 'tool'), step: record.step } };
    case 'document-opened':
      if (typeof record.label !== 'string') throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, label: record.label } };
    case 'document-closed':
      return { revision, frame: { revision, type } };
    case 'error-raised':
      if (typeof record.error !== 'string') throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, error: record.error } };
    case 'popup-changed': {
      const popup = record.popup;
      if (popup !== null && plainRecord(popup) === null) throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, popup: popup as CadPopup | null } };
    }
    case 'vendor-pending':
      if (!isRevision(record.token) || !isRevision(record.generation) || !isRevision(record.entities)) {
        throw new Error('CAD_EVENT_INVALID');
      }
      return {
        revision,
        frame: {
          revision,
          type,
          token: record.token,
          generation: record.generation,
          entities: record.entities,
        },
      };
    case 'vendor-settled': {
      const diagnostics = record.diagnostics;
      if (
        !isRevision(record.token) ||
        !isRevision(record.applied) ||
        !Array.isArray(diagnostics) ||
        diagnostics.length > 16 ||
        diagnostics.some(item => typeof item !== 'string')
      ) {
        throw new Error('CAD_EVENT_INVALID');
      }
      return {
        revision,
        frame: {
          revision,
          type,
          token: record.token,
          applied: record.applied,
          diagnostics: diagnostics as string[],
        },
      };
    }
    case 'events-dropped':
      if (!isRevision(record.count)) throw new Error('CAD_EVENT_INVALID');
      return { revision, frame: { revision, type, count: record.count } };
    default:
      return { revision, frame: null };
  }
}

/** One frame from JSON text or an already-parsed object. */
export function readEvent(raw: unknown): ParsedCadEvent {
  if (typeof raw === 'string') {
    let parsed: unknown;
    try {
      parsed = JSON.parse(raw);
    } catch (error) {
      throw new Error(`CAD_EVENT_INVALID: ${String(error)}`, { cause: error });
    }
    return parseCadEvent(parsed);
  }
  return parseCadEvent(raw);
}

/** The frame carried by one event, or `null` for an unmodelled type. */
export function parseCadEventFrame(value: unknown): CadEventFrame | null {
  return readEvent(value).frame;
}

/**
 * Whether this event means the model changed (and a page carrier needs frames).
 *
 * Deliberately **false** for `status-changed`: status arrives on every rendered
 * frame, so pumping from it would keep the frame loop asking forever. Status is
 * the sampler's source, not a pump trigger. `events-dropped` is a transport hint
 * (the gap check already asks for a snapshot), not a model change.
 */
export function cadEventPumpsFrames(type: CadEventFrame['type']): boolean {
  switch (type) {
    case 'status-changed':
    case 'cursor-changed':
    case 'events-dropped':
    // The vendor pass does not change the model yet: geometry insertion is a
    // later milestone, so these frames must not pump the page carrier.
    case 'vendor-pending':
    case 'vendor-settled':
      return false;
    default:
      return true;
  }
}

/**
 * The recovery delay after `failures` consecutive transport failures.
 *
 * The historical polling formula (`500 * 2^n`, capped at 4 s) is kept on purpose:
 * first retry 1 s, then 2 s, then 4 s. This is only scheduled **while broken**;
 * a successful (re)subscribe resets the count and cancels the timer.
 */
export function cadEventBackoff(failures: number): number {
  return Math.min(CAD_EVENT_BACKOFF_CAP_MS, CAD_EVENT_BACKOFF_BASE_MS * 2 ** Math.min(failures, 3));
}
