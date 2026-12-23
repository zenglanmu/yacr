// Pure construction, validation, host-result and open-state helpers for the
// View > Section Planes > Set Section Plane... dialog.
//
// The six inputs are starting values owned by the dialog; the drawing's stored
// section plane stays on the host. The dialog only assembles a plain-decimal
// `SECTIONPLANE SET` line and submits it through the shell's one command funnel.
import type { CadCommandResult } from '../../cad/cad-command.ts';
import { commandMessageFor } from '../../commands/command-message.ts';
import type { Translator } from '../../i18n.ts';

/** The six numeric inputs, in command order (origin then normal). */
export type SectionFieldId =
  | 'origin_x'
  | 'origin_y'
  | 'origin_z'
  | 'normal_x'
  | 'normal_y'
  | 'normal_z';

export interface SectionPlaneFields {
  readonly originX: string;
  readonly originY: string;
  readonly originZ: string;
  readonly normalX: string;
  readonly normalY: string;
  readonly normalZ: string;
}

/**
 * Starting values for a new dialog entry: the world origin and the +Z normal.
 * They are editable defaults, never a read of the drawing's stored plane.
 */
export const SECTION_PLANE_DEFAULT_FIELDS: SectionPlaneFields = Object.freeze({
  originX: '0',
  originY: '0',
  originZ: '0',
  normalX: '0',
  normalY: '0',
  normalZ: '1',
});

export const SECTION_PLANE_FIELD_IDS: readonly SectionFieldId[] = Object.freeze([
  'origin_x',
  'origin_y',
  'origin_z',
  'normal_x',
  'normal_y',
  'normal_z',
]);

const NUMBER_ERROR_KEY = 'concept.section_dialog.error_number';
const NORMAL_ZERO_ERROR_KEY = 'concept.section_dialog.error_normal_zero';

interface NormalizedNumber {
  readonly text: string;
  readonly value: number;
}

/**
 * Normalize one plain decimal token without going through an exponent form.
 *
 * Accepted inputs are `123`, `-1.5`, `+2`, `.5`, `5.` and leading/trailing
 * zeros. Exponents, hex, `NaN`, `Infinity`, thousands separators and embedded
 * spaces are refused locally; the host still re-parses every number.
 */
function normalizeDecimal(raw: string): NormalizedNumber | null {
  const token = raw.trim();
  if (token === '') return null;
  const match = /^([+-]?)(?:(\d+)(?:\.(\d*))?|\.(\d+))$/.exec(token);
  if (match === null) return null;
  const sign = match[1] === '-' ? '-' : '';
  const wholeRaw = match[2] ?? '0';
  const fractionRaw = match[2] !== undefined ? (match[3] ?? '') : (match[4] ?? '');
  const digits = (wholeRaw + fractionRaw).replace(/^0+/, '');
  if (digits === '') return { text: '0', value: 0 };
  const whole = wholeRaw.replace(/^0+/, '') || '0';
  const fraction = fractionRaw.replace(/0+$/, '');
  const text = `${sign}${whole}${fraction === '' ? '' : `.${fraction}`}`;
  const value = Number(text);
  if (!Number.isFinite(value)) return null;
  return { text, value };
}

/** One validated `SECTIONPLANE SET` line, or the first local problem. */
export type SectionPlaneCommandResult =
  | {
    readonly ok: true;
    readonly command: string;
    /** The six normalized tokens in command order. */
    readonly numbers: readonly string[];
  }
  | {
    readonly ok: false;
    readonly key: string;
    readonly fields: readonly SectionFieldId[];
  };

/**
 * Validate the six fields and build the typed `SECTIONPLANE SET` command.
 *
 * The normal must be nonzero (every finite value is accepted, with the host
 * keeping the final say). The output always uses one space between tokens and
 * plain decimals, so the host sees exactly the numbers the user confirmed.
 */
export function sectionPlaneSetCommand(fields: SectionPlaneFields): SectionPlaneCommandResult {
  const raw = [
    fields.originX,
    fields.originY,
    fields.originZ,
    fields.normalX,
    fields.normalY,
    fields.normalZ,
  ];
  const normalized: NormalizedNumber[] = [];
  for (let index = 0; index < raw.length; index += 1) {
    const parsed = normalizeDecimal(raw[index]);
    if (parsed === null) {
      return { ok: false, key: NUMBER_ERROR_KEY, fields: [SECTION_PLANE_FIELD_IDS[index]] };
    }
    normalized.push(parsed);
  }
  const normalIsZero = normalized.slice(3).every(entry => entry.value === 0);
  if (normalIsZero) {
    return {
      ok: false,
      key: NORMAL_ZERO_ERROR_KEY,
      fields: ['normal_x', 'normal_y', 'normal_z'],
    };
  }
  const numbers = normalized.map(entry => entry.text);
  return {
    ok: true,
    command: `SECTIONPLANE SET ${numbers.join(' ')}`,
    numbers,
  };
}

// ---------------------------------------------------------------------------
// Chrome-local open state (no React dependency; tests and menu actions read it).
// ---------------------------------------------------------------------------

const LISTENERS = new Set<() => void>();
let windowOpen = false;

