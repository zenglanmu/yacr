// The BIM View Control Bar's pure model.
//
// The reference view control bar sits under the drawing area and names the state
// of the active view (scale, detail level, visual style, shadows, crop, section
// box, temporary hide/isolate). This build only has real commands/actions for a
// subset of those controls; the rest are **pending** rows, disabled and carrying
// the key of the sentence that says which capability is missing. The scale,
// detail and visual-style rows are live selectors over the host's real
// `cad_status` data (with explicit pending fallbacks when the host reports
// none): the style selector offers `VSCURRENT WIREFRAME|SHADED|XRAY` and never
// cycles blindly. The crop row is a live chrome-local action over an open
// document: it opens the existing BIM tray View range panel (which owns the
// crop fields and dispatches the real `VIEWRANGE CROP ...`/`VIEWRANGE CROP OFF`
// lines), so it carries no command line of its own. Nothing here invents a
// state: an unknown `visualStyle`, a missing scale list, an unknown
// `detailLevel` or an unreadable `cad_display` answer produces a pending item
// with no dispatch line, never a guessed style, a default `1:1` scale or a
// default detail level.
//
// The module has no React/DOM dependency so `test/bim-viewbar.test.ts` can walk
// the same list the component renders.
import type { IconName } from '../../icons.tsx';
import type { CadStatus } from '../../cad/cad-status.ts';
import {
  activeScaleRow,
  activeScaleStatus,
  cannoScaleCommand,
  scaleListRows,
  scaleRatioText,
} from '../../cad/scale-list.ts';
import { visualStyleCommand, visualStyleToken } from '../../ribbon/visual-styles-gallery.ts';
import type { VisualStyleToken } from '../../ribbon/visual-styles-gallery.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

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

/** The three body display tokens in the style selector's reference order. */
export const VISUAL_STYLE_TOKENS: readonly VisualStyleToken[] = Object.freeze([
  'WIREFRAME',
  'SHADED',
  'XRAY',
]);

/** The catalog label key for one admitted style token (the existing gallery keys). */
export function visualStyleLabelKey(token: VisualStyleToken): string {
  if (token === 'WIREFRAME') return 'view.gallery.visual_styles.wireframe';
  if (token === 'SHADED') return 'view.gallery.visual_styles.shaded';
  return 'view.gallery.visual_styles.xray';
}

/** One selectable style in the bar's visual-style dropdown. */
export interface VisualStyleOption {
  /** The host token sent with `VSCURRENT <TOKEN>`. */
  readonly token: VisualStyleToken;
  /** The existing catalog label key for this style. */
  readonly labelKey: string;
  /** The exact router command line for this option. */
  readonly command: string;
}

/**
 * The three admitted style options in reference order. Labels reuse the
 * existing `view.gallery.visual_styles.wireframe|shaded|xray` keys; no new
 * catalog entry is introduced.
 */
export function visualStyleOptions(): readonly VisualStyleOption[] {
  return Object.freeze(VISUAL_STYLE_TOKENS.map(token => Object.freeze({
    token,
    labelKey: visualStyleLabelKey(token),
    command: visualStyleCommand(token),
  })));
}

/** The host's `cad_status.detailLevel` tokens, in reference order. */
export type DetailLevel = 'coarse' | 'medium' | 'fine';

/** Detail levels in the selector's deterministic order. */
export const DETAIL_LEVELS: readonly DetailLevel[] = Object.freeze([
  'coarse',
  'medium',
  'fine',
]);

/** The pending sentence for a host that reports no readable detail level. */
export const DETAIL_PENDING_KEY = 'bim.viewbar.detail.pending';

/** Read `detailLevel` from an arbitrary host status value, tolerantly. */
function statusDetailLevel(status: unknown): unknown {
  if (typeof status !== 'object' || status === null) return undefined;
  return (status as { readonly detailLevel?: unknown }).detailLevel;
}

