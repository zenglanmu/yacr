// Layer States Manager and Edit Layer State UI parity: the split component
// sources (no DOM), official column order, default-open restore panel, neutral
// copy, small New/Update/Rename and Import/Export dialogs, real write behavior
// and bilingual catalog keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
} from '../src/layers/layer-states.ts';
import {
  LAYER_STATE_EMPTY_CELL,
  LAYER_STATE_LIST_COLUMN_KEYS,
  layerStateSpaceLabelKey,
} from '../src/layers/layer-states-view.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const SOURCES = [
  'components/LayerStatesDialog.tsx',
  'components/LayerStateEditDialog.tsx',
  'components/LayerStatesPropertiesPanel.tsx',
  'components/LayerStateNamingDialog.tsx',
  'components/LayerStatesFileDialog.tsx',
  'layers/layer-states.ts',
  'layers/layer-states-view.ts',
];

test('the Manager is split into semantic dialogs and keeps the shared command funnel', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const naming = await readModule('components/LayerStateNamingDialog.tsx');
  const fileDialog = await readModule('components/LayerStatesFileDialog.tsx');
  const panel = await readModule('components/LayerStatesPropertiesPanel.tsx');
  const edit = await readModule('components/LayerStateEditDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes("export const LAYER_STATES_COMMAND = 'cad_layer_states'"));
  for (const name of SOURCES) {
    assert.ok((await readModule(name)).split('\n').length <= 1000, `${name} stays within the line limit`);
  }
  assert.ok(dialog.includes('readLayerStates(invoke)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'writes stay on the one command funnel');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-states-title"'));
  assert.ok(dialog.includes("import { LayerStatesPropertiesPanel } from './LayerStatesPropertiesPanel.tsx'"));
  assert.ok(dialog.includes("import { LayerStateNamingDialog } from './LayerStateNamingDialog.tsx'"));
  assert.ok(dialog.includes("import { LayerStatesFileDialog } from './LayerStatesFileDialog.tsx'"));
  assert.ok(dialog.includes("import { LayerStateEditDialog } from './LayerStateEditDialog.tsx'"));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.stopPropagation()'));
  assert.ok(dialog.includes('if (editName !== null || naming !== null || fileForm !== null) return;'));
  assert.ok(dialog.includes('confirmDelete'), 'delete is a two-step confirmation inside the dialog');
  assert.ok(dialog.includes("runRestoreOrDelete('restore'"), 'double-click/row restore shares the action path');
  assert.ok(dialog.includes("runRestoreOrDelete('delete'"));
  assert.ok(dialog.includes('onChanged?.()'));
  assert.ok(dialog.includes("t('layers.states.read_failed'"));
  assert.ok(dialog.includes("t('layers.states.write_failed'"));
  // The old inline forms moved into small sub-dialogs; the list top stays clean.
  assert.equal(dialog.includes('layer-states__new'), false);
  for (const id of ['layer-states-name', 'layer-states-description', 'layer-states-rename', 'layer-states-path']) {
    assert.equal(dialog.includes(`id="${id}"`), false, `inline ${id} moved out`);
  }
  assert.ok(dialog.includes("setNaming({ mode: 'new' })"));
  assert.ok(dialog.includes("setNaming({ mode: 'update', name: selected })"));
  assert.ok(dialog.includes("setNaming({ mode: 'rename', name: selected })"));
  // Naming dialog: State name + Description + OK/Cancel; rename uses a name field.
  assert.ok(naming.includes('role="dialog"'));
  assert.ok(naming.includes('aria-modal="true"'));
  assert.ok(naming.includes('aria-labelledby="layer-state-naming-title"'));
  assert.ok(naming.includes("'layers.states.new_title'"));
  assert.ok(naming.includes("'layers.states.update_title'"));
  assert.ok(naming.includes("'layers.states.rename_title'"));
  assert.ok(naming.includes("t('layers.states.name_label')"));
  assert.ok(naming.includes("t('layers.states.description_label')"));
  assert.ok(naming.includes("t('layers.states.ok')"));
  assert.ok(naming.includes("t('tool.cancel')"));
  assert.ok(naming.includes('id="layer-states-name"'));
  assert.ok(naming.includes('id="layer-states-description"'));
  assert.ok(naming.includes('id="layer-states-rename"'));
  assert.ok(naming.includes('nameRef.current?.focus?.()'));
  assert.ok(naming.includes('nameRef.current?.select?.()'));
  assert.ok(naming.includes("t('layers.states.description_placeholder')"));
  assert.ok(naming.includes("t('layers.states.new_placeholder')"));
  assert.ok(naming.includes('layer-states__sub-backdrop'));
  // File dialog keeps the real path/replace controls out of the list body.
  assert.ok(fileDialog.includes('id="layer-states-path"'));
  assert.ok(fileDialog.includes('checked={replaceExisting}'));
  assert.ok(fileDialog.includes("t('layers.states.replace_existing')"));
  assert.ok(fileDialog.includes("t('layers.states.path_placeholder')"));
  assert.ok(fileDialog.includes("layers.states.file_export_title"));
  assert.ok(fileDialog.includes("layers.states.file_import_title"));
  assert.ok(fileDialog.includes('id="layer-states-file-title"'));
  assert.ok(fileDialog.includes('layer-states__sub-backdrop'));
  // No leftover aria-describedby links to removed long paragraphs.
  for (const source of [dialog, edit, panel, naming, fileDialog]) {
    assert.equal(source.includes('aria-describedby'), false);
  }
});

