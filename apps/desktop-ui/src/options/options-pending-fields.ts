// Official 2024 Options page layouts for the pages this build does not model.
//
// Pure data: every group, field, choice and action below is transcribed from
// the official 2024 reference listing (NOTES-ROUND6 section 1.4) in the
// official order. The dialog renders each item as a disabled placeholder with
// catalog reference text; none of these descriptors carries a settings key,
// wire name or write callback, so the page can never pretend to edit or apply.
//
// `files` is a mixed page: its real fonts rows live in OPTIONS_FIELDS and this
// module only carries the remaining official Files groups. `system` and
// `profiles` own no host settings field at all; `modeling3d` is now a real page
// (the ZOOMWHEEL row in OPTIONS_FIELDS) whose remaining official groups are
// stated by the text-only omitted notice in `options-omitted.ts`.

export type PendingTabId = 'files' | 'system' | 'profiles';

/** The pending page ids, in the official tab order. */
export const PENDING_PAGE_ORDER: readonly PendingTabId[] = Object.freeze([
  'files',
  'system',
  'profiles',
]);

/**
 * The disabled control shape a pending field renders. `radio_group` is one
 * official label with several radio choices; `radio` is a single radio member
 * of its group. `path` and `text` share the disabled text input shape but name
 * the official reference placeholder differently.
 */
export type PendingFieldKind =
  | 'checkbox'
  | 'radio'
  | 'radio_group'
  | 'select'
  | 'list'
  | 'text'
  | 'path'
  | 'button';

/** One official choice inside a radio group. */
export interface PendingChoice {
  readonly id: string;
  readonly labelKey: string;
}

/** One disabled official field placeholder. */
export interface PendingField {
  readonly id: string;
  readonly kind: PendingFieldKind;
  readonly labelKey: string;
  /** Catalog key for the reference-only placeholder text inside the control. */
  readonly referenceKey: string;
  readonly choices?: readonly PendingChoice[];
}

/** One official group box (or a single-field leaf row). */
export interface PendingGroup {
  readonly id: string;
  /** Group title. A leaf group reuses its single field's label key. */
  readonly labelKey: string;
  readonly fields: readonly PendingField[];
}

/** One disabled official action button. */
export interface PendingAction {
  readonly id: string;
  readonly labelKey: string;
}

/** One pending page: notice, official groups, optional top/bottom actions. */
export interface PendingPage {
  readonly tab: PendingTabId;
  /** Optional page-specific pending note key (Files names its real rows). */
  readonly noticeKey?: string;
  readonly leadingActions?: readonly PendingAction[];
  readonly groups: readonly PendingGroup[];
  readonly actions?: readonly PendingAction[];
}

function groupKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.group.${id}`;
}

function fieldKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.field.${id}`;
}

function actionKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.action.${id}`;
}

/** The reference-only placeholder catalog key for one field kind. */
export function pendingReferenceKey(kind: PendingFieldKind): string {
  return `options.pending.ref.${kind}`;
}

function field(
  tab: PendingTabId,
  id: string,
  kind: PendingFieldKind,
  extra: {
    readonly labelKey?: string;
    readonly choices?: readonly PendingChoice[];
  } = {},
): PendingField {
  const base = {
    id,
    kind,
    labelKey: extra.labelKey ?? fieldKey(tab, id),
    referenceKey: pendingReferenceKey(kind),
  };
  if (extra.choices && extra.choices.length > 0) {
    return Object.freeze({ ...base, choices: Object.freeze([...extra.choices]) });
  }
  return Object.freeze(base);
}

/**
 * A leaf group: one official row (a path, text or single radio) whose title is
 * the field's own label, so the dialog renders one control instead of a group
 * box plus a duplicate label.
 */
function leaf(
  tab: PendingTabId,
  id: string,
  kind: PendingFieldKind,
  extra: { readonly choices?: readonly PendingChoice[] } = {},
): PendingGroup {
  const labelKey = fieldKey(tab, id);
  return Object.freeze({
    id,
    labelKey,
    fields: Object.freeze([field(tab, id, kind, { ...extra, labelKey })]),
  });
}

function group(
  tab: PendingTabId,
  id: string,
  fields: readonly PendingField[],
): PendingGroup {
  return Object.freeze({
    id,
    labelKey: groupKey(tab, id),
    fields: Object.freeze([...fields]),
  });
}

function action(tab: PendingTabId, id: string): PendingAction {
  return Object.freeze({ id, labelKey: actionKey(tab, id) });
}

// Official 2024 Files tab order (NOTES-ROUND6 1.4.1). The two real fonts rows
// (editable directory + effective directory) remain in OPTIONS_FIELDS and are
// rendered by the dialog above this pending page body.
const FILES_GROUPS: readonly PendingGroup[] = Object.freeze([
  leaf('files', 'support_file_search_path', 'path'),
  leaf('files', 'working_support_file_search_path', 'path'),
  leaf('files', 'trusted_locations', 'path'),
  leaf('files', 'device_driver_file_search_path', 'path'),
  leaf('files', 'project_files_search_path', 'path'),
  group('files', 'customization_files', [
    field('files', 'main_customization_file', 'path'),
    field('files', 'enterprise_customization_file', 'path'),
    field('files', 'custom_icon_location', 'path'),
  ]),
  group('files', 'help_and_miscellaneous_file_names', [
    field('files', 'help_file', 'path'),
    field('files', 'default_internet_location', 'path'),
    field('files', 'configuration_file', 'path'),
  ]),
  group('files', 'text_editor_dictionary_and_font_file_names', [
    field('files', 'text_editor_application', 'path'),
    field('files', 'main_dictionary', 'path'),
    field('files', 'custom_dictionary_file', 'path'),
    field('files', 'alternate_font_file', 'path'),
    field('files', 'font_mapping_file', 'path'),
  ]),
  group('files', 'print_file_spooler_and_prolog_section_names', [
    field('files', 'plot_file_name_for_legacy_plotting_scripts', 'path'),
    field('files', 'print_spool_executable', 'path'),
    field('files', 'postscript_prolog_section_name', 'path'),
  ]),
  group('files', 'printer_support_file_path', [
    field('files', 'print_spooler_file_location', 'path'),
    field('files', 'printer_configuration_search_path', 'path'),
    field('files', 'printer_description_file_search_path', 'path'),
    field('files', 'plot_style_table_search_path', 'path'),
  ]),
  leaf('files', 'automatic_save_file_location', 'path'),
  leaf('files', 'color_book_locations', 'path'),
  leaf('files', 'pdf_import_image_location', 'path'),
  leaf('files', 'data_sources_location', 'path'),
  group('files', 'template_settings', [
    field('files', 'drawing_template_file_location', 'path'),
    field('files', 'sheet_set_template_file_location', 'path'),
    field('files', 'default_template_file_name_for_qnew', 'path'),
    field('files', 'default_template_for_sheet_creation_and_page_setup_overrides', 'path'),
  ]),
  leaf('files', 'blocks_sync_folder_location', 'path'),
  leaf('files', 'tool_palettes_file_locations', 'path'),
  leaf('files', 'authoring_palette_file_locations', 'path'),
  leaf('files', 'log_file_location', 'path'),
  group('files', 'action_recorder_settings', [
    field('files', 'actions_recording_file_location', 'path'),
    field('files', 'additional_actions_reading_file_locations', 'path'),
  ]),
  leaf('files', 'plot_and_publish_log_file_location', 'path'),
  leaf('files', 'xref_backup_file_location', 'path'),
  leaf('files', 'temporary_drawing_file_location', 'path'),
  leaf('files', 'temporary_external_reference_file_location', 'path'),
  leaf('files', 'texture_maps_search_path', 'path'),
  leaf('files', 'web_file_search_path', 'path'),
  leaf('files', 'dgn_mapping_setups_location', 'path'),
  leaf('files', 'activity_insights_event_location', 'path'),
]);

const FILES_LEADING_ACTIONS: readonly PendingAction[] = Object.freeze([
  action('files', 'browse'),
]);

const FILES_ACTIONS: readonly PendingAction[] = Object.freeze([
  action('files', 'browse'),
  action('files', 'add'),
  action('files', 'remove'),
  action('files', 'move_up'),
  action('files', 'move_down'),
  action('files', 'set_current'),
]);

// Official 2024 System tab order (NOTES-ROUND6 1.4.5).
const SYSTEM_GROUPS: readonly PendingGroup[] = Object.freeze([
  group('system', 'hardware_acceleration', [
    field('system', 'graphics_performance', 'button'),
    field('system', 'automatically_check_for_certification_update', 'checkbox'),
  ]),
  group('system', 'current_pointing_device', [
    field('system', 'current_system_pointing_device', 'radio'),
    field('system', 'wintab_compatible_digitizer', 'radio'),
    field('system', 'accept_input_from', 'select'),
  ]),
  leaf('system', 'user_name', 'text'),
  group('system', 'touch_experience', [
    field('system', 'display_touch_mode_ribbon_panel', 'checkbox'),
  ]),
  group('system', 'layout_regen_options', [
    field('system', 'regen_when_switching_layouts', 'radio'),
    field('system', 'cache_model_tab_and_last_layout', 'radio'),
    field('system', 'cache_model_tab_and_all_layouts', 'radio'),
  ]),
  group('system', 'general_options', [
    field('system', 'hidden_messages_settings', 'button'),
    field('system', 'display_ole_text_size_dialog', 'checkbox'),
    field('system', 'beep_on_error_in_user_input', 'checkbox'),
    field('system', 'allow_long_symbol_names', 'checkbox'),
  ]),
  group('system', 'help', [
    field('system', 'access_online_content_when_available', 'checkbox'),
  ]),
  group('system', 'infocenter', [
    field('system', 'balloon_notifications', 'select'),
  ]),
  group('system', 'security', [
    field('system', 'security_options', 'button'),
  ]),
  group('system', 'dbconnect_options', [
    field('system', 'store_links_index_in_drawing_file', 'checkbox'),
    field('system', 'open_tables_in_read_only_mode', 'checkbox'),
  ]),
]);

// Official 2024 3D Modeling tab order (NOTES-ROUND6 1.4.8) is no longer a
// pending page: the `zoomWheel` row lives in OPTIONS_FIELDS and the remaining
// official groups are stated by the text-only omitted notice.

// Official 2024 Profiles tab order (NOTES-ROUND6 1.4.10).
const PROFILES_GROUPS: readonly PendingGroup[] = Object.freeze([
  group('profiles', 'profiles', [
    field('profiles', 'current_profile', 'text'),
    field('profiles', 'available_profiles', 'list'),
  ]),
]);

const PROFILES_ACTIONS: readonly PendingAction[] = Object.freeze([
  action('profiles', 'set_current'),
  action('profiles', 'add_to_list'),
  action('profiles', 'rename'),
  action('profiles', 'delete'),
  action('profiles', 'export'),
  action('profiles', 'import'),
  action('profiles', 'reset'),
]);

/** The four pending pages, keyed by tab id. */
export const PENDING_PAGES: Readonly<Record<PendingTabId, PendingPage>> = Object.freeze({
  files: Object.freeze({
    tab: 'files',
    noticeKey: 'options.pending.files.note',
    leadingActions: FILES_LEADING_ACTIONS,
    groups: FILES_GROUPS,
    actions: FILES_ACTIONS,
  }),
  system: Object.freeze({
    tab: 'system',
    noticeKey: 'options.pending.system.note',
    groups: SYSTEM_GROUPS,
  }),
  profiles: Object.freeze({
    tab: 'profiles',
    noticeKey: 'options.pending.profiles.note',
    groups: PROFILES_GROUPS,
    actions: PROFILES_ACTIONS,
  }),
});