/**
 * Admit one `cad_status.detailLevel` value: only the three reference tokens
 * are accepted (trimmed, case-insensitively). Anything else is `null`, so the
 * detail row stays a pending explanation instead of guessing `medium`.
 */
export function detailLevelToken(value: unknown): DetailLevel | null {
  if (typeof value !== 'string') return null;
  const token = value.trim().toLowerCase();
  if (token === 'coarse' || token === 'medium' || token === 'fine') return token;
  return null;
}

/** The exact router line for one admitted detail token (`DETAIL <LEVEL>`). */
export function detailCommand(token: DetailLevel): string {
  return `DETAIL ${token.toUpperCase()}`;
}

/** One selectable detail level in the bar's dropdown. */
export interface DetailOption {
  /** The host token sent with `DETAIL <LEVEL>`. */
  readonly token: DetailLevel;
  /** The catalog label key for the option (added by the i18n registry). */
  readonly labelKey: string;
  /** The exact router command line for this option. */
  readonly command: string;
}

/**
 * The three detail-level options in reference order. Labels come from the
 * catalogs (`bim.viewbar.detail.coarse|medium|fine`), never hard-coded copy.
 */
export function detailOptions(): readonly DetailOption[] {
  return Object.freeze(DETAIL_LEVELS.map(token => Object.freeze({
    token,
    labelKey: `bim.viewbar.detail.${token}`,
    command: detailCommand(token),
  })));
}

/** The detail readout the bar shows, projected from `cad_status.detailLevel`. */
export interface DetailReadout {
  /** The admitted token, or `null` when the host reported nothing readable. */
  readonly token: DetailLevel | null;
  /** The pending sentence key, only when there is no admitted detail token. */
  readonly pendingKey: 'bim.viewbar.detail.pending' | null;
}

/**
 * Project `cad_status.detailLevel` into the bar's detail readout. A missing or
 * unrecognised value is pending; no default detail level is invented.
 */
