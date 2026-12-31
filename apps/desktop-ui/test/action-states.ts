// Split out of `named-views.test.ts` (piece 3) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  NAMED_VIEW_CURRENT,
  NAMED_VIEW_PROPERTY_GROUPS,
  NEW_VIEW_TABS,
  formatNamedViewNumber,
  isNamedViewsDialogCommand,
  namedViewActionCommand,
  namedViewActionDisabledReason,
  namedViewActionTransition,
  namedViewActions,
  namedViewActiveSpace,
  namedViewCurrentValueKey,
  namedViewDeleteCommand,
  namedViewFilter,
  namedViewFovText,
  namedViewNameErrorKey,
  namedViewPendingKey,
  namedViewPointText,
  namedViewPropertyValue,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSelected,
  namedViewSelectionIs,
  namedViewSelectionKey,
  namedViewSpaceKey,
  namedViewStoredRows,
  namedViewSuccessKey,
  namedViewTree,
  newViewTabStep,
  quoteNamedViewName,
} from '../src/cad/named-views.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

import { en, orthoRange, orthoView, orthoWorkPlane, perspView, rowByKey, views, zh } from "./bare-dialog-selector-args.ts";


test('action states enable only the real row actions and keep pending controls disabled', () => {
  const current = namedViewActions({ selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false });
  assert.deepEqual(current, {
    setCurrent: false, newView: true, updateLayers: false,
    editBoundaries: false, delete: false, apply: false, help: false,
  });
  const saved = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
  });
  assert.equal(saved.setCurrent, true);
  assert.equal(saved.delete, true);
  assert.equal(saved.newView, true);
  assert.equal(saved.updateLayers, false);
  assert.equal(saved.editBoundaries, false);
  assert.equal(saved.apply, false);
  assert.equal(saved.help, false);
  // A name that cannot be quoted disables every action that addresses the row.
  const unquotable = namedViewActions({
    selection: { kind: 'view', name: 'Plan "A"' }, hasDocument: true, busy: false,
  });
  assert.equal(unquotable.setCurrent, false);
  assert.equal(unquotable.delete, false);
  assert.equal(unquotable.apply, false);
  assert.equal(unquotable.newView, true);
  assert.equal(
    namedViewActionDisabledReason('setCurrent', {
      selection: { kind: 'view', name: 'Plan "A"' }, hasDocument: true, busy: false,
    }),
    'named_views.error.name_quote',
  );
  assert.equal(
    namedViewActionDisabledReason('delete', {
      selection: { kind: 'view', name: 'Plan' }, hasDocument: false, busy: false,
    }),
    'named_views.no_document',
  );
  assert.equal(
    namedViewActionDisabledReason('setCurrent', {
      selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false,
    }),
    'named_views.pending.current_row',
  );
  assert.equal(
    namedViewActionDisabledReason('apply', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.apply',
  );
  assert.equal(
    namedViewActionDisabledReason('apply', {
      selection: NAMED_VIEW_CURRENT, hasDocument: false, busy: true,
    }),
    'named_views.pending.apply',
  );
  assert.equal(
    namedViewActionDisabledReason('updateLayers', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.update_layers',
  );
  assert.equal(
    namedViewActionDisabledReason('editBoundaries', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.edit_boundaries',
  );
  assert.equal(
    namedViewActionDisabledReason('help', {
      selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
    }),
    'named_views.pending.help',
  );
  const noDocument = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: false, busy: false,
  });
  assert.equal(noDocument.setCurrent, false);
  assert.equal(noDocument.newView, false);
  assert.equal(noDocument.delete, false);
  assert.equal(noDocument.apply, false);
  const busy = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: true,
  });
  assert.equal(busy.setCurrent, false);
  assert.equal(busy.newView, false);
  assert.equal(busy.delete, false);
  assert.equal(busy.apply, false);
});

