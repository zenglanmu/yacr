// The BIM View Control Bar's pure model.
//
// Revit's View Control Bar sits under the drawing area and names the state of the
// active view (scale, detail level, visual style, shadows, crop, section box,
// temporary hide/isolate). This build only has real commands for a subset of
// those controls; the rest are **pending** rows, disabled and carrying the key of
// the sentence that says which capability is missing. Nothing here invents a
// state: an unknown `visualStyle` or an unreadable `cad_display` answer produces a
// pending item with no dispatch line, never a guessed toggle target.
//
// The module has no React/DOM dependency so `test/bim-viewbar.test.ts` can walk
// the same list the component renders.
import type { IconName } from '../../icons.tsx';
import { visualStyleCommand, visualStyleToken } from '../../ribbon/visual-styles-gallery.ts';
import type { VisualStyleToken } from '../../ribbon/visual-styles-gallery.ts';

/** The host's `cad_status.visualStyle`, read without inventing a default. */
export interface VisualStyleReadout {
  /** The admitted token, or `null` when the host reported something else. */
  readonly token: VisualStyleToken | null;
  /** The host's non-empty value when it was not admitted (shown verbatim). */
  readonly raw: string | null;
}

/**
 * Split one `visualStyle` value into the admitted token and the raw remainder.
 *
 * A missing field (older host, no document yet) is `{ token: null, raw: null }`;
 * an unrecognised token keeps its text so the readout can name what the host
 * actually said instead of pretending the view is wireframe, shaded or X-Ray.
 */
export function visualStyleReadout(value: unknown): VisualStyleReadout {
  const token = visualStyleToken(value);
  if (token !== null) {
    return { token, raw: typeof value === 'string' ? value.trim() : null };
  }
  if (typeof value === 'string' && value.trim() !== '') {
    return { token: null, raw: value.trim() };
  }
  return { token: null, raw: null };
}

/**
 * The next admitted style in the bar's deterministic cycle:
 * `SHADED` → `WIREFRAME` → `XRAY` → `SHADED`.
 */
export function nextStyleToken(token: VisualStyleToken): VisualStyleToken {
  return token === 'SHADED' ? 'WIREFRAME' : token === 'WIREFRAME' ? 'XRAY' : 'SHADED';
}

/**
 * The exact cycle line for a known style, or `null` when the host token is not
 * one of the three admitted styles. An unknown style has no deterministic next
 * state, so the control is disabled instead of guessing.
 */
export function visualStyleToggleCommand(value: unknown): string | null {
  const readout = visualStyleReadout(value);
  return readout.token === null ? null : visualStyleCommand(nextStyleToken(readout.token));
}

/** The catalog label key for one admitted style token. */
export function visualStyleLabelKey(token: VisualStyleToken): string {
  if (token === 'WIREFRAME') return 'concept.styles.wireframe';
  if (token === 'SHADED') return 'concept.styles.shaded';
  return 'view.gallery.visual_styles.xray';
}

/** How the `cad_display` read is going. */
export type ShadowsPhase = 'loading' | 'ready' | 'error';

/** The shadows section's state: the host-owned `tables/display.json` flag. */
export interface ShadowsView {
  readonly phase: ShadowsPhase;
  /** The host's `shadows.enabled` only in the `ready` phase. */
  readonly enabled: boolean | null;
}

/**
 * The exact `SHADOWS ON|OFF` toggle for a known state.
 *
 * `SHADOWS CAST` is a different command and is deliberately not reachable from
 * this bar. While the record is loading or unreadable there is no toggle line:
 * the component shows the pending/error sentence instead of a guessed state.
 */
export function shadowsToggleCommand(view: ShadowsView): string | null {
  if (view.phase !== 'ready' || view.enabled === null) return null;
  return `SHADOWS ${view.enabled ? 'OFF' : 'ON'}`;
}

/** Every control the bar renders, in the order it renders them. */
export type ViewBarItemId =
  | 'scale'
  | 'detail'
  | 'visualStyle'
  | 'shadows'
  | 'crop'
  | 'hide'
  | 'isolate'
  | 'unhide';

