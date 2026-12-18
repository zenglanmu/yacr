// Layer Filter Properties dialog (AutoCAD 2024 Layer Properties Manager):
// official fields/columns order, honest disabled/pending state with no named
// user filter storage, real panel/menu entries, and catalog parity.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  LAYER_FILTER_MENU_DIALOG_IDS,
  LAYER_FILTER_MENU_IDS,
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
  LAYER_FILTER_MENU_PENDING_IDS,
  filterListContextMenu,
} from '../src/layers/layer-filter-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the dialog model follows the official 2024 field and column order', () => {
  assert.equal(LAYER_FILTER_PROPERTIES_DIALOG_ID, 'layer-filter-properties');
  assert.deepEqual(LAYER_FILTER_PROPERTIES_FIELDS.map(field => field.id), [
    'filter_name', 'filter_definition', 'filter_preview',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map(column => column.id), [
    'property', 'operator', 'value',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map(column => column.id), [
    'status', 'name', 'on', 'freeze', 'lock', 'plot', 'color',
  ]);
  assert.deepEqual(LAYER_FILTER_PROPERTIES_FOOTER_IDS, ['ok', 'cancel', 'help']);

  assert.ok(LAYER_FILTER_PROPERTIES_DEFINITION_ROWS.length >= 2);
  for (const row of LAYER_FILTER_PROPERTIES_DEFINITION_ROWS) {
    assert.ok(row.id && row.property && row.operator && row.value, 'complete reference row');
    assert.ok(LAYER_FILTER_PROPERTIES_PROPERTY_OPTIONS.some(option => option.id === row.property));
    assert.ok(LAYER_FILTER_PROPERTIES_OPERATOR_OPTIONS.some(option => option.id === row.operator));
  }

  assert.deepEqual(
    LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map(row => row.name),
    ['PS_Annot', 'TB_TEXT1', 'TB_TEXT3', 'TB_TEXT4'],
    'official Annotation preview layers',
  );
  assert.deepEqual(
    LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map(row => row.color),
    ['cyan', 'red', '160', 'blue'],
  );
});

test('the three real entries map to the Layer Filter Properties dialog and New Group Filter stays pending', () => {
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
  const menu = filterListContextMenu({ busy: false, layerCount: 3 });
  const items = Object.fromEntries(menu.sections.flatMap(section => section.items).map(item => [item.id, item]));
  for (const id of LAYER_FILTER_MENU_DIALOG_IDS) {
    assert.equal(items[id].enabled, true, `${id} really opens the dialog`);
    assert.equal(items[id].pendingKey, undefined);
  }
  assert.equal(items[LAYER_FILTER_MENU_IDS.newGroupFilter].enabled, false);
  assert.equal(items[LAYER_FILTER_MENU_IDS.newGroupFilter].pendingKey, 'layers.filter_menu.pending.user_filters');
  assert.ok(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.newGroupFilter));
  assert.equal(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.newPropertiesFilter), false);
  assert.equal(LAYER_FILTER_MENU_PENDING_IDS.includes(LAYER_FILTER_MENU_IDS.properties), false);
});

