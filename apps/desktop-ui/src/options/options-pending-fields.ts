// Options page layouts for the pages this build does not model yet.
//
// Pure data: every group, field, choice and action below mirrors the official
// Options dialog in its official order and column arrangement. The dialog
// renders each item as a disabled control carrying a short "Unavailable"
// reason; none of these descriptors carries a settings key, wire name or write
// callback, so the page can never pretend to edit or apply.
//
// `files` is a mixed page laid out as the official category tree (the editable
// Support File Search Path list lives in `options-files.ts`); its real fonts
// rows are placed in an Additional Settings group below the tree. `system` and
// `profiles` own no host settings field at all. `modeling3d` is a real page
// (the ZOOMWHEEL row in OPTIONS_FIELDS) whose remaining official groups are a
// two-column disabled layout in `options-pending-modeling3d.ts`.

import { FILES_ACTIONS as FILES_MODEL_ACTIONS, FILES_CATEGORIES } from './options-files.ts';
import type { FilesCategory } from './options-files.ts';

export type PendingTabId =
  | 'files'
  | 'display'
  | 'openSave'
  | 'plot'
  | 'system'
  | 'user'
  | 'drafting'
  | 'modeling3d'
  | 'selection'
  | 'profiles';

/** The shell/mixed pages whose layout is carried in this module, in tab order. */
export const SHELL_PAGE_ORDER: readonly PendingTabId[] = Object.freeze([
  'files',
  'system',
  'profiles',
]);

/**
 * The disabled control shape a pending field renders. `radio_group` is one
 * official label with several radio choices; `radio` is a single radio member
 * of its group. `path` and `text` share the disabled text input shape.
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

/** One official choice inside a select or radio group. */
export interface PendingChoice {
  readonly id: string;
  readonly labelKey: string;
}

/** One disabled official field control. */
export interface PendingField {
  readonly id: string;
  readonly kind: PendingFieldKind;
  readonly labelKey: string;
  /** Catalog key for the short user-facing reason shown on the control. */
  readonly referenceKey: string;
  readonly choices?: readonly PendingChoice[];
  /**
   * A drop-down whose own displayed choice already names the setting (for
   * example the current pointing device) renders without a duplicate label.
   */
  readonly hideLabel?: boolean;
  /**
   * An official sub-option shown indented under the control that owns it (for
   * example the visual-style checkboxes under Display the ViewCube).
   */
  readonly nested?: boolean;
}

/**
 * A slot that puts one of the page's real, editable rows back in its official
 * group position. The descriptor names the existing settings field by id; the
 * dialog renders it through the same row and control as every other real row.
 */
export interface RealFieldSlot {
  readonly id: string;
  readonly kind: 'real';
  readonly fieldId: string;
}

/** One entry inside an official group: a disabled placeholder or a real slot. */
export type PendingGroupField = PendingField | RealFieldSlot;

/** Whether a group entry is a slot for a real settings field. */
export function isRealFieldSlot(entry: PendingGroupField): entry is RealFieldSlot {
  return entry.kind === 'real';
}

/** One official group box (or a single-field leaf row). */
export interface PendingGroup {
  readonly id: string;
  /** Group title. A leaf group reuses its single field's label key. */
  readonly labelKey: string;
  readonly fields: readonly PendingGroupField[];
}

/** One disabled official action button. */
export interface PendingAction {
  readonly id: string;
  readonly labelKey: string;
}

/** How a page arranges its groups: a form (optionally columnar), a list or a tree. */
export type PendingPageLayout = 'form' | 'list' | 'tree';

/** Where a page renders its action buttons relative to the groups. */
export type PendingActionsPlacement = 'right' | 'bottom';

