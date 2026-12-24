// Concept Materials panel Edit view split structure (round 177).
//
// The Materials body keeps every shared state owner, the draft, the tile refs,
// the selection and the command dispatch while the Edit tab markup lives in
// MaterialsPanelEdit.tsx. This suite pins the named export, the import/render
// chain, the DOM/aria contract, the exact import set, the no-cycle boundary,
// the state ownership and the line headroom so the Edit markup cannot drift
// back into the panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/MaterialsPanel.tsx';
const EDIT = 'domains/concept/MaterialsPanelEdit.tsx';
const GALLERY = 'domains/concept/MaterialsGallery.tsx';
const PREVIEW = 'domains/concept/MaterialsPreview.tsx';
const HELPER = 'domains/concept/materials-panel.ts';
const STORAGE = 'domains/concept/material-preview-storage.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Edit view is a named component imported and rendered by the panel after the tabs', async () => {
  const panel = await readModule(PANEL);
  const edit = await readModule(EDIT);
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');

  assert.match(edit, /export function MaterialsPanelEdit\(/);
  assert.ok(edit.includes('interface MaterialsPanelEditProps {'));
  assert.ok(panel.includes("import { MaterialsPanelEdit } from './MaterialsPanelEdit.tsx';"));
  assert.match(panel, /<MaterialsPanelEdit\b/);
  assert.equal(panel.split('<MaterialsPanelEdit').length - 1, 1, 'one render site');
  assert.ok(!panel.includes('export function MaterialsPanelEdit('));
  assert.ok(!panel.includes('interface MaterialsPanelEditProps'));
  assert.ok(!panel.includes('function MaterialOpacityField('));
  assert.ok(!panel.includes('interface OpacityFieldProps'));
  assert.ok(edit.includes('function MaterialOpacityField('));
  assert.ok(edit.includes('interface OpacityFieldProps'));

  // DOM order: preview, name row, tabs, then the Select/Edit tab bodies, then
  // the shared browser/report actions. Source order is Render order.
  const previewAt = panel.indexOf('<MaterialsPreview');
  const headerAt = panel.indexOf('<MaterialsPanelHeader');
  const tabsAt = panel.indexOf('<MaterialsPanelTabs');
  const galleryAt = panel.indexOf('<MaterialsGallery');
  const editAt = panel.indexOf('<MaterialsPanelEdit');
  const actionsAt = panel.indexOf('<MaterialsPanelActions');
  assert.ok(previewAt > 0, 'preview is rendered');
  assert.ok(headerAt > previewAt, 'the name row follows the preview');
  assert.ok(tabsAt > headerAt, 'the tabs follow the name row');
  assert.ok(galleryAt > tabsAt, 'the Select view follows the tabs');
  assert.ok(editAt > galleryAt, 'the Edit view follows the tabs in the other branch');
  assert.ok(actionsAt > editAt, 'the shared actions follow the tab bodies');
  assert.ok(header.includes('concept-materialsPanel__nameRow'), 'the header draws the name row');
  assert.ok(tabs.includes('concept-materialsPanel__tabs'), 'the tabs module draws the tab strip');
  assert.ok(actions.includes('concept-materialsPanel__actions'), 'the actions module draws the footer');

  // The body binds every shared value as an explicit prop.
  for (const needle of [
    'material={material}',
    'draft={editDraft}',
    'opacityPercent={opacityPercent}',
    'textureValid={textureValid}',
    'canEditMaterial={canEditMaterial}',
    'canSave={canSave}',
    'canDelete={canDelete}',
    'draftInvalid={draftInvalid}',
    'showChoose={documentLabel !== null && documentMaterials.length > 0 && material === null}',
    'documentEmpty={documentEmpty}',
    'onTextureChange={updateTexture}',
    'onColorChange={updateColor}',
    'onOpacityCommit={updateOpacityPercent}',
    'onSave={commitEdit}',
    'onCancel={cancelEdit}',
    'onDelete={removeSelectedMaterial}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
});

test('the Edit view keeps the real Edit DOM, aria, disabled, title and callbacks', async () => {
  const edit = await readModule(EDIT);

  for (const needle of [
    'className="concept-materialsPanel__edit"',
    'role="tabpanel"',
    "aria-label={t('concept.materials.edit')}",
    '{documentEmpty}',
    '{showChoose ? (',
    "t('concept.materials.edit_choose')",
    'material !== null && draft !== null ? (',
    'className="concept-materialsPanel__form"',
    'role="group"',
    "aria-label={t('concept.materials.edit_named', { name: material.name })}",
    'checked={textureValid}',
    'disabled={!canEditMaterial || !textureValid}',
    'if (draft === null || event.currentTarget.checked) return;',
    'onTextureChange(null);',
    'className="concept-materialsPanel__textureInput"',
    "value={draft.texture ?? ''}",
    'disabled={!canEditMaterial}',
    'spellCheck={false}',
    "aria-label={t('concept.materials.edit_texture')}",
    'aria-invalid={draft.texture !== null && !textureValid}',
    "title={t('concept.materials.edit_texture_hint')}",
    "onTextureChange(value === '' ? null : value);",
    "t('concept.materials.edit_texture_hint')",
    "t('concept.materials.edit_use_texture_hint')",
    "t('concept.materials.edit_use_texture')",
    'concept-materialsPanel__disabledField',
    'value=""',
    'readOnly',
    'aria-label={t(materialUnavailableLabelKey(\'image_size\'))}',
    "renderUnavailableCheck('colorize')",
    "renderUnavailableCheck('metalness')",
    "renderUnavailableCheck('roughness')",
    "renderUnavailableCheck('invert')",
    "renderUnavailableCheck('normal')",
    "renderUnavailableCheck('ambient_occlusion')",
    'htmlFor="concept-material-color"',
    'id="concept-material-color"',
    'type="color"',
    'value={draft.color}',
    'onColorChange(event.currentTarget.value);',
    'concept-materialsPanel__colorValue',
    '<MaterialOpacityField',
    'key={material.name}',
    'percent={opacityPercent}',
    "label={t('concept.materials.edit_opacity')}",
    'onCommit={onOpacityCommit}',
    'type="range"',
    'type="number"',
    "t(materialUnavailableLabelKey('section_fill'))",
    'concept-materialsPanel__disabledAction',
    'draftInvalid ? (',
    'concept-materialsPanel__invalid',
    'role="alert"',
    "t('concept.materials.edit_invalid')",
    'concept-materialsPanel__editActions',
    'disabled={!canSave}',
    'onClick={onSave}',
    "t('concept.materials.edit_save')",
    'onClick={onCancel}',
    "t('concept.materials.edit_cancel')",
    'disabled={!canDelete}',
    "title={t('concept.materials.delete_named', { name: material.name })}",
    'onClick={onDelete}',
    "t('concept.materials.delete')",
  ]) {
    assert.ok(edit.includes(needle), needle);
  }
  assert.equal((edit.match(/type="range"/g) ?? []).length, 1, 'only the real opacity slider');
  assert.equal((edit.match(/type="number"/g) ?? []).length, 1, 'only the real opacity percent field');
  assert.equal((edit.match(/type="checkbox"/g) ?? []).length, 2, 'texture checkbox plus one shared unavailable checkbox helper');

  const panelAt = edit.indexOf('concept-materialsPanel__edit');
  const formAt = edit.indexOf('concept-materialsPanel__form');
  const actionsAt = edit.indexOf('concept-materialsPanel__editActions');
  assert.ok(panelAt >= 0 && panelAt < formAt && formAt < actionsAt, 'tab panel, form, then actions');
  assert.ok(edit.indexOf('{documentEmpty}') < formAt, 'the empty document notice precedes the form');
  assert.ok(edit.indexOf('{showChoose ? (') < formAt, 'the choose notice precedes the form');
  assert.ok(edit.indexOf('concept-materialsPanel__textureInput') < edit.indexOf('type="color"'));
  assert.ok(edit.indexOf('type="color"') < edit.indexOf('<MaterialOpacityField'));
  assert.ok(edit.indexOf('<MaterialOpacityField') < edit.indexOf("renderUnavailableCheck('metalness')"));

  const beforeActions = edit.slice(formAt, actionsAt);
  assert.doesNotMatch(
    beforeActions,
    /runCommand|dispatch|MATERIAL\s+"/,
    'the Edit fields neither dispatch nor print fake commands',
  );
  assert.doesNotMatch(beforeActions, /value=\{\d/, 'no fabricated numeric values');
});

test('the Edit view imports only its display boundary; the body owns every shared owner', async () => {
  const panel = await readModule(PANEL);
  const edit = await readModule(EDIT);
  const gallery = await readModule(GALLERY);
  const preview = await readModule(PREVIEW);
  const helper = await readModule(HELPER);
  const storage = await readModule(STORAGE);

  assert.deepEqual(importSet(edit), [
    '../../context.ts',
    './materials-panel.ts',
    './materials.ts',
    'react',
  ]);
  for (const match of edit.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  // Only types come from the panel helper's sibling command module.
  assert.match(edit, /import type \{ DocumentMaterial, MaterialDraft \} from '\.\/materials\.ts';/);
  assert.doesNotMatch(edit, /^import \{[^}]*\} from ['"]\.\/materials\.ts['"]/m);
  assert.ok(edit.includes("import { materialUnavailableLabelKey } from './materials-panel.ts';"));
  assert.ok(edit.includes("import type { MaterialUnavailableField } from './materials-panel.ts';"));
  assert.ok(edit.includes("import { useI18n } from '../../context.ts';"));

  // No cycle: the Edit view never imports the body or its siblings, and no
  // sibling/helper/storage imports the Edit view back.
  assert.doesNotMatch(edit, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(edit, /from ['"][^'"]*MaterialsGallery[^'"]*['"]/);
  assert.doesNotMatch(edit, /from ['"][^'"]*MaterialsPreview[^'"]*['"]/);
  assert.doesNotMatch(edit, /MaterialsGallery|MaterialsPreview/);
  for (const [name, source] of [
    ['gallery', gallery],
    ['preview', preview],
    ['helper', helper],
    ['storage', storage],
  ]) {
    assert.ok(!source.includes('MaterialsPanelEdit'), `${name}: no import cycle to the Edit view`);
  }
  assert.doesNotMatch(gallery, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(preview, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);

  // Display-only apart from the moved opacity text buffer: no shared state,
  // refs, shell, commands, IPC, storage, listeners or global DOM access.
  assert.equal((edit.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'only the opacity text buffer');
  assert.equal((edit.match(/\buseEffect\(/g) ?? []).length, 1, 'only the opacity text sync');
  assert.doesNotMatch(edit, /\buse(Ref|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore)\b/);
  for (const forbidden of [
    'useShell', 'shell.', 'invoke(', 'runCommand', 'submitCommand', 'readMaterials',
    'openMaterialsBrowser', 'cad_command', 'cad_set_', 'localStorage', 'sessionStorage',
    'addEventListener', 'window.', 'document.',
    'setSelectedName', 'setEditor', 'setTab', 'setPaletteSource', 'setModeMenu',
    'setMaterialThumbnailMode',
  ]) {
    assert.ok(!edit.includes(forbidden), `edit must not contain ${forbidden}`);
  }
  assert.doesNotMatch(edit, /^import ['"]/m, 'no side-effect import');

  // Every shared state owner, the draft update, the gesture/selection handlers
  // and the real save/cancel/delete dispatch stay in the panel.
  for (const needle of [
    "const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });",
    "const [tab, setTab] = useState<'select' | 'edit'>('select');",
    "const [paletteSource, setPaletteSource] = useState<MaterialPaletteSource>('document');",
    'const [selectedName, setSelectedName] = useState<string | null>(null);',
    'const [editor, setEditor] = useState<',
    'const [modeMenu, setModeMenu] = useState<MenuAnchor | null>(null);',
    'const tileRefs = useRef<Array<HTMLButtonElement | null>>([]);',
    'const updateDraft = (next: MaterialDraft) => {',
    'const commitEdit = () => {',
    'const removeSelectedMaterial = () => {',
    'const updateTexture = (texture: string | null) => {',
    'const updateColor = (color: string) => {',
    'const updateOpacityPercent = (percent: number) => {',
    'const cancelEdit = () => setEditor(null);',
    'const canDelete = canEditMaterial && deleteCommand !== null;',
    'const opacityPercent = editDraft === null ? 0 : materialOpacityPercent(editDraft.transparency);',
    'materialEditCommands(material, editDraft)',
    'materialDeleteCommand(material.name)',
    'readMaterials(invoke)',
    'shell.runCommand(deleteCommand)',
    'for (const command of saveCommands) shell.runCommand(command);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 7, 'shared state and the local query stay in the body');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 3, 'shared effects plus the search reset stay in the body');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 1, 'only the tile ref array');
  assert.equal((panel.match(/\buseMemo\(/g) ?? []).length, 2, 'the entry and name derivations stay');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared mode store stays');
  assert.equal((panel.match(/\binvoke\b/g) ?? []).length, 3, 'the import name, module path and read call');
  assert.equal(
    (panel.match(/\buseState(?:<|\()/g) ?? []).length + (edit.match(/\buseState(?:<|\()/g) ?? []).length,
    8,
    'the body and the moved opacity buffer keep the existing seven state components plus the local query',
  );
  assert.equal(
    (panel.match(/\buseEffect\(/g) ?? []).length + (edit.match(/\buseEffect\(/g) ?? []).length,
    4,
    'the body and the moved opacity sync keep the existing effects plus the search reset',
  );
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const edit = await readModule(EDIT);

  const panelLines = physicalLines(panel);
  const editLines = physicalLines(edit);
  assert.ok(panelLines >= 350 && panelLines <= 440, `MaterialsPanel.tsx is ${panelLines} lines`);
  assert.ok(editLines > 0 && editLines <= 1000, `MaterialsPanelEdit.tsx is ${editLines} lines`);
  assert.ok(panelLines < 1000, 'panel body under the code-file ceiling');

  for (const [name, source] of [['MaterialsPanel.tsx', panel], ['MaterialsPanelEdit.tsx', edit]]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the Edit view renders exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const match of edit.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  assert.ok(keys.size > 0, 'the Edit view renders catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.materials.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