test('the list columns follow the official order with readable Space and neutral Same as DWG', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const edit = await readModule('components/LayerStateEditDialog.tsx');
  const view = await readModule('layers/layer-states-view.ts');
  assert.ok(dialog.includes('LAYER_STATE_LIST_COLUMN_KEYS.map'));
  for (const key of [
    'layers.column.name', 'layers.states.col_space',
    'layers.states.col_same_as_dwg', 'layers.states.col_description',
  ]) {
    assert.ok(view.includes(`'${key}'`), `view column ${key}`);
  }
  assert.deepEqual(
    LAYER_STATE_LIST_COLUMN_KEYS.map(key => en[key]),
    ['Name', 'Space', 'Same as DWG', 'Description'],
  );
  assert.equal(layerStateSpaceLabelKey(0), 'layers.states.space.model');
  assert.equal(layerStateSpaceLabelKey(1), 'layers.states.space.layout');
  assert.equal(layerStateSpaceLabelKey(undefined), null);
  assert.equal(layerStateSpaceLabelKey(2), null);
  assert.equal(LAYER_STATE_EMPTY_CELL, '—');
  assert.ok(dialog.includes('layerStateSpaceLabelKey(row.spaceRaw)'));
  assert.ok(dialog.includes('LAYER_STATE_EMPTY_CELL'));
  assert.ok(dialog.includes("t('layers.states.same_as_dwg_unavailable')"));
  assert.ok(dialog.includes('row.description'));
  assert.equal(dialog.includes('row.spaceRaw ?? 0'), false);
  for (const old of ['space_raw_value', 'space_raw_note', 'columns_omitted', 'col_layers']) {
    assert.equal(dialog.includes(old), false, `no ${old} in the manager`);
  }
  // The Edit Layer State dialog shows the same readable Space value.
  assert.ok(edit.includes('layerStateSpaceLabelKey(row.spaceRaw)'));
  assert.equal(edit.includes('space_raw_value'), false);
  assert.equal(edit.includes('space_raw_note'), false);
});

