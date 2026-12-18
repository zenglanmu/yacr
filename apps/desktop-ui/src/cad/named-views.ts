// View Manager dialog model (pure data + the bare `VIEW` selector match).
//
// The bare `VIEW` command opens the View Manager, while its argument forms
// (`VIEW SAVE/RESTORE/DELETE <name>`, `NEWVIEW <name>`) are the actual host
// writes. This module keeps the dialog's local grammar, tree grouping, property
// placeholders and button states DOM-free so the Node contract tests can drive
// them directly; the host remains the authority for duplicates, caps and view
// restoration.
import type { CadActiveSpace, CadViewStatus } from './cad-status.ts';

/** Control characters a single-line view name cannot carry. */
const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `VIEW` selector (never `VIEW SAVE …`). */
export function isNamedViewsDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'VIEW';
}

/** Local validation key for a new view name, or `null` when it can be sent. */
export function namedViewNameErrorKey(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'named_views.error.name_required';
  if (CONTROL.test(name)) return 'named_views.error.name_invalid';
  // `NEWVIEW WINDOW …` is the rectangular-window form; a current-view name
  // beginning with WINDOW would be parsed as that form and refused by the host.
  if (/^WINDOW(?:\s|$)/i.test(name)) return 'named_views.error.name_reserved';
  return null;
}

/** `NEWVIEW <name>` for the current display, or `null` for an invalid name. */
export function namedViewSaveCommand(rawName: unknown): string | null {
  if (namedViewNameErrorKey(rawName) !== null) return null;
  return `NEWVIEW ${String(rawName ?? '').trim()}`;
}

function existingName(raw: unknown): string | null {
  const name = String(raw ?? '').trim();
  if (name.length === 0 || CONTROL.test(name)) return null;
  return name;
}

/** `VIEW RESTORE <name>` for one stored view row, or `null` for an invalid name. */
export function namedViewRestoreCommand(name: unknown): string | null {
  const valid = existingName(name);
  return valid === null ? null : `VIEW RESTORE ${valid}`;
}

/** `VIEW DELETE <name>` for one stored view row, or `null` for an invalid name. */
export function namedViewDeleteCommand(name: unknown): string | null {
  const valid = existingName(name);
  return valid === null ? null : `VIEW DELETE ${valid}`;
}

/** The catalog key for the drawing space a saved view belongs to. */
export function namedViewSpaceKey(space: CadViewStatus['space'] | string): string {
  if (space === 'paper') return 'named_views.space.paper';
  if (space === 'block') return 'named_views.space.block';
  return 'named_views.space.model';
}

/** The selected tree row: the read-only Current row or one saved view. */
export type NamedViewSelection =
  | { readonly kind: 'current' }
  | { readonly kind: 'view'; readonly name: string };

export const NAMED_VIEW_CURRENT: NamedViewSelection = { kind: 'current' };

/** A stable identity for a selection (React keys and tests). */
export function namedViewSelectionKey(selection: NamedViewSelection): string {
  return selection.kind === 'current' ? 'current' : `view:${selection.name}`;
}

/** Whether a saved view name is currently selected. */
export function namedViewSelectionIs(
  selection: NamedViewSelection,
  name: string,
): boolean {
  return selection.kind === 'view' && selection.name === name;
}

/** The saved row for a selection, or `null` for the Current row / stale name. */
export function namedViewSelected(
  views: readonly CadViewStatus[],
  selection: NamedViewSelection,
): CadViewStatus | null {
  if (selection.kind !== 'view') return null;
  return views.find(view => view.name === selection.name) ?? null;
}

/** Case-insensitive local filter over the saved view names. */
export function namedViewFilter(
  views: readonly CadViewStatus[],
  query: string,
): readonly CadViewStatus[] {
  const needle = String(query ?? '').trim().toLowerCase();
  if (needle === '') return views;
  return views.filter(view => view.name.toLowerCase().includes(needle));
}

/** One node group below the Views root. `preset` is always a pending placeholder. */
export type NamedViewTreeGroupId = 'model' | 'layout' | 'block' | 'preset';

export interface NamedViewTreeGroup {
  readonly id: NamedViewTreeGroupId;
  readonly labelKey: string;
  readonly views: readonly CadViewStatus[];
  readonly pending: boolean;
}

/** The tree root plus its ordered groups; a Block Views group appears only when needed. */
export interface NamedViewTreeModel {
  readonly labelKey: string;
  readonly currentLabelKey: string;
  readonly groups: readonly NamedViewTreeGroup[];
}