/**
 * The left-to-right order of the reference view control bar.
 *
 * Revit prints scale and detail level first, then visual style, sun/shadows and
 * crop, and finally the temporary hide/isolate run. Only the rows this build can
 * actually service carry a command; the rest are pending.
 */
export const VIEWBAR_ORDER: readonly ViewBarItemId[] = Object.freeze([
  'scale',
  'detail',
  'visualStyle',
  'shadows',
  'crop',
  'hide',
  'isolate',
  'unhide',
]);

/** One rendered control: either a real dispatch line or a pending explanation. */
export interface ViewBarItem {
  readonly id: ViewBarItemId;
  /** The catalog label used by the tooltip/accessible name. */
  readonly labelKey: string;
  readonly icon: IconName;
  /** The exact command line, or `null` for an unreadable/pending item. */
  readonly command: string | null;
  /** The sentence key naming the missing capability/readout, or `null`. */
  readonly pendingKey: string | null;
}

/** The live inputs the bar's controls depend on. */
export interface ViewBarInput {
  readonly visualStyle: unknown;
  readonly shadows: ShadowsView;
}

/**
 * Project the live state into the control list.
 *
 * Every item carries exactly one of `command` or `pendingKey`. Pending rows are
 * the scale/detail/crop controls this build models no data for, plus a style or
 * shadow toggle whose host state is genuinely unknown.
 */
export function viewBarItems(input: ViewBarInput): readonly ViewBarItem[] {
  const styleLine = visualStyleToggleCommand(input.visualStyle);
  const shadowsLine = shadowsToggleCommand(input.shadows);
  const items: ViewBarItem[] = [
    {
      id: 'scale',
      labelKey: 'bim.viewbar.scale',
      icon: 'scale',
      command: null,
      pendingKey: 'bim.viewbar.scale.pending',
    },
    {
      id: 'detail',
      labelKey: 'bim.viewbar.detail',
      icon: 'filter',
      command: null,
      pendingKey: 'bim.viewbar.detail.pending',
    },
    {
      id: 'visualStyle',
      labelKey: 'draw.kind.vscurrent',
      icon: 'view',
      command: styleLine,
      pendingKey: styleLine === null ? 'bim.viewbar.visual_style.unreadable' : null,
    },
    {
      id: 'shadows',
      labelKey: 'draw.kind.shadows',
      icon: 'sun',
      command: shadowsLine,
      pendingKey: shadowsLine === null
        ? (input.shadows.phase === 'error' ? 'bim.viewbar.shadows.error' : 'bim.viewbar.shadows.loading')
        : null,
    },
    {
      id: 'crop',
      labelKey: 'bim.viewbar.crop',
      icon: 'selectAll',
      command: null,
      pendingKey: 'bim.viewbar.crop.panel',
    },
    {
      id: 'hide',
      labelKey: 'draw.kind.hideobjects',
      icon: 'clearSelection',
      command: 'HIDEOBJECTS',
      pendingKey: null,
    },
    {
      id: 'isolate',
      labelKey: 'draw.kind.isolateobjects',
      icon: 'layers',
      command: 'ISOLATEOBJECTS',
      pendingKey: null,
    },
    {
      id: 'unhide',
      labelKey: 'draw.kind.unisolateobjects',
      icon: 'eye',
      command: 'UNISOLATEOBJECTS',
      pendingKey: null,
    },
  ];
  return Object.freeze(items.map(item => Object.freeze(item)));
}

/** Why an item cannot be pressed: pending data, or the shared admission. */
export type ViewBarDisabledReason = 'pending' | 'unavailable' | null;

/** The disabled reason for one item under the shell's own admission. */
export function viewBarDisabledReason(
  item: ViewBarItem,
  canCommand: (command: string) => boolean,
): ViewBarDisabledReason {
  if (item.command === null || item.pendingKey !== null) return 'pending';
  return canCommand(item.command) ? null : 'unavailable';
}

/** Whether one item may dispatch under the shell's own admission. */
export function itemEnabled(
  item: ViewBarItem,
  canCommand: (command: string) => boolean,
): boolean {
  return viewBarDisabledReason(item, canCommand) === null;
}