export function detailReadout(
  status: unknown,
): DetailReadout {
  const token = detailLevelToken(statusDetailLevel(status));
  return token === null
    ? { token: null, pendingKey: DETAIL_PENDING_KEY }
    : { token, pendingKey: null };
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

/**
 * How the bar's scale readout relates to the drawing's real scale data.
 *
 * - `unavailable`: the host reported neither a scale list nor an active scale
 *   (older host or no document) — the row stays pending, never a guessed scale;
 * - `unset`: the host reports a scale list (possibly empty) but no active scale;
 * - `set`: the active `CANNOSCALE` name resolves to a stored scale-list row;
 * - `fallback`: the active name is reported but no stored row matches it, so the
 *   name is shown verbatim with no invented ratio.
 */
export type ScaleState = 'unavailable' | 'unset' | 'set' | 'fallback';

/** The scale readout the bar shows, projected from `cad_status.scales`/`activeScale`. */
export interface ScaleReadout {
  readonly state: ScaleState;
  /** The active `CANNOSCALE` name verbatim, or `null` when unset/unavailable. */
  readonly name: string | null;
  /** The stored `paper:drawing` ratio when the active name resolves to a row. */
  readonly ratio: string | null;
  /** Whether the active name resolves to a stored scale-list row. */
  readonly named: boolean;
  /** The pending sentence key, only when there is no scale data at all. */
  readonly pendingKey: 'bim.viewbar.scale.pending' | null;
}

/** The pending sentence for a host that reports no scale data at all. */
export const SCALE_PENDING_KEY = 'bim.viewbar.scale.pending';

/**
 * Project the drawing's real `cad_status.scales` / `cad_status.activeScale`
 * into the bar's scale readout.
 *
 * A missing `scales` array and a missing `activeScale` is `unavailable`; a
 * reported list without an active scale is `unset`; an active name is shown
 * verbatim and its stored row supplies the ratio when one matches. No default
 * scale is ever invented.
 */
export function scaleReadout(status: Partial<CadStatus> | null | undefined): ScaleReadout {
  const rowsListed = Array.isArray(status?.scales);
  const active = activeScaleStatus(status);
  const activeName = typeof active?.name === 'string' ? active.name.trim() : '';
  if (activeName === '') {
    return rowsListed
      ? { state: 'unset', name: null, ratio: null, named: false, pendingKey: null }
      : { state: 'unavailable', name: null, ratio: null, named: false, pendingKey: SCALE_PENDING_KEY };
  }
  const row = activeScaleRow(scaleListRows(status), active);
  if (row !== null) {
    return {
      state: 'set',
      name: activeName,
      ratio: scaleRatioText(row),
      named: true,
      pendingKey: null,
    };
  }
  return { state: 'fallback', name: activeName, ratio: null, named: false, pendingKey: null };
}

/** One selectable scale in the bar's dropdown, derived from `cad_status.scales`. */
export interface ScaleOption {
  /** The stored scale-table row name (verbatim). */
  readonly name: string;
  /** The stored `paper:drawing` ratio text. */
  readonly ratio: string;
  /** `CANNOSCALE <token>`, or `null` when the typed grammar cannot spell it. */
  readonly command: string | null;
  /** Whether this row is the drawing's stored active `CANNOSCALE`. */
  readonly selected: boolean;
  /** A name the typed grammar cannot spell is shown but cannot be chosen. */
  readonly disabled: boolean;
}

/**
 * The bar's scale dropdown options: only the drawing's real `cad_status.scales`
 * rows, in host order, with the active name matched case-insensitively. An
 * unspellable row is disabled with its real label instead of being rewritten.
 */
export function scaleOptions(
  status: Partial<CadStatus> | null | undefined,
): readonly ScaleOption[] {
  const rows = scaleListRows(status);
  const active = activeScaleStatus(status);
  const activeKey = typeof active?.name === 'string' ? active.name.trim().toLowerCase() : '';
  return Object.freeze(rows.map(row => {
    const command = cannoScaleCommand(row.name);
    return Object.freeze({
      name: row.name,
      ratio: scaleRatioText(row),
      command,
      selected: activeKey.length > 0 && row.name.trim().toLowerCase() === activeKey,
      disabled: command === null,
    });
  }));
}

/**
 * `CANNOSCALE <name>` for one stored scale name, or `null` when the typed
 * grammar cannot spell it (empty, control character or double quote).
 */
export function scaleCommand(name: unknown): string | null {
  return cannoScaleCommand(name);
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
 * Scale and detail level come first, then visual style, sun/shadows and crop,
 * and finally the temporary hide/isolate run. Only the rows this build can
 * actually service carry a command or action; the rest are pending.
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

/**
 * One rendered control: a real dispatch line, a chrome-local shell action or a
 * pending explanation. The scale row is a selector row (`select: 'scale'`,
 * `optionCommands` carrying the spellable `CANNOSCALE <name>` lines) with a
 * reported scale list: it may carry no single dispatch line (its choices live
 * in `scaleOptions`), and it carries the pending sentence only when the host
 * reports no scale data at all. The detail row is a live selector
 * (`select: 'detail'`, current `detailToken`) when `cad_status.detailLevel` is
 * an admitted token — carrying no command, action or pending key — and falls
 * back to its pending explanation when the host reports no readable level.
 * The visual-style row is the same shape (`select: 'visualStyle'`, current
 * `visualStyleToken`): with an admitted host token it offers the three real
 * `VSCURRENT` lines and carries no dispatch line of its own; an unknown or
 * missing token keeps the pending explanation.
 */
export interface ViewBarItem {
  readonly id: ViewBarItemId;
  /** The catalog label used by the tooltip/accessible name. */
  readonly labelKey: string;
  readonly icon: IconName;
  /** The exact router command line, or `null` for an action/pending item. */
  readonly command: string | null;
  /** The chrome-local shell action token, or `null` for a command/pending item. */
  readonly action: string | null;
  /** An optional tooltip sentence key for a live row (the crop panel hint). */
  readonly hintKey: string | null;
  /** The sentence key naming the missing capability/readout, or `null`. */
  readonly pendingKey: string | null;
  /** The live selector model this row renders, or `null` for other rows. */
  readonly select?: 'scale' | 'detail' | 'visualStyle' | null;
  /** The per-option dispatch lines of a live selector (the scale list rows). */
  readonly optionCommands?: readonly string[] | null;
  /** The admitted current detail token for the live detail selector, or `null`. */
  readonly detailToken?: DetailLevel | null;
  /** The admitted current visual-style token for the live style selector, or `null`. */
  readonly visualStyleToken?: VisualStyleToken | null;
}

/** The live inputs the bar's controls depend on. */
export interface ViewBarInput {
  readonly visualStyle: unknown;
  readonly shadows: ShadowsView;
  /**
   * The host `cad_status` scale block (`scales`/`activeScale`). Absent means no
   * scale data was reported, so the scale row stays pending.
   */
  readonly scale?: Partial<CadStatus> | null;
  /**
   * The host `cad_status` detail block (`detailLevel`). Absent means no detail
   * data was reported, so the detail row stays pending; when omitted entirely
   * the status block supplied as `scale` is also consulted (the bar passes one
   * `shell.status` snapshot for both).
   */
  readonly detail?: unknown;
  /** The raw `cad_status.detailLevel` value, when supplied directly. */
  readonly detailLevel?: unknown;
  /**
   * Whether a drawing is open. Only a reported open document admits the crop
   * row's shell action; absent or `false` keeps that row pending instead of
   * offering a panel for a document that may not exist.
   */
  readonly documentOpen?: boolean;
}

/**
 * Project the live state into the control list.
 *
 * Every item carries at most one of `command`, `action` or `pendingKey`; a
 * selector row may carry none (a scale list is reported but no scale is active
 * yet, or the detail row is served by its live `<select>`). The crop row is
 * the live action that opens the BIM tray View range panel while a document is
 * open; without a document it keeps the pending explanation. Pending rows are
 * the detail row only when the host reports no readable `detailLevel`, the
 * scale row only when the host reports no scale data at all, the visual-style
 * row only when the host reports no admitted style token, plus a shadow toggle
 * whose host state is genuinely unknown.
 */
export function viewBarItems(input: ViewBarInput): readonly ViewBarItem[] {
  const style = visualStyleReadout(input.visualStyle);
  const shadowsLine = shadowsToggleCommand(input.shadows);
  const scale = scaleReadout(input.scale);
  const scaleChoices = scaleOptions(input.scale);
  const scaleOptionCommands: string[] = [];
  for (const choice of scaleChoices) {
    if (choice.command !== null) scaleOptionCommands.push(choice.command);
  }
  const scaleLine = scale.name === null ? null : scaleCommand(scale.name);
  const detailValue = input.detailLevel !== undefined
    ? input.detailLevel
    : input.detail !== undefined
      ? statusDetailLevel(input.detail)
      : statusDetailLevel(input.scale);
  const detailToken = detailLevelToken(detailValue);
  const documentOpen = input.documentOpen === true;
  const items: ViewBarItem[] = [
    {
      id: 'scale',
      labelKey: 'bim.viewbar.scale',
      icon: 'scale',
      command: scaleLine,
      action: null,
      hintKey: null,
      pendingKey: scale.pendingKey,
      select: scaleChoices.length > 0 ? 'scale' : null,
      optionCommands: scaleChoices.length > 0 ? Object.freeze(scaleOptionCommands) : null,
      detailToken: null,
      visualStyleToken: null,
    },
    {
      id: 'detail',
      labelKey: 'bim.viewbar.detail',
      icon: 'filter',
      command: null,
      action: null,
      hintKey: null,
      pendingKey: detailToken === null ? DETAIL_PENDING_KEY : null,
      select: detailToken === null ? null : 'detail',
      detailToken,
      visualStyleToken: null,
    },
    {
      id: 'visualStyle',
      labelKey: 'draw.kind.vscurrent',
      icon: 'view',
      command: null,
      action: null,
      hintKey: null,
      pendingKey: style.token === null ? 'bim.viewbar.visual_style.unreadable' : null,
      select: style.token === null ? null : 'visualStyle',
      detailToken: null,
      visualStyleToken: style.token,
    },
    {
      id: 'shadows',
      labelKey: 'draw.kind.shadows',
      icon: 'sun',
      command: shadowsLine,
      action: null,
      hintKey: null,
      pendingKey: shadowsLine === null
        ? (input.shadows.phase === 'error' ? 'bim.viewbar.shadows.error' : 'bim.viewbar.shadows.loading')
        : null,
      select: null,
      detailToken: null,
      visualStyleToken: null,
    },
    {
      id: 'crop',
      labelKey: 'bim.viewbar.crop',
      icon: 'selectAll',
      command: null,
      action: documentOpen ? SHELL_ACTIONS.viewRange : null,
      hintKey: documentOpen ? 'bim.viewbar.crop.panel' : null,
      pendingKey: documentOpen ? null : 'bim.viewbar.crop.panel',
      select: null,
      detailToken: null,
      visualStyleToken: null,
    },
    {
      id: 'hide',
      labelKey: 'draw.kind.hideobjects',
      icon: 'clearSelection',
      command: 'HIDEOBJECTS',
      action: null,
      hintKey: null,
      pendingKey: null,
      select: null,
      detailToken: null,
      visualStyleToken: null,
    },
    {
      id: 'isolate',
      labelKey: 'draw.kind.isolateobjects',
      icon: 'layers',
      command: 'ISOLATEOBJECTS',
      action: null,
      hintKey: null,
      pendingKey: null,
      select: null,
      detailToken: null,
      visualStyleToken: null,
    },
    {
      id: 'unhide',
      labelKey: 'draw.kind.unisolateobjects',
      icon: 'eye',
      command: 'UNISOLATEOBJECTS',
      action: null,
      hintKey: null,
      pendingKey: null,
      select: null,
      detailToken: null,
      visualStyleToken: null,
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
  if (item.pendingKey !== null) return 'pending';
  // A live scale selector is admitted when at least one real
  // `CANNOSCALE <name>` option is admitted (an unspellable row is never the probe).
  if (item.select === 'scale') {
    const commands = [...(item.optionCommands ?? [])];
    if (item.command !== null) commands.push(item.command);
    return commands.some(command => canCommand(command)) ? null : 'unavailable';
  }
  // A live detail selector may carry no single command line: it is admitted
  // when at least one real `DETAIL <LEVEL>` line is admitted by the shell.
  if (item.select === 'detail') {
    return detailOptions().some(option => canCommand(option.command)) ? null : 'unavailable';
  }
  // A live visual-style selector is admitted by the real parameterized
  // `VSCURRENT WIREFRAME|SHADED|XRAY` lines (the bare `VSCURRENT` name needs an
  // argument, so it is never the admission probe).
  if (item.select === 'visualStyle') {
    return visualStyleOptions().some(option => canCommand(option.command)) ? null : 'unavailable';
  }
  // A chrome-local shell action never rides the CAD command lane, so the
  // command admission cannot disable it.
  if (item.action !== null) return null;
  if (item.command === null) return 'pending';
  return canCommand(item.command) ? null : 'unavailable';
}

/** Whether one item may dispatch under the shell's own admission. */
export function itemEnabled(
  item: ViewBarItem,
  canCommand: (command: string) => boolean,
): boolean {
  return viewBarDisabledReason(item, canCommand) === null;
}
