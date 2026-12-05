// Live `MAKE2D` progress (`cad_status.make2dProgress`).
//
// `MAKE2D` runs as a background job because a real model can take minutes to
// classify. The host exposes the worker's own work-unit counts; this module only
// validates the block and turns it into the one status-bar label. `null`/absent
// means no job is running (the completion notice is a separate status message),
// never a fabricated 100% bar.
import type { Translator } from '../i18n.ts';

/** The host's live Make 2D job block. */
export interface CadMake2DProgress {
  /** Stable phase key: `collect` or `classify`. */
  readonly phase: string;
  /** Work units finished in this phase. */
  readonly done: number;
  /** Total work units, or `0` while the phase is still measuring. */
  readonly total: number;
}

/** One localised progress label for the status bars. */
export interface Make2DProgressView {
  readonly phase: string;
  /** Real percentage (`0..100`) or `null` while the phase has no total yet. */
  readonly percent: number | null;
  readonly ratio: number | null;
  /** Phase-only sentence for the polite live region (rare changes). */
  readonly phaseLabel: string;
  /** Phase plus percentage for the visual progress chip. */
  readonly label: string;
}

function nonNegativeInteger(value: unknown): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/** Validate a present block; `null`/absent is the honest "no job". */
export function parseMake2DProgress(value: unknown): CadMake2DProgress | null {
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
  return value as CadMake2DProgress;
}

/** Localise one live job, or `null` when there is no running job. */
export function make2dProgressView(
  progress: CadMake2DProgress | null | undefined,
  t: Translator,
): Make2DProgressView | null {
  if (!progress) return null;
  const phaseKey = progress.phase === 'classify'
    ? 'make2d.progress.classify'
    : progress.phase === 'collect'
      ? 'make2d.progress.collect'
      : null;
  const phaseLabel = phaseKey === null ? t('make2d.progress.measuring') : t(`make2d.phase.${progress.phase}`);
  if (progress.total <= 0) {
    return {
      phase: progress.phase,
      percent: null,
      ratio: null,
      phaseLabel,
      label: t('make2d.progress.measuring'),
    };
  }
  const ratio = Math.max(0, Math.min(1, progress.done / progress.total));
  const percent = Math.floor(ratio * 100);
  return {
    phase: progress.phase,
    percent,
    ratio,
    phaseLabel,
    label: phaseKey === null
      ? t('make2d.progress.measuring')
      : t(phaseKey, { percent }),
  };
}
