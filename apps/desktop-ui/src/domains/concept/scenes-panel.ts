// The Scenes panel's pure helpers: the delete line for a row, the real
// space/style/3D facts a row shows and the panel's own failure sentences.
//
// The command grammar is shared with the Scene Tabs strip (`scene-tabs.ts`):
// save and restore lines come from there, and this module only adds the
// `SCENE DELETE <name>` builder plus the panel's row copy. Nothing here reads,
// writes or invents a scene row; the panel validates a name only enough to
// disable a meaningless click and lets the host re-validate the line.

import type { Translator } from '../../i18n.ts';
import { commandMessageFor } from '../../commands/command-message.ts';
import { sceneNameForCommand } from './scene-tabs.ts';
import type { SceneTabsFailure } from './scene-tabs.ts';
import type { SceneRow } from './scenes.ts';

/** One action the panel can request from the host. */
export type ScenePanelAction = 'save' | 'restore' | 'delete';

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

/** The user-visible sentence for one failed panel action. */
export function scenePanelFailureText(
  t: Translator,
  action: ScenePanelAction,
  failure: ScenePanelActionFailure,
): string {
  if (failure.kind === 'unconfirmed') {
    return t(
      action === 'delete' ? 'concept.scenes.delete_unconfirmed' : 'concept.scenes.save_unconfirmed',
    );
  }
  const reason = failure.kind === 'host'
    ? failure.detail
    : commandMessageFor(failure.result, t)?.text ?? '';
  if (action === 'save') return t('concept.scenes.save_failed', { reason });
  if (action === 'restore') return t('concept.scenes.restore_failed', { reason });
  return t('concept.scenes.delete_failed', { reason });
}
