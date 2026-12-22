// Layer Filter Properties dialog (AutoCAD 2024 Layer Properties Manager):
// official fields/columns order, real session user filter editor, real preview,
// Named Filters session operations, live OK and disabled pending Help.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_FILTER_MENU_DIALOG_IDS,
  LAYER_FILTER_MENU_IDS,
  LAYER_FILTER_MENU_PENDING_IDS,
  LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS,
  LAYER_FILTER_PROPERTIES_DEFINITION_ROWS,
  LAYER_FILTER_PROPERTIES_DIALOG_ID,
  LAYER_FILTER_PROPERTIES_ENTRIES,
  LAYER_FILTER_PROPERTIES_FIELDS,
  LAYER_FILTER_PROPERTIES_FOOTER_IDS,
  LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS,
  LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS,
  LAYER_FILTER_PROPERTIES_PREVIEW_ROWS,
  LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS,
  filterListContextMenu,
} from '../src/layers/layer-filter-menu.ts';
import { LAYER_USER_FILTER_PROPERTIES, LAYER_FILTER_OPERATORS } from '../src/layers/layer-user-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the dialog model follows the official 2024 field, column and vocabulary order', () => {
  assert.equal(LAYER_FILTER_PROPERTIES_DIALOG_ID, 'layer-filter-properties');
  assert.deepEqual(LAYER_FILTER_PROPERTIES_FIELDS.map(field => field.id), [
    'filter_name', 'filter_definition', 'filter_preview', 'named_filters',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map(column => column.id), [
    'property', 'operator', 'value',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map(column => column.id), [
    'status', 'name', 'on', 'freeze', 'lock', 'plot', 'color',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_FOOTER_IDS, ['ok', 'cancel', 'help']);

  assert.deepEqual(LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.map(option => option.id), [
    'name', 'on', 'freeze', 'lock', 'plot', 'color', 'linetype', 'lineweight', 'transparency', 'used',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.map(option => option.id), [
    'equals', 'not_equals', 'lt', 'lte', 'gt', 'gte',
  ]);
  assert.deepEqual(
    LAYER_USER_FILTER_PROPERTIES.map(property => property.id),
    LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.map(option => option.id),
  );
  assert.deepEqual(
    LAYER_FILTER_OPERATORS.map(operator => operator.id),
    LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.map(option => option.id),
  );
  assert.equal(LAYER_USER_FILTER_PROPERTIES.find(property => property.id === 'used').extension, true);

  assert.ok(LAYER_FILTER_PROPERTIES_DEFINITION_ROWS.length >= 2);
  for (const row of LAYER_FILTER_PROPERTIES_DEFINITION_ROWS) {
    assert.ok(row.id && row.property && row.operator && row.value, 'complete reference row');
    assert.ok(LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.some(option => option.id === row.property));
    assert.ok(LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.some(option => option.id === row.operator));
  }

  assert.deepEqual(
    LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map(row => row.name),
    ['PS_Annot', 'TB_TEXT1', 'TB_TEXT3', 'TB_TEXT4'],
    'official Annotation preview rows stay the reference example',
  );
  assert.deepEqual(
    LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map(row => row.color),
    ['cyan', 'red', '160', 'blue'],
  );
});

test('the three real entries map to the dialog and Properties needs a selected user filter', () => {
  assert.deepEqual(
    LAYER_FILTER_PROPERTIES_ENTRIES.map(entry => [entry.id, entry.trigger]),
    [
      ['panel.new_property_filter', 'toolbar'],
      [LAYER_FILTER_MENU_IDS.newPropertiesFilter, 'menu'],
      [LAYER_FILTER_MENU_IDS.properties, 'menu'],
    ],
  );
  assert.deepEqual([...LAYER_FILTER_MENU_DIALOG_IDS], [
    LAYER_FILTER_MENU_IDS.newPropertiesFilter,
    LAYER_FILTER_MENU_IDS.properties,
  ]);
  const selected = Object.fromEntries(
    filterListContextMenu({ busy: false, layerCount: 3, userFilterId: 'user-filter-1' })
      .sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  for (const id of LAYER_FILTER_MENU_DIALOG_IDS) {
    assert.equal(selected[id].enabled, true, `${id} really opens the dialog`);
    assert.equal(selected[id].pendingKey, undefined);
  }
  const unselected = Object.fromEntries(
    filterListContextMenu({ busy: false, layerCount: 3 })
      .sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  assert.equal(unselected[LAYER_FILTER_MENU_IDS.newPropertiesFilter].enabled, true);
  assert.equal(unselected[LAYER_FILTER_MENU_IDS.properties].enabled, false);
  assert.equal(unselected[LAYER_FILTER_MENU_IDS.properties].pendingKey, 'layers.filter_menu.pending.no_user_filter');
  assert.equal(unselected[LAYER_FILTER_MENU_IDS.newGroupFilter].enabled, false);
  assert.equal(unselected[LAYER_FILTER_MENU_IDS.newGroupFilter].pendingKey, 'layers.filter_menu.pending.user_filters');
  assert.ok(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.newGroupFilter));
  assert.equal(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.newPropertiesFilter), false);
  assert.equal(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.properties), false);
});

test('the dialog renders a real editor, real preview, Named Filters and only Help is unavailable', async () => {
  const dialog = await readModule('components/LayerFilterPropertiesDialog.tsx');
  const css = await readModule('components/layer-filter-properties.css');
  assert.ok(dialog.includes("import './layer-filter-properties.css';"));
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-filter-properties-title"'));
  assert.ok(dialog.includes('data-testid="layer-filter-properties-dialog"'));
  assert.ok(dialog.includes("t('layers.filter_props.title')"));
  assert.ok(dialog.includes("t('layers.filter_props.filter_name')"));
  assert.ok(dialog.includes("t('layers.filter_props.filter_definition')"));
  assert.ok(dialog.includes("t('layers.filter_props.filter_preview')"));
  assert.equal(dialog.includes("t('layers.filter_props.semantics')"), false);
  assert.equal(dialog.includes('layer-filter-props__semantics'), false, 'no long semantics paragraph');
  assert.ok(dialog.includes('data-session-only="true"'));
  assert.ok(dialog.includes("t('layers.filter_props.session_note')"));
  assert.ok(
    dialog.includes('className="layer-filter-props__session"'),
    'the session note stays as the accessible description',
  );
  assert.ok(css.includes('.layer-filter-props__session'));
  assert.match(css, /\.layer-filter-props__session \{[\s\S]*?clip: rect\(0 0 0 0\)/);
  assert.ok(dialog.includes('sharedLayersStore()'));
  assert.ok(dialog.includes('sharedUserFilterStore()'));
  assert.ok(dialog.includes('useSyncExternalStore(layerStore.subscribe, layerStore.getState)'));
  assert.ok(dialog.includes('useSyncExternalStore(userStore.subscribe, userStore.getState)'));
  assert.ok(dialog.includes('previewUserFilter(layersState.layers, { rows }, PREVIEW_LIMIT)'));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map'));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map'));
  assert.ok(dialog.includes('LAYER_USER_FILTER_PROPERTIES.map'));
  assert.ok(dialog.includes('LAYER_FILTER_OPERATORS') || dialog.includes('layerFilterOperatorSpec(operatorId)'));

  // Filter name input is live: controlled value, onChange, local validation.
  assert.ok(dialog.includes('ref={nameRef}'));
  assert.ok(dialog.includes('value={name}'));
  assert.ok(dialog.includes('onChange={event => { setSubmitError(null); setName(event.target.value); }}'));
  assert.ok(dialog.includes('validateUserFilterName(name, userState.filters, editingId)'));
  assert.ok(dialog.includes('validateUserFilterDefinition(rows)'));
  assert.ok(dialog.includes('userFilterErrorKey(nameError)'));
  assert.ok(dialog.includes('userFilterErrorKey(definitionError)'));

  // Filter definition: live property/operator/value controls per condition.
  const definitionStart = dialog.indexOf('layer-filter-props__grid--definition');
  const definitionEnd = dialog.indexOf('layer-filter-properties-preview-label');
  const definition = dialog.slice(definitionStart, definitionEnd);
  assert.ok(definition.length > 0);
  assert.ok(definition.includes('rows.map((row, rowIndex) => ('));
  assert.ok(definition.includes('row.conditions.map(condition => {'));
  assert.ok(definition.includes("t('layers.filter_props.logic_or')"));
  assert.ok(definition.includes('onPropertyChange(row.id, condition.id, event.target.value as LayerFilterPropertyId)'));
  assert.ok(definition.includes('onOperatorChange(row.id, condition.id, event.target.value as LayerFilterOperatorId)'));
  assert.ok(definition.includes('onValueChange(row.id, condition.id, event.target.value)'));
  assert.ok(definition.includes('onClick={() => removeCondition(row.id, condition.id)}'));
  assert.ok(definition.includes('onClick={() => addCondition(row.id)}'));
  assert.ok(definition.includes('onClick={() => removeRow(row.id)}'));
  assert.ok(definition.includes('onClick={addRow}'));
  const selectTags = definition.match(/<select[\s\S]*?>/g) ?? [];
  const inputTags = definition.match(/<input[\s\S]*?>/g) ?? [];
  assert.ok(selectTags.length >= 3, 'property, operator and boolean value controls are real selects');
  assert.ok(inputTags.length >= 1, 'text/number value control is a real input');
  for (const tag of [...selectTags, ...inputTags]) {
    assert.equal(tag.includes('data-pending'), false, `no pending control: ${tag.slice(0, 80)}`);
    assert.equal(tag.includes('disabled'), false, `no disabled control: ${tag.slice(0, 80)}`);
    assert.ok(tag.includes('onChange'), `live control: ${tag.slice(0, 80)}`);
  }
  const buttons = definition.match(/<Button[\s\S]*?(?:\/>|<\/Button>)/g) ?? [];
  assert.ok(buttons.length >= 4, 'add row, add condition, remove condition and remove line are buttons');
  for (const button of buttons) {
    assert.equal(button.includes('disabled'), false);
    assert.equal(button.includes('data-pending'), false);
    assert.ok(button.includes('onClick'), 'every definition button has a live handler');
  }

  // Real preview from the session layer rows, with explicit empty/invalid copy.
  assert.ok(dialog.includes('preview.matchedRows.map(row => {'));
  assert.ok(dialog.includes('data-preview-count={preview.matched}'));
  assert.ok(dialog.includes("t('layers.filter_props.preview_count', { matched: preview.matched, total: preview.total })"));
  assert.ok(dialog.includes("t('layers.filter_props.preview_incomplete')"));
  assert.ok(dialog.includes("t('layers.filter_props.preview_empty')"));
  assert.ok(dialog.includes("t('layers.filter_props.preview_truncated'"));
  assert.ok(dialog.includes('layerSwatch(row)'));
  assert.ok(dialog.includes('layerColorToken(row)'));
  assert.ok(dialog.includes('row.off !== true'));
  assert.ok(dialog.includes('row.frozen ?'));
  assert.ok(dialog.includes('row.locked ?'));
  assert.ok(dialog.includes('row.plottable ?'));
  assert.equal(dialog.includes('LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map'), false, 'no static sample rows are rendered');

  // Named Filters: Current select loads a session filter, Save As creates one,
  // Delete Current Filter List removes it.
  assert.ok(dialog.includes("t('layers.filter_props.named_filters')"));
  assert.ok(dialog.includes("t('layers.filter_props.named_current')"));
  assert.ok(dialog.includes('value={namedValue}'));
  assert.ok(dialog.includes('onChange={event => loadNamed(event.target.value)}'));
  assert.ok(dialog.includes('userState.filters.map(filter => ('));
  assert.ok(dialog.includes('onClick={saveAs}'));
  assert.ok(dialog.includes('onClick={deleteCurrent}'));
  assert.ok(dialog.includes('userStore.create({ name, rows })'));
  assert.ok(dialog.includes('userStore.update(editingId, { name, rows })'));
  assert.ok(dialog.includes('userStore.remove(editingId)'));
  assert.ok(dialog.includes("t('layers.filter_props.save_as')"));
  assert.ok(dialog.includes("t('layers.filter_props.delete_current')"));

  // Footer: OK is live when the draft validates, Cancel closes, Help is unavailable.
  const okButton = dialog.slice(dialog.indexOf('layer-filter-props__ok'), dialog.indexOf('layer-filter-props__cancel'));
  assert.ok(okButton.includes('disabled={!canSave}'));
  assert.ok(okButton.includes('onClick={commit}'));
  assert.equal(okButton.includes('data-pending="true"'), false);
  const cancelButton = dialog.slice(
    dialog.indexOf('layer-filter-props__cancel'),
    dialog.indexOf('layer-filter-props__spacer'),
  );
  assert.ok(cancelButton.includes('onClick={onClose}'));
  assert.equal(cancelButton.includes('disabled'), false);
  const helpButton = dialog.slice(dialog.indexOf('layer-filter-props__help'));
  assert.ok(helpButton.includes('disabled'));
  assert.ok(helpButton.includes('data-pending="true"'));
  assert.ok(helpButton.includes("t('layers.filter_props.pending.help')"));
  assert.ok(helpButton.includes("title={t('layers.filter_props.pending.help')}"));
  assert.equal(en['layers.filter_props.pending.help'], 'Unavailable');
  assert.equal(zh['layers.filter_props.pending.help'], '当前不可用');
  assert.equal(helpButton.includes('onClick'), false);

  // Portal/backdrop/Escape/initial focus/focus return contract.
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('nameRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('tabIndex={-1}'));

  // Stylesheet carries both themes' tokens and the new dialog selectors.
  assert.ok(css.includes('.layer-filter-props__backdrop'));
  assert.ok(css.includes('.layer-filter-props__grid'));
  assert.ok(css.includes('.layer-filter-props__footer'));
  assert.ok(css.includes('.layer-filter-props__session'));
  assert.ok(css.includes('.layer-filter-props__error'));
  assert.ok(css.includes('.layer-filter-props__named'));
  assert.ok(css.includes('.layer-filter-props__preview-summary'));
  assert.ok(css.includes('var(--chrome-2)'));
  assert.ok(css.includes('var(--field)'));
});

test('the dialog and its models have bilingual labels with the official English wording', async () => {
  const dialog = await readModule('components/LayerFilterPropertiesDialog.tsx');
  assert.equal(/[\u3400-\u9fff]/.test(dialog), false, 'no hardcoded CJK in the dialog');
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-filter-menu.ts')), false);
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-user-filter.ts')), false);
  assert.equal(en['layers.filter_props.title'], 'Layer Filter Properties');
  for (const label of [
    'Filter name', 'Filter definition', 'Filter preview', 'Named Filters', 'Current',
    'Save As...', 'Delete Current Filter List', 'Property', 'Operator', 'Value',
    'Status', 'Name', 'On', 'Freeze', 'Lock', 'Plot', 'Color', 'Linetype',
    'Lineweight', 'Transparency', 'Used',
  ]) {
    assert.ok(Object.values(en).includes(label), `en catalog carries ${label}`);
  }
  assert.equal(en['layers.filter_props.ok'], 'OK');
  assert.equal(en['layers.filter_props.cancel'], 'Cancel');
  assert.equal(en['layers.filter_props.help'], 'Help');
  const keys = [
    ...LAYER_FILTER_PROPERTIES_FIELDS.map(field => field.labelKey),
    ...LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map(column => column.labelKey),
    ...LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map(column => column.labelKey),
    ...LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.map(option => option.labelKey),
    ...LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.map(option => option.labelKey),
    ...LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.flatMap(row => [row.onKey, row.freezeKey, row.lockKey, row.plotKey]),
    ...LAYER_FILTER_PROPERTIES_ENTRIES.map(entry => entry.labelKey),
    'layers.filter_props.title',
    'layers.filter_props.ok',
    'layers.filter_props.cancel',
    'layers.filter_props.help',
    'layers.filter_props.pending.help',
    'layers.filter_props.open_tooltip',
    'layers.filter_props.session_note',
    'layers.filter_props.named_filters',
    'layers.filter_props.named_current',
    'layers.filter_props.named_current_aria',
    'layers.filter_props.named_none',
    'layers.filter_props.save_as',
    'layers.filter_props.delete_current',
    'layers.filter_props.row.add',
    'layers.filter_props.row.remove',
    'layers.filter_props.row.add_aria',
    'layers.filter_props.row.remove_aria',
    'layers.filter_props.row.add_condition',
    'layers.filter_props.row.add_condition_aria',
    'layers.filter_props.row.remove_line',
    'layers.filter_props.row.remove_line_aria',
    'layers.filter_props.row.condition_remove_aria',
    'layers.filter_props.logic_or',
    'layers.filter_props.logic_and',
    'layers.filter_props.control.property_aria',
    'layers.filter_props.control.operator_aria',
    'layers.filter_props.control.value_aria',
    'layers.filter_props.column.actions',
    'layers.filter_props.value.true',
    'layers.filter_props.value.false',
    'layers.filter_props.preview_count',
    'layers.filter_props.preview_incomplete',
    'layers.filter_props.preview_empty',
    'layers.filter_props.preview_truncated',
    'layers.filter_props.error.name_empty',
    'layers.filter_props.error.name_duplicate',
    'layers.filter_props.error.definition_empty',
    'layers.filter_props.error.row_empty',
    'layers.filter_props.error.property_unknown',
    'layers.filter_props.error.operator_not_allowed',
    'layers.filter_props.error.value_invalid',
    'layers.filter_props.error.not_found',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not blank`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not blank`);
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  for (const catalog of [zh, en]) {
    for (const key of [
      'layers.filter_props.semantics',
      'layers.filter_props.pending.note',
      'layers.filter_props.pending.field',
      'layers.filter_props.pending.ok',
    ]) {
      assert.equal(key in catalog, false, `drops stale ${key}`);
    }
  }
  assert.equal(en['layers.filter_props.session_note'], 'Filters apply to this session only.');
  assert.ok(zh['layers.filter_props.session_note'].includes('会话'));
  const devTone = /auto\s*cad|2024|this build|not model|placeholder|pending|\bhost\b|本构建|宿主|未建模|待实现/i;
  for (const catalog of [zh, en]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('layers.filter_props.')) continue;
      assert.equal(devTone.test(value), false, `${key}: ${value}`);
    }
  }
});
