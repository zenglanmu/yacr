// Live background recovery-snapshot progress (`cad_status.recoveryProgress`).
//
// The host encodes/stores a dirty document's recovery snapshot on a worker. The
// block exists only while that job runs; a completed/failed/cancelled job is the
// host's one-per-document status line, never a fabricated 100% bar.
import type { Translator } from '../i18n.ts';

/** The host's live recovery-snapshot block. */
export interface CadRecoveryProgress {
  /** Stable phase key: `snapshot`, `encode` or `write`. */
  readonly phase: string;
  /** Work units finished in this phase (0 while unmeasured). */
  readonly done: number;
  /** Total work units (0 while the phase is still measuring). */
  readonly total: number;
}

/** One localised label for the status bars. */
export interface RecoveryProgressView {
  readonly phase: string;
  readonly phaseLabel: string;
  readonly label: string;
}

function nonNegativeInteger(value: unknown): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/** Validate a present block; `null`/absent is the honest "no job". */
export function parseRecoveryProgress(value: unknown): CadRecoveryProgress | null {
  if (value === null || value === undefined) return null;
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const progress = value as Record<string, unknown>;
  if (typeof progress.phase !== 'string' || progress.phase.length === 0
    || !nonNegativeInteger(progress.done)
    || !nonNegativeInteger(progress.total)) {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadRecoveryProgress;
}

const PHASE_KEYS: Readonly<Record<string, string>> = Object.freeze({
  snapshot: 'recovery.progress.snapshot',
  encode: 'recovery.progress.encode',
  write: 'recovery.progress.write',
});

/** Localise one live job, or `null` when there is no running job. */
export function recoveryProgressView(
  progress: CadRecoveryProgress | null | undefined,
  t: Translator,
): RecoveryProgressView | null {
  if (!progress) return null;
  const key = PHASE_KEYS[progress.phase];
  const phaseLabel = key === undefined
    ? t('recovery.progress.measuring')
    : t(key);
  return { phase: progress.phase, phaseLabel, label: phaseLabel };
}
