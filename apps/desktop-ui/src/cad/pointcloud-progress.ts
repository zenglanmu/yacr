// Live `POINTCLOUDATTACH` progress (`cad_status.pointCloudAttachProgress`).
//
// The decode runs in the host background worker; the wire exposes its phase
// and (when measured) real work-unit counts. The point-cloud decoders have no
// unit counter, so the current host sends `done=0,total=0` (indeterminate) and
// this view never invents a percentage. The completion line is a separate host
// status notice.
import type { Translator } from '../i18n.ts';

/** The host's live point-cloud attach progress block. */
export interface CadPointCloudAttachProgress {
  /** Stable phase key: `decode` or `finalize`. */
  readonly phase: string;
  /** Work units finished in this phase, or `0` while indeterminate. */
  readonly done: number;
  /** Total work units, or `0` while indeterminate. */
  readonly total: number;
}

/** One localised progress label for the status bars. */
export interface PointCloudAttachProgressView {
  readonly phase: string;
  /** Real percentage (`0..100`) or `null` while the phase is indeterminate. */
  readonly percent: number | null;
  readonly ratio: number | null;
  readonly label: string;
}

function nonNegativeInteger(value: unknown): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/** Validate a present block; `null`/absent is the honest "no job". */
export function parsePointCloudAttachProgress(
  value: unknown,
): CadPointCloudAttachProgress | null {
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
  return value as CadPointCloudAttachProgress;
}

const PHASE_KEYS: Readonly<Record<string, string>> = Object.freeze({
  decode: 'pointcloudattach.progress.decode',
  finalize: 'pointcloudattach.progress.finalize',
});

/** Localise one live job, or `null` when there is no running job. */
export function pointCloudAttachProgressView(
  progress: CadPointCloudAttachProgress | null | undefined,
  t: Translator,
): PointCloudAttachProgressView | null {
  if (!progress) return null;
  const phaseKey = PHASE_KEYS[progress.phase];
  const phaseLabel = phaseKey === undefined
    ? t('pointcloudattach.progress.measuring')
    : t(phaseKey);
  if (progress.total <= 0) {
    return {
      phase: progress.phase,
      percent: null,
      ratio: null,
      label: phaseLabel,
    };
  }
  const ratio = Math.max(0, Math.min(1, progress.done / progress.total));
  const percent = Math.floor(ratio * 100);
  return {
    phase: progress.phase,
    percent,
    ratio,
    label: t('pointcloudattach.progress.count', { percent }),
  };
}