test('the restore panel defaults open and New/Update keep the real metadata and mask writes', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const naming = await readModule('components/LayerStateNamingDialog.tsx');
  const panel = await readModule('components/LayerStatesPropertiesPanel.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(dialog.includes('const [propertiesExpanded, setPropertiesExpanded] = useState(true);'));
  assert.ok(dialog.includes('<LayerStatesPropertiesPanel'));
  assert.ok(dialog.includes('expanded={propertiesExpanded}'));
  assert.ok(panel.includes('hidden={!expanded}'));
  assert.ok(panel.includes('LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index)'));
  assert.ok(panel.includes('checked={layerStateMaskHasBit(mask, index)}'));
  assert.ok(panel.includes('onChange={() => onToggle(index)}'));
  assert.ok(panel.includes('layerStateMaskUnknownBits(mask)'));
  assert.ok(panel.includes("t('layers.states.mask_unknown_bits', { mask: unknownBits })"));
  assert.ok(panel.includes("t('layers.states.select_all')"));
  assert.ok(panel.includes("t('layers.states.clear_all')"));
  assert.ok(dialog.includes('toggleLayerStateMaskBit(mask, index)'));
  assert.ok(dialog.includes('setMaskDraft(LAYER_STATE_MASK_ALL)'));
  assert.ok(dialog.includes('setMaskDraft(0)'));
  assert.ok(dialog.includes('descriptionDraft'));
  assert.ok(naming.includes('initialDescription'));
  assert.ok(dialog.includes('initialDescription={descriptionDraft}'));
  assert.ok(dialog.includes('layerStateSaveCommand(name, description, mask)'));
  assert.ok(dialog.includes('layerStateUpdateCommand(name, description, mask)'));
  assert.ok(dialog.includes('normalizeLayerStateDescription(descriptionInput)'));
  assert.ok(dialog.includes('confirmLayerStateUpdate(name, await liveLayerCount(invoke), latest, description, mask)'));
  assert.ok(dialog.includes('layerStateRenameCommand(oldName, newName)'));
  assert.ok(dialog.includes('confirmLayerStateRename(before, latest, oldName, newName)'));
  assert.ok(dialog.includes("t('layers.states.description_invalid'"));
  assert.ok(dialog.includes("t('layers.states.update_metadata_mismatch'"));
  assert.ok(dialog.includes("'layers.states.save_unconfirmed'"));
  assert.ok(wire.includes('export function layerStateSaveCommand('));
  assert.ok(wire.includes('export function layerStateUpdateCommand('));
  assert.ok(wire.includes('refreshLayers(invoke)'), 'the live layer count cross-checks the snapshot size');
  for (const source of [dialog, panel, naming]) {
    assert.equal(source.includes('layers.states.mask_note'), false);
    assert.equal(source.includes('layer-states__pending'), false);
  }
});

