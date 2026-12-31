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
import { CONTROL, NAMED_VIEW_CURRENT, NAMED_VIEW_PROPERTY_GROUPS, NAMED_VIEW_STORED_FIELDS, QUOTE, finiteNumber, formatNamedViewNumber, isNamedViewsDialogCommand, namedViewActionCommand, namedViewActiveSpace, namedViewCurrentValueKey, namedViewDeleteCommand, namedViewFilter, namedViewFovText, namedViewNameErrorKey, namedViewPendingKey, namedViewPointText, namedViewPropertyValue, namedViewRestoreCommand, namedViewSaveCommand, namedViewSelected, namedViewSelectionIs, namedViewSelectionKey, namedViewSpaceKey, namedViewTree, pending, pendingProperty, quoteNamedViewName, storedPointValue, storedRangeNumber } from "./dialog-command.ts";
import type { NamedViewActionKind, NamedViewPendingReason, NamedViewPropertyGroup, NamedViewPropertyRow, NamedViewPropertyValue, NamedViewPropertyValueKind, NamedViewSelection, NamedViewStoredRow, NamedViewTreeGroup, NamedViewTreeGroupId, NamedViewTreeModel } from "./dialog-command.ts";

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
    readonly loading?: boolean;
  },
): string | null {
  if (action === 'updateLayers') return 'named_views.pending.update_layers';
  if (action === 'editBoundaries') return 'named_views.pending.edit_boundaries';
  if (action === 'apply') return 'named_views.pending.apply';
  if (action === 'help') return 'named_views.pending.help';
  if (input.busy) return 'named_views.pending.busy';
  if (!input.hasDocument) {
    return input.loading === true ? 'field.loading' : 'named_views.no_document';
  }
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
export { NAMED_VIEW_CURRENT, NAMED_VIEW_PROPERTY_GROUPS, formatNamedViewNumber, isNamedViewsDialogCommand, namedViewActionCommand, namedViewActiveSpace, namedViewCurrentValueKey, namedViewDeleteCommand, namedViewFilter, namedViewFovText, namedViewNameErrorKey, namedViewPendingKey, namedViewPointText, namedViewPropertyValue, namedViewRestoreCommand, namedViewSaveCommand, namedViewSelected, namedViewSelectionIs, namedViewSelectionKey, namedViewSpaceKey, namedViewTree, quoteNamedViewName } from "./dialog-command.ts";
export type { NamedViewActionKind, NamedViewPendingReason, NamedViewPropertyGroup, NamedViewPropertyRow, NamedViewPropertyValue, NamedViewPropertyValueKind, NamedViewSelection, NamedViewStoredRow, NamedViewTreeGroup, NamedViewTreeGroupId, NamedViewTreeModel } from "./dialog-command.ts";