test('action transitions wait, succeed on fresh host status and report host words', () => {
  const baseStatus = {
    views: [
      { name: 'Plan', is3d: false, space: 'model' },
      { name: 'Plan A', is3d: false, space: 'model' },
    ],
    error: null,
  };
  const baseline = { status: baseStatus, statusError: '', commandResult: null };
  const accepted = (command: string) => ({ kind: 'accepted', command });
  const freshViews = (views: unknown[], error: string | null = null) => ({
    ...baseStatus,
    views,
    commandLog: ['VIEW'],
    error,
  });

  // Set Current (restore): accepted + fresh status with the row still present.
  assert.equal(
    namedViewActionTransition({
      action: 'restore',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views),
      commandResult: accepted('VIEW RESTORE "Plan"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'restore',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.unknown: there is no saved view named `Plan`'),
      commandResult: accepted('VIEW RESTORE "Plan"'),
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'view.unknown: there is no saved view named `Plan`' } },
  );
  // Delete: success is the fresh status no longer listing the row.
  assert.equal(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views.filter(view => view.name !== 'Plan')),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.name_required: refused'),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'view.name_required: refused' } },
  );
  assert.equal(
    namedViewActionTransition({
      action: 'delete',
      targetName: 'Plan',
      baseline,
      status: freshViews(baseStatus.views, 'view.name_required: refused'),
      commandResult: accepted('VIEW DELETE "Plan"'),
    }).kind,
    'failed',
  );
  // Save: success is the fresh status listing the new row; a queued refusal or
  // a local admission failure keeps the host's/command's own words.
  assert.equal(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: freshViews([...baseStatus.views, { name: 'Plan B', is3d: false, space: 'model' }]),
      commandResult: accepted('VIEW SAVE "Plan B"'),
    }).kind,
    'succeeded',
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: { kind: 'failed', error: 'host refused VIEW SAVE' },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'host refused VIEW SAVE' } },
  );
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: { kind: 'unsupported', command: 'VIEW SAVE "Plan B"', reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'command.unsupported', params: { command: 'VIEW SAVE "Plan B"' } },
    },
  );
  // Accepted but no fresh host status yet: keep waiting, never fake success.
  assert.deepEqual(
    namedViewActionTransition({
      action: 'save',
      targetName: 'Plan B',
      baseline,
      status: baseStatus,
      commandResult: accepted('VIEW SAVE "Plan B"'),
    }),
    { kind: 'wait' },
  );
  assert.equal(namedViewSuccessKey('restore'), 'named_views.notice.restored');
  assert.equal(namedViewSuccessKey('delete'), 'named_views.notice.deleted');
  assert.equal(namedViewSuccessKey('save'), 'named_views.notice.saved');
});

test('New View / Shot Properties tab order and roving keyboard steps', () => {
  assert.deepEqual(NEW_VIEW_TABS.map(tab => tab.id), ['view', 'shot']);
  assert.deepEqual(NEW_VIEW_TABS.map(tab => tab.labelKey), ['new_view.tab.view', 'new_view.tab.shot']);
  assert.equal(newViewTabStep('view', 'ArrowRight'), 'shot');
  assert.equal(newViewTabStep('shot', 'ArrowRight'), 'view');
  assert.equal(newViewTabStep('view', 'ArrowLeft'), 'shot');
  assert.equal(newViewTabStep('shot', 'ArrowLeft'), 'view');
  assert.equal(newViewTabStep('shot', 'Home'), 'view');
  assert.equal(newViewTabStep('view', 'End'), 'shot');
  assert.equal(newViewTabStep('view', 'Enter'), null);
});

