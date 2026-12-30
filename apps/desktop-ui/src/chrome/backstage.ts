// Pure model for the BIM File backstage overlay.
//
// The File tab in the BIM band is an accent tab but not a normal ribbon page:
// clicking it opens the backstage instead of selecting the tab. This module
// holds the two pure decisions (which tab opens the backstage, and how a tab
// click updates the open flag / active tab) plus the navigation rows.
//
// Every navigation row reuses an existing catalog label and an existing
// dispatch token: `action` rows go through the shared shell-action funnel and
// `command` rows carry the same payload-free router selectors the File panel
// already dispatches. No row invents a command or a catalog key.
import type { RibbonItem } from '../ribbon/ribbon-model.ts';
import type { RibbonTab } from '../ribbon/ribbon-model.ts';
import { SHELL_ACTIONS } from '../ribbon/actions.ts';

/** The BIM band's accented File tab. It is the only backstage opener. */
export const BIM_FILE_TAB_ID = 'bim.file';

/**
 * The left navigation column, in the reference order: Info, New, Open, Save,
 * Save As, Export, Plot, Close, Options.
 *
 * `selection_filter.save_as` is the existing "Save As..." catalog label (the
 * catalogs have no dedicated file-command Save As key); the command itself is
 * the real `SAVEAS` selector, which the host resolves through the save family.
 */
export const BACKSTAGE_NAV: readonly RibbonItem[] = Object.freeze([
  Object.freeze({ id: 'backstage.info', labelKey: 'fileinfo.title', icon: 'info', action: SHELL_ACTIONS.fileinfo }),
  Object.freeze({ id: 'backstage.new', labelKey: 'qat.new', icon: 'new', command: 'NEW' }),
  Object.freeze({ id: 'backstage.open', labelKey: 'file.open', icon: 'open', command: 'OPEN' }),
  Object.freeze({ id: 'backstage.save', labelKey: 'qat.save', icon: 'save', command: 'SAVE' }),
  Object.freeze({ id: 'backstage.saveas', labelKey: 'selection_filter.save_as', icon: 'save', command: 'SAVEAS' }),
  Object.freeze({ id: 'backstage.export', labelKey: 'file.export', icon: 'export', command: 'EXPORT' }),
  Object.freeze({ id: 'backstage.plot', labelKey: 'file.plot', icon: 'printer', command: 'PLOT' }),
  Object.freeze({ id: 'backstage.close', labelKey: 'doctabs.close', icon: 'close', command: 'CLOSE' }),
  Object.freeze({ id: 'backstage.options', labelKey: 'file.options', icon: 'settings', action: SHELL_ACTIONS.options }),
]);

/** Whether `tab` is the BIM File tab that opens the backstage. */
export function isBackstageTab(tab: Pick<RibbonTab, 'id'>): boolean {
  return tab.id === BIM_FILE_TAB_ID;
}

/**
 * The next backstage open flag for a tab click.
 *
 * The File tab toggles (click again to return to the ribbon); any other tab
 * leaves the backstage closed without ever opening it for a non-BIM profile.
 */
export function nextBackstageOpen(open: boolean, tab: Pick<RibbonTab, 'id'>): boolean {
  return isBackstageTab(tab) ? !open : false;
}

/**
 * The next active ribbon tab for a tab click.
 *
 * The File tab never becomes the active ribbon page: the previous non-File tab
 * stays active underneath the overlay, so closing the backstage reveals the
 * exact tab the reader was on. Other tabs select themselves as before.
 */
export function nextRibbonActiveTab(activeId: string, tab: Pick<RibbonTab, 'id'>): string {
  return isBackstageTab(tab) ? activeId : tab.id;
}
