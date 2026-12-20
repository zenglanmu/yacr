// Official Options groups and fields that are not modelled on the real
// settings pages.
//
// `options-pending-fields.ts` carries the disabled reference placeholders for
// pages this build does not model at all (`system`, `profiles`) and for the
// rest of `files`. The seven pages below do own real `cad_settings` rows, but
// the official dialog also lists groups and fields this build has no setting
// for. Those are silently absent; this module names them so the dialog can
// state the boundary without inventing controls or stored values.
//
// Pure data: no settings key, wire name, write callback or control descriptor.
// Every entry is a catalog key; the dialog renders the text as a notice only.

export type OmittedTabId =
  | 'display' | 'openSave' | 'plot' | 'user' | 'drafting' | 'modeling3d' | 'selection';

/** The real settings pages with omitted official content, in tab order. */
export const OMITTED_PAGE_ORDER: readonly OmittedTabId[] = Object.freeze([
  'display',
  'openSave',
  'plot',
  'user',
  'drafting',
  'modeling3d',
  'selection',
]);

/** The notice heading shown above every omitted-groups list. */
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
   * and why the listed official groups are omitted.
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

// Official Display page. `Color theme` and `Crosshair size` are real rows in
// OPTIONS_FIELDS and are therefore not listed here; the Window Elements list
// names only the remaining official fields.
const DISPLAY_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('display', 'window_elements'),
  group('display', 'layout_elements'),
  group('display', 'display_resolution'),
  group('display', 'display_performance'),
  group('display', 'fade_control'),
]);

// Official Open and Save page. The DXF/ACIS export version, import edge limit
// and recovery save interval rows live above the notice; the official groups
// below have no backing setting.
const OPEN_SAVE_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('openSave', 'file_save'),
  group('openSave', 'file_safety_precautions'),
  group('openSave', 'file_open'),
  group('openSave', 'application_menu'),
  group('openSave', 'external_references'),
  group('openSave', 'objectarx_applications'),
]);

// Official Plot and Publish page. `Default plot format` is the only real row on
// this page; every official group is listed, with its fields.
const PLOT_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('plot', 'default_plot_settings'),
  group('plot', 'plot_to_file'),
  group('plot', 'background_processing'),
  group('plot', 'plot_publish_log'),
  group('plot', 'auto_publish'),
  group('plot', 'general_plot_options'),
  group('plot', 'plot_offset'),
  group('plot', 'plot_stamp_settings'),
  group('plot', 'plot_style_table_settings'),
]);

// Official User Preferences page. The units, language, backend and format
// notice rows stay real; the official groups below are not modelled.
const USER_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('user', 'windows_standard_behavior'),
  group('user', 'insertion_scale'),
  group('user', 'fields'),
  group('user', 'coordinate_data_entry_priority'),
  group('user', 'associative_dimensioning'),
  group('user', 'hyperlink'),
  group('user', 'undo_redo'),
  group('user', 'page_buttons'),
]);

// Official Drafting page. Object snap aperture is real, but it lives on the
// Selection page (honest placement note); `Aperture Size` is therefore not
// listed as omitted here.
const DRAFTING_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('drafting', 'autosnap_settings'),
  group('drafting', 'autosnap_marker_size'),
  group('drafting', 'object_snap_options'),
  group('drafting', 'autotrack_settings'),
  group('drafting', 'alignment_point_acquisition'),
  group('drafting', 'drafting_tooltip_appearance'),
  group('drafting', 'lights_glyph_settings'),
  group('drafting', 'cameras_glyph_settings'),
]);

// Official Selection page. `Pickbox Size`, `Grip Size` and `Object Selection
// Limit for Display of Grips` are real rows (`pickboxSize`, `gripSize`,
// `gripObjLimit`) and are excluded from the Grips list.
const SELECTION_GROUPS: readonly OmittedGroup[] = Object.freeze([
  group('selection', 'selection_modes'),
  group('selection', 'preview'),
  group('selection', 'grips'),
  group('selection', 'ribbon_options'),
]);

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
  display: Object.freeze({
    tab: 'display',
    noteKey: 'options.omitted.display.note',
    groups: DISPLAY_GROUPS,
  }),
  openSave: Object.freeze({
    tab: 'openSave',
    noteKey: 'options.omitted.openSave.note',
    groups: OPEN_SAVE_GROUPS,
  }),
  plot: Object.freeze({
    tab: 'plot',
    noteKey: 'options.omitted.plot.note',
    groups: PLOT_GROUPS,
  }),
  user: Object.freeze({
    tab: 'user',
    noteKey: 'options.omitted.user.note',
    groups: USER_GROUPS,
  }),
  drafting: Object.freeze({
    tab: 'drafting',
    noteKey: 'options.omitted.drafting.note',
    groups: DRAFTING_GROUPS,
  }),
  modeling3d: Object.freeze({
    tab: 'modeling3d',
    noteKey: 'options.omitted.modeling3d.note',
    groups: MODELING3D_GROUPS,
  }),
  selection: Object.freeze({
    tab: 'selection',
    noteKey: 'options.omitted.selection.note',
    groups: SELECTION_GROUPS,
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
