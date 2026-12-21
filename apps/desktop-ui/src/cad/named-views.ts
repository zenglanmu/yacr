// View Manager dialog model (pure data + the bare `VIEW` selector match).
//
// The bare `VIEW` command opens the View Manager, while its quoted argument
// forms (`VIEW SAVE/RESTORE/DELETE "<name>"`) are the actual host writes. This
// module keeps the dialog's local grammar, tree grouping, property
// placeholders, button states and command-result transitions DOM-free so the
// Node contract tests can drive them directly; the host remains the authority
// for duplicates, caps, quoting and view restoration.
import type {
  CadActiveSpace,
  CadStatus,
  CadViewCameraStatus,
  CadViewRange,
  CadViewStatus,
  CadViewWorkPlaneStatus,
} from './cad-status.ts';
import type { CadCommandResult } from './cad-command.ts';

/** Control characters (and double quotes) a command-line view name cannot carry. */
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;
const QUOTE = '"';

/** Whether typed text is the bare `VIEW` selector (never `VIEW SAVE …`). */
export function isNamedViewsDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'VIEW';
}

/** Local validation key for a view name, or `null` when it can be quoted/sent. */
export function namedViewNameErrorKey(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'named_views.error.name_required';
  if (CONTROL.test(name)) return 'named_views.error.name_invalid';
  // The host's quote-aware tokenizer has no escape sequence, so a name with a
  // double quote cannot be sent as one unambiguous quoted token.
  if (name.includes(QUOTE)) return 'named_views.error.name_quote';
  return null;
}

/** `"<name>"` for the host's quoted `VIEW` grammar, or `null` when unquotable. */
export function quoteNamedViewName(rawName: unknown): string | null {
  if (namedViewNameErrorKey(rawName) !== null) return null;
  return `"${String(rawName ?? '').trim()}"`;
}

/** `VIEW SAVE "<name>"` for the current display, or `null` for an invalid name. */
export function namedViewSaveCommand(rawName: unknown): string | null {
  const quoted = quoteNamedViewName(rawName);
  return quoted === null ? null : `VIEW SAVE ${quoted}`;
}

/** `VIEW RESTORE "<name>"` for one stored view row, or `null` when unquotable. */
export function namedViewRestoreCommand(name: unknown): string | null {
  const quoted = quoteNamedViewName(name);
  return quoted === null ? null : `VIEW RESTORE ${quoted}`;
}

/** `VIEW DELETE "<name>"` for one stored view row, or `null` when unquotable. */
export function namedViewDeleteCommand(name: unknown): string | null {
  const quoted = quoteNamedViewName(name);
  return quoted === null ? null : `VIEW DELETE ${quoted}`;
}

/** The real row actions the dialog can dispatch as `VIEW` commands. */
export type NamedViewActionKind = 'restore' | 'delete' | 'save';

