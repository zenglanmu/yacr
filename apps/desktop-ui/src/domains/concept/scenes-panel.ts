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
