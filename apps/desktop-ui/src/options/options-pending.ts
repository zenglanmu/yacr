// Pending Options pages this build does not model.
//
// Pure data/model glue: `options-pending-fields.ts` carries the transcribed
// official column layouts for `files` (rest of the page), `system` and
// `profiles`. The dialog renders them as disabled controls in official group
// boxes, each carrying a short neutral reason; this module exposes the lookup
// and the list of catalog keys a page points at so tests can check both
// catalogs.
//
// `files` is a mixed page: it owns the real fonts rows and also shows the
// disabled layout for the rest of its groups. `system` and `profiles` own no
// settings field at all, so their layout is their whole page. `modeling3d` is a
// real page now (ZOOMWHEEL row plus the omitted notice), not a pending shell.
import {
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
} from './options-pending-fields.ts';
import type { PendingPage } from './options-pending-fields.ts';

export {
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
  PENDING_UNAVAILABLE_KEY,
  pendingReferenceKey,
} from './options-pending-fields.ts';
export type {
  PendingAction,
  PendingActionsPlacement,
  PendingChoice,
  PendingField,
  PendingFieldKind,
  PendingGroup,
  PendingPage,
  PendingPageLayout,
  PendingTabId,
} from './options-pending-fields.ts';

/** One unmodelled official page entry. */
export interface PendingTab {
  readonly page: PendingPage;
}

/** The unmodelled pages, keyed by tab id. */
export const PENDING_TABS: Readonly<Record<string, PendingTab>> = Object.freeze({
  files: Object.freeze({ page: PENDING_PAGES.files }),
  system: Object.freeze({ page: PENDING_PAGES.system }),
  profiles: Object.freeze({ page: PENDING_PAGES.profiles }),
});

/** The pending entry for one tab id, or `null` when the page is not pending. */
export function pendingTab(tabId: string | null | undefined): PendingTab | null {
  if (typeof tabId !== 'string' || tabId.length === 0) return null;
  return PENDING_TABS[tabId] ?? null;
}

/**
 * Every catalog key one pending page references: group titles, field labels,
 * the shared unavailable reason, choices, the optional page hint and the action
 * labels. The order matches the rendered order. Returns an empty list for a
 * non-pending tab id.
 */
export function pendingPageKeys(tabId: string | null | undefined): string[] {
  const entry = pendingTab(tabId);
  if (!entry) return [];
  const page = entry.page;
  const keys: string[] = [];
  if (page.noticeKey) keys.push(page.noticeKey);
  for (const column of page.columns) {
    for (const group of column) {
      if (group.labelKey !== group.fields[0]?.labelKey) keys.push(group.labelKey);
      for (const field of group.fields) {
        keys.push(field.labelKey);
        keys.push(field.referenceKey);
        for (const choice of field.choices ?? []) keys.push(choice.labelKey);
      }
    }
  }
  for (const action of page.actions ?? []) keys.push(action.labelKey);
  return keys;
}
