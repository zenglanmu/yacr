// Layer States Manager contract: wire normalisation, typed LAYERSTATE command
// builders, the official action/property specs, the real `Update` read-back
// check, the Edit Layer State shell and the dialog/toolbar integration read as
// source (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_STATES_COMMAND,
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  LAYERSTATE_COMMAND,
  confirmLayerStateExportStatus,
  confirmLayerStateImport,
  confirmLayerStateImportStatus,
  confirmLayerStateUpdate,
  findLayerStateRow,
  isLayerStateError,
  layerStateExportCommand,
  layerStateImportCommand,
  layerStateCommand,
  parseLayerStateFileStatus,
  parseLayerStatesAnswer,
  updateLayerStateCommand,
} from '../src/layers/layer-states.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the host answer normalises rows, drops unusable rows and keeps the cap honest', () => {
  assert.equal(LAYER_STATES_COMMAND, 'cad_layer_states');
  const answer = parseLayerStatesAnswer({
    states: [
      { name: 'Plan A', layerCount: 5 },
      { name: 'Plan B', layerCount: 0 },
      { name: '  Plan C  ', layerCount: 3 },
      { name: 'Plan A', layerCount: 9 },
      { name: '', layerCount: 2 },
      { name: 'Bad count', layerCount: -1 },
      { name: 'NaN count', layerCount: Number.NaN },
      { layerCount: 2 },
      'not-a-row',
    ],
    cap: 32,
  });
  assert.deepEqual(answer.states, [
    { name: 'Plan A', layerCount: 5 },
    { name: 'Plan B', layerCount: 0 },
    { name: 'Plan C', layerCount: 3 },
  ]);
  assert.equal(answer.cap, 32);
  // Malformed/absent answers never invent a state or cap.
  assert.deepEqual(parseLayerStatesAnswer(null), { states: [], cap: 0 });
  assert.deepEqual(parseLayerStatesAnswer({ states: 'x', cap: -1 }), { states: [], cap: 0 });
});

test('LAYERSTATE lines trim names, preserve spaces and refuse empty/control names', () => {
  assert.equal(LAYERSTATE_COMMAND, 'LAYERSTATE');
  assert.equal(layerStateCommand('save', '  Plan A  '), 'LAYERSTATE SAVE Plan A');
  assert.equal(layerStateCommand('restore', 'Plan A'), 'LAYERSTATE RESTORE Plan A');
  assert.equal(layerStateCommand('delete', 'Plan B'), 'LAYERSTATE DELETE Plan B');
  for (const bad of ['', '   ', '\n', 'A\nB', 'A\tB', null, undefined, 42, {}]) {
    assert.equal(layerStateCommand('save', bad), null, String(bad));
  }
  // A name is passed verbatim (the host parser takes the trimmed remainder).
  assert.equal(layerStateCommand('save', 'A B'), 'LAYERSTATE SAVE A B');
});