test('the dialog component renders the official layout with every field disabled pending', async () => {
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
  assert.ok(dialog.includes("t('layers.filter_props.semantics')"));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_DEFINITION_COLUMNS.map'));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_PREVIEW_COLUMNS.map'));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_DEFINITION_ROWS.map'));
  assert.ok(dialog.includes('LAYER_FILTER_PROPERTIES_PREVIEW_ROWS.map'));
  assert.ok(dialog.includes("aria-label={t('layers.filter_props.row.remove_aria')}"));
  assert.ok(dialog.includes("t('layers.filter_props.row.add')"));
  for (const key of [
    'layers.filter_props.pending.note',
    'layers.filter_props.pending.field',
    'layers.filter_props.pending.ok',
    'layers.filter_props.pending.help',
    'layers.filter_props.ok',
    'layers.filter_props.cancel',
    'layers.filter_props.help',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`), `dialog renders ${key}`);
  }
  // Visible pending note names the missing storage and is marked pending.
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes('data-pending="true"'));

  // Every definition field control and row action is disabled + data-pending:
  // no onChange/onClick writes live on any placeholder control.
  const definition = dialog.slice(
    dialog.indexOf('layer-filter-props__grid--definition'),
    dialog.indexOf('layer-filter-props__grid--preview'),
  );
  assert.ok(definition.length > 0);
  const selectTags = definition.match(/<select[\s\S]*?>/g) ?? [];
  const inputTags = definition.match(/<input[\s\S]*?>/g) ?? [];
  assert.equal(selectTags.length, 2, 'reference definition renders property and operator selects');
  assert.equal(inputTags.length, 1, 'reference definition renders the value field');
  for (const tag of [...selectTags, ...inputTags]) {
    assert.ok(tag.includes('disabled'), `disabled control: ${tag.slice(0, 80)}`);
    assert.ok(tag.includes('data-pending="true"'));
    assert.equal(tag.includes('onChange'), false);
  }
  const buttons = definition.match(/<Button[\s\S]*?<\/Button>/g) ?? [];
  assert.ok(buttons.length >= 1, 'row remove/add buttons are present');
  for (const button of buttons) {
    assert.ok(button.includes('disabled'));
    assert.ok(button.includes('data-pending="true"'));
    assert.equal(button.includes('onClick'), false);
  }

  // Only Cancel is live; OK and Help are disabled pending.
  const okButton = dialog.slice(dialog.indexOf('layer-filter-props__ok'), dialog.indexOf('layer-filter-props__cancel'));
  assert.ok(okButton.includes('disabled'));
  assert.ok(okButton.includes('data-pending="true"'));
  assert.equal(okButton.includes('onClick'), false);
  const helpButton = dialog.slice(dialog.indexOf('layer-filter-props__help'));
  assert.ok(helpButton.includes('disabled'));
  assert.ok(helpButton.includes('data-pending="true"'));
  assert.equal(helpButton.includes('onClick'), false);
  const cancelButton = dialog.slice(
    dialog.indexOf('layer-filter-props__cancel'),
    dialog.indexOf('layer-filter-props__spacer'),
  );
  assert.ok(cancelButton.includes('onClick={onClose}'));
  assert.equal(cancelButton.includes('disabled'), false);

  // Portal/backdrop/Escape/initial focus/focus return contract.
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('cancelRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('tabIndex={-1}'));

  // Stylesheet carries both themes' tokens and dialog/footer selectors.
  assert.ok(css.includes('.layer-filter-props__backdrop'));
  assert.ok(css.includes('.layer-filter-props__grid'));
  assert.ok(css.includes('.layer-filter-props__footer'));
  assert.ok(css.includes('var(--chrome-2)'));
  assert.ok(css.includes('var(--field)'));
});

test('the dialog and its models have bilingual labels with the official English wording', async () => {
  const dialog = await readModule('components/LayerFilterPropertiesDialog.tsx');
  assert.equal(/[\u3400-\u9fff]/.test(dialog), false, 'no hardcoded CJK in the dialog');
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('layers/layer-filter-menu.ts')), false);
  assert.equal(en['layers.filter_props.title'], 'Layer Filter Properties');
  for (const label of ['Filter name', 'Filter definition', 'Filter preview', 'Property', 'Operator', 'Value', 'Status', 'Name', 'On', 'Freeze', 'Lock', 'Plot', 'Color']) {
    assert.ok(Object.values(en).includes(label), `en catalog carries ${label}`);
  }
  assert.equal(en['layers.filter_props.ok'], 'OK');
  assert.equal(en['layers.filter_props.cancel'], 'Cancel');
  assert.equal(en['layers.filter_props.help'], 'Help');
  const keys = [
    ...LAYER_FILTER_PROPERTIES_FIELDS.flatMap(field => [field.labelKey, field.pendingKey]),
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
    'layers.filter_props.pending.note',
    'layers.filter_props.pending.field',
    'layers.filter_props.pending.ok',
    'layers.filter_props.pending.help',
    'layers.filter_props.open_tooltip',
    'layers.filter_props.semantics',
    'layers.filter_props.row.add',
    'layers.filter_props.row.remove',
    'layers.filter_props.row.add_aria',
    'layers.filter_props.row.remove_aria',
    'layers.filter_props.control.property_aria',
    'layers.filter_props.control.operator_aria',
    'layers.filter_props.control.value_aria',
    'layers.filter_props.column.actions',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is not blank`);
    assert.ok(en[key].trim().length > 0, `en ${key} is not blank`);
  }
});
