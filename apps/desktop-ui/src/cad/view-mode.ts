// The live view-mode readout (2D plan vs 3D perspective/orthographic).
//
// `cad_status.view` is the host's own camera state and is the only source this
// module reads: no local mirror, no guess from the projection alone, and no
// label for a host that has not reported an orientation. The mode chip in the
// status bar and any future reader share this one mapping, so a 2D/3D switch
// can never show two different words in two places.
import type { CadViewOrientation } from './cad-status.ts';

/** One ready-to-render mode label: catalog keys only, never a built sentence. */
export interface ViewModeReadout {
  /** `2d` or `3d`: the CSS hook and the coarse mode, never a projection. */
  readonly mode: '2d' | '3d';
  /** The short status-bar label (`2D`, `3D · Perspective`, …). */
  readonly labelKey: string;
  /** The hover/assistive sentence that spells the mode out. */
  readonly titleKey: string;
}

/** The catalog key for a 2D plan view. */
export const VIEW_MODE_2D_KEY = 'status.view.mode.2d';
/** The catalog key for a 3D perspective view. */
export const VIEW_MODE_3D_PERSPECTIVE_KEY = 'status.view.mode.3d_perspective';
/** The catalog key for a 3D orthographic view. */
export const VIEW_MODE_3D_ORTHOGRAPHIC_KEY = 'status.view.mode.3d_orthographic';

/**
 * Map the host's orientation to its status-bar label, or `null` when there is
 * no orientation to report.
 *
 * The mode is taken verbatim from `view.mode`; the projection only refines the
 * 3D label. A 2D view is always the orthographic plan, so it never shows a
 * `3D · …` word. An unknown combination (an older/newer host) returns `null`
 * rather than inventing a mode — the chip disappears, exactly like the ViewCube
 * on a missing basis.
 */
export function viewModeReadout(
  view: CadViewOrientation | null | undefined,
): ViewModeReadout | null {
  if (!view) return null;
  if (view.mode === '2d') {
    return { mode: '2d', labelKey: VIEW_MODE_2D_KEY, titleKey: 'status.view.title.2d' };
  }
  if (view.mode !== '3d') return null;
  if (view.projection === 'perspective') {
    return {
      mode: '3d',
      labelKey: VIEW_MODE_3D_PERSPECTIVE_KEY,
      titleKey: 'status.view.title.3d_perspective',
    };
  }
  if (view.projection === 'orthographic') {
    return {
      mode: '3d',
      labelKey: VIEW_MODE_3D_ORTHOGRAPHIC_KEY,
      titleKey: 'status.view.title.3d_orthographic',
    };
  }
  return null;
}
