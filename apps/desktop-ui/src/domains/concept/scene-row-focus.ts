// Local focus movement between the Scenes panel's painted row main buttons.
//
// The panel keeps the React key binding and the DOM scope lookup; this module
// turns the painted, enabled main buttons into the pure `sceneRowNavigation`
// target and focuses it. It never clicks, restores, renames, deletes, changes
// the active row or calls the command funnel.
import { sceneRowNavigation } from './scenes-panel.ts';
import type { SceneRowKeyGuards, SceneRowKeyModifiers } from './scenes-panel.ts';

/** One painted scene row main button: its row name and whether it can focus. */
export interface SceneRowFocusButton {
  readonly dataset: { readonly sceneName?: string };
  readonly disabled: boolean;
  focus(): void;
}

/**
 * Consume one row focus key over the painted, enabled main buttons.
 *
 * Returns `false` for an unhandled, IME, modifier or guarded key so the caller
 * leaves the browser behavior alone; otherwise focus moves to the returned
 * target when there is one and the caller consumes the key.
 */
export function sceneRowFocusByKey(
  buttons: readonly SceneRowFocusButton[],
  current: string,
  key: string,
  composing: boolean,
  modifiers: SceneRowKeyModifiers,
  guards: SceneRowKeyGuards,
): boolean {
  const names = buttons.map(button => button.dataset.sceneName ?? '');
  const navigation = sceneRowNavigation(names, current, key, composing, modifiers, guards);
  if (!navigation.handled) return false;
  if (navigation.target === null) return true;
  const next = buttons.find(button => (button.dataset.sceneName ?? '') === navigation.target);
  if (next !== undefined && !next.disabled) next.focus();
  return true;
}