test('View Manager layout, real vs pending controls and New dialog contract', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const model = await readModule('cad/named-views.ts');
  const hook = await readModule('cad/use-named-view-actions.ts');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('viewsOf(shell.status)'));
  assert.ok(dialog.includes("activeSpaceOf(shell.status)"));
  assert.ok(hook.includes('useNamedViewActionController'));
  assert.ok(hook.includes('shell.submitCommand(command)'));
  assert.ok(hook.includes('namedViewActionTransition'));
  assert.ok(dialog.includes('useNamedViewActionController()'));
  assert.ok(dialog.includes("controller.submit('restore', view.name)"));
  assert.ok(dialog.includes("controller.submit('delete', target)"));
  assert.ok(model.includes('VIEW SAVE ${quoted}'));
  assert.ok(model.includes('VIEW RESTORE ${quoted}'));
  assert.ok(model.includes('VIEW DELETE ${quoted}'));
  assert.ok(dialog.includes("t('named_views.delete_confirm', { name: confirmDelete })"));
  assert.ok(dialog.includes("import './named-views.css'"));
  assert.ok(dialog.includes("t('named_views.title')"));
  assert.ok(dialog.includes("t('named_views.current_view_label')"));
  assert.ok(dialog.includes('NAMED_VIEW_PROPERTY_GROUPS'));
  assert.ok(dialog.includes("t('named_views.column.view')"));
  assert.ok(dialog.includes("t('named_views.column.value')"));
  assert.ok(dialog.includes('data-property-group={group.id}'));
  assert.ok(dialog.includes('data-pending="true"'));
  // Official shell: no search filter, hint, row badges, stored-data group,
  // bottom save form or immediate-apply note.
  assert.equal(dialog.includes('type="search"'), false);
  assert.equal(dialog.includes('named-views__filter'), false);
  assert.equal(dialog.includes('named_views.search_label'), false);
  assert.equal(dialog.includes('named_views.hint'), false);
  assert.equal(dialog.includes('named-views__badge'), false);
  assert.equal(dialog.includes('namedViewStoredRows'), false);
  assert.equal(dialog.includes('named_views.stored.title'), false);
  assert.equal(dialog.includes('named_views.stored.select_view'), false);
  assert.equal(dialog.includes('data-property-group="stored"'), false);
  assert.equal(dialog.includes('data-stored-property'), false);
  assert.equal(dialog.includes('named-views__save'), false);
  assert.equal(dialog.includes('named_views.name_label'), false);
  assert.equal(dialog.includes("t('named_views.save')"), false);
  assert.equal(dialog.includes('named-views__instant'), false);
  assert.equal(dialog.includes('named_views.ok_note'), false);
  assert.equal(dialog.includes("controller.submit('save', draft)"), false);
  assert.ok(dialog.includes('<fieldset className="named-views__views">'));
  assert.ok(dialog.includes("t(tree.labelKey)"));
  assert.ok(dialog.includes('namedViewPendingKey(value.reason)'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'named_views.no_document')"));
  assert.ok(dialog.includes('propertyValueText(value, t)'));
  // No-view and command-failure states stay explicit (empty tree note, error alert).
  assert.ok(dialog.includes("t('named_views.tree.empty')"));
  assert.ok(dialog.includes('named_views.error.failed'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="tree"'));
  assert.ok(dialog.includes('role="treeitem"'));
  assert.ok(dialog.includes('trapTabKey(event, dialogRef.current)'));
  assert.ok(dialog.includes("restoreFocus(restore)"));
  assert.ok(dialog.includes('currentRowRef.current?.focus'));

  // Official action column order: Set Current, New..., Update Layers, Edit Boundaries..., Delete.
  const actionLabels = [
    "t('named_views.set_current')",
    "t('named_views.new')",
    "t('named_views.update_layers')",
    "t('named_views.edit_boundaries')",
    "t('named_views.delete')",
  ];
  const actionIndexes = actionLabels.map(label => dialog.indexOf(label));
  for (const index of actionIndexes) assert.ok(index >= 0);
  for (let i = 1; i < actionIndexes.length; i += 1) {
    assert.ok(actionIndexes[i - 1] < actionIndexes[i], actionLabels[i]);
  }
  // Real actions use their computed enablement; pending actions carry disabled + data-pending.
  assert.ok(dialog.includes('disabled={!actions.setCurrent}'));
  assert.ok(dialog.includes('disabled={!actions.newView}'));
  assert.ok(dialog.includes('disabled={!actions.delete}'));
  assert.ok(dialog.includes('setConfirmDelete(selection.name)'));
  assert.ok(dialog.includes('onClick={deleteSelected}'));
  assert.ok(dialog.includes('onClick={restoreSelected}'));
  assert.ok(dialog.includes('title={t(\'named_views.pending.update_layers\')}'));
  assert.ok(dialog.includes('title={t(\'named_views.pending.edit_boundaries\')}'));

  // Footer order and semantics: OK / Cancel close, Apply is disabled pending
  // (no editable properties) and Help is pending.
  const footerStart = dialog.indexOf('<footer className="named-views__footer">');
  assert.ok(footerStart >= 0);
  const footer = dialog.slice(footerStart, dialog.indexOf('</footer>', footerStart));
  const footerLabels = [
    "t('dialog.options.ok')",
    "t('dialog.options.cancel')",
    "t('dialog.options.apply')",
    "t('dialog.options.help')",
  ];
  const footerIndexes = footerLabels.map(label => footer.indexOf(label));
  for (const index of footerIndexes) assert.ok(index >= 0);
  for (let i = 1; i < footerIndexes.length; i += 1) {
    assert.ok(footerIndexes[i - 1] < footerIndexes[i], footerLabels[i]);
  }
  assert.ok(footer.includes("title={t('named_views.pending.apply')}"));
  assert.equal(footer.includes('disabled={!actions.apply}'), false);
  assert.equal(footer.includes('onClick={restoreSelected}'), false);
  assert.ok(dialog.includes("t('named_views.pending.apply')"));
  assert.equal(dialog.includes('named_views.apply_pending'), false);
  assert.ok(dialog.includes('role="status"'));
  assert.ok(footer.includes("title={t('named_views.pending.help')}"));
  assert.equal(dialog.includes('dialog.options.help_pending'), false);

  // Size and shell CSS stay close to the official 587×388 manager.
  const css = await readModule('components/named-views.css');
  assert.ok(css.includes('width: min(587px, calc(100vw - 32px))'));
  assert.ok(css.includes('height: auto;'));
  assert.ok(css.includes('max-height: min(388px, calc(100vh - 32px))'));
  assert.equal(css.includes('.named-views__hint'), false);
  assert.equal(css.includes('.named-views__filter'), false);
  assert.equal(css.includes('.named-views__badge'), false);
  assert.equal(css.includes('.named-views__save'), false);
  assert.equal(css.includes('.named-views__instant'), false);
  assert.ok(css.includes('.named-views__views'));

  // New View / Shot Properties shell.
  const newStart = dialog.indexOf('export function NewViewDialog');
  assert.ok(newStart > 0);
  const newDialog = dialog.slice(newStart);
  assert.ok(newDialog.includes('createPortal('));
  assert.ok(newDialog.includes('role="dialog"'));
  assert.ok(newDialog.includes('aria-modal="true"'));
  assert.ok(newDialog.includes("t('new_view.title')"));
  assert.ok(newDialog.includes("t('new_view.name_label')"));
  assert.ok(newDialog.includes("t('new_view.category_label')"));
  assert.ok(newDialog.includes("t('new_view.type_label')"));
  assert.ok(newDialog.includes("t('new_view.boundary')"));
  assert.ok(newDialog.includes("t('new_view.boundary_current')"));
  assert.ok(newDialog.includes("t('new_view.boundary_window')"));
  assert.ok(newDialog.includes("t('new_view.boundary_pick')"));
  assert.ok(newDialog.includes('NEW_VIEW_TABS.map'));
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(newDialog.includes("t('new_view.save_layer_snapshot')"));
  assert.ok(newDialog.includes("t('new_view.ucs_label')"));
  assert.ok(newDialog.includes("t('new_view.live_section_label')"));
  assert.ok(newDialog.includes("t('new_view.visual_style_label')"));
  assert.ok(newDialog.includes("t('new_view.background')"));
  assert.ok(newDialog.includes("t('new_view.save_sun_properties')"));
  assert.ok(newDialog.includes("t('new_view.current_override')"));
  assert.ok(newDialog.includes("t('new_view.pending')"));
  assert.ok(newDialog.includes("t('new_view.pending_control')"));
  assert.ok(newDialog.includes("t('new_view.shot_pending')"));
  assert.ok(newDialog.includes("t('new_view.name_note')"));
  assert.ok(newDialog.includes("t('named_views.pending.help')"));
  assert.equal(newDialog.includes('dialog.options.help_pending'), false);
  assert.equal(newDialog.includes('new_view.ok_pending'), false);
  assert.ok(newDialog.includes('disabled'));
  assert.ok(newDialog.includes('data-pending="true"'));
  assert.ok(newDialog.includes('nameRef.current?.focus'));
  assert.ok(newDialog.includes('newViewTabStep(current, event.key)'));
  assert.ok(newDialog.includes("controller.submit('save', name)"));
  assert.equal(newDialog.includes('submitCommand'), false, 'New dialog submits through the controller');
  // The name input is the only editable control; it is only busy-disabled.
  const nameInput = newDialog.match(/<input[^>]*id="new-view-name"[^>]*>/)?.[0] ?? '';
  assert.ok(nameInput.length > 0);
  assert.ok(nameInput.includes('disabled={busy}'));

  // User-visible copy and source carry no reference product name, no pending CJK.
  assert.equal(/autocad/i.test(dialog), false, 'no product name in dialog source');
  assert.equal(/autocad/i.test(model), false, 'no product name in model source');
  assert.equal(/autocad/i.test(hook), false, 'no product name in controller source');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');

  const surfaces = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(surfaces.includes("import { NamedViewsDialog } from './NamedViewsDialog.tsx'"));
  assert.ok(surfaces.includes('{state.namedViews ? <NamedViewsDialog onClose={closeNamedViews} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openNamedViews,'));
  assert.ok(app.includes('openQuickSelect,'));
  assert.ok(app.includes('openResources:'));
});
