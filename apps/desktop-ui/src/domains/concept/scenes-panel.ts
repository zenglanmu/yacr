// The Scenes panel's pure helpers: the delete and update lines for a row, the
// real space/style/3D facts a row shows and the panel's own failure sentences.
//
// The command grammar is shared with the Scene Tabs strip (`scene-tabs.ts`):
// save and restore lines come from there, and this module only adds the
// `SCENE DELETE <name>` builder and the update wrapper over the save grammar,
// plus the panel's row copy. Nothing here reads, writes or invents a scene row;
// the panel validates a name only enough to disable a meaningless click and
// lets the host re-validate the line.

import type { Translator } from '../../i18n.ts';
import { commandMessageFor } from '../../commands/command-message.ts';
import {
  sceneNameForCommand,
  sceneRenameCommand,
  sceneSaveCommand,
} from './scene-tabs.ts';
import type { SceneTabsFailure } from './scene-tabs.ts';
import type { SceneRow } from './scenes.ts';
import { DEFAULT_SCENE_PLAY_DELAY_MS } from './scene-play-delay.ts';

/** One action the panel can request from the host. */
export type ScenePanelAction = 'save' | 'restore' | 'delete' | 'update' | 'rename';

/** A panel action can also fail its post-read confirmation. */
export type ScenePanelActionFailure =
  | SceneTabsFailure
  | { readonly kind: 'unconfirmed' };

/** `SCENE DELETE <name>` matching the host's trimmed-remainder grammar. */
export function sceneDeleteCommand(name: string): string | null {
  const valid = sceneNameForCommand(name);
  return valid === null ? null : `SCENE DELETE ${valid}`;
}

/**
 * `SCENE SAVE <name>` for the Update Scene control: the host replaces the row
 * with the current view/style/tags, or reports `scene.unchanged` when nothing
 * differs. No separate command exists, and no active name means no line.
 */
export function sceneUpdateCommand(name: string | null): string | null {
  if (name === null) return null;
  return sceneSaveCommand(name);
}

/** A local rename refusal before any command line is built. */
export type SceneRenameProblem = 'empty' | 'control' | 'too_long' | 'duplicate';

/** The host's named-view name ceiling. */
export const SCENE_NAME_MAX_CHARS = 255;

const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

function sceneNameFold(name: string): string {
  return name.trim().replace(/[A-Z]/g, letter => letter.toLowerCase());
}

/**
 * Check the draft of the active scene rename.
 *
 * The active row itself is excluded from the duplicate check, so a case-only
 * change (`overview` → `Overview`) stays possible; another row with the same
 * folded name is refused locally. The host still re-validates the line.
 */
export function sceneRenameValidationError(
  from: string,
  to: string,
  existing: readonly string[],
): SceneRenameProblem | null {
  const target = to.trim();
  if (target === '') return 'empty';
  if (CONTROL_CHARACTER.test(target)) return 'control';
  if ([...target].length > SCENE_NAME_MAX_CHARS) return 'too_long';
  const foldedFrom = sceneNameFold(from);
  const foldedTarget = sceneNameFold(target);
  if (existing.some(name => {
    const folded = sceneNameFold(name);
    return folded === foldedTarget && folded !== foldedFrom;
  })) return 'duplicate';
  return null;
}

/** The neutral sentence for one local rename refusal. */
export function sceneRenameProblemText(
  t: Translator,
  problem: SceneRenameProblem,
): string {
  if (problem === 'empty') return t('concept.scenes.rename_empty');
  if (problem === 'control') return t('concept.scenes.rename_invalid');
  if (problem === 'too_long') return t('concept.scenes.rename_too_long');
  return t('concept.scenes.rename_duplicate');
}

/** `SCENE RENAME <old> <new>` with quote-aware tokens. */
export function sceneRenamePanelCommand(from: string, to: string): string | null {
  return sceneRenameCommand(from, to);
}

/**
 * Whether one scene's stored name contains the local search query.
 *
 * The query and the name are trimmed and compared case-insensitively; an empty
 * or whitespace-only query matches every row. Only the stored scene name is
 * searched, never the space/style/3D facts the row also displays.
 */
export function sceneNameMatches(name: string, query: string): boolean {
  const needle = query.trim().toLowerCase();
  if (needle === '') return true;
  return name.trim().toLowerCase().includes(needle);
}