test('only layer-state host reasons are treated as dialog errors', () => {
  assert.equal(isLayerStateError('layerstate.unknown_name: no named layer state is called X'), true);
  assert.equal(isLayerStateError('layerstate.dangling_layer: ...'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerStates'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerstate-export ...'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerstate-import ...'), true);
  assert.equal(isLayerStateError('layerstate.exported: {"name":"A","path":"/x.las","bytes":3}'), false);
  assert.equal(isLayerStateError('layerstate.imported: {"name":"A","path":"/x.las","replace":false}'), false);
  assert.equal(isLayerStateError('layer.in_use: ...'), false);
  assert.equal(isLayerStateError(''), false);
  assert.equal(isLayerStateError(null), false);
});

test('the manager lists the official buttons in order and marks real, shell and pending entries', () => {
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => action.id),
    ['new', 'update', 'edit', 'rename', 'delete', 'import', 'export'],
  );
  // English labels are the recorded official screenshot/Help wording verbatim.
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => en[action.labelKey]),
    ['New...', 'Update', 'Edit...', 'Rename', 'Delete', 'Import...', 'Export...'],
  );
  // New... / Update / Delete / Import... / Export... dispatch real host work;
  // Edit... opens the honest read-only shell; Rename stays pending.
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'real').map(action => action.id),
    ['new', 'update', 'delete', 'import', 'export'],
  );
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'shell').map(action => action.id),
    ['edit'],
  );
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'pending').map(action => action.id),
    ['rename'],
  );
  for (const action of LAYER_STATE_MANAGER_ACTIONS) {
    assert.ok(zh[action.labelKey]?.trim(), `zh label ${action.labelKey}`);
    assert.ok(en[action.labelKey]?.trim(), `en label ${action.labelKey}`);
    assert.equal(action.real, undefined, `${action.id} carries no stale boolean`);
    if (action.kind === 'real') {
      assert.equal(action.pendingKey, null, action.id);
    } else {
      assert.equal(typeof action.pendingKey, 'string', action.id);
      assert.ok(zh[action.pendingKey]?.trim(), `zh pending ${action.pendingKey}`);
      assert.ok(en[action.pendingKey]?.trim(), `en pending ${action.pendingKey}`);
      assert.match(en[action.pendingKey], /^Not modelled in this build/);
    }
  }
});

test('Update re-saves under the selected name and is confirmed by the read-back', () => {
  // The write is the ordinary SAVE line: the host replaces a same-name snapshot.
  assert.equal(updateLayerStateCommand('  Plan A  '), 'LAYERSTATE SAVE Plan A');
  assert.equal(updateLayerStateCommand('Plan A'), layerStateCommand('save', 'Plan A'));
  for (const bad of ['', '   ', '\n', 'A\nB', null, undefined, 42, {}]) {
    assert.equal(updateLayerStateCommand(bad), null, String(bad));
  }

  const answer = (states, cap = 32) => ({ states, cap });
  // A replace re-appends the snapshot as the newest row with the drawing's count.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([
      { name: 'Plan B', layerCount: 3 },
      { name: 'Plan A', layerCount: 6 },
    ])),
    { kind: 'ok', layerCount: 6 },
  );
  // Without a live layer count the check is presence + newest position only.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', null, answer([{ name: 'Plan A', layerCount: 6 }])),
    { kind: 'ok', layerCount: 6 },
  );
  // A name the answer no longer lists is a failure, never an assumed success.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([{ name: 'Plan B', layerCount: 3 }])),
    { kind: 'missing' },
  );
  // Still not the newest row: the answer predates the queued write.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([
      { name: 'Plan A', layerCount: 6 },
      { name: 'Plan B', layerCount: 3 },
    ])),
    { kind: 'not_newest', layerCount: 6 },
  );
  // The snapshot kept an older layer count: the replace did not take effect.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([{ name: 'Plan A', layerCount: 5 }])),
    { kind: 'count_mismatch', layerCount: 5, expected: 6 },
  );
  // A non-integer expected count is not used as a cross-check.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', Number.NaN, answer([{ name: 'Plan A', layerCount: 5 }])),
    { kind: 'ok', layerCount: 5 },
  );
});

