// Concept Materials panel component split (round 163).
//
// The Materials body keeps every shared state owner, its handlers, the tile
// refs, the mode menu and the command dispatch while the preview box, the
// Select toolbar/grid and the Edit form live in their own display modules.
// This suite pins the split boundary, the named exports, the import/render
// chain, the import sets, the state ownership and the line headroom so the
// moved markup cannot drift back into the panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the split components are display-only with exact imports and no cycle back', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const edit = await readModule('domains/concept/MaterialsPanelEdit.tsx');
  const header = await readModule('domains/concept/MaterialsPanelHeader.tsx');
  const tabs = await readModule('domains/concept/MaterialsPanelTabs.tsx');
  const notice = await readModule('domains/concept/MaterialsPanelNotice.tsx');
  const actions = await readModule('domains/concept/MaterialsPanelActions.tsx');
  const modeMenu = await readModule('domains/concept/MaterialsPanelModeMenu.tsx');
  const helper = await readModule('domains/concept/materials-panel.ts');
  const storage = await readModule('domains/concept/material-preview-storage.ts');

  const galleryImports = [...gallery.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(galleryImports)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    './materials-panel.ts',
    './MaterialsSearch.tsx',
    './MaterialsPreview.tsx',
    'react',
  ].sort());
  const previewImports = [...preview.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(previewImports)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    './materials-panel.ts',
  ].sort());
  const editImports = [...edit.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(editImports)].sort(), [
    '../../context.ts',
    './materials-panel.ts',
    './materials.ts',
    'react',
  ].sort());
  const headerImports = [...header.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(headerImports)].sort(), [
    '../../context.ts',
    './materials.ts',
  ].sort());
  const tabsImports = [...tabs.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(tabsImports)].sort(), ['../../context.ts']);
  const noticeImports = [...notice.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(noticeImports)].sort(), ['../../context.ts']);
  const actionsImports = [...actions.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(actionsImports)].sort(), ['../../context.ts']);
  const modeMenuImports = [...modeMenu.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(modeMenuImports)].sort(), [
    '../../context.ts',
    './materials-panel.ts',
  ].sort());

  // No import cycle: neither child imports the body, the helper or the storage
  // module, and the gallery's only sibling edge is the cube renderer.
  assert.doesNotMatch(gallery, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(preview, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(edit, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(gallery, /from ['"][^'"]*materials\.ts['"]/);
  assert.doesNotMatch(preview, /from ['"][^'"]*materials\.ts['"]/);
  assert.doesNotMatch(preview, /MaterialsGallery/);
  assert.doesNotMatch(gallery, /MaterialsPanelEdit/);
  assert.doesNotMatch(preview, /MaterialsPanelEdit/);
  for (const [name, source] of [
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.doesNotMatch(source, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/, `${name}: never imports the body`);
    assert.doesNotMatch(source, /MaterialsGallery|MaterialsPreview|MaterialsPanelEdit/, `${name}: no sibling cycle`);
  }
  assert.doesNotMatch(helper, /MaterialsGallery|MaterialsPreview|MaterialsPanelEdit|MaterialsPanelHeader|MaterialsPanelTabs|MaterialsPanelNotice|MaterialsPanelActions|MaterialsPanelModeMenu/);
  assert.doesNotMatch(storage, /MaterialsGallery|MaterialsPreview|MaterialsPanelEdit|MaterialsPanelHeader|MaterialsPanelTabs|MaterialsPanelNotice|MaterialsPanelActions|MaterialsPanelModeMenu/);

  for (const [name, source] of [
    ['gallery', gallery],
    ['preview', preview],
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.doesNotMatch(
      source,
      /\buse(State|Ref|Effect|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore)\b/,
      `${name}: display-only module owns no hooks`,
    );
    assert.doesNotMatch(
      source,
      /useShell|shell\.|invoke\(|runCommand|submitCommand|readMaterials|cad_command|cad_set_|localStorage|sessionStorage|addEventListener|window\.|document\./,
      `${name}: no shell, command, IPC or storage path`,
    );
    assert.doesNotMatch(
      source,
      /setSelectedName|setEditor|setTab|setPaletteSource|setModeMenu|setMaterialThumbnailMode/,
      `${name}: no state writes`,
    );
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
  }

  // The Edit view owns only the opacity text buffer; the draft, selection,
  // commands and every shared state write stay in the body.
  assert.match(edit, /import type \{ DocumentMaterial, MaterialDraft \} from '\.\/materials\.ts';/);
  assert.doesNotMatch(edit, /^import \{[^}]*\} from ['"]\.\/materials\.ts['"]/m);
  assert.doesNotMatch(edit, /\buse(Ref|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore)\b/);
  assert.doesNotMatch(
    edit,
    /useShell|shell\.|invoke\(|runCommand|submitCommand|readMaterials|openMaterialsBrowser|cad_command|cad_set_|localStorage|sessionStorage|addEventListener|window\.|document\./,
    'edit: no shell, command, IPC or storage path',
  );
  assert.doesNotMatch(
    edit,
    /setSelectedName|setEditor|setTab|setPaletteSource|setModeMenu|setMaterialThumbnailMode/,
    'edit: no shared state writes',
  );
  assert.doesNotMatch(edit, /^import ['"]/m, 'edit: no side-effect import');
  assert.equal((edit.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'edit: only the opacity text buffer');
  assert.equal((edit.match(/\buseEffect\(/g) ?? []).length, 1, 'edit: only the opacity text sync');

  // Every shared state owner, handler, effect and the command dispatch stayed
  // in the panel with the tile ref array and the single grid key handler.
  for (const needle of [
    "const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });",
    "const [tab, setTab] = useState<'select' | 'edit'>('select');",
    "const [paletteSource, setPaletteSource] = useState<MaterialPaletteSource>('document');",
    'const [selectedName, setSelectedName] = useState<string | null>(null);',
    'const [editor, setEditor] = useState<',
    'const [modeMenu, setModeMenu] = useState<MenuAnchor | null>(null);',
    'const tileRefs = useRef<Array<HTMLButtonElement | null>>([]);',
    'const updateDraft = (next: MaterialDraft) => {',
    'const changeName = (name: string) => {',
    'const commitEdit = () => {',
    'const removeSelectedMaterial = () => {',
    'const createMaterial = () => {',
    'const copySelectedMaterial = () => {',
    'const paintSelected = () => {',
    'const paintEntry = (entry: MaterialPanelEntry) => {',
    'const updateTexture = (texture: string | null) => {',
    'const updateColor = (color: string) => {',
    'const updateOpacityPercent = (percent: number) => {',
    'const cancelEdit = () => setEditor(null);',
    'const toggleModeMenu = (event: React.MouseEvent<HTMLButtonElement>) => {',
    'const selectThumbnailMode = (option: MaterialThumbnailMode) => {',
    'const onGridContextMenu = (event: React.MouseEvent<HTMLUListElement>) => {',
    'const onGridKeyDown = (event: React.KeyboardEvent<HTMLUListElement>) => {',
    'const previewShape = previewEntry === null',
    'const canDelete = canEditMaterial && deleteCommand !== null;',
    'const opacityPercent = editDraft === null ? 0 : materialOpacityPercent(editDraft.transparency);',
    'readMaterials(invoke)',
    'materialPanelNewCommand(knownNames)',
    'materialPanelCopyCommand(selectedEntry.name, knownNames)',
    'materialEditCommands(material, editDraft)',
    'materialDeleteCommand(material.name)',
    'const noticeKind: MaterialsPanelNoticeKind | null = state.phase === \'error\'',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal(
    (panel.match(/\buseState(?:<|\()/g) ?? []).length,
    7,
    'the panel keeps every shared state component',
  );
  assert.equal(
    (panel.match(/\buseState(?:<|\()/g) ?? []).length + (edit.match(/\buseState(?:<|\()/g) ?? []).length,
    8,
    'the panel and Edit view keep the existing seven state components plus the local query',
  );
  assert.equal(
    (panel.match(/\buseRef(?:<|\()/g) ?? []).length,
    1,
    'only the tile ref array',
  );
  assert.equal(
    (panel.match(/\buseEffect\(/g) ?? []).length,
    3,
    'the material read, search reset and mode-menu dismissal effects stay',
  );
  assert.equal(
    (panel.match(/\buseEffect\(/g) ?? []).length + (edit.match(/\buseEffect\(/g) ?? []).length,
    4,
    'the moved opacity text sync keeps the existing effects plus the search reset',
  );
  assert.equal((panel.match(/\buseMemo\(/g) ?? []).length, 2, 'the entry and name derivations stay');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared mode store stays');
  assert.equal(
    (panel.match(/\binvoke\b/g) ?? []).length,
    3,
    'the import name, the module path and the one read call',
  );
  assert.equal((panel.match(/const onGridKeyDown/g) ?? []).length, 1);
  assert.equal((gallery.match(/onKeyDown=/g) ?? []).length, 1);

  // All modules stay under the ceiling; the panel stays in the target band
  // after handing the preview, Select and Edit markup to the children.
  const panelLines = panel.split('\n').length;
  const galleryLines = gallery.split('\n').length;
  const previewLines = preview.split('\n').length;
  const editLines = edit.split('\n').length;
  const headerLines = header.split('\n').length;
  const tabsLines = tabs.split('\n').length;
  const noticeLines = notice.split('\n').length;
  const actionsLines = actions.split('\n').length;
  const modeMenuLines = modeMenu.split('\n').length;
  assert.ok(panelLines >= 350 && panelLines <= 440, `MaterialsPanel.tsx is ${panelLines} lines`);
  assert.ok(galleryLines <= 1000, `MaterialsGallery.tsx is ${galleryLines} lines`);
  assert.ok(previewLines <= 1000, `MaterialsPreview.tsx is ${previewLines} lines`);
  assert.ok(editLines > 0 && editLines <= 1000, `MaterialsPanelEdit.tsx is ${editLines} lines`);
  assert.ok(headerLines > 0 && headerLines <= 1000, `MaterialsPanelHeader.tsx is ${headerLines} lines`);
  assert.ok(tabsLines > 0 && tabsLines <= 1000, `MaterialsPanelTabs.tsx is ${tabsLines} lines`);
  assert.ok(noticeLines > 0 && noticeLines <= 1000, `MaterialsPanelNotice.tsx is ${noticeLines} lines`);
  assert.ok(actionsLines > 0 && actionsLines <= 1000, `MaterialsPanelActions.tsx is ${actionsLines} lines`);
  assert.ok(modeMenuLines > 0 && modeMenuLines <= 1000, `MaterialsPanelModeMenu.tsx is ${modeMenuLines} lines`);

  // No copied reference, brand or development wording enters the panel or the
  // new display modules.
  for (const [name, source] of [
    ['panel', panel],
    ['gallery', gallery],
    ['preview', preview],
    ['edit', edit],
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(
      source,
      /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/,
      `${name}: neutral wording`,
    );
  }
});