export function namedViewTree(
  views: readonly CadViewStatus[],
  query = '',
): NamedViewTreeModel {
  const visible = namedViewFilter(views, query);
  const groups: NamedViewTreeGroup[] = [
    {
      id: 'model',
      labelKey: 'named_views.tree.model',
      views: visible.filter(view => view.space === 'model'),
      pending: false,
    },
    {
      id: 'layout',
      labelKey: 'named_views.tree.layout',
      views: visible.filter(view => view.space === 'paper'),
      pending: false,
    },
  ];
  const block = visible.filter(view => view.space === 'block');
  if (block.length > 0) {
    groups.push({
      id: 'block',
      labelKey: 'named_views.tree.block',
      views: block,
      pending: false,
    });
  }
  groups.push({
    id: 'preset',
    labelKey: 'named_views.tree.preset',
    views: [],
    pending: true,
  });
  return {
    labelKey: 'named_views.tree.label',
    currentLabelKey: 'named_views.tree.current',
    groups,
  };
}

/** The active drawing space reduced to the two spaces a view can be saved in. */
export function namedViewActiveSpace(
  activeSpace: CadActiveSpace | null | undefined,
): 'model' | 'paper' {
  return activeSpace?.kind === 'paper' ? 'paper' : 'model';
}

/** Catalog key for the `Current View:` line (real active space, never fabricated). */
export function namedViewCurrentValueKey(
  activeSpace: CadActiveSpace | null | undefined,
): string {
  return namedViewActiveSpace(activeSpace) === 'paper'
    ? 'named_views.current_view.paper'
    : 'named_views.current_view.model';
}

/** One property row's value source. Pending rows are disabled placeholders. */
export type NamedViewPropertyValueKind = 'name' | 'space' | 'type' | 'pending';

export interface NamedViewPropertyRow {
  readonly key: string;
  readonly labelKey: string;
  readonly valueKind: NamedViewPropertyValueKind;
}

export interface NamedViewPropertyGroup {
  readonly id: 'general' | 'animation' | 'view' | 'clipping';
  readonly labelKey: string;
  readonly rows: readonly NamedViewPropertyRow[];
}

function pendingProperty(key: string): NamedViewPropertyRow {
  return {
    key,
    labelKey: `named_views.prop.${key}`,
    valueKind: 'pending',
  };
}

/**
 * The advertised property layout. Only Name / Space / Display type are real
 * projections of the host's `views[]` state; every official General, Animation,
 * View and Clipping field beyond them has no host projection and stays a
 * disabled placeholder (never a fabricated camera or clipping value).
 */
export const NAMED_VIEW_PROPERTY_GROUPS: readonly NamedViewPropertyGroup[] = [
  {
    id: 'general',
    labelKey: 'named_views.group.general',
    rows: [
      { key: 'name', labelKey: 'named_views.prop.name', valueKind: 'name' },
      { key: 'space', labelKey: 'named_views.prop.space', valueKind: 'space' },
      { key: 'type', labelKey: 'named_views.prop.type', valueKind: 'type' },
      pendingProperty('category'),
      pendingProperty('viewport_association'),
      pendingProperty('ucs'),
      pendingProperty('restore_ortho_ucs'),
      pendingProperty('set_relative_to'),
      pendingProperty('layer_snapshot'),
      pendingProperty('annotation_scale'),
      pendingProperty('visual_style'),
      pendingProperty('background'),
      pendingProperty('live_section'),
    ],
  },
  {
    id: 'animation',
    labelKey: 'named_views.group.animation',
    rows: [
      pendingProperty('anim_view_type'),
      pendingProperty('anim_transition_type'),
      pendingProperty('anim_transition_duration'),
      pendingProperty('anim_movement'),
      pendingProperty('anim_playback_duration'),
      pendingProperty('anim_distance'),
      pendingProperty('anim_distance_up'),
      pendingProperty('anim_distance_down'),
      pendingProperty('anim_distance_forward'),
      pendingProperty('anim_distance_back'),
      pendingProperty('anim_degrees_left'),
      pendingProperty('anim_degrees_right'),
      pendingProperty('anim_degrees_up'),
      pendingProperty('anim_degrees_down'),
      pendingProperty('anim_pan_left'),
      pendingProperty('anim_pan_right'),
      pendingProperty('anim_pan_up'),
      pendingProperty('anim_pan_down'),
      pendingProperty('anim_percentage_in'),
      pendingProperty('anim_percentage_out'),
      pendingProperty('anim_current_position'),
      pendingProperty('anim_look_at_pivot'),
    ],
  },
  {
    id: 'view',
    labelKey: 'named_views.group.view',
    rows: [
      pendingProperty('camera_x'),
      pendingProperty('camera_y'),
      pendingProperty('camera_z'),
      pendingProperty('target_x'),
      pendingProperty('target_y'),
      pendingProperty('target_z'),
      pendingProperty('roll_angle'),
      pendingProperty('height'),
      pendingProperty('width'),
      pendingProperty('perspective'),
      pendingProperty('lens_length'),
      pendingProperty('field_of_view'),
    ],
  },
  {
    id: 'clipping',
    labelKey: 'named_views.group.clipping',
    rows: [
      pendingProperty('front_plane'),
      pendingProperty('back_plane'),
      pendingProperty('clipping'),
    ],
  },
];