test('restore stays mask-aware and unmodelled manager/Edit controls stay disabled with short titles', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const edit = await readModule('components/LayerStateEditDialog.tsx');
  assert.ok(dialog.includes('layerStateRestoreCommand(name, maskDraft)'));
  assert.ok(dialog.includes('restoreLayerStateAndConfirm(invoke, row, maskDraft)'));
  assert.ok(dialog.includes('layerStateRowReportsMask(row)'));
  for (const key of [
    'layers.states.restore_mask_unsupported_host', 'layers.states.restore_mismatch',
    'layers.states.restore_missing_layer', 'layers.states.restore_unconfirmed',
  ]) {
    assert.ok(dialog.includes(`t('${key}'`), `manager renders ${key}`);
  }
  assert.ok(dialog.includes('LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map('));
  assert.equal(dialog.match(/type="checkbox" disabled/g)?.length, 2, 'Xref + restore options');
  assert.equal(dialog.includes('defaultChecked'), false, 'placeholder checkboxes never fake a saved selection');
  assert.ok(dialog.includes("title={t('layers.states.pending_xref')}"));
  assert.ok(dialog.includes("t('layers.states.pending_restore_options')"));
  assert.ok(dialog.includes("title={t('layers.states.pending_help')}"));
  // Edit... is the read-only captured-layer dialog and never writes.
  assert.ok(edit.includes('aria-labelledby="layer-state-edit-title"'));
  assert.ok(edit.includes('row.layers ?? []'));
  assert.ok(edit.includes('LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index)'));
  assert.ok(edit.includes('checked={layerStateMaskHasBit(mask, index)}'));
  assert.ok(edit.includes('readOnly'));
  assert.ok(edit.includes("t('layers.states.select_layers_to_add')"));
  assert.ok(edit.includes("title={t('layers.states.pending_select_layers')}"));
  assert.ok(edit.includes("title={t('layers.states.pending_restore_options')}"));
  assert.ok(edit.includes("title={t('layers.states.pending_help')}"));
  assert.equal(edit.match(/type="checkbox" disabled/g)?.length, 1, 'restore options only');
  assert.equal(edit.includes('submitCommand'), false);
  assert.equal(edit.includes('onChanged'), false);
  assert.ok(edit.includes('layer.name ?? t(\'layers.states.edit_missing_layer\''));
  assert.ok(edit.includes('layers.states.value.by_layer'));
  assert.ok(edit.includes('layers.states.value.color_aci'));
  assert.ok(edit.includes('onClick={onClose}'));
  assert.ok(edit.includes("window.addEventListener('keydown', onKeyDown, true)"));
  for (const removed of [
    'layers.states.edit_intro', 'layers.states.edit_pending_note',
    'layers.states.edit_mask_readonly_note', 'layers.states.edit_no_properties',
    'layer-states__omitted', 'layer-states__pending',
  ]) {
    assert.equal(edit.includes(removed), false, `no ${removed}`);
  }
  // The Edit dialog still renders the real captured layer table read-only.
  for (const key of [
    'layers.states.edit_title', 'layers.states.edit_metadata_group',
    'layers.states.description_label', 'layers.states.col_space', 'layers.states.edit_mask_label',
    'layers.states.edit_layers_group', 'layers.states.edit_restore_group',
    'layers.states.edit_empty_layers', 'layers.states.col_xref',
    'layers.states.value.on', 'layers.states.value.off', 'layers.states.value.frozen',
    'layers.states.value.thawed', 'layers.states.value.locked', 'layers.states.value.unlocked',
    'layers.states.value.plot', 'layers.states.value.no_plot', 'layers.states.value.yes',
    'layers.states.value.no', 'layers.states.value.by_layer', 'layers.states.value.default',
  ]) {
    assert.ok(edit.includes(`'${key}'`), `edit renders ${key}`);
  }
  assert.ok(edit.includes('<table className="layer-states__layer-table">'));
  assert.ok(edit.includes('layers.map(layer => ('));
  assert.ok(edit.includes('layer.layerId'));
  assert.ok(edit.includes('layer.linetype'));
  assert.ok(edit.includes('layer.opacity'));
  assert.ok(edit.includes('layer.plotStyle'));
  assert.ok(edit.includes('layer.frozenInNewViewport'));
  assert.ok(edit.includes('layer.xrefDependent'));
});