/**
 * The scene rows a local search query shows.
 *
 * This is a display filter only: it returns the same row objects in stored
 * order and returns the original list untouched for an empty query. It never
 * names, creates or changes a scene; callers keep using the full list for the
 * active row, playback, validation and commands.
 */
export function filteredSceneRows(
  scenes: readonly SceneRow[],
  query: string,
): readonly SceneRow[] {
  if (query.trim() === '') return scenes;
  return scenes.filter(scene => sceneNameMatches(scene.name, query));
}

/**
 * The real row facts, in display order: the active space, the display style
 * and the 3D marker when the scene captured the 3D observation mode.
 *
 * Values are the host's own strings (trimmed); a missing field is omitted
 * instead of being replaced with a placeholder word, so an unpopulated row
 * reads as empty rather than as invented detail.
 */
export function scenePanelMeta(scene: SceneRow, threeDLabel: string): readonly string[] {
  const parts: string[] = [];
  const space = scene.space.trim();
  const style = scene.style.trim();
  if (space !== '') parts.push(space);
  if (style !== '') parts.push(style);
  if (scene.is3d) parts.push(threeDLabel);
  return parts;
}

/** The host's or funnel's own words for one failure, or `''` when unconfirmed. */
export function scenePanelFailureReason(
  t: Translator,
  failure: ScenePanelActionFailure,
): string {
  if (failure.kind === 'unconfirmed') return '';
  return failure.kind === 'host'
    ? failure.detail
    : commandMessageFor(failure.result, t)?.text ?? '';
}

/** The user-visible sentence for one failed panel action. */
export function scenePanelFailureText(
  t: Translator,
  action: ScenePanelAction,
  failure: ScenePanelActionFailure,
): string {
  if (failure.kind === 'unconfirmed') {
    if (action === 'update') return t('concept.scenes.update_unconfirmed');
    if (action === 'rename') return t('concept.scenes.rename_unconfirmed');
    return t(
      action === 'delete' ? 'concept.scenes.delete_unconfirmed' : 'concept.scenes.save_unconfirmed',
    );
  }
  const reason = scenePanelFailureReason(t, failure);
  if (action === 'save') return t('concept.scenes.save_failed', { reason });
  if (action === 'restore') return t('concept.scenes.restore_failed', { reason });
  if (action === 'update') return t('concept.scenes.update_failed', { reason });
  if (action === 'rename') return t('concept.scenes.rename_failed', { reason });
  return t('concept.scenes.delete_failed', { reason });
}

/**
 * The default wait between two scene restores while the panel plays its
 * animation. The editable interval and its local persistence live in
 * `scene-play-delay.ts`; this alias stays for callers that only need the
 * default.
 */
export const SCENE_PLAY_DELAY_MS = DEFAULT_SCENE_PLAY_DELAY_MS;

/** What makes the Play Animation control actionable. */
export interface ScenePlayGate {
  readonly canScene: boolean;
  readonly ready: boolean;
  readonly sceneCount: number;
  readonly busy: boolean;
  readonly editing: boolean;
}

/** Play Animation needs a ready list of at least two scenes and no dialog. */
export function scenePlayAvailable(gate: ScenePlayGate): boolean {
  return gate.canScene
    && gate.ready
    && gate.sceneCount >= 2
    && !gate.busy
    && !gate.editing;
}

/**
 * The scene names to visit while playing, each once.
 *
 * The walk starts after the active row and wraps to the front, so an unknown
 * active row starts at the first scene; when the active row is the last scene
 * the order is simply the list order. The result is a new array and never
 * invents a row.
 */
export function scenePlayOrder(
  scenes: readonly { readonly name: string }[],
  active: string | null,
): readonly string[] {
  const names = scenes.map(scene => scene.name);
  if (names.length === 0 || active === null) return names;
  const folded = active.trim().replace(/[A-Z]/g, letter => letter.toLowerCase());
  const index = names.findIndex(
    name => name.trim().replace(/[A-Z]/g, letter => letter.toLowerCase()) === folded,
  );
  if (index < 0) return names;
  return [...names.slice(index + 1), ...names.slice(0, index + 1)];
}

