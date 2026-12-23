// Concept Materials panel component split (round 163).
//
// The Materials body keeps every shared state owner, its handlers, the tile
// refs, the mode menu and the Edit form with the command dispatch while the
// preview box and the Select toolbar/grid live in their own display-only
// modules. This suite pins the split boundary, the named exports, the
// import/render chain, the import sets, the state ownership and the line
// headroom so the moved markup cannot drift back into the panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the preview box and Select gallery are named components imported and rendered by the panel', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');
  const trayBody = await readModule('domains/ui/tray-body.tsx');

  assert.match(gallery, /export function MaterialsGallery\(/);
  assert.match(preview, /export function MaterialsPreview\(/);
  assert.match(preview, /export function renderCube\(/);
  assert.ok(gallery.includes('interface MaterialsGalleryProps {'));
  assert.ok(preview.includes('interface MaterialsPreviewProps {'));

  assert.ok(panel.includes("import { MaterialsGallery } from './MaterialsGallery.tsx';"));
  assert.ok(panel.includes("import { MaterialsPreview } from './MaterialsPreview.tsx';"));
  assert.match(panel, /<MaterialsGallery\b/);
  assert.match(panel, /<MaterialsPreview\b/);
  assert.ok(!panel.includes('export function MaterialsGallery('));
  assert.ok(!panel.includes('export function MaterialsPreview('));
  assert.ok(!panel.includes('export function renderCube('));
  assert.ok(!panel.includes('interface MaterialsGalleryProps'));
  assert.ok(!panel.includes('interface MaterialsPreviewProps'));

  // The tray entry still reaches the same named body export.
  assert.ok(trayPanels.includes("export { MaterialsBody } from '../concept/MaterialsPanel.tsx';"));
  assert.match(panel, /export function MaterialsBody\(\)/);
  assert.match(trayBody, /case 'materials': return <MaterialsBody \/>;/);

  // The body binds its existing state, handlers and display values as props.
  for (const needle of [
    'entries={entries}',
    'selectedEntry={selectedEntry}',
    'paletteSource={paletteSource}',
    'available={available}',
    'canEditMaterial={canEditMaterial}',
    'canCreate={newCommand !== null}',
    'canCopy={copyCommand !== null}',
    'thumbnailMode={thumbnailMode}',
    'modeMenuOpen={modeMenu !== null}',
    'showEmpty={showEmpty}',
    'tileRefs={tileRefs}',
    'onGridKeyDown={onGridKeyDown}',
    'onGridContextMenu={onGridContextMenu}',
    'onCreate={createMaterial}',
    'onCopy={copySelectedMaterial}',
    'onToggleModeMenu={toggleModeMenu}',
    'onPaletteSource={setPaletteSource}',
    'onPaintSelected={paintSelected}',
    'onPaintEntry={paintEntry}',
    'entry={previewEntry}',
    'faces={selectedFaces}',
    'shape={previewShape}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  // The preview markup moved out of the body and keeps its real DOM contract.
  for (const selector of [
    'concept-materialsPanel__preview',
    'concept-materialsPanel__cube--preview',
    'concept-materialsPanel__flat--preview',
    'concept-materialsPanel__textureBadge',
  ]) {
    assert.ok(preview.includes(selector), `preview renders ${selector}`);
    assert.ok(!panel.includes(selector), `panel no longer renders ${selector}`);
  }
  for (const needle of [
    'role="img"',
    "aria-label={t('concept.materials.panel.preview_label')}",
    "renderCube(faces, 'concept-materialsPanel__cube--preview')",
    'style={{ backgroundColor: entry.color, opacity: faces.opacity }}',
    "title={t('concept.materials.panel.textured')}",
    'Icon name="image" size={12}',
  ]) {
    assert.ok(preview.includes(needle), needle);
  }

  // The Select toolbar/grid markup moved out of the body and keeps its DOM.
  for (const selector of [
    'concept-materialsPanel__select',
    'concept-materialsPanel__toolbar',
    'concept-materialsPanel__iconButton',
    'concept-materialsPanel__source',
    'concept-materialsPanel__grid',
    'concept-materialsPanel__cube--tile',
    'concept-materialsPanel__flat',
  ]) {
    assert.ok(gallery.includes(selector), `gallery renders ${selector}`);
    assert.ok(!panel.includes(selector), `panel no longer renders ${selector}`);
  }
  // The tile class stays in the body only as the keyboard handler's target
  // guard; no tile markup remains there.
  assert.ok(panel.includes("target.classList.contains('concept-materialsPanel__tile')"));
  assert.ok(!panel.includes('data-origin={entry.origin}'));
  assert.ok(!panel.includes('data-preview={shape}'));
  assert.ok(!panel.includes('ref={element => { tileRefs.current[index] = element; }}'));
  for (const needle of [
    'role="tabpanel"',
    "aria-label={t('concept.materials.select')}",
    'role="toolbar"',
    "aria-label={t('concept.materials.panel.toolbar')}",
    "t('concept.materials.panel.new')",
    "t('concept.materials.panel.copy')",
    "t('concept.materials.panel.source.document')",
    "t('concept.materials.panel.source_label')",
    'aria-haspopup="menu"',
    'aria-expanded={modeMenuOpen}',
    'showEmpty ? (',
    'data-origin={entry.origin}',
    'data-preview={shape}',
    'title={entry.name}',
    'aria-pressed={isSelected}',
    'disabled={!available}',
    'ref={element => { tileRefs.current[index] = element; }}',
    "renderCube(faces, 'concept-materialsPanel__cube--tile')",
    'onClick={() => onPaintEntry(entry)}',
    'key={`${entry.origin}:${entry.name}`}',
  ]) {
    assert.ok(gallery.includes(needle), needle);
  }

  // The shared shell, Edit form, actions and mode menu stay in the panel.
  for (const needle of [
    'concept-materialsPanel__nameRow',
    'concept-materialsPanel__tabs',
    'concept-materialsPanel__edit',
    'concept-materialsPanel__form',
    'concept-materialsPanel__editActions',
    'concept-materialsPanel__actions',
    'concept-materialsPanel__modeMenu',
    'role="menuitemradio"',
    'const documentEmpty =',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
});

test('the split components are display-only with exact imports and no cycle back', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  const gallery = await readModule('domains/concept/MaterialsGallery.tsx');
  const preview = await readModule('domains/concept/MaterialsPreview.tsx');
  const helper = await readModule('domains/concept/materials-panel.ts');
  const storage = await readModule('domains/concept/material-preview-storage.ts');

  const galleryImports = [...gallery.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(galleryImports)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    './materials-panel.ts',
    './MaterialsPreview.tsx',
    'react',
  ].sort());
  const previewImports = [...preview.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(previewImports)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    './materials-panel.ts',
  ].sort());

  // No import cycle: neither child imports the body, the helper or the storage
  // module, and the gallery's only sibling edge is the cube renderer.
  assert.doesNotMatch(gallery, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(preview, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/);
  assert.doesNotMatch(gallery, /from ['"][^'"]*materials\.ts['"]/);
  assert.doesNotMatch(preview, /from ['"][^'"]*materials\.ts['"]/);
  assert.doesNotMatch(preview, /MaterialsGallery/);
  assert.doesNotMatch(helper, /MaterialsGallery|MaterialsPreview/);
  assert.doesNotMatch(storage, /MaterialsGallery|MaterialsPreview/);

  for (const [name, source] of [['gallery', gallery], ['preview', preview]]) {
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
    'const commitEdit = () => {',
    'const removeSelectedMaterial = () => {',
    'const createMaterial = () => {',
    'const copySelectedMaterial = () => {',
    'const paintSelected = () => {',
    'const paintEntry = (entry: MaterialPanelEntry) => {',
    'const toggleModeMenu = (event: React.MouseEvent<HTMLButtonElement>) => {',
    'const onGridContextMenu = (event: React.MouseEvent<HTMLUListElement>) => {',
    'const onGridKeyDown = (event: React.KeyboardEvent<HTMLUListElement>) => {',
    'const previewShape = previewEntry === null',
    'readMaterials(invoke)',
    'materialPanelNewCommand(knownNames)',
    'materialPanelCopyCommand(selectedEntry.name, knownNames)',
    'materialEditCommands(material, editDraft)',
    'materialDeleteCommand(material.name)',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal(
    (panel.match(/\buseState(?:<|\()/g) ?? []).length,
    7,
    'the panel keeps every existing state component',
  );
  assert.equal(
    (panel.match(/\buseRef(?:<|\()/g) ?? []).length,
    1,
    'only the tile ref array',
  );
  assert.equal(
    (panel.match(/\buseEffect\(/g) ?? []).length,
    3,
    'the material read, mode-menu dismissal and opacity text sync effects stay',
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

  // Both modules stay under the ceiling; the panel stays in the target band
  // after handing the preview and Select markup to the children.
  const panelLines = panel.split('\n').length;
  const galleryLines = gallery.split('\n').length;
  const previewLines = preview.split('\n').length;
  assert.ok(panelLines >= 600 && panelLines <= 720, `MaterialsPanel.tsx is ${panelLines} lines`);
  assert.ok(galleryLines <= 1000, `MaterialsGallery.tsx is ${galleryLines} lines`);
  assert.ok(previewLines <= 1000, `MaterialsPreview.tsx is ${previewLines} lines`);

  // No copied reference, brand or development wording enters the panel or the
  // new display modules.
  for (const [name, source] of [
    ['panel', panel],
    ['gallery', gallery],
    ['preview', preview],
  ]) {
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(
      source,
      /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/,
      `${name}: neutral wording`,
    );
  }
});
