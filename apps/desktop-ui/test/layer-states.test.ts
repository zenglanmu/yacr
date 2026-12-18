// Layer States Manager contract: wire normalisation, typed LAYERSTATE command
// builders, the AutoCAD 2024 action/property specs, and the dialog/toolbar
// integration read as source (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_STATES_COMMAND,
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  LAYERSTATE_COMMAND,
  isLayerStateError,
  layerStateCommand,
  parseLayerStatesAnswer,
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
  assert.equal(isLayerStateError('layer.in_use: ...'), false);
  assert.equal(isLayerStateError(''), false);
  assert.equal(isLayerStateError(null), false);
});

test('the manager lists AutoCAD 2024\'s buttons in official order with honest pending entries', () => {
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => action.id),
    ['new', 'update', 'edit', 'rename', 'delete', 'import', 'export'],
  );
  // English labels are the official 2024 screenshot/Help wording verbatim.
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => en[action.labelKey]),
    ['New...', 'Update', 'Edit...', 'Rename', 'Delete', 'Import...', 'Export...'],
  );
  // Only New... and Delete are real; every other button names its missing host
  // capability and must never claim to be implemented.
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.real).map(action => action.id),
    ['new', 'delete'],
  );
  for (const action of LAYER_STATE_MANAGER_ACTIONS) {
    assert.ok(zh[action.labelKey]?.trim(), `zh label ${action.labelKey}`);
    assert.ok(en[action.labelKey]?.trim(), `en label ${action.labelKey}`);
    if (action.real) {
      assert.equal(action.pendingKey, null, action.id);
    } else {
      assert.equal(typeof action.pendingKey, 'string', action.id);
      assert.ok(zh[action.pendingKey]?.trim(), `zh pending ${action.pendingKey}`);
      assert.ok(en[action.pendingKey]?.trim(), `en pending ${action.pendingKey}`);
      assert.match(en[action.pendingKey], /^Not modelled in this build/);
    }
  }
});

test('the restore-option and 11-property lists follow the official 2024 order', () => {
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

test('the dialog mirrors the AutoCAD 2024 layer-states layout and disables unmodelled controls', async () => {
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
  assert.equal(dialog.match(/type="checkbox" disabled/g)?.length, 3, 'Xref + 2 restore-option + property templates are disabled');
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
    'layers.states.pending_update',
    'layers.states.pending_edit',
    'layers.states.pending_rename',
    'layers.states.pending_import',
    'layers.states.pending_export',
    'layers.states.pending_help',
    'layers.states.pending_restore_scope',
    'layers.states.pending_xref',
    'layers.states.collapse_properties',
    'layers.states.expand_properties',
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
  for (const key of ['layers.states.count', 'layers.states.delete_confirm', 'layers.states.read_failed', 'layers.states.saved', 'layers.states.restored', 'layers.states.deleted']) {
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
