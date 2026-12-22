// Disabled official page layouts for Options pages without full host backing.
//
// Pure data/model glue: `options-pending-fields.ts` carries the transcribed
// official layouts for `files`, `system` and `profiles`; the two parity modules
// carry the six setting pages (`display`, `openSave`, `plot`, `user`,
// `drafting`, `selection`) whose real rows are placed back in their official
// group positions through `real(...)` slots. The dialog renders every
// placeholder as a disabled control in its official group box, each carrying a
// short neutral reason; this module exposes the lookup and the list of catalog
// keys a page points at so tests can check both catalogs.
//
// `files` is the official category tree (Support File Search Path editable in
// `options-files.ts`) with the product's font rows in an Additional Settings
// group; the seven parity pages render their real rows inside the grouped
// layout itself. `system` and `profiles` own no settings field at all.
import { PENDING_PAGES as SHELL_PAGES } from './options-pending-fields.ts';
import type { PendingPage, PendingTabId } from './options-pending-fields.ts';
import { PRIMARY_PARITY_PAGES } from './options-pending-display-plot.ts';
import { MODELING3D_PARITY_PAGE } from './options-pending-modeling3d.ts';
import { SECONDARY_PARITY_PAGES } from './options-pending-preferences.ts';

export {
  PENDING_UNAVAILABLE_KEY,
  isRealFieldSlot,
  pendingReferenceKey,
} from './options-pending-fields.ts';
export type {
  PendingAction,
  PendingActionsPlacement,
  PendingChoice,
  PendingField,
  PendingFieldKind,
  PendingGroup,
  PendingGroupField,
  PendingPage,
  PendingPageLayout,
  PendingTabId,
  RealFieldSlot,
} from './options-pending-fields.ts';

/** One official layout entry, keyed by its tab id. */
export interface PendingTab {
  readonly page: PendingPage;
}

/** Every layout page, in official tab order. */
export const PENDING_PAGE_ORDER: readonly PendingTabId[] = Object.freeze([
  'files',
  'display',
  'openSave',
  'plot',
  'system',
  'user',
  'drafting',
  'modeling3d',
  'selection',
  'profiles',
]);

/** The shell/mixed pages first (as declared) followed by the parity pages. */
export const PENDING_PAGES: Readonly<Record<PendingTabId, PendingPage>> = Object.freeze({
  ...SHELL_PAGES,
  ...PRIMARY_PARITY_PAGES,
  modeling3d: MODELING3D_PARITY_PAGE,
  ...SECONDARY_PARITY_PAGES,
});

/** The layout entries, keyed by tab id. */
export const PENDING_TABS: Readonly<Record<string, PendingTab>> = Object.freeze({
  files: Object.freeze({ page: PENDING_PAGES.files }),
  display: Object.freeze({ page: PENDING_PAGES.display }),
  openSave: Object.freeze({ page: PENDING_PAGES.openSave }),
  plot: Object.freeze({ page: PENDING_PAGES.plot }),
  system: Object.freeze({ page: PENDING_PAGES.system }),
  user: Object.freeze({ page: PENDING_PAGES.user }),
  drafting: Object.freeze({ page: PENDING_PAGES.drafting }),
  modeling3d: Object.freeze({ page: PENDING_PAGES.modeling3d }),
  selection: Object.freeze({ page: PENDING_PAGES.selection }),
  profiles: Object.freeze({ page: PENDING_PAGES.profiles }),
});

/** The layout entry for one tab id, or `null` when the page has none. */
export function pendingTab(tabId: string | null | undefined): PendingTab | null {
  if (typeof tabId !== 'string' || tabId.length === 0) return null;
  return PENDING_TABS[tabId] ?? null;
}

/** Whether a page layout carries at least one real settings-field slot. */
export function pageHasRealFields(page: PendingPage): boolean {
  return [...page.groups, ...(page.additionalGroups ?? [])].some(
    group => group.fields.some(entry => entry.kind === 'real'),
  );
}

/**
 * Every catalog key one layout page references: group titles, placeholder
 * labels, the shared unavailable reason, choices, the optional page hint and
 * the action labels. Real field slots take their copy from `OPTIONS_FIELDS` and
 * are skipped. The order matches the rendered order.
 */
export function pendingPageKeys(tabId: string | null | undefined): string[] {
  const entry = pendingTab(tabId);
  if (!entry) return [];
  const page = entry.page;
  const keys: string[] = [];
  if (page.noticeKey) keys.push(page.noticeKey);
  for (const column of page.columns) {
    for (const group of column) {
      const first = group.fields[0];
      const firstLabel = first && first.kind !== 'real' ? first.labelKey : undefined;
      if (group.labelKey !== firstLabel) keys.push(group.labelKey);
      for (const field of group.fields) {
        if (field.kind === 'real') continue;
        keys.push(field.labelKey);
        keys.push(field.referenceKey);
        for (const choice of field.choices ?? []) keys.push(choice.labelKey);
      }
    }
  }
  for (const group of page.additionalGroups ?? []) {
    const first = group.fields[0];
    const firstLabel = first && first.kind !== 'real' ? first.labelKey : undefined;
    if (group.labelKey !== firstLabel) keys.push(group.labelKey);
    for (const field of group.fields) {
      if (field.kind === 'real') continue;
      keys.push(field.labelKey);
      keys.push(field.referenceKey);
      for (const choice of field.choices ?? []) keys.push(choice.labelKey);
    }
  }
  for (const action of page.actions ?? []) keys.push(action.labelKey);
  return keys;
}