test('Import/Export build one quoted LAYERSTATE line and require the host status + read-back', () => {
  assert.equal(
    layerStateExportCommand('Plan A', '/tmp/plan a.las'),
    'LAYERSTATE EXPORT "Plan A" "/tmp/plan a.las"',
  );
  assert.equal(
    layerStateImportCommand('/tmp/plan.las', false),
    'LAYERSTATE IMPORT "/tmp/plan.las"',
  );
  assert.equal(
    layerStateImportCommand('/tmp/plan.las', true),
    'LAYERSTATE IMPORT "/tmp/plan.las" REPLACE',
  );
  for (const bad of ['', '   ', 'plan.txt', 'a\nb.las', 'a"b.las', null, undefined, 42]) {
    assert.equal(layerStateExportCommand('Plan A', bad), null, String(bad));
    assert.equal(layerStateImportCommand(bad, false), null, String(bad));
  }
  assert.equal(layerStateExportCommand('A"B', '/tmp/x.las'), null);

  // The host status is JSON after a stable prefix; malformed/partial text is
  // never treated as a success.
  assert.deepEqual(
    parseLayerStateFileStatus('layerstate.exported: {"name":"Plan A","path":"/tmp/a.las","bytes":123}'),
    { kind: 'exported', name: 'Plan A', path: '/tmp/a.las', bytes: 123 },
  );
  assert.deepEqual(
    parseLayerStateFileStatus('layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":true}'),
    { kind: 'imported', name: 'Plan A', path: '/tmp/a.las', replace: true },
  );
  for (const bad of [
    '', 'layerstate.exported: {', 'layerstate.exported: {"name":"A"}',
    'layerstate.exported: {"name":"A","path":"/x","bytes":-1}',
    'layerstate.imported: {"name":"A","path":"/x","replace":"yes"}',
    'layerstate.exported: []', null,
  ]) {
    assert.equal(parseLayerStateFileStatus(bad), null, String(bad));
  }
  assert.deepEqual(
    confirmLayerStateExportStatus(
      'layerstate.exported: {"name":"Plan A","path":"/tmp/a.las","bytes":9}',
      'Plan A',
      '/tmp/a.las',
    ),
    { kind: 'ok', bytes: 9 },
  );
  assert.deepEqual(
    confirmLayerStateExportStatus(
      'layerstate.exported: {"name":"Other","path":"/tmp/a.las","bytes":9}',
      'Plan A',
      '/tmp/a.las',
    ),
    { kind: 'none' },
  );
  assert.deepEqual(
    confirmLayerStateImportStatus(
      'layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":false}',
      '/tmp/a.las',
      false,
    ),
    { kind: 'ok', name: 'Plan A' },
  );
  assert.deepEqual(
    confirmLayerStateImportStatus(
      'layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":true}',
      '/tmp/a.las',
      false,
    ),
    { kind: 'none' },
  );

  const before = { states: [{ name: 'Plan B', layerCount: 2 }], cap: 32 };
  // A new state is confirmed only when it is listed last (the store appends it).
  assert.deepEqual(
    confirmLayerStateImport(before, {
      states: [{ name: 'Plan B', layerCount: 2 }, { name: 'Plan A', layerCount: 3 }],
      cap: 32,
    }, 'Plan A', false),
    { kind: 'ok', layerCount: 3 },
  );
  // Without REPLACE a pre-existing name is a conflict, never success.
  const beforeWithA = {
    states: [{ name: 'Plan A', layerCount: 2 }, { name: 'Plan B', layerCount: 2 }],
    cap: 32,
  };
  assert.deepEqual(
    confirmLayerStateImport(beforeWithA, {
      states: [{ name: 'Plan A', layerCount: 2 }, { name: 'Plan B', layerCount: 2 }],
      cap: 32,
    }, 'Plan A', false),
    { kind: 'conflict' },
  );
  assert.deepEqual(
    confirmLayerStateImport(before, {
      states: [{ name: 'Plan A', layerCount: 2 }, { name: 'Plan B', layerCount: 2 }],
      cap: 32,
    }, 'Plan A', true),
    { kind: 'not_newest', layerCount: 2 },
  );
  assert.deepEqual(
    confirmLayerStateImport(before, { states: [{ name: 'Plan B', layerCount: 2 }], cap: 32 }, 'Plan A', true),
    { kind: 'missing' },
  );
});

test('findLayerStateRow resolves the exact stored name and never guesses', () => {
  const answer = { states: [{ name: 'Plan A', layerCount: 2 }], cap: 32 };
  assert.deepEqual(findLayerStateRow(answer, ' Plan A '), { name: 'Plan A', layerCount: 2 });
  assert.equal(findLayerStateRow(answer, 'plan a'), null);
  assert.equal(findLayerStateRow(answer, 'Plan'), null);
  assert.equal(findLayerStateRow(answer, ''), null);
  assert.equal(findLayerStateRow(answer, null), null);
  assert.equal(findLayerStateRow({ states: [], cap: 0 }, 'Plan A'), null);
});

