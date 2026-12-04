// Live scene-painting progress (`cad_status.sceneLoad`).
//
// The renderer draws big scenes in bounded progressive pages. A pan/zoom
// restarts that walk and pauses it after the first page while the gesture is
// active, so the canvas is *intentionally* partial until the view settles. This
// module turns that host state into the chrome's one progress view; it never
// invents a phase or a percentage.
import type { Translator } from '../i18n.ts';

/** The host's live scene-painting block. */
export interface CadSceneLoad {
  /** `preparing` | `uploading` | `paginating` | `paused` | `complete`. */
  readonly phase: string;
  /** Batches of the current progressive plan already drawn. */
  readonly done: number;
  /** Batches the plan will draw, or `null` while it is not built/paging. */
  readonly total: number | null;
  /** The counting unit (`batches`). */
  readonly unit: string;
  /** Whether the last presented frame is the complete current scene. */
  readonly complete: boolean;
  /** Whether an active camera gesture paused the walk. */
  readonly paused: boolean;
}

/** The progress affordance shape shared with the open/import bars. */
export interface SceneLoadView {
  readonly phase: string;
  readonly count: string;
  readonly detail: string;
  readonly ratio: number | null;
  readonly determinate: boolean;
  /** True only while the host reports an active gesture pause. */
  readonly paused: boolean;
  /** True only when the host reports the complete scene. */
  readonly complete: boolean;
}

function nonNegativeInteger(value: unknown): boolean {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0;
}

/**
 * Validate a present `sceneLoad` block. `null`/absent is the host's honest
 * "no renderer attached" (or an older payload) and is not an error.
 */
export function parseSceneLoad(value: unknown): CadSceneLoad | null {
  if (value === null || value === undefined) return null;
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const load = value as Record<string, unknown>;
  if (typeof load.phase !== 'string' || load.phase.length === 0
    || !nonNegativeInteger(load.done)
    || !(load.total === null || nonNegativeInteger(load.total))
    || typeof load.unit !== 'string' || load.unit.length === 0
    || typeof load.complete !== 'boolean'
    || typeof load.paused !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadSceneLoad;
}

/**
 * The localised progress view, or `null` when there is nothing to show.
 *
 * A completed scene returns `null` here: the chrome's persistent state word
 * (not a floating bar) carries "loaded", so a finished page walk does not leave
 * a permanent progress strip. The raw block still exposes `complete` for a
 * caller that wants the one-shot acknowledgement.
 */
export function sceneLoadView(load: CadSceneLoad | null | undefined, t: Translator): SceneLoadView | null {
  if (!load || load.complete) return null;
  const determinate = load.total !== null;
  const ratio = determinate
    ? (load.total! > 0 ? Math.min(1, load.done / load.total!) : 1)
    : null;
  const count = determinate
    ? t('scene.progress.count', { done: load.done, total: load.total })
    : t('scene.progress.indeterminate', { done: load.done });
  return {
    phase: t(`scene.phase.${load.phase}`),
    count,
    detail: count,
    ratio,
    determinate,
    paused: load.paused,
    complete: false,
  };
}
