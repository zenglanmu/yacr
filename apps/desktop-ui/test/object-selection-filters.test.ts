// AutoCAD 2024 Object Selection Filters dialog contract (bare `FILTER`): the
// selector route, the pure model (official property/operator order, button
// states, no-document projection), the chrome surface wiring, the disabled
// placeholder contract of the component, and the bilingual catalog.
//
// The Rust `FILTER` command remains the authority for the structured
// argument form (`FILTER <expr>`); this suite pins that the bare word opens the
// dialog and every other spelling still falls through to the router. Named
// filters stay one of the host's named refusals (`filter.named_unsupported`),
// so the dialog never claims to save or apply a filter.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES } from './helpers.ts';
import {
  SELECTION_FILTER_AXIS_OPERATOR,
  SELECTION_FILTER_AXIS_ROWS,
  SELECTION_FILTER_AXIS_HINT_KEY,
  SELECTION_FILTER_APPLY_HINT_KEY,
  SELECTION_FILTER_BUTTONS,
  SELECTION_FILTER_BUILDER_HINT_KEY,
  SELECTION_FILTER_CURRENT_NONE_KEY,
  SELECTION_FILTER_EXPRESSION_HINT_KEY,
  SELECTION_FILTER_EXPRESSION_SAMPLE,
  SELECTION_FILTER_HELP_PENDING_KEY,
  SELECTION_FILTER_LIST_EMPTY_KEY,
  SELECTION_FILTER_LOADING_KEY,
  SELECTION_FILTER_NAME_MAX,
  SELECTION_FILTER_NAMED_HINT_KEY,
  SELECTION_FILTER_NO_DOCUMENT_KEY,
  SELECTION_FILTER_OPERATORS,
  SELECTION_FILTER_PENDING_HINT_KEY,
  SELECTION_FILTER_PENDING_NOTE_KEY,
  SELECTION_FILTER_PROPERTIES,
  SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  isSelectionFilterDialogCommand,
  selectionFilterButton,
  selectionFilterDialogModel,
} from '../src/cad/selection-filter-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closeSelectionFilter,
  openLayerWalk,
  openQuickSelect,
  openSelectionFilter,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