test('the restore-option and 11-property lists follow the official order', () => {
  assert.deepEqual(
    LAYER_STATE_PROPERTY_LABEL_KEYS.map(key => en[key]),
    [
      'On / Off',
      'Frozen / Thawed',
      'Visibility in Current VP',
      'Locked / Unlocked',
      'Plot / No Plot',
      'Color',
      'Linetype',
      'Lineweight',
      'Transparency',
      'Plot Style',
      'New VP Frozen / Thawed',
    ],
  );
  assert.equal(LAYER_STATE_PROPERTY_LABEL_KEYS.length, 11);
  assert.deepEqual(
    LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => en[key]),
    [
      'Turn off layers not found in layer state',
      'Apply properties as viewport overrides',
    ],
  );
  assert.equal(LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.length, 2);
  for (const key of [...LAYER_STATE_PROPERTY_LABEL_KEYS, ...LAYER_STATE_RESTORE_OPTION_LABEL_KEYS]) {
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
});

test('the dialog reads cad_layer_states, writes via the shared funnel and is a portalled modal', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes("export const LAYER_STATES_COMMAND = 'cad_layer_states'"));
  assert.ok(dialog.includes('readLayerStates(invoke)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'writes stay on the one command funnel');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-states-title"'));
  assert.ok(dialog.includes('aria-describedby="layer-states-hint"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.stopPropagation()'));
  assert.ok(dialog.includes('confirmDelete'), 'delete is a two-step confirmation inside the dialog');
  assert.ok(dialog.includes("runAction('save', draft)"));
  assert.ok(dialog.includes("runAction('restore'"), 'double-click/row restore shares the action path');
  assert.ok(dialog.includes("runAction('delete'"));
  assert.ok(dialog.includes('onChanged?.()'));
  assert.ok(dialog.includes("t('layers.states.read_failed'"));
  assert.ok(dialog.includes("t('layers.states.write_failed'"));
  assert.ok(dialog.includes('nameRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('if (loading || initialFocusDone.current) return;'), 'focus lands after loading enables the field');
  // `New...` reuses the inline form by focusing it (a real local action).
  assert.ok(dialog.includes('const focusNewState = useCallback('));
  assert.ok(dialog.includes('nameRef.current?.select?.()'));
  assert.ok(dialog.includes('onClick={focusNewState}'));
});

