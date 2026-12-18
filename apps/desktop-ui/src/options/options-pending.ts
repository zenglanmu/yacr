// Pending statements for the official 2024 Options pages this build does not
// model.
//
// Pure data: each pending page names the official groups (from the 2024
// reference listing) that have no host setting here. The dialog renders those
// group names as read-only reference text under one pending notice; it never
// renders a control that could pretend to write them.
//
// `files` is a mixed page: it owns the real fonts rows and also shows this
// statement for the rest of the official Files groups. `system`, `modeling3d`
// and `profiles` own no field at all, so the statement is their whole page.
import type { Translator } from '../i18n.ts';

/** The notice title shown on every pending page (both catalogs carry it). */
export const PENDING_TITLE_KEY = 'options.pending.title';

/** The notice sentence; it takes `{tab}` with the localized tab label. */
export const PENDING_BODY_KEY = 'options.pending.body';

/** One unmodelled official page: its group reference list key. */
export interface PendingTab {
  readonly groupsKey: string;
}

/**
 * The unmodelled pages, keyed by tab id. `groupsKey` holds the official group
 * names joined with `|`; [`pendingGroups`] splits them for the list.
 */
export const PENDING_TABS: Readonly<Record<string, PendingTab>> = Object.freeze({
  files: { groupsKey: 'options.pending.files.groups' },
  system: { groupsKey: 'options.pending.system.groups' },
  modeling3d: { groupsKey: 'options.pending.modeling3d.groups' },
  profiles: { groupsKey: 'options.pending.profiles.groups' },
});

/** The pending entry for one tab id, or `null` when the page is not pending. */
export function pendingTab(tabId: string | null | undefined): PendingTab | null {
  if (typeof tabId !== 'string' || tabId.length === 0) return null;
  return PENDING_TABS[tabId] ?? null;
}

/** The official group names of one pending page, in reference order. */
export function pendingGroups(tabId: string | null | undefined, t: Translator): string[] {
  const entry = pendingTab(tabId);
  if (!entry) return [];
  const text = t(entry.groupsKey);
  if (text === entry.groupsKey) return [];
  return text
    .split('|')
    .map(part => part.trim())
    .filter(part => part.length > 0);
}