test('bare FILTER opens the dialog while argument, dashed and SSX forms stay router lines', () => {
  for (const text of ['FILTER', 'filter', ' Filter ', '\tFiLtEr\n']) {
    assert.equal(isSelectionFilterDialogCommand(text), true, JSON.stringify(text));
  }
  for (const text of [
    'FILTER (AND (LAYER = "Walls"))',
    'FILTER LAYER Walls',
    '-FILTER',
    'SSX',
    'FILTERS',
    'FILTER2',
    'F I L T E R',
    '',
    null,
    undefined,
  ]) {
    assert.equal(isSelectionFilterDialogCommand(text), false, JSON.stringify(text));
  }
  assert.deepEqual(localSelectorFor('FILTER', 'desktop'), { kind: 'selectionFilter' });
  assert.deepEqual(localSelectorFor(' filter ', 'mobile'), { kind: 'selectionFilter' });
  // Argument forms are not intercepted: they remain the host command's lines.
  assert.equal(localSelectorFor('FILTER (AND (LAYER = "Walls"))', 'desktop'), null);
  assert.equal(localSelectorFor('FILTER LAYER Walls', 'desktop'), null);
  assert.equal(localSelectorFor('-FILTER', 'desktop'), null);
  assert.equal(localSelectorFor('SSX', 'desktop'), null);

  // Admission is untouched: FILTER is not a chrome-local command, the bare word
  // and the legacy property form are admitted exactly as before.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('FILTER'), false);
  assert.deepEqual(admitCommandText('FILTER', { status: LOADED }), {
    kind: 'admitted', command: 'FILTER', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('FILTER LAYER Walls', { status: LOADED }), {
    kind: 'admitted', command: 'FILTER LAYER WALLS', reasonKey: null,
  });
});

test('the model pins the official 2024 property and logical-operator order', () => {
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => row.id), [
    'object', 'color', 'layer', 'linetype', 'lineweight',
    'linetype_scale', 'transparency', 'space', 'text', 'block_name',
  ]);
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => row.labelKey), [
    'selection_filter.property.object', 'selection_filter.property.color',
    'selection_filter.property.layer', 'selection_filter.property.linetype',
    'selection_filter.property.lineweight', 'selection_filter.property.linetype_scale',
    'selection_filter.property.transparency', 'selection_filter.property.space',
    'selection_filter.property.text', 'selection_filter.property.block_name',
  ]);
  assert.deepEqual(SELECTION_FILTER_PROPERTIES.map(row => en[row.labelKey]), [
    'Object', 'Color', 'Layer', 'Linetype', 'Lineweight',
    'Linetype scale', 'Transparency', 'Space', 'Text', 'Block name',
  ]);

  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => row.id), [
    'begin_and', 'begin_or', 'begin_xor', 'begin_not',
    'end_and', 'end_or', 'end_xor', 'end_not',
  ]);
  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => row.labelKey), [
    'selection_filter.operator.begin_and', 'selection_filter.operator.begin_or',
    'selection_filter.operator.begin_xor', 'selection_filter.operator.begin_not',
    'selection_filter.operator.end_and', 'selection_filter.operator.end_or',
    'selection_filter.operator.end_xor', 'selection_filter.operator.end_not',
  ]);
  assert.deepEqual(SELECTION_FILTER_OPERATORS.map(row => en[row.labelKey]), [
    'Begin AND', 'Begin OR', 'Begin XOR', 'Begin NOT',
    'End AND', 'End OR', 'End XOR', 'End NOT',
  ]);

  assert.deepEqual(SELECTION_FILTER_AXIS_ROWS.map(row => row.id), ['x', 'y', 'z']);
  assert.deepEqual(SELECTION_FILTER_AXIS_ROWS.map(row => en[row.labelKey]), ['X:', 'Y:', 'Z:']);
  assert.equal(SELECTION_FILTER_AXIS_OPERATOR, '=');

  // The expression sample names the host's real structured command form.
  assert.equal(SELECTION_FILTER_EXPRESSION_SAMPLE, 'FILTER (AND (LAYER = "Walls") ...)');
  assert.equal(SELECTION_FILTER_NAME_MAX, 18, 'filter.nfl name limit');
});

test('only Cancel is live: every builder and named-filter button is pending', () => {
  assert.deepEqual(SELECTION_FILTER_BUTTONS.map(button => button.id), [
    'select', 'add_to_list', 'substitute', 'add_selected_object',
    'edit_item', 'delete', 'clear_list', 'delete_current_filter_list',
    'apply', 'cancel', 'help',
  ]);
  for (const button of SELECTION_FILTER_BUTTONS) {
    if (button.id === 'cancel') {
      assert.equal(button.enabled, true, 'cancel closes the dialog');
      assert.equal(button.pending, false);
    } else {
      assert.equal(button.enabled, false, `${button.id} is a disabled placeholder`);
      assert.equal(button.pending, true, `${button.id} is pending`);
      assert.equal(typeof en[button.labelKey], 'string', button.labelKey);
      assert.equal(typeof zh[button.labelKey], 'string', button.labelKey);
    }
  }
  assert.equal(selectionFilterButton('apply').enabled, false);
  assert.equal(selectionFilterButton('apply').pending, true);
  assert.equal(selectionFilterButton('cancel').enabled, true);
  assert.throws(() => selectionFilterButton('nope'), /unknown selection filter button/);
});