/** One pending page: official column layout, groups, optional actions. */
export interface PendingPage {
  readonly tab: PendingTabId;
  readonly layout: PendingPageLayout;
  /** Group boxes per visual column, left to right. */
  readonly columns: readonly (readonly PendingGroup[])[];
  /** Every group once, in official reading order (the columns flattened). */
  readonly groups: readonly PendingGroup[];
  /**
   * Optional product-specific settings groups rendered below the official
   * page layout. They hold real editable rows that have no official group of
   * their own, so the official group order stays untouched.
   */
  readonly additionalGroups?: readonly PendingGroup[];
  /** Optional short page-level user hint (Files names its real rows). */
  readonly noticeKey?: string;
  readonly actions?: readonly PendingAction[];
  readonly actionsPlacement?: PendingActionsPlacement;
}

/** The catalog key for the short reason shown on every disabled control. */
export const PENDING_UNAVAILABLE_KEY = 'options.pending.unavailable';

function groupKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.group.${id}`;
}

function fieldKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.field.${id}`;
}

function choiceKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.choice.${id}`;
}

function actionKey(tab: PendingTabId, id: string): string {
  return `options.pending.${tab}.action.${id}`;
}

/**
 * The short user-facing reason for one disabled placeholder. Every control
 * shape shares the same neutral wording: the pages have no write path.
 */
export function pendingReferenceKey(_kind: PendingFieldKind): string {
  return PENDING_UNAVAILABLE_KEY;
}

export function choice(tab: PendingTabId, id: string): PendingChoice {
  return Object.freeze({ id, labelKey: choiceKey(tab, id) });
}

export function field(
  tab: PendingTabId,
  id: string,
  kind: PendingFieldKind,
  extra: {
    readonly labelKey?: string;
    readonly choices?: readonly PendingChoice[];
    readonly hideLabel?: boolean;
    readonly nested?: boolean;
  } = {},
): PendingField {
  const base = {
    id,
    kind,
    labelKey: extra.labelKey ?? fieldKey(tab, id),
    referenceKey: pendingReferenceKey(kind),
  };
  const withFlags = extra.hideLabel ? { ...base, hideLabel: true } : base;
  const withNested = extra.nested ? { ...withFlags, nested: true } : withFlags;
  if (extra.choices && extra.choices.length > 0) {
    return Object.freeze({ ...withNested, choices: Object.freeze([...extra.choices]) });
  }
  return Object.freeze(withNested);
}

/**
 * A leaf group: one official row whose title is the field's own label, so the
 * dialog renders one control instead of a group box plus a duplicate label.
 */
export function leaf(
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

export function group(
  tab: PendingTabId,
  id: string,
  fields: readonly PendingGroupField[],
): PendingGroup {
  return Object.freeze({
    id,
    labelKey: groupKey(tab, id),
    fields: Object.freeze([...fields]),
  });
}

export function action(tab: PendingTabId, id: string): PendingAction {
  return Object.freeze({ id, labelKey: actionKey(tab, id) });
}

/** A real settings field placed back in its official group position. */
export function real(fieldId: string): RealFieldSlot {
  return Object.freeze({ id: fieldId, kind: 'real', fieldId });
}

/**
 * One official Files category as a tree row descriptor. The row keeps the
 * official label key; its disabled field descriptor is only metadata for the
 * catalog-key walker, never a fabricated path value.
 */
function filesCategoryGroup(category: FilesCategory): PendingGroup {
  const entry: PendingField = Object.freeze({
    id: category.id,
    kind: 'path',
    labelKey: category.labelKey,
    referenceKey: PENDING_UNAVAILABLE_KEY,
  });
  return Object.freeze({
    id: category.id,
    labelKey: category.labelKey,
    fields: Object.freeze([entry]),
  });
}

// Files tab: the official 28-category tree order. Support File Search Path is
// the one editable category (its real path rows come from the host snapshot,
// never from this static table). The other 27 select a neutral unavailable
// state and show no fake paths.
const FILES_GROUPS: readonly PendingGroup[] = Object.freeze(
  FILES_CATEGORIES.map(filesCategoryGroup),
);

const FILES_ACTIONS: readonly PendingAction[] = Object.freeze(
  FILES_MODEL_ACTIONS.map(entry => action('files', entry.id)),
);

// The product's own font-directory rows have no official Files category; they
// sit in the page's Additional Settings group and never mix into the official
// Support File Search Path list.
const FILES_ADDITIONAL: readonly PendingGroup[] = Object.freeze([
  group('files', 'additional', [real('fontsDir'), real('fontsDirEffective')]),
]);

// System tab: two official columns. Left: hardware acceleration, the current
// pointing device and layout regeneration; right: general options, help,
// InfoCenter, security and dbConnect options.
const SYSTEM_LEFT: readonly PendingGroup[] = Object.freeze([
  group('system', 'hardware_acceleration', [
    field('system', 'graphics_performance', 'button'),
    field('system', 'automatically_check_for_certification_update', 'checkbox'),
  ]),
  group('system', 'current_pointing_device', [
    // The current pointing device is one drop-down whose choices are the
    // system pointing device and the Wintab-compatible digitizer.
    field('system', 'current_system_pointing_device', 'select', {
      choices: [
        choice('system', 'current_system_pointing_device'),
        choice('system', 'wintab_compatible_digitizer'),
      ],
      hideLabel: true,
    }),
    field('system', 'accept_input_from', 'radio_group', {
      choices: [
        choice('system', 'digitizer_only'),
        choice('system', 'digitizer_and_mouse'),
      ],
    }),
  ]),
  group('system', 'layout_regen_options', [
    field('system', 'regen_when_switching_layouts', 'radio'),
    field('system', 'cache_model_tab_and_last_layout', 'radio'),
    field('system', 'cache_model_tab_and_all_layouts', 'radio'),
  ]),
]);

const SYSTEM_RIGHT: readonly PendingGroup[] = Object.freeze([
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
    field('system', 'balloon_notifications', 'button'),
  ]),
  group('system', 'security', [
    field('system', 'security_options', 'button'),
  ]),
  group('system', 'dbconnect_options', [
    field('system', 'store_links_index_in_drawing_file', 'checkbox'),
    field('system', 'open_tables_in_read_only_mode', 'checkbox'),
  ]),
]);

const SYSTEM_COLUMNS: readonly (readonly PendingGroup[])[] = Object.freeze([
  SYSTEM_LEFT,
  SYSTEM_RIGHT,
]);

const SYSTEM_GROUPS: readonly PendingGroup[] = Object.freeze([
  ...SYSTEM_LEFT,
  ...SYSTEM_RIGHT,
]);

// Profiles tab: the official current profile lives in the dialog header, never
// inside the page. The page owns only the empty profile list (no fabricated
// profile data) and the action column beside it.
const PROFILES_GROUPS: readonly PendingGroup[] = Object.freeze([
  leaf('profiles', 'available_profiles', 'list'),
]);

const PROFILES_COLUMNS: readonly (readonly PendingGroup[])[] = Object.freeze([
  PROFILES_GROUPS,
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

/** The pending pages, keyed by tab id. */
export const PENDING_PAGES: Readonly<Record<'files' | 'system' | 'profiles', PendingPage>> = Object.freeze({
  files: Object.freeze({
    tab: 'files',
    layout: 'tree',
    columns: Object.freeze([FILES_GROUPS]),
    groups: FILES_GROUPS,
    additionalGroups: FILES_ADDITIONAL,
    actions: FILES_ACTIONS,
    actionsPlacement: 'right',
  }),
  system: Object.freeze({
    tab: 'system',
    layout: 'form',
    columns: SYSTEM_COLUMNS,
    groups: SYSTEM_GROUPS,
  }),
  profiles: Object.freeze({
    tab: 'profiles',
    layout: 'list',
    columns: PROFILES_COLUMNS,
    groups: PROFILES_GROUPS,
    actions: PROFILES_ACTIONS,
    actionsPlacement: 'right',
  }),
});