/** The keys a focused scene row uses to move focus between the painted rows. */
export const SCENE_ROW_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled scene-row focus navigation key. */
export type SceneRowNavigationKey = (typeof SCENE_ROW_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between scene row main buttons (never activation). */
export function isSceneRowNavigationKey(key: string): key is SceneRowNavigationKey {
  return (SCENE_ROW_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The modifier keys that turn a row keystroke into a chord, not navigation. */
export interface SceneRowKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** The open panel surfaces that keep arrow keys away from the row list. */
export interface SceneRowKeyGuards {
  readonly renaming: boolean;
  readonly confirming: boolean;
  readonly menuOpen: boolean;
}

/** Whether a row key event belongs to an IME, a modifier chord or an open editor. */
function sceneRowKeyInert(
  composing: boolean,
  modifiers: SceneRowKeyModifiers,
  guards: SceneRowKeyGuards,
): boolean {
  if (composing) return true;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) return true;
  return guards.renaming || guards.confirming || guards.menuOpen;
}

/** The outcome of one scene-row focus key: handled and where focus goes. */
export interface SceneRowNavigation {
  /** `false` for an unhandled key or a guarded/IME/modifier event. */
  readonly handled: boolean;
  /** The row name to focus, or `null` when focus stays on the current row. */
  readonly target: string | null;
}

/**
 * Move focus between the currently painted scene row main buttons.
 *
 * `names` is the row names of the enabled main buttons in paint order (the
 * caller reads them from the DOM, so disabled rows and a row whose main button
 * is gone are already reflected). Arrow Up/Down move one row and clamp at the
 * ends, Home/End go to the first/last row; focus never wraps. An unknown
 * current name, an empty list, a single row or an edge already at the target
 * stays put (`target: null`). Enter, Space, F2 and Delete are not navigation
 * keys, so native activation and the row rename/delete keys stay untouched;
 * IME composition, any modifier or an open rename/confirmation/menu leaves the
 * key to the browser (`handled: false`).
 */
export function sceneRowNavigation(
  names: readonly string[],
  current: string,
  key: string,
  composing: boolean,
  modifiers: SceneRowKeyModifiers,
  guards: SceneRowKeyGuards,
): SceneRowNavigation {
  if (!isSceneRowNavigationKey(key)) return { handled: false, target: null };
  if (sceneRowKeyInert(composing, modifiers, guards)) return { handled: false, target: null };
  const count = names.length;
  const index = names.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : names[next] };
}

/** One row keyboard gesture that opens the existing row context menu. */
export type SceneRowMenuKey = 'shift-f10' | 'context-menu';

/**
 * Map a scene-row keystroke to the row context-menu gesture, or `null`.
 *
 * Shift+F10 (never with Ctrl/Alt/Meta) and the dedicated ContextMenu key
 * (with no modifier at all) open the same row menu as a right-click. IME
 * composition, plain F10 (the application's own polar key), modified variants
 * and every other key return `null`, so the caller leaves them alone.
 */
export function sceneRowContextMenuKey(
  key: string,
  composing: boolean,
  modifiers: SceneRowKeyModifiers,
): SceneRowMenuKey | null {
  if (composing) return null;
  if (key === 'ContextMenu') {
    if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) return null;
    return 'context-menu';
  }
  if (key !== 'F10' || !modifiers.shift) return null;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta) return null;
  return 'shift-f10';
}

/** The row main button's own box that anchors a keyboard-opened menu. */
export interface SceneRowMenuAnchorRect {
  readonly left: number;
  readonly bottom: number;
}

/** The menu anchor point from the row main button's real painted box. */
export function sceneRowMenuAnchor(
  rect: SceneRowMenuAnchorRect,
): { readonly x: number; readonly y: number } {
  return { x: rect.left, y: rect.bottom };
}

/** The row menu gate shared by the mouse and keyboard entry points. */
export interface SceneRowMenuGate extends SceneRowKeyGuards {
  readonly playing: boolean;
  readonly restoreDisabled: boolean;
}

/**
 * Whether a row menu may open: no playback, no unavailable row and no open
 * rename editor, confirmation bar or row menu. The caller still consumes its
 * own key when this is false and the key belongs to the focused row button.
 */
export function sceneRowMenuAllowed(gate: SceneRowMenuGate): boolean {
  return !gate.playing
    && !gate.restoreDisabled
    && !gate.renaming
    && !gate.confirming
    && !gate.menuOpen;
}