test('Rename/Import/Export keep their real host writes inside the small dialogs', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const naming = await readModule('components/LayerStateNamingDialog.tsx');
  const fileDialog = await readModule('components/LayerStatesFileDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes('export function layerStateRenameCommand('));
  assert.ok(dialog.includes('runRename(naming.name, name)'));
  assert.ok(dialog.includes('confirmLayerStateRename(before, latest, oldName, newName)'));
  assert.ok(dialog.includes("t('layers.states.rename_hint')"));
  assert.ok(dialog.includes("t('layers.states.rename_invalid')"));
  assert.ok(dialog.includes("t('layers.states.renamed'"));
  assert.ok(dialog.includes("t('layers.states.rename_unconfirmed'"));
  assert.ok(naming.includes("t('layers.states.rename_label', { name: subjectName ?? '' })"));
  assert.ok(naming.includes('trimmedName !== subjectName'));
  assert.equal(dialog.includes('layer-states__rename-form'), false);
  assert.ok(dialog.includes("action.pendingKey !== null ? t(action.pendingKey) : undefined"));
  // Import/Export.
  assert.ok(wire.includes('export function layerStateExportCommand('));
  assert.ok(wire.includes('export function layerStateImportCommand('));
  assert.ok(dialog.includes('runExport(path)'));
  assert.ok(dialog.includes('runImport(path, replace)'));
  assert.ok(dialog.includes('confirmLayerStateExportStatus(status, name, path)'));
  assert.ok(dialog.includes('confirmLayerStateImportStatus(status, path, replace)'));
  assert.ok(dialog.includes('confirmLayerStateImport(before, latest, importedName, replace)'));
  assert.ok(dialog.includes("t('layers.states.export_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.import_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.path_invalid'"));
  assert.ok(dialog.includes("setFileForm('export')"));
  assert.ok(dialog.includes("setFileForm('import')"));
  assert.ok(dialog.includes('onSubmit={async (path, replace)'));
  assert.equal(dialog.includes('layer-states__file-form'), false);
  assert.equal(dialog.includes('id="layer-states-path"'), false);
  assert.ok(fileDialog.includes("'layers.states.import_action'"));
  assert.ok(fileDialog.includes("'layers.states.export_action'"));
  assert.ok(fileDialog.includes("'layers.states.import_path_label'"));
  assert.ok(fileDialog.includes("'layers.states.export_path_label'"));
  assert.ok(fileDialog.includes('role="alert"'));
  assert.ok(fileDialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
});

test('the dialog mirrors the official layout, neutral status copy and default-open panel', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const panel = await readModule('components/LayerStatesPropertiesPanel.tsx');
  const naming = await readModule('components/LayerStateNamingDialog.tsx');
  const fileDialog = await readModule('components/LayerStatesFileDialog.tsx');
  for (const key of [
    'layers.states.manager', 'layers.states.list_group', 'layers.states.xref_filter',
    'layers.states.restore_options', 'layers.states.current_state', 'layers.states.help',
    'layers.states.restore', 'layers.states.close', 'layers.states.collapse_properties',
    'layers.states.expand_properties', 'layers.states.pending_xref',
    'layers.states.pending_help', 'layers.states.pending_restore_options',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`), `dialog renders ${key}`);
  }
  for (const key of [
    'layers.states.properties_group', 'layers.states.select_all', 'layers.states.clear_all',
    'layers.states.mask_unknown_bits',
  ]) {
    assert.ok(panel.includes(`'${key}'`), `panel renders ${key}`);
  }
  for (const key of [
    'layers.states.new_title', 'layers.states.update_title', 'layers.states.rename_title',
    'layers.states.name_label', 'layers.states.description_label', 'layers.states.ok',
  ]) {
    assert.ok(naming.includes(`'${key}'`), `naming dialog renders ${key}`);
  }
  assert.ok(fileDialog.includes("'layers.states.file_import_title'"));
  assert.ok(fileDialog.includes("'layers.states.file_export_title'"));
  assert.ok(dialog.includes('aria-expanded={propertiesExpanded}'));
  assert.ok(dialog.includes("icon={propertiesExpanded ? 'chevronLeft' : 'chevronRight'}"));
  assert.ok(dialog.includes('onClick={() => setPropertiesExpanded(open => !open)}'));
  assert.equal(en['layers.states.current_state'], 'Current layer state: —');
  assert.equal(zh['layers.states.current_state'].includes('—'), true);
  assert.notEqual(zh['layers.states.current_state'], en['layers.states.current_state']);
  for (const source of [dialog, panel, naming, fileDialog]) {
    for (const fragment of [
      'layers.states.hint', 'layers.states.columns_omitted', 'layers.states.pending_note',
      'layers.states.mask_note', 'layers.states.space_raw_value',
      'layer-states__hint', 'layer-states__omitted', 'layer-states__pending',
    ]) {
      assert.equal(source.includes(fragment), false, `no ${fragment}`);
    }
  }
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
  const stateKeys = Object.keys(en).filter(key => key.startsWith('layers.states.'));
  const zhStateKeys = Object.keys(zh).filter(key => key.startsWith('layers.states.'));
  assert.deepEqual([...zhStateKeys].sort(), [...stateKeys].sort());
  for (const key of stateKeys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
  for (const key of [
    'layers.states.col_same_as_dwg', 'layers.states.same_as_dwg_unavailable',
    'layers.states.space.model', 'layers.states.space.layout',
    'layers.states.new_title', 'layers.states.update_title', 'layers.states.rename_title',
    'layers.states.file_import_title', 'layers.states.file_export_title',
  ]) {
    assert.ok(en[key]?.trim(), `en ${key}`);
    assert.ok(zh[key]?.trim(), `zh ${key}`);
  }
  for (const removed of [
    'layers.states.hint', 'layers.states.save', 'layers.states.col_layers',
    'layers.states.columns_omitted', 'layers.states.pending_note',
    'layers.states.pending_edit', 'layers.states.pending_rename',
    'layers.states.pending_import', 'layers.states.pending_export',
    'layers.states.pending_restore_scope', 'layers.states.edit_intro',
    'layers.states.edit_no_properties', 'layers.states.edit_pending_note',
    'layers.states.space_raw_note', 'layers.states.space_raw_value',
    'layers.states.rename_action', 'layers.states.mask_note',
    'layers.states.edit_mask_readonly_note',
  ]) {
    assert.equal(en[removed], undefined, `en removed ${removed}`);
    assert.equal(zh[removed], undefined, `zh removed ${removed}`);
  }
  const placeholders = value => (String(value).match(/\{[a-z]+\}/gi) ?? []).sort().join(',');
  for (const key of stateKeys) {
    assert.equal(placeholders(zh[key]), placeholders(en[key]), key);
  }
  for (const banned of [
    'AutoCAD', '2024', 'this build', 'not modelled', 'not modeled', 'reference implementation',
  ]) {
    for (const key of stateKeys) {
      assert.equal(String(en[key]).toLowerCase().includes(banned.toLowerCase()), false, `${key} en ${banned}`);
      assert.equal(String(zh[key]).includes(banned), false, `${key} zh ${banned}`);
    }
  }
  for (const banned of ['\u672c\u6784\u5efa', '\u672a\u5efa\u6a21']) {
    for (const key of stateKeys) {
      assert.equal(String(zh[key]).includes(banned), false, `${key} zh banned`);
    }
  }
  for (const name of [...SOURCES, 'components/LayersPaletteTools.tsx']) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff]/.test(source), false, name);
  }
  for (const key of [
    ...LAYER_STATE_PROPERTY_LABEL_KEYS, ...LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  ]) {
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
});

test('the dialog styles cover the official columns, split panels and sub-dialogs', async () => {
  const css = await readModule('components/layer-states.css');
  for (const token of ['var(--chrome-2)', 'var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--danger)', 'var(--accent-strong)']) {
    assert.ok(css.includes(token), `uses ${token}`);
  }
  assert.ok(css.includes('.layer-states__backdrop'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('.layer-states__row.is-selected'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px)'));
  assert.ok(css.includes('width: min(686px, calc(100vw - 32px))'));
  for (const selector of [
    '.layer-states__state-actions', '.layer-states__check', '.layer-states__properties',
    '.layer-states__current', '.layer-states__collapse', '.layer-states__details',
    '.layer-states__layer-table-wrap', '.layer-states__layer-table', '.layer-states__row-description',
    '.layer-states__row-space', '.layer-states__row-same', '.layer-states--edit',
    '.layer-states__sub-backdrop', '.layer-states__sub', '.layer-states__sub-body',
    '.layer-states__sub-field', '.layer-states__sub-actions',
  ]) {
    assert.ok(css.includes(selector), `styles ${selector}`);
  }
  for (const removed of [
    '.layer-states__hint', '.layer-states__new', '.layer-states__omitted',
    '.layer-states__pending', '.layer-states__rename-form', '.layer-states__file-form',
    '.layer-states__name-wide', '.layer-states__row-count',
  ]) {
    assert.equal(css.includes(removed), false, `no ${removed}`);
  }
  assert.match(css, /grid-template-columns: minmax\(0, 1\.2fr\) 52px 84px minmax\(0, 1fr\)/);
});