/** A resolved property value: literal text, a catalog key, or a pending placeholder. */
export type NamedViewPropertyValue =
  | { readonly kind: 'text'; readonly text: string }
  | { readonly kind: 'key'; readonly key: string }
  | { readonly kind: 'pending' };

/** Resolve one property row from the real selection data; never invents values. */
export function namedViewPropertyValue(
  row: NamedViewPropertyRow,
  selection: NamedViewSelection,
  view: CadViewStatus | null,
  activeSpace: CadActiveSpace | null | undefined,
): NamedViewPropertyValue {
  if (row.valueKind === 'pending') return { kind: 'pending' };
  if (selection.kind === 'view' && view === null) return { kind: 'pending' };
  if (row.valueKind === 'name') {
    if (selection.kind === 'view' && view !== null) {
      return { kind: 'text', text: view.name };
    }
    return { kind: 'key', key: 'named_views.tree.current' };
  }
  if (row.valueKind === 'space') {
    if (selection.kind === 'view' && view !== null) {
      return { kind: 'key', key: namedViewSpaceKey(view.space) };
    }
    return { kind: 'key', key: namedViewSpaceKey(namedViewActiveSpace(activeSpace)) };
  }
  // Display type is only projected for saved rows; the active view exposes no
  // 2D/3D flag in `cad_status`.
  if (view === null) return { kind: 'pending' };
  return {
    kind: 'key',
    key: view.is3d ? 'named_views.kind.3d' : 'named_views.kind.2d',
  };
}

/** Which real/pending actions are enabled for the current selection. */
export interface NamedViewActionState {
  readonly setCurrent: boolean;
  readonly newView: boolean;
  readonly updateLayers: false;
  readonly editBoundaries: false;
  readonly delete: boolean;
  readonly apply: false;
  readonly help: false;
}

/**
 * Action enablement: Set Current and Delete need a saved view row (never the
 * Current row); New... only needs a ready document. Update Layers, Edit
 * Boundaries..., Apply and Help have no host model and stay disabled.
 */
export function namedViewActions(input: {
  readonly selection: NamedViewSelection;
  readonly hasDocument: boolean;
  readonly busy: boolean;
}): NamedViewActionState {
  const ready = input.hasDocument && !input.busy;
  const savedRow = input.selection.kind === 'view';
  return {
    setCurrent: ready && savedRow,
    newView: ready,
    updateLayers: false,
    editBoundaries: false,
    delete: ready && savedRow,
    apply: false,
    help: false,
  };
}

/** The New View / Shot Properties tab order. */
export const NEW_VIEW_TABS = [
  { id: 'view', labelKey: 'new_view.tab.view' },
  { id: 'shot', labelKey: 'new_view.tab.shot' },
] as const;

export type NewViewTabId = (typeof NEW_VIEW_TABS)[number]['id'];

/** Roving-tab keyboard steps for the New View / Shot Properties tablist. */
export function newViewTabStep(
  current: NewViewTabId,
  key: string,
): NewViewTabId | null {
  const index = NEW_VIEW_TABS.findIndex(item => item.id === current);
  if (index < 0) return null;
  if (key === 'ArrowRight') {
    return NEW_VIEW_TABS[(index + 1) % NEW_VIEW_TABS.length]?.id ?? null;
  }
  if (key === 'ArrowLeft') {
    return NEW_VIEW_TABS[(index - 1 + NEW_VIEW_TABS.length) % NEW_VIEW_TABS.length]?.id ?? null;
  }
  if (key === 'Home') return NEW_VIEW_TABS[0]?.id ?? null;
  if (key === 'End') return NEW_VIEW_TABS[NEW_VIEW_TABS.length - 1]?.id ?? null;
  return null;
}
