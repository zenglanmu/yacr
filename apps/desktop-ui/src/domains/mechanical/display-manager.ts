// The mechanical DisplayManager's seven pages and their pure keyboard model.
//
// DisplayManager is one manager in the left strip with seven official pages:
// Appearances (the reused Materials body), Decals (an explicit not-yet-
// available empty state, because no decal data model exists), Lights (the real
// directional light and camera headlight read from the document's display
// record), Cameras (the document's real saved named views), Scenes (the reused
// Scenes body), Shadows and Fog (the reused concept Shadows/Fog bodies).
// The selected page is presentation state only: it is never sent over IPC or
// written to the document, and it is persisted in the UI-local storage key the
// store owns. The store (`display-manager-store.ts`) owns the selection; this
// module keeps the tab order, the default and the arrow/Home/End contract
// testable without React or a host.

/** The seven DisplayManager pages, in strip order. */
export type DisplayManagerTab =
  | 'appearance'
  | 'decals'
  | 'lights'
  | 'cameras'
  | 'scenes'
  | 'shadows'
  | 'fog';

/** One tab descriptor: the stable id and the catalog key of its label. */
export interface DisplayManagerTabDescriptor {
  readonly id: DisplayManagerTab;
  readonly labelKey: string;
}

/** Appearance is the first page and the default. */
export const DISPLAY_MANAGER_DEFAULT_TAB: DisplayManagerTab = 'appearance';

/** The seven tabs in display order. */
export const DISPLAY_MANAGER_TABS: readonly DisplayManagerTabDescriptor[] = Object.freeze<
  DisplayManagerTabDescriptor[]
>([
  { id: 'appearance', labelKey: 'mechanical.manager.appearance' },
  { id: 'decals', labelKey: 'mechanical.manager.decals' },
  { id: 'lights', labelKey: 'mechanical.manager.lights' },
  { id: 'cameras', labelKey: 'mechanical.manager.cameras' },
  { id: 'scenes', labelKey: 'concept.panel.scenes' },
  { id: 'shadows', labelKey: 'concept.panel.shadows' },
  { id: 'fog', labelKey: 'concept.panel.fog' },
]);

/**
 * The tab one keyboard event selects, or `null` for keys the strip ignores.
 * Left/Right wrap, Home goes first and End goes last; any other key leaves the
 * selection alone (the tab button's native Enter/Space click still works).
 */
export function nextDisplayManagerTab(
  current: DisplayManagerTab,
  key: string,
): DisplayManagerTab | null {
  if (key === 'Home') return DISPLAY_MANAGER_TABS[0].id;
  if (key === 'End') return DISPLAY_MANAGER_TABS[DISPLAY_MANAGER_TABS.length - 1].id;
  if (key !== 'ArrowLeft' && key !== 'ArrowRight') return null;
  const index = DISPLAY_MANAGER_TABS.findIndex(tab => tab.id === current);
  if (index < 0) return null;
  const step = key === 'ArrowRight' ? 1 : DISPLAY_MANAGER_TABS.length - 1;
  return DISPLAY_MANAGER_TABS[(index + step) % DISPLAY_MANAGER_TABS.length].id;
}