/** The exact host line for one dialog action, or `null` when the name is unusable. */
export function namedViewActionCommand(
  action: NamedViewActionKind,
  rawName: unknown,
): string | null {
  if (action === 'restore') return namedViewRestoreCommand(rawName);
  if (action === 'delete') return namedViewDeleteCommand(rawName);
  return namedViewSaveCommand(rawName);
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

/** Why a property row has no value right now. */
export type NamedViewPendingReason = 'not_stored' | 'not_projected' | 'not_applicable';

/** One property row's value source. Pending rows are disabled placeholders. */
export type NamedViewPropertyValueKind =
  | 'name'
  | 'space'
  | 'type'
  | 'camera_x'
  | 'camera_y'
  | 'camera_z'
  | 'target_x'
  | 'target_y'
  | 'target_z'
  | 'perspective'
  | 'field_of_view'
  | 'pending';

export interface NamedViewPropertyRow {
  readonly key: string;
  readonly labelKey: string;
  readonly valueKind: NamedViewPropertyValueKind;
  /** Pending rows only: whether the field is absent from the stored view or just unprojected. */
  readonly pendingReason?: NamedViewPendingReason;
}

export interface NamedViewPropertyGroup {
  readonly id: 'general' | 'animation' | 'view' | 'clipping';
  readonly labelKey: string;
  readonly rows: readonly NamedViewPropertyRow[];
}

function pendingProperty(
  key: string,
  reason: NamedViewPendingReason = 'not_stored',
): NamedViewPropertyRow {
  return {
    key,
    labelKey: `named_views.prop.${key}`,
    valueKind: 'pending',
    pendingReason: reason,
  };
}

/**
 * The advertised 50-row property layout. Name / Space / Display type are real
 * projections of the host's `views[]` state, and the stored camera's eye and
 * target plus its projection kind and perspective FOV are read back from the
 * same row when the host projects them. Every other official General,
 * Animation, View and Clipping field has no stored field in the saved-view
 * model (height/width, lens length, animation, clipping, layer snapshot, …) and
 * stays a disabled placeholder that says so, never a fabricated value.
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
      { key: 'camera_x', labelKey: 'named_views.prop.camera_x', valueKind: 'camera_x' },
      { key: 'camera_y', labelKey: 'named_views.prop.camera_y', valueKind: 'camera_y' },
      { key: 'camera_z', labelKey: 'named_views.prop.camera_z', valueKind: 'camera_z' },
      { key: 'target_x', labelKey: 'named_views.prop.target_x', valueKind: 'target_x' },
      { key: 'target_y', labelKey: 'named_views.prop.target_y', valueKind: 'target_y' },
      { key: 'target_z', labelKey: 'named_views.prop.target_z', valueKind: 'target_z' },
      pendingProperty('roll_angle'),
      pendingProperty('height'),
      pendingProperty('width'),
      { key: 'perspective', labelKey: 'named_views.prop.perspective', valueKind: 'perspective' },
      pendingProperty('lens_length'),
      { key: 'field_of_view', labelKey: 'named_views.prop.field_of_view', valueKind: 'field_of_view' },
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
  | { readonly kind: 'pending'; readonly reason: NamedViewPendingReason };

/** The catalog key explaining why a row is pending. */
export function namedViewPendingKey(reason: NamedViewPendingReason): string {
  if (reason === 'not_projected') return 'named_views.pending.not_projected';
  if (reason === 'not_applicable') return 'named_views.pending.not_applicable';
  return 'named_views.pending.not_stored';
}

function finiteNumber(value: number | undefined | null): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

/** Display-only number formatting: rounds to 4 decimals and never prints `-0`. */
export function formatNamedViewNumber(value: number): string {
  if (!Number.isFinite(value)) return '—';
  const rounded = Math.round(value * 10000) / 10000;
  return String(Object.is(rounded, -0) ? 0 : rounded);
}

/** Display one stored world point/axis as `(x, y, z)`. */
export function namedViewPointText(point: readonly number[]): string {
  return `(${formatNamedViewNumber(point[0] ?? Number.NaN)}, `
    + `${formatNamedViewNumber(point[1] ?? Number.NaN)}, `
    + `${formatNamedViewNumber(point[2] ?? Number.NaN)})`;
}

/** Display a stored vertical FOV (radians) in degrees. */
export function namedViewFovText(radians: number): string {
  return `${formatNamedViewNumber((radians * 180) / Math.PI)}°`;
}

function pending(reason: NamedViewPendingReason): NamedViewPropertyValue {
  return { kind: 'pending', reason };
}

/** Resolve one property row from the real selection data; never invents values. */
export function namedViewPropertyValue(
  row: NamedViewPropertyRow,
  selection: NamedViewSelection,
  view: CadViewStatus | null,
  activeSpace: CadActiveSpace | null | undefined,
): NamedViewPropertyValue {
  if (row.valueKind === 'pending') {
    return pending(row.pendingReason ?? 'not_stored');
  }
  if (selection.kind === 'view' && view === null) return pending('not_projected');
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
  if (row.valueKind === 'type') {
    if (selection.kind !== 'view' || view === null) return pending('not_projected');
    return {
      kind: 'key',
      key: view.is3d ? 'named_views.kind.3d' : 'named_views.kind.2d',
    };
  }
  const camera = selection.kind === 'view' && view !== null ? view.camera ?? null : null;
  if (camera === null) return pending('not_projected');
  if (
    row.valueKind === 'camera_x' || row.valueKind === 'camera_y' || row.valueKind === 'camera_z'
    || row.valueKind === 'target_x' || row.valueKind === 'target_y' || row.valueKind === 'target_z'
  ) {
    const vector = row.valueKind.startsWith('camera_') ? camera.eye : camera.target;
    const axis = row.valueKind.endsWith('_x') ? 0 : row.valueKind.endsWith('_y') ? 1 : 2;
    const value = vector[axis];
    if (!finiteNumber(value)) return pending('not_projected');
    return { kind: 'text', text: formatNamedViewNumber(value) };
  }
  if (row.valueKind === 'perspective') {
    return {
      kind: 'key',
      key: camera.projection === 'perspective'
        ? 'named_views.value.yes'
        : 'named_views.value.no',
    };
  }
  // Field of View is stored only for a perspective camera (radians -> degrees for display).
  if (camera.projection !== 'perspective') return pending('not_applicable');
  const fov = camera.perspectiveFovRadians;
  if (!finiteNumber(fov) || fov <= 0) return pending('not_projected');
  return { kind: 'text', text: namedViewFovText(fov) };
}

/** One read-only stored-view row (`cad_status.views[].camera/workPlane/viewRange`). */
export interface NamedViewStoredRow {
  readonly key: string;
  readonly labelKey: string;
  readonly value: NamedViewPropertyValue;
}

const NAMED_VIEW_STORED_FIELDS = [
  { key: 'camera_up', labelKey: 'named_views.stored.camera_up' },
  { key: 'projection', labelKey: 'named_views.stored.projection' },
  { key: 'ortho_scale', labelKey: 'named_views.stored.ortho_scale' },
  { key: 'perspective_fov', labelKey: 'named_views.stored.perspective_fov' },
  { key: 'work_plane_origin', labelKey: 'named_views.stored.work_plane_origin' },
  { key: 'work_plane_u', labelKey: 'named_views.stored.work_plane_u' },
  { key: 'work_plane_v', labelKey: 'named_views.stored.work_plane_v' },
  { key: 'view_range_top', labelKey: 'named_views.stored.view_range_top' },
  { key: 'view_range_cut', labelKey: 'named_views.stored.view_range_cut' },
  { key: 'view_range_bottom', labelKey: 'named_views.stored.view_range_bottom' },
  { key: 'view_range_depth', labelKey: 'named_views.stored.view_range_depth' },
  { key: 'view_range_crop', labelKey: 'named_views.stored.view_range_crop' },
] as const;

function storedPointValue(
  point: readonly [number, number, number] | undefined,
): NamedViewPropertyValue {
  if (point === undefined || !point.every(entry => finiteNumber(entry))) {
    return pending('not_projected');
  }
  return { kind: 'text', text: namedViewPointText(point) };
}

function storedRangeNumber(
  range: CadViewRange | null,
  field: 'top' | 'cut' | 'bottom' | 'depth',
): NamedViewPropertyValue {
  if (range === null) return pending('not_projected');
  const value = range[field];
  if (!finiteNumber(value)) return pending('not_projected');
  return { kind: 'text', text: formatNamedViewNumber(value) };
}

function storedValue(
  key: (typeof NAMED_VIEW_STORED_FIELDS)[number]['key'],
  camera: CadViewCameraStatus | null,
  plane: CadViewWorkPlaneStatus | null,
  range: CadViewRange | null,
): NamedViewPropertyValue {
  switch (key) {
    case 'camera_up':
      return camera === null ? pending('not_projected') : storedPointValue(camera.up);
    case 'projection':
      if (camera === null) return pending('not_projected');
      return {
        kind: 'key',
        key: camera.projection === 'perspective'
          ? 'named_views.projection.perspective'
          : 'named_views.projection.orthographic',
      };
    case 'ortho_scale': {
      if (camera === null) return pending('not_projected');
      if (camera.projection !== 'orthographic') return pending('not_applicable');
      const scale = camera.orthoScale;
      if (!finiteNumber(scale) || scale <= 0) return pending('not_projected');
      return { kind: 'text', text: formatNamedViewNumber(scale) };
    }
    case 'perspective_fov': {
      if (camera === null) return pending('not_projected');
      if (camera.projection !== 'perspective') return pending('not_applicable');
      const fov = camera.perspectiveFovRadians;
      if (!finiteNumber(fov) || fov <= 0) return pending('not_projected');
      return { kind: 'text', text: formatNamedViewNumber(fov) };
    }
    case 'work_plane_origin':
      return plane === null ? pending('not_projected') : storedPointValue(plane.origin);
    case 'work_plane_u':
      return plane === null ? pending('not_projected') : storedPointValue(plane.u);
    case 'work_plane_v':
      return plane === null ? pending('not_projected') : storedPointValue(plane.v);
    case 'view_range_top':
      return storedRangeNumber(range, 'top');
    case 'view_range_cut':
      return storedRangeNumber(range, 'cut');
    case 'view_range_bottom':
      return storedRangeNumber(range, 'bottom');
    case 'view_range_depth':
      return storedRangeNumber(range, 'depth');
    case 'view_range_crop': {
      if (range === null) return pending('not_projected');
      const crop = range.crop ?? null;
      if (crop === null) return { kind: 'key', key: 'named_views.value.none' };
      const { minX, minY, maxX, maxY } = crop;
      if (!finiteNumber(minX) || !finiteNumber(minY)
        || !finiteNumber(maxX) || !finiteNumber(maxY)) {
        return pending('not_projected');
      }
      return {
        kind: 'text',
        text: `(${formatNamedViewNumber(minX)}, ${formatNamedViewNumber(minY)}) - `
          + `(${formatNamedViewNumber(maxX)}, ${formatNamedViewNumber(maxY)})`,
      };
    }
  }
}

/**
 * The read-only stored camera/work-plane/view-range rows of one saved view.
 * Absent blocks are reported as pending (`not_projected`) instead of defaulted;
 * an orthographic camera marks the perspective FOV as `not_applicable` and a
 * perspective camera marks the orthographic scale the same way.
 */
export function namedViewStoredRows(view: CadViewStatus): readonly NamedViewStoredRow[] {
  const camera = view.camera ?? null;
  const plane = view.workPlane ?? null;
  const range = view.viewRange ?? null;
  return NAMED_VIEW_STORED_FIELDS.map(field => ({
    key: field.key,
    labelKey: field.labelKey,
    value: storedValue(field.key, camera, plane, range),
  }));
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

/** Every dialog action id the disabled-reason helper answers for. */
export type NamedViewActionId =
  | 'setCurrent'
  | 'newView'
  | 'updateLayers'
  | 'editBoundaries'
  | 'delete'
  | 'apply'
  | 'help';

/**
 * Action enablement: Set Current and Delete need a saved view row whose name
 * can be quoted (never the Current row); New... only needs a ready document.
 * Update Layers, Edit Boundaries..., Apply and Help have no host model and
 * stay disabled (Apply has no editable property changes to apply).
 */
export function namedViewActions(input: {
  readonly selection: NamedViewSelection;
  readonly hasDocument: boolean;
  readonly busy: boolean;
}): NamedViewActionState {
  const ready = input.hasDocument && !input.busy;
  const savedRow = input.selection.kind === 'view'
    && quoteNamedViewName(input.selection.name) !== null;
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

/** The catalog key explaining why an action is disabled, or `null` when usable. */
export function namedViewActionDisabledReason(
  action: NamedViewActionId,
  input: {
    readonly selection: NamedViewSelection;
    readonly hasDocument: boolean;
    readonly busy: boolean;
  },
): string | null {
  if (action === 'updateLayers') return 'named_views.pending.update_layers';
  if (action === 'editBoundaries') return 'named_views.pending.edit_boundaries';
  if (action === 'apply') return 'named_views.pending.apply';
  if (action === 'help') return 'dialog.options.help_pending';
  if (input.busy) return 'named_views.pending.busy';
  if (!input.hasDocument) return 'named_views.no_document';
  if (action === 'newView') return null;
  if (input.selection.kind !== 'view') {
    return action === 'setCurrent'
      ? 'named_views.pending.current_row'
      : 'named_views.pending.select_view';
  }
  return namedViewNameErrorKey(input.selection.name);
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type NamedViewActionFailure =
  | { readonly kind: 'host'; readonly detail: string }
  | {
    readonly kind: 'local';
    readonly key: string;
    readonly params: Readonly<Record<string, string>>;
  };

/** What the host showed when the submit started (for change comparison). */
export interface NamedViewActionBaseline {
  readonly status: Partial<CadStatus> | null | undefined;
  readonly statusError: string;
  readonly commandResult: CadCommandResult | null;
}

/** What the next host update means for one in-flight View Manager action. */
export type NamedViewActionTransition =
  | { readonly kind: 'wait' }
  | { readonly kind: 'succeeded' }
  | { readonly kind: 'failed'; readonly failure: NamedViewActionFailure };

function statusErrorOf(status: Partial<CadStatus> | null | undefined): string {
  const error = status?.error;
  return typeof error === 'string' ? error : '';
}

function actionSucceeded(
  action: NamedViewActionKind,
  targetName: string,
  status: Partial<CadStatus> | null | undefined,
): boolean {
  const views = status?.views ?? [];
  if (action === 'delete') return !views.some(view => view.name === targetName);
  // Save and restore both need the row to exist in the freshly read status.
  return views.some(view => view.name === targetName);
}

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * A host-side refusal (a queued command that failed, an admission failure, or
 * a new `cad_status.error`) is reported with the host's own words; success is
 * only reported from this command's accepted answer plus a fresh status that
 * shows the saved row added / removed (restore keeps the row and the refreshed
 * camera/space). While neither is visible the controller keeps waiting.
 */
export function namedViewActionTransition(input: {
  readonly action: NamedViewActionKind;
  readonly targetName: string;
  readonly baseline: NamedViewActionBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): NamedViewActionTransition {
  const { action, targetName, baseline, status, commandResult } = input;
  const freshResult = commandResult !== null && commandResult !== baseline.commandResult
    ? commandResult
    : null;
  let accepted = false;
  if (freshResult !== null) {
    if (freshResult.kind === 'failed') {
      if (freshResult.reasonKey) {
        return {
          kind: 'failed',
          failure: {
            kind: 'local',
            key: freshResult.reasonKey,
            params: { command: freshResult.command ?? '' },
          },
        };
      }
      return { kind: 'failed', failure: { kind: 'host', detail: freshResult.error } };
    }
    if (freshResult.kind === 'unsupported') {
      return {
        kind: 'failed',
        failure: {
          kind: 'local',
          key: freshResult.reasonKey ?? 'command.unsupported',
          params: { command: freshResult.command },
        },
      };
    }
    if (freshResult.kind === 'blocked') {
      return {
        kind: 'failed',
        failure: {
          kind: 'local',
          key: freshResult.messageKey,
          params: { command: freshResult.command },
        },
      };
    }
    accepted = freshResult.kind === 'accepted';
  }
  if (freshResult !== null && status !== baseline.status) {
    const error = statusErrorOf(status);
    if (error !== '' && (error !== baseline.statusError || accepted)) {
      return { kind: 'failed', failure: { kind: 'host', detail: error } };
    }
    if (accepted && actionSucceeded(action, targetName, status)) {
      return { kind: 'succeeded' };
    }
  }
  return { kind: 'wait' };
}

/** The catalog key for the success notice of one completed action. */
export function namedViewSuccessKey(action: NamedViewActionKind): string {
  if (action === 'restore') return 'named_views.notice.restored';
  if (action === 'delete') return 'named_views.notice.deleted';
  return 'named_views.notice.saved';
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