function publishOpen(next: boolean): void {
  if (windowOpen === next) return;
  windowOpen = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Set Section Plane window is currently shown. */
export function conceptSectionPlaneDialogOpen(): boolean {
  return windowOpen;
}

/** Subscribe to open/close changes; returns the unsubscribe function. */
export function subscribeConceptSectionPlaneDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Open the Set Section Plane window; already open is a no-op. */
export function openConceptSectionPlaneDialog(): void {
  publishOpen(true);
}

/** Close the Set Section Plane window; already closed is a no-op. */
export function closeConceptSectionPlaneDialog(): void {
  publishOpen(false);
}

// ---------------------------------------------------------------------------
// Host result settling.
// ---------------------------------------------------------------------------

/** The host's error sentence from one status snapshot, or `''`. */
export function sectionStatusError(status: unknown): string {
  if (status === null || typeof status !== 'object') return '';
  const error = (status as { readonly error?: unknown }).error;
  return typeof error === 'string' ? error : '';
}

interface SectionCommandLogEntry {
  readonly kind?: unknown;
  readonly command?: unknown;
  readonly code?: unknown;
  readonly sequence?: unknown;
}

function sectionCommandLog(status: unknown): readonly SectionCommandLogEntry[] {
  if (status === null || typeof status !== 'object') return [];
  const log = (status as { readonly commandLog?: unknown }).commandLog;
  if (!Array.isArray(log)) return [];
  return log.filter(
    (entry): entry is SectionCommandLogEntry => entry !== null && typeof entry === 'object',
  );
}

function entrySequence(entry: SectionCommandLogEntry): number | null {
  return typeof entry.sequence === 'number' && Number.isFinite(entry.sequence)
    ? entry.sequence
    : null;
}

/** The pre-submit snapshot the transition compares against. */
export interface SectionSubmitBaseline {
  readonly status: unknown;
  readonly statusError: string;
  readonly commandResult: CadCommandResult | null;
  readonly commandLogLength: number;
  readonly commandLogLastSequence: number | null;
}

/** Capture the pre-submit status and result references. */
export function sectionSubmitBaseline(
  status: unknown,
  commandResult: CadCommandResult | null,
): SectionSubmitBaseline {
  const log = sectionCommandLog(status);
  let last: number | null = null;
  for (const entry of log) {
    const sequence = entrySequence(entry);
    if (sequence !== null && (last === null || sequence > last)) last = sequence;
  }
  return {
    status,
    statusError: sectionStatusError(status),
    commandResult,
    commandLogLength: log.length,
    commandLogLastSequence: last,
  };
}

function newCommandLogEntries(
  baseline: SectionSubmitBaseline,
  status: unknown,
): readonly SectionCommandLogEntry[] {
  const log = sectionCommandLog(status);
  const lastSequence = baseline.commandLogLastSequence;
  if (lastSequence !== null) {
    return log.filter(entry => {
      const sequence = entrySequence(entry);
      return sequence !== null && sequence > lastSequence;
    });
  }
  return log.length > baseline.commandLogLength
    ? log.slice(baseline.commandLogLength)
    : [];
}

/** What one fresh host snapshot means for an in-flight Set Section Plane submit. */
export type SectionSubmitFailure =
  | { readonly kind: 'result'; readonly result: CadCommandResult }
  | { readonly kind: 'host'; readonly detail: string };

export type SectionSubmitTransition =
  | { readonly kind: 'wait' }
  | { readonly kind: 'accepted' }
  | { readonly kind: 'failed'; readonly failure: SectionSubmitFailure };

/**
 * Settle one in-flight submit from the next command result and status.
 *
 * A refused funnel result settles immediately with that result. Queue
 * admission alone is not success: the next fresh status must also show the
 * host's `SECTIONPLANE` log entry without a new error. A new host error (its
 * status sentence or error log entry) settles as a failure with the host's own
 * words, so the dialog can keep the form instead of closing on a refusal.
 */
export function sectionSubmitTransition(input: {
  readonly baseline: SectionSubmitBaseline;
  readonly accepted?: boolean;
  readonly status: unknown;
  readonly commandResult: CadCommandResult | null;
}): SectionSubmitTransition {
  const { baseline, status, commandResult } = input;
  const accepted = input.accepted === true;
  const fresh = commandResult !== null && commandResult !== baseline.commandResult
    ? commandResult
    : null;
  if (fresh !== null
    && (fresh.kind === 'failed' || fresh.kind === 'unsupported' || fresh.kind === 'blocked')) {
    return { kind: 'failed', failure: { kind: 'result', result: fresh } };
  }
  const nowAccepted = accepted || fresh?.kind === 'accepted';
  if (!nowAccepted) return { kind: 'wait' };
  if (status === baseline.status) return { kind: 'wait' };
  const entries = newCommandLogEntries(baseline, status);
  const errorEntry = entries.find(entry => entry.kind === 'error');
  const error = sectionStatusError(status);
  if (error !== '' && (error !== baseline.statusError || errorEntry !== undefined)) {
    return { kind: 'failed', failure: { kind: 'host', detail: error } };
  }
  if (errorEntry !== undefined) {
    const code = errorEntry.code;
    return {
      kind: 'failed',
      failure: { kind: 'host', detail: typeof code === 'string' ? code : '' },
    };
  }
  const sawSection = entries.some(entry => entry.kind === 'command'
    && typeof entry.command === 'string'
    && entry.command.trim().toUpperCase().startsWith('SECTIONPLANE'));
  if (sawSection) return { kind: 'accepted' };
  return { kind: 'wait' };
}

/** One submitted line plus the snapshot its host outcome is compared against. */
export interface SectionSubmitAttempt {
  readonly command: string;
  readonly baseline: SectionSubmitBaseline;
}

/** The user-visible sentence for one failed submit, including the host's words. */
export function sectionPlaneFailureText(
  t: Translator,
  failure: SectionSubmitFailure,
): string {
  const reason = failure.kind === 'host'
    ? failure.detail
    : commandMessageFor(failure.result, t)?.text ?? '';
  if (reason === '') return t('concept.section_dialog.failed_unknown');
  return t('concept.section_dialog.failed', { reason });
}
