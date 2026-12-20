// Pending official 2024 Options pages this build does not model.
//
// Pure data/model glue: `options-pending-fields.ts` carries the transcribed
// official groups/fields for `files` (rest of the page), `system` and
// `profiles`. The dialog renders them as disabled reference placeholders under
// one pending notice; this module exposes the lookup and the list of catalog
// keys a page points at so tests can check both catalogs.
//
// `files` is a mixed page: it owns the real fonts rows and also shows the
// pending layout for the rest of the official Files groups. `system` and
// `profiles` own no settings field at all, so their pending layout is their
// whole page. `modeling3d` is a real page now (ZOOMWHEEL row plus the omitted
// notice), not a pending shell.
import {
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
} from './options-pending-fields.ts';
import type { PendingPage } from './options-pending-fields.ts';

export {
  PENDING_PAGES,
  PENDING_PAGE_ORDER,
  pendingReferenceKey,
} from './options-pending-fields.ts';
export type {
  PendingAction,
  PendingChoice,
  PendingField,
  PendingFieldKind,
  PendingGroup,
  PendingPage,
  PendingTabId,
} from './options-pending-fields.ts';

/** The notice title shown on every pending page (both catalogs carry it). */
export const PENDING_TITLE_KEY = 'options.pending.title';

/** The notice sentence; it takes `{tab}` with the localized tab label. */
export const PENDING_BODY_KEY = 'options.pending.body';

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
 * Every catalog key one pending page references: action labels, group titles,
 * field labels, reference placeholders, choices and the optional page note.
 * The order matches the rendered order. Returns an empty list for a non-pending
 * tab id.
 */
export function pendingPageKeys(tabId: string | null | undefined): string[] {
  const entry = pendingTab(tabId);
  if (!entry) return [];
  const page = entry.page;
  const keys: string[] = [];
  const pushAction = (action: { readonly labelKey: string }) => {
    keys.push(action.labelKey);
  };
  for (const action of page.leadingActions ?? []) pushAction(action);
  for (const group of page.groups) {
    if (group.labelKey !== group.fields[0]?.labelKey) keys.push(group.labelKey);
    for (const field of group.fields) {
      keys.push(field.labelKey);
      keys.push(field.referenceKey);
      for (const choice of field.choices ?? []) keys.push(choice.labelKey);
    }
  }
  for (const action of page.actions ?? []) pushAction(action);
  if (page.noticeKey) keys.push(page.noticeKey);
  return keys;
}
