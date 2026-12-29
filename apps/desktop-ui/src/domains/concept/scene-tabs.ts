// The concept profile's Scene Tabs helpers: visibility, the real `SCENE`
// command lines, the automatic name and the command/status transition.
//
// The host grammar (`cad-ui-core`'s `parse_scene_argument`) takes the trimmed
// remainder after `SAVE`/`RESTORE`/`DELETE` as the name, spaces included; there
// is no quoting layer there, so those builders append the trimmed name
// verbatim. `RENAME` takes two quote-aware tokens (quoted names escape `\"` and
// `\\`), so its builder quotes only when a name contains whitespace, a quote or
// a backslash. The host resolves names case-insensitively (ASCII) and replaces
// a save with the same folded name, so the automatic name avoids collisions
// with the same folding.
//
// Nothing here writes or invents rows: the component reads `cad_scenes` and
// sends `SCENE SAVE/RESTORE` through the one shell command funnel. A result
// that is only queue admission is never treated as completion; the host's next
// fresh `cad_status` (a new error or a new frame) is what settles the action,
// and a save additionally waits for its row in a fresh `cad_scenes` read.

import type { CadCommandResult } from '../../cad/cad-command.ts';
import type { Translator } from '../../i18n.ts';
import { commandMessageFor } from '../../commands/command-message.ts';
import { sceneDeleteCommand, sceneUpdateCommand } from './scenes-panel.ts';
import { CONTROL_CHARACTER, SCENE_TAB_CLICK_DELAY_MS, SCENE_TAB_MENU_CONFIRM_ITEMS, SCENE_TAB_MENU_ITEMS, SCENE_TAB_MENU_SECTIONS, asciiFold, buildSceneTabMenu, findSceneName, nextSceneName, sceneNameForCommand, sceneRenameCommand, sceneRenameStoredName, sceneRenameToken, sceneRestoreCommand, sceneSaveCommand, sceneStatusError, sceneTabClickIntent, sceneTabContextMenuKey, sceneTabDeleteConfirmMenu, sceneTabMenuAllowed, sceneTabMenuAnchor, sceneTabMenuBase, sceneTabMenuItems, sceneTabsBaseline, sceneTabsTransition, sceneTabsVisible } from "./visibility-visible.ts";
import type { SceneTabClickIntent, SceneTabContextMenuKey, SceneTabKeyModifiers, SceneTabMenuAnchorRect, SceneTabMenuGate, SceneTabMenuInput, SceneTabMenuItem, SceneTabMenuModel, SceneTabMenuSection, SceneTabsActionFailure, SceneTabsBaseline, SceneTabsFailure, SceneTabsTransition, SceneTabsVisibility } from "./visibility-visible.ts";

/** The user-visible sentence for one failed scene action. */
export function sceneTabsFailureText(
  t: Translator,
  action: 'restore' | 'save' | 'rename' | 'update' | 'delete',
  failure: SceneTabsActionFailure,
): string {
  if (failure.kind === 'unconfirmed') {
    if (action === 'rename') return t('concept.scene_tabs.rename_unconfirmed');
    if (action === 'update') return t('concept.scene_tabs.update_unconfirmed');
    if (action === 'delete') return t('concept.scene_tabs.delete_unconfirmed');
    return t('concept.scene_tabs.save_unconfirmed');
  }
  const reason = failure.kind === 'host'
    ? failure.detail
    : commandMessageFor(failure.result, t)?.text ?? '';
  if (action === 'rename') return t('concept.scene_tabs.rename_failed', { reason });
  if (action === 'update') return t('concept.scene_tabs.update_failed', { reason });
  if (action === 'delete') return t('concept.scene_tabs.delete_failed', { reason });
  return t(
    action === 'save' ? 'concept.scene_tabs.save_failed' : 'concept.scene_tabs.restore_failed',
    { reason },
  );
}
export { SCENE_TAB_CLICK_DELAY_MS, SCENE_TAB_MENU_CONFIRM_ITEMS, SCENE_TAB_MENU_ITEMS, SCENE_TAB_MENU_SECTIONS, buildSceneTabMenu, findSceneName, nextSceneName, sceneNameForCommand, sceneRenameCommand, sceneRenameStoredName, sceneRestoreCommand, sceneSaveCommand, sceneStatusError, sceneTabClickIntent, sceneTabContextMenuKey, sceneTabDeleteConfirmMenu, sceneTabMenuAllowed, sceneTabMenuAnchor, sceneTabMenuItems, sceneTabsBaseline, sceneTabsTransition, sceneTabsVisible } from "./visibility-visible.ts";
export type { SceneTabClickIntent, SceneTabContextMenuKey, SceneTabKeyModifiers, SceneTabMenuAnchorRect, SceneTabMenuGate, SceneTabMenuInput, SceneTabMenuItem, SceneTabMenuModel, SceneTabMenuSection, SceneTabsActionFailure, SceneTabsBaseline, SceneTabsFailure, SceneTabsTransition, SceneTabsVisibility } from "./visibility-visible.ts";