test('the dialog mirrors the official layer-states layout and disables unmodelled controls', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  // Title, group captions and official button labels come from the catalogs.
  for (const key of [
    'layers.states.manager', 'layers.states.list_group', 'layers.states.xref_filter',
    'layers.states.restore_options', 'layers.states.properties_group', 'layers.states.current_state',
    'layers.states.columns_omitted', 'layers.states.pending_note', 'layers.states.help',
    'layers.states.restore', 'layers.states.close', 'layers.states.select_all',
    'layers.states.clear_all', 'layers.states.collapse_properties', 'layers.states.expand_properties',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`), `dialog renders ${key}`);
  }
  // The list keeps only real host columns (Name + Layers); omitted official
  // columns are named in the visible note instead of being filled with fake cells.
  assert.ok(dialog.includes("t('layers.column.name')"));
  assert.ok(dialog.includes("t('layers.states.col_layers')"));
  assert.equal(dialog.includes('>Model<'), false, 'no invented Space cell');
  assert.equal(dialog.includes('>Yes<'), false, 'no invented Same as DWG cell');
  // Official list-side button order is driven by the shared spec.
  assert.ok(dialog.includes('LAYER_STATE_MANAGER_ACTIONS.map('));
  assert.ok(dialog.includes("action.id === 'new'"));
  assert.ok(dialog.includes("action.id === 'delete'"));
  assert.ok(dialog.includes('action.pendingKey !== null ? t(action.pendingKey) : undefined'));
  // Pending buttons are disabled, explained, and dispatch nothing.
  const titleIndex = dialog.indexOf('title={action.pendingKey !== null');
  assert.ok(titleIndex > 0, 'pending action branch present');
  const buttonStart = dialog.lastIndexOf('<Button', titleIndex);
  const buttonEnd = dialog.indexOf('</Button>', titleIndex);
  const pendingButton = dialog.slice(buttonStart, buttonEnd + '</Button>'.length);
  assert.ok(pendingButton.includes('disabled'));
  assert.equal(pendingButton.includes('onClick'), false, 'pending action never dispatches a command');
  assert.ok(dialog.includes('aria-describedby="layer-states-pending-note"'));
  // 11 properties + 2 restore options + the Xref checkbox are disabled checkboxes.
  assert.ok(dialog.includes('LAYER_STATE_PROPERTY_LABEL_KEYS.map('));
  assert.ok(dialog.includes('LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map('));
  // 5 disabled-checkbox templates: the manager's Xref box, its restore-option map
  // and its property map, plus the Edit Layer State shell's Restore column and
  // restore-option map. Every one of them is disabled pending.
  assert.equal(dialog.match(/type="checkbox" disabled/g)?.length, 5, 'Xref + restore options + properties (manager and edit shell)');
  assert.equal(dialog.includes('defaultChecked'), false, 'placeholder checkboxes never fake a saved selection');
  assert.ok(dialog.includes('aria-describedby="layer-states-pending-note"'));
  assert.ok(dialog.includes("const pendingRestoreScope = t('layers.states.pending_restore_scope');"));
  assert.ok(dialog.includes("title={t('layers.states.pending_xref')}"));
  assert.ok(dialog.includes("title={t('layers.states.pending_help')}"));
  // The status line is honest: the host has no current-state field.
  assert.equal(en['layers.states.current_state'], 'Current layer state: not tracked in this build');
  assert.equal(en['layers.states.current_state'].includes('UNSAVED'), false, 'never prints a quoted local guess');
  // The footer's circular button really collapses/expands the properties group.
  assert.ok(dialog.includes('hidden={!propertiesExpanded}'));
  assert.ok(dialog.includes('aria-expanded={propertiesExpanded}'));
  assert.ok(dialog.includes("icon={propertiesExpanded ? 'chevronLeft' : 'chevronRight'}"));
  assert.ok(dialog.includes('onClick={() => setPropertiesExpanded(open => !open)}'));
  assert.ok(dialog.includes('id="layer-states-pending-note"'));
});

test('Update is a real write confirmed by a read-back and Edit... opens the honest shell', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  // The Update button re-saves the current layer table under the selected name.
  assert.ok(wire.includes('export function updateLayerStateCommand('));
  assert.ok(wire.includes("return layerStateCommand('save', name);"));
  assert.ok(dialog.includes('updateLayerStateCommand(name)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'Update stays on the one command funnel');
  // It is never reported from the ack: the host answer must confirm it.
  assert.ok(dialog.includes('confirmLayerStateUpdate(name, await liveLayerCount(), latest)'));
  assert.ok(dialog.includes('refreshLayers(invoke)'), 'the live layer count cross-checks the snapshot size');
  assert.ok(dialog.includes("t('layers.states.update_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.update_count_mismatch'"));
  assert.ok(dialog.includes("t('layers.states.updated'"));
  // Gating: Update needs a selected state and must not run while loading/busy.
  assert.ok(dialog.includes('const canUpdate = selected !== null && !loading && !busy;'));
  assert.ok(dialog.includes('disabled={!canUpdate}'));
  assert.ok(dialog.includes('void runUpdate(selected)'));
  assert.ok(dialog.includes("title={t('layers.states.update_hint')}"));
  // Edit... opens the Edit Layer State shell for the selected state.
  assert.ok(dialog.includes('const canEdit = selected !== null && !loading && !busy;'));
  assert.ok(dialog.includes('disabled={!canEdit}'));
  assert.ok(dialog.includes('onClick={() => { if (selected !== null) setEditName(selected); }}'));
  assert.ok(dialog.includes('title={t(\'layers.states.edit_hint\')}'));
  assert.ok(dialog.includes('aria-haspopup="dialog"'));
  assert.ok(dialog.includes('function EditLayerStateDialog('));
  assert.ok(dialog.includes('aria-labelledby="layer-state-edit-title"'));
  assert.ok(dialog.includes('aria-describedby="layer-state-edit-hint"'));
  assert.ok(dialog.includes("t('layers.states.edit_pending_note'"));
  assert.ok(dialog.includes('aria-describedby="layer-state-edit-pending"'));
  assert.ok(dialog.includes('name={editRow.name}'));
  assert.ok(dialog.includes('layerCount={editRow.layerCount}'), 'the shell shows the real captured count');
  // The shell owns Escape while it is open, so the manager stands down.
  assert.ok(dialog.includes('if (editName !== null) return;'));
  // The shell performs no write at all: its buttons only close it.
  const shell = dialog.slice(dialog.indexOf('function EditLayerStateDialog('));
  assert.ok(shell.length > 0);
  assert.equal(shell.includes('submitCommand'), false, 'the Edit shell never dispatches a command');
  assert.equal(shell.includes('onChanged'), false, 'the Edit shell never reports a change');
  assert.ok(shell.includes('onClick={onClose}'));
});

test('Import.../Export... are real: path form, status confirmation and read-back, never ack-only', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes('export function layerStateExportCommand('));
  assert.ok(wire.includes('export function layerStateImportCommand('));
  assert.ok(dialog.includes('layerStateExportCommand(name, path)'));
  assert.ok(dialog.includes('layerStateImportCommand(path, replace)'));
  assert.ok(dialog.includes("runExport(pathDraft)"));
  assert.ok(dialog.includes("runImport(pathDraft, replaceExisting)"));
  // Both use the one shared command funnel.
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  // Success is confirmed by the host's own status line and then the state
  // read-back; the queued ack alone is never reported as success.
  assert.ok(dialog.includes('confirmLayerStateExportStatus(status, name, path)'));
  assert.ok(dialog.includes('confirmLayerStateImportStatus(status, path, replace)'));
  assert.ok(dialog.includes('confirmLayerStateImport(before, latest, importedName, replace)'));
  assert.ok(dialog.includes("t('layers.states.export_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.import_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.exported'"));
  assert.ok(dialog.includes("t('layers.states.imported'"));
  assert.ok(dialog.includes("t('layers.states.path_invalid'"));
  // The import form carries the explicit REPLACE checkbox (not disabled).
  assert.ok(dialog.includes("t('layers.states.replace_existing')"));
  assert.ok(dialog.includes('checked={replaceExisting}'));
  assert.ok(dialog.includes('id="layer-states-path"'));
  assert.ok(dialog.includes("action.id === 'export'"));
  assert.ok(dialog.includes("action.id === 'import'"));
  assert.ok(dialog.includes("setFileForm('export')"));
  assert.ok(dialog.includes("setFileForm('import')"));
});

test('the Layers palette exposes the manager trigger and reloads its table after a restore', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  assert.ok(tools.includes('layers__states-trigger'));
  assert.ok(tools.includes("t('layers.states.manager')"));
  assert.ok(tools.includes('aria-haspopup="dialog"'));
  assert.ok(tools.includes('aria-expanded={statesOpen}'));
  assert.ok(palette.includes("import { LayerStatesDialog } from './LayerStatesDialog.tsx'"));
  assert.ok(palette.includes('<LayerStatesDialog'));
  assert.ok(palette.includes('void store.load()'), 'restore refreshes the layer table');
  assert.ok(palette.includes('statesTriggerRef.current?.focus?.({ preventScroll: true })'));
});

test('all Layer States Manager copy exists in both catalogs and the sources carry no CJK', async () => {
  const keys = [
    'layers.states.manager',
    'layers.states.hint',
    'layers.states.count',
    'layers.states.name_label',
    'layers.states.new_placeholder',
    'layers.states.save',
    'layers.states.restore',
    'layers.states.delete',
    'layers.states.delete_confirm',
    'layers.states.confirm_delete',
    'layers.states.close',
    'layers.states.empty',
    'layers.states.name_empty',
    'layers.states.read_failed',
    'layers.states.write_failed',
    'layers.states.saved',
    'layers.states.restored',
    'layers.states.deleted',
    'layers.states.col_layers',
    'layers.states.busy',
    'layers.states.new',
    'layers.states.update',
    'layers.states.edit',
    'layers.states.rename',
    'layers.states.import',
    'layers.states.export',
    'layers.states.help',
    'layers.states.list_group',
    'layers.states.xref_filter',
    'layers.states.restore_options',
    'layers.states.turn_off_missing',
    'layers.states.viewport_overrides',
    'layers.states.properties_group',
    'layers.states.select_all',
    'layers.states.clear_all',
    'layers.states.current_state',
    'layers.states.columns_omitted',
    'layers.states.pending_note',
    'layers.states.update_hint',
    'layers.states.updated',
    'layers.states.update_unconfirmed',
    'layers.states.update_count_mismatch',
    'layers.states.edit_hint',
    'layers.states.edit_title',
    'layers.states.edit_intro',
    'layers.states.edit_no_properties',
    'layers.states.edit_restore_group',
    'layers.states.edit_pending_note',
    'layers.states.ok',
    'layers.states.pending_edit',
    'layers.states.pending_rename',
    'layers.states.pending_help',
    'layers.states.pending_restore_scope',
    'layers.states.pending_xref',
    'layers.states.collapse_properties',
    'layers.states.expand_properties',
    'layers.states.export_hint',
    'layers.states.import_hint',
    'layers.states.export_path_label',
    'layers.states.import_path_label',
    'layers.states.path_placeholder',
    'layers.states.replace_existing',
    'layers.states.export_action',
    'layers.states.import_action',
    'layers.states.path_invalid',
    'layers.states.exported',
    'layers.states.imported',
    'layers.states.export_unconfirmed',
    'layers.states.import_unconfirmed',
    ...LAYER_STATE_PROPERTY_LABEL_KEYS,
    ...LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  ];
  const sources = [
    await readModule('components/LayerStatesDialog.tsx'),
    await readModule('components/LayersPaletteTools.tsx'),
    await readModule('layers/layer-states.ts'),
  ].join('\n');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.ok(sources.includes(`'${key}'`), `rendered ${key}`);
  }
  // Placeholders match between the two catalogs.
  for (const key of [
    'layers.states.count', 'layers.states.delete_confirm', 'layers.states.read_failed',
    'layers.states.saved', 'layers.states.restored', 'layers.states.deleted',
    'layers.states.updated', 'layers.states.update_unconfirmed',
    'layers.states.update_count_mismatch',
    'layers.states.exported', 'layers.states.imported',
    'layers.states.export_unconfirmed', 'layers.states.import_unconfirmed',
  ]) {
    const placeholders = value => (String(value).match(/\{[a-z]+\}/gi) ?? []).sort().join(',');
    assert.equal(placeholders(zh[key]), placeholders(en[key]), key);
  }
  for (const name of ['components/LayerStatesDialog.tsx', 'components/LayersPaletteTools.tsx', 'layers/layer-states.ts']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff]/.test(source), false, name);
  }
});

test('the dialog styles use chrome tokens and never position the palette itself', async () => {
  const css = await readModule('components/layer-states.css');
  for (const token of ['var(--chrome-2)', 'var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--danger)', 'var(--accent-strong)']) {
    assert.ok(css.includes(token), `uses ${token}`);
  }
  assert.ok(css.includes('.layer-states__backdrop'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('.layer-states__row.is-selected'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px)'));
  // Layout blocks for the official dialog regions.
  for (const selector of [
    '.layer-states__state-actions',
    '.layer-states__check',
    '.layer-states__properties',
    '.layer-states__pending',
    '.layer-states__current',
    '.layer-states__collapse',
  ]) {
    assert.ok(css.includes(selector), `styles ${selector}`);
  }
});
