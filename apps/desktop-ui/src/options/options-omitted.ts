// Official Options groups and fields that are not modelled on the remaining
// real page with omitted content (3D Modeling).
//
// The six other setting pages render their remaining official rows as disabled
// controls inside official group boxes (`options-pending-*.ts`). 3D Modeling
// keeps its real ZOOMWHEEL row and states the rest of its official groups as a
// short text notice.
//
// Pure data: no settings key, wire name, write callback or control descriptor.
// Every entry is a catalog key; the dialog renders the text as a notice only.

export type OmittedTabId = 'modeling3d';

/** The real settings pages with omitted official content, in tab order. */
export const OMITTED_PAGE_ORDER: readonly OmittedTabId[] = Object.freeze(['modeling3d']);

/** The notice heading shown above the omitted-groups list. */
export const OMITTED_TITLE_KEY = 'options.omitted.title';

/** The notice body stating what the list below means (no controls/values). */
export const OMITTED_BODY_KEY = 'options.omitted.body';

/** One official group whose fields are not modelled on this page. */
export interface OmittedGroup {
  readonly id: string;
  /** Catalog key for the official group title. */
  readonly labelKey: string;
  /** Catalog key for the localized list of the group's official field names. */
  readonly fieldsKey: string;
}

/** One real page: its page-specific note and the omitted official groups. */
export interface OmittedPage {
  readonly tab: OmittedTabId;
  /**
   * Catalog key for the page sentence naming which real rows this build keeps
   * and what the listed official groups mean.
   */
  readonly noteKey: string;
  readonly groups: readonly OmittedGroup[];
}

function group(tab: OmittedTabId, id: string): OmittedGroup {
  return Object.freeze({
    id,
    labelKey: `options.omitted.${tab}.group.${id}`,
    fieldsKey: `options.omitted.${tab}.fields.${id}`,
  });
}

// Official 3D Modeling page. `Reverse Mouse Wheel Zoom` is the real `zoomWheel`
// row (ZOOMWHEEL); the field list for the 3D Navigation group therefore names
// only its remaining official rows. The other four groups have no setting.
const MODELING3D_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('modeling3d', 'crosshairs_3d'),
  group('modeling3d', 'display_tools_in_viewport'),
  group('modeling3d', 'objects_3d'),
  group('modeling3d', 'navigation_3d'),
  group('modeling3d', 'dynamic_input'),
]);

/** The omitted-content notice for each real page, keyed by tab id. */
export const OMITTED_PAGES: Readonly<Record<OmittedTabId, OmittedPage>> = Object.freeze({
  modeling3d: Object.freeze({
    tab: 'modeling3d',
    noteKey: 'options.omitted.modeling3d.note',
    groups: MODELING3D_GROUPS,
  }),
});

/** The omitted-content notice for one tab id, or `null` for any other page. */
export function omittedPage(tabId: string | null | undefined): OmittedPage | null {
  if (typeof tabId !== 'string' || tabId.length === 0) return null;
  return OMITTED_PAGES[tabId as OmittedTabId] ?? null;
}

/**
 * Every catalog key one omitted page references, in rendered order: the shared
 * title/body, the page note, then each group title and fields line. Returns an
 * empty list for a page without an omitted-content notice.
 */
export function omittedPageKeys(tabId: string | null | undefined): string[] {
  const page = omittedPage(tabId);
  if (!page) return [];
  const keys = [OMITTED_TITLE_KEY, OMITTED_BODY_KEY, page.noteKey];
  for (const entry of page.groups) {
    keys.push(entry.labelKey);
    keys.push(entry.fieldsKey);
  }
  return keys;
}