test('the dialog model reports document state but Apply is never enabled', () => {
  assert.deepEqual(selectionFilterDialogModel(LOADED), {
    hasDocument: true,
    loading: false,
    applyEnabled: false,
    currentName: null,
  });
  assert.deepEqual(selectionFilterDialogModel(null), {
    hasDocument: false,
    loading: false,
    applyEnabled: false,
    currentName: null,
  });
  assert.deepEqual(selectionFilterDialogModel(undefined), {
    hasDocument: false,
    loading: false,
    applyEnabled: false,
    currentName: null,
  });
  const loading = selectionFilterDialogModel({ ...LOADED, loading: true });
  assert.equal(loading.hasDocument, false);
  assert.equal(loading.loading, true);
  assert.equal(loading.applyEnabled, false);

  const noDocument = selectionFilterDialogModel({ ...LOADED, documentLabel: null });
  assert.equal(noDocument.hasDocument, false);
  assert.equal(noDocument.loading, false);
  assert.equal(noDocument.applyEnabled, false, 'Apply is disabled with no document too');
  // A source status without the loading flag still counts as a ready document.
  assert.equal(selectionFilterDialogModel({ documentLabel: 'fixture.dwg' }).hasDocument, true);
});

test('the chrome surface store opens and closes selectionFilter idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, true);
  // One chrome float at a time: opening another surface closes this dialog.
  openLayerWalk();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  openQuickSelect();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  openSelectionFilter();
  closeSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false);
  closeSelectionFilter();
  assert.equal(chromeSurfaceSnapshot().selectionFilter, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog renders the official layout with disabled pending placeholders only', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="selection-filter-heading"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("import './object-selection-filters.css'"));
  assert.ok(dialog.includes("t('selection_filter.title')"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');

  // Section labels and fields in officially ordered positions.
  const order = [
    "t('selection_filter.list.label')",
    't(SELECTION_FILTER_LIST_EMPTY_KEY)',
    "t('selection_filter.group.select')",
    't(SELECTION_FILTER_BUILDER_HINT_KEY)',
    'SELECTION_FILTER_PROPERTIES.map',
    'SELECTION_FILTER_OPERATORS.map',
    'value={SELECTION_FILTER_EXPRESSION_SAMPLE}',
    'SELECTION_FILTER_AXIS_ROWS.map',
    'label(\'add_to_list\')',
    'label(\'substitute\')',
    'label(\'add_selected_object\')',
    'label(\'edit_item\')',
    'label(\'delete\')',
    'label(\'clear_list\')',
    "t('selection_filter.group.named')",
    't(SELECTION_FILTER_CURRENT_NONE_KEY)',
    "t('selection_filter.save_as')",
    'label(\'delete_current_filter_list\')',
    'label(\'apply\')',
    'label(\'cancel\')',
    'label(\'help\')',
  ];
  let previous = -1;
  for (const needle of order) {
    const index = dialog.indexOf(needle);
    assert.ok(index > previous, `${needle} must appear after the previous field`);
    previous = index;
  }

  // The model drives the projection and the real expression sample is shown.
  assert.ok(dialog.includes('selectionFilterDialogModel(shell.status)'));
  assert.ok(dialog.includes('SELECTION_FILTER_EXPRESSION_SAMPLE'));
  assert.ok(dialog.includes('SELECTION_FILTER_NAME_MAX'));
  assert.ok(dialog.includes('model.hasDocument'));
  assert.ok(dialog.includes('SELECTION_FILTER_NO_DOCUMENT_KEY'));
  assert.ok(dialog.includes('SELECTION_FILTER_LOADING_KEY'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_PENDING_NOTE_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_PENDING_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_NAMED_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_APPLY_HINT_KEY)'));
  assert.ok(dialog.includes('selection-filter-pending-note'));
  assert.equal(dialog.includes('data-pending="true"'), true);

  // No pending control writes anything: no onChange anywhere, and onClick only
  // closes the dialog (header close and Cancel).
  assert.equal(dialog.includes('onChange'), false, 'no writable pending control');
  assert.equal(dialog.includes('defaultChecked'), false, 'no fake checked default');
  assert.equal(dialog.includes('invoke('), false, 'the dialog never sends a host command');
  assert.equal(dialog.includes('submitCommand'), false, 'Apply does not fabricate selection');
  assert.equal((dialog.match(/onClick=\{onClose\}/g) ?? []).length, 2, 'close + Cancel only');
  assert.ok(dialog.includes('<Button ref={cancelRef} onClick={onClose}>'));

  // Every button/select/input/textarea is either the live Cancel or a disabled
  // placeholder carrying data-pending="true".
  const tags = [...dialog.matchAll(/<(Button|button|select|input|textarea)\b[\s\S]*?>/g)]
    .map(match => match[0]);
  assert.ok(tags.length >= 15, `expected the full control set, saw ${tags.length}`);
  const live = tags.filter(tag => tag.includes('onClick={onClose}') && !tag.includes('disabled'));
  assert.equal(live.length, 1, 'only Cancel is a live control');
  for (const tag of tags) {
    if (live.includes(tag)) continue;
    assert.ok(tag.includes('disabled'), tag);
    assert.ok(tag.includes('data-pending="true"'), tag);
  }

  // Named-filter Current is disabled and shows <None>; Save As is a disabled
  // 18-character field; Apply/Help are disabled placeholders.
  assert.ok(dialog.includes("defaultValue=\"\""));
  assert.ok(dialog.includes('maxLength={SELECTION_FILTER_NAME_MAX}'));
  assert.ok(dialog.includes('placeholder={t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)}'));

  const css = await readModule('components/object-selection-filters.css');
  assert.ok(css.includes('.selection-filter__backdrop'));
  assert.ok(css.includes('.selection-filter__columns'));
  assert.ok(css.includes('.selection-filter__footer'));
  assert.ok(css.includes('.selection-filter__option[disabled]'));
  assert.ok(css.includes('.selection-filter__control[disabled]'));
  assert.ok(css.includes('.selection-filter__control[data-pending="true"]'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare FILTER to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly selectionFilter: boolean'));
  assert.ok(surfaces.includes('selectionFilter: false,'));
  assert.ok(surfaces.includes('export function openSelectionFilter()'));
  assert.ok(surfaces.includes('export function closeSelectionFilter()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { ObjectSelectionFiltersDialog } from './ObjectSelectionFiltersDialog.tsx'"));
  assert.ok(chrome.includes('state.selectionFilter'));
  assert.ok(chrome.includes('<ObjectSelectionFiltersDialog onClose={closeSelectionFilter} />'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openSelectionFilter,'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isSelectionFilterDialogCommand } from '../cad/selection-filter-dialog.ts'"));
  assert.ok(selectors.includes("readonly openSelectionFilter: () => void;"));
  assert.ok(selectors.includes("if (isSelectionFilterDialogCommand(text)) return { kind: 'selectionFilter' };"));
  assert.ok(selectors.includes("case 'selectionFilter': openSelectionFilter(); break;"));
});

test('the Object Selection Filters catalog keys exist in both languages with matching placeholders', () => {
  const keys = [
    'selection_filter.title', 'selection_filter.pending.note',
    'selection_filter.pending.hint', 'selection_filter.no_document',
    'selection_filter.loading', 'selection_filter.group.select',
    'selection_filter.group.named', 'selection_filter.property_list',
    'selection_filter.properties_heading', 'selection_filter.operators_heading',
    'selection_filter.expression_label', 'selection_filter.expression_hint',
    'selection_filter.select', 'selection_filter.add_to_list',
    'selection_filter.substitute', 'selection_filter.add_selected_object',
    'selection_filter.edit_item', 'selection_filter.delete',
    'selection_filter.clear_list', 'selection_filter.list.label',
    'selection_filter.list.empty', 'selection_filter.current',
    'selection_filter.current.none', 'selection_filter.named_hint',
    'selection_filter.save_as', 'selection_filter.save_as_placeholder',
    'selection_filter.delete_current_filter_list', 'selection_filter.apply',
    'selection_filter.apply_hint', 'selection_filter.cancel',
    'selection_filter.help', 'selection_filter.help_pending',
    'selection_filter.builder_hint', 'selection_filter.axis.x',
    'selection_filter.axis.y', 'selection_filter.axis.z',
    'selection_filter.axis_hint',
    'selection_filter.property.object', 'selection_filter.property.color',
    'selection_filter.property.layer', 'selection_filter.property.linetype',
    'selection_filter.property.lineweight', 'selection_filter.property.linetype_scale',
    'selection_filter.property.transparency', 'selection_filter.property.space',
    'selection_filter.property.text', 'selection_filter.property.block_name',
    'selection_filter.operator.begin_and', 'selection_filter.operator.begin_or',
    'selection_filter.operator.begin_xor', 'selection_filter.operator.begin_not',
    'selection_filter.operator.end_and', 'selection_filter.operator.end_or',
    'selection_filter.operator.end_xor', 'selection_filter.operator.end_not',
  ];
  assert.equal(keys.length, 55);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }

  // Catalog-key constants used by the dialog resolve to real entries.
  for (const key of [
    SELECTION_FILTER_PENDING_NOTE_KEY, SELECTION_FILTER_PENDING_HINT_KEY,
    SELECTION_FILTER_NO_DOCUMENT_KEY, SELECTION_FILTER_LOADING_KEY,
    SELECTION_FILTER_BUILDER_HINT_KEY, SELECTION_FILTER_EXPRESSION_HINT_KEY,
    SELECTION_FILTER_AXIS_HINT_KEY, SELECTION_FILTER_LIST_EMPTY_KEY,
    SELECTION_FILTER_NAMED_HINT_KEY, SELECTION_FILTER_APPLY_HINT_KEY,
    SELECTION_FILTER_HELP_PENDING_KEY, SELECTION_FILTER_CURRENT_NONE_KEY,
    SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY,
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }

  // Official AutoCAD 2024 English labels and honest boundary sentences.
  assert.equal(en['selection_filter.title'], 'Object Selection Filters');
  assert.equal(en['selection_filter.group.select'], 'Select Filter');
  assert.equal(en['selection_filter.group.named'], 'Named Filters');
  assert.equal(en['selection_filter.property_list'], 'Filter Property List');
  assert.equal(en['selection_filter.add_to_list'], 'Add to List');
  assert.equal(en['selection_filter.substitute'], 'Substitute');
  assert.equal(en['selection_filter.add_selected_object'], 'Add Selected Object <');
  assert.equal(en['selection_filter.edit_item'], 'Edit Item');
  assert.equal(en['selection_filter.delete'], 'Delete');
  assert.equal(en['selection_filter.clear_list'], 'Clear List');
  assert.equal(en['selection_filter.current'], 'Current:');
  assert.equal(en['selection_filter.current.none'], '<None>');
  assert.equal(en['selection_filter.save_as'], 'Save As...');
  assert.equal(en['selection_filter.delete_current_filter_list'], 'Delete Current Filter List');
  assert.equal(en['selection_filter.apply'], 'Apply');
  assert.equal(en['selection_filter.cancel'], 'Cancel');
  assert.equal(en['selection_filter.help'], 'Help');
  assert.match(en['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(en['selection_filter.pending.note'], /FILTER <expr>/);
  assert.match(en['selection_filter.expression_hint'], /FILTER \(AND \(LAYER = "Walls"\) \.\.\.\)/);
  assert.match(en['selection_filter.named_hint'], /18 characters/);
  assert.match(en['selection_filter.apply_hint'], /never fabricates a selection/);
  assert.match(zh['selection_filter.pending.note'], /filter\.nfl/);
  assert.match(zh['selection_filter.expression_hint'], /FILTER \(AND \(LAYER = "Walls"\) \.\.\.\)/);
});
