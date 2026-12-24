// Concept Materials panel header/tabs/notice/actions/mode-menu split
// structure (round 185).
//
// The Materials body keeps every shared state owner, the draft, the tile refs,
// the grid keyboard handler, the read and dismissal effects and the command
// dispatch while the name row, Select/Edit tabs, notice line, footer actions
// and thumbnail-mode menu live in their own display modules. This suite pins
// the named exports, the import/render chain, the DOM order, the exact import
// sets, the no-cycle boundary, the display-only purity, the state ownership
// and the line headroom so the moved markup cannot drift back into the panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/MaterialsPanel.tsx';
const HEADER = 'domains/concept/MaterialsPanelHeader.tsx';
const TABS = 'domains/concept/MaterialsPanelTabs.tsx';
const NOTICE = 'domains/concept/MaterialsPanelNotice.tsx';
const ACTIONS = 'domains/concept/MaterialsPanelActions.tsx';
const MODE_MENU = 'domains/concept/MaterialsPanelModeMenu.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/;
const HOOKS = /\buse(State|Ref|Effect|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore)\b/;
const FORBIDDEN = /useShell|shell\.|invoke\(|runCommand|submitCommand|readMaterials|openMaterialsBrowser|cad_command|cad_set_|localStorage|sessionStorage|addEventListener|window\.|document\./;
const STATE_WRITES = /setSelectedName|setEditor|setTab|setPaletteSource|setModeMenu|setMaterialThumbnailMode/;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the header, tabs, notice, actions and mode menu are named components imported and rendered by the panel', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const tabs = await readModule(TABS);
  const notice = await readModule(NOTICE);
  const actions = await readModule(ACTIONS);
  const modeMenu = await readModule(MODE_MENU);

  const modules = [
    ['MaterialsPanelHeader', header],
    ['MaterialsPanelTabs', tabs],
    ['MaterialsPanelNotice', notice],
    ['MaterialsPanelActions', actions],
    ['MaterialsPanelModeMenu', modeMenu],
  ];
  for (const [name, source] of modules) {
    assert.match(source, new RegExp(`export function ${name}\\(`), `${name}: named export`);
    assert.ok(source.includes(`interface ${name}Props {`), `${name}: explicit props interface`);
    assert.ok(panel.includes(`import { ${name} } from './${name}.tsx';`), `${name}: imported by the body`);
    assert.match(panel, new RegExp(`<${name}\\b`), `${name}: rendered by the body`);
    assert.equal(panel.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.ok(!panel.includes(`export function ${name}(`), `${name}: not re-declared in the body`);
    assert.ok(!panel.includes(`interface ${name}Props`), `${name}: props stay in the module`);
  }

  // Render order (source order is DOM order): preview, name row, tabs, notice,
  // the Select/Edit tab body, the shared actions and the anchored mode menu.
  const order = [
    '<MaterialsPreview',
    '<MaterialsPanelHeader',
    '<MaterialsPanelTabs',
    '<MaterialsPanelNotice',
    '<MaterialsGallery',
    '<MaterialsPanelEdit',
    '<MaterialsPanelActions',
    '<MaterialsPanelModeMenu',
  ];
  let previous = -1;
  for (const marker of order) {
    const at = panel.indexOf(marker);
    assert.ok(at > previous, `${marker} follows the previous render site`);
    previous = at;
  }

  // The body binds each shared value and callback as an explicit prop.
  for (const needle of [
    'nameDraft={nameDraft}',
    'selectedName={selectedEntry?.name ?? null}',
    'canEditMaterial={canEditMaterial}',
    'onNameChange={changeName}',
    '<MaterialsPanelTabs tab={tab} onSwitchTab={switchTab} />',
    '<MaterialsPanelNotice kind={noticeKind} reason={state.reason} />',
    'canReadReport={canReadReport}',
    'onOpenBrowser={() => openMaterialsBrowser()}',
    "onReport={() => shell.runCommand('MATERIALS')}",
    'left={modeMenuPoint.left}',
    'top={modeMenuPoint.top}',
    'mode={thumbnailMode}',
    'onSelect={selectThumbnailMode}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  // The header renders the real name input and forwards typed values only.
  for (const needle of [
    'concept-materialsPanel__nameRow',
    'concept-materialsPanel__nameLabel',
    'concept-materialsPanel__nameInput',
    'type="text"',
    "value={nameDraft !== null ? nameDraft.name : (selectedName ?? '')}",
    'readOnly={nameDraft === null || !canEditMaterial}',
    'aria-readonly={nameDraft === null || !canEditMaterial}',
    "aria-label={t('concept.materials.edit_name')}",
    "t('concept.materials.edit_name')",
    "if (nameDraft === null || !canEditMaterial) return;",
    'onNameChange(event.currentTarget.value);',
  ]) {
    assert.ok(header.includes(needle), `header: ${needle}`);
  }

  // The tabs keep the real tablist/tab roles and forward the requested tab.
  for (const needle of [
    'concept-materialsPanel__tabs',
    'role="tablist"',
    "aria-label={t('concept.panel.materials')}",
    'role="tab"',
    "aria-selected={tab === 'select'}",
    "aria-selected={tab === 'edit'}",
    'concept-materialsPanel__tab',
    "onSwitchTab('select')",
    "onSwitchTab('edit')",
    "t('concept.materials.select')",
    "t('concept.materials.edit')",
  ]) {
    assert.ok(tabs.includes(needle), `tabs: ${needle}`);
  }
  assert.equal((tabs.match(/role="tab"/g) ?? []).length, 2, 'exactly the Select and Edit tabs');

  // The notice renders the error/no-document/loading lines from the body's kind.
  for (const needle of [
    'concept-materialsPanel__notice',
    "kind === 'error'",
    "t('concept.materials.error')",
    'role="alert"',
    'reason',
    "kind === 'no_document'",
    "t('concept.materials.no_document')",
    "kind === 'loading'",
    "t('concept.materials.loading')",
    'return null;',
  ]) {
    assert.ok(notice.includes(needle), `notice: ${needle}`);
  }

  // The actions keep the browser/report buttons, their labels and the gate.
  for (const needle of [
    'concept-materialsPanel__actions',
    'concept-panel__action',
    "t('concept.materials.browser')",
    "t('concept.materials.report')",
    'disabled={!canReadReport}',
    'onClick={() => onOpenBrowser()}',
    'onClick={() => onReport()}',
  ]) {
    assert.ok(actions.includes(needle), `actions: ${needle}`);
  }
  assert.equal((actions.match(/concept-panel__action/g) ?? []).length, 2, 'exactly the two actions');

  // The mode menu keeps the real radio-checked options and the clamped anchor.
  for (const needle of [
    'className="concept-materialsPanel__modeMenu"',
    'role="menu"',
    "aria-label={t('concept.materials.panel.mode_menu')}",
    'style={{ left: `${left}px`, top: `${top}px` }}',
    'onContextMenu={event => event.preventDefault()}',
    'MATERIAL_THUMBNAIL_MODES.map(option => (',
    'role="menuitemradio"',
    'aria-checked={mode === option}',
    'concept-materialsPanel__modeOption',
    "mode === option ? 'is-checked' : ''",
    'concept-materialsPanel__modeCheck',
    "mode === option ? '✓' : ''",
    'onClick={() => onSelect(option)}',
    't(materialThumbnailModeLabelKey(option))',
  ]) {
    assert.ok(modeMenu.includes(needle), `mode menu: ${needle}`);
  }
});

test('the moved markup is gone from the body while its owners and handlers stay', async () => {
  const panel = await readModule(PANEL);

  for (const needle of [
    'concept-materialsPanel__nameRow',
    'concept-materialsPanel__nameInput',
    'concept-materialsPanel__tabs',
    'role="tablist"',
    'role="tab"',
    'concept-materialsPanel__notice',
    'concept-materialsPanel__actions',
    'concept-panel__action',
    'role="menu"',
    'role="menuitemradio"',
    'aria-checked',
    'concept-materialsPanel__modeOption',
    'concept-materialsPanel__modeCheck',
    "t('concept.materials.browser')",
    "t('concept.materials.report')",
    "t('concept.materials.edit_name')",
    "t('concept.materials.select')",
    "t('concept.materials.error')",
    "t('concept.materials.no_document')",
    "t('concept.materials.loading')",
    "t('concept.panel.materials')",
    "t('concept.materials.panel.mode_menu')",
  ]) {
    assert.ok(!panel.includes(needle), `panel no longer renders ${needle}`);
  }
  // The only class-name mention left is the dismissal guard for the menu.
  assert.equal(
    (panel.match(/concept-materialsPanel__modeMenu/g) ?? []).length,
    1,
    'only the dismissal guard mentions the menu class',
  );
  assert.ok(panel.includes("target.closest('.concept-materialsPanel__modeMenu')"));

  // The state, derivations and callbacks stay owned by the body.
  for (const needle of [
    "const [state, setState] = useState<MaterialsState>({ phase: 'ready', answer: null, reason: '' });",
    "const [tab, setTab] = useState<'select' | 'edit'>('select');",
    "const [paletteSource, setPaletteSource] = useState<MaterialPaletteSource>('document');",
    "const [query, setQuery] = useState('');",
    'const [selectedName, setSelectedName] = useState<string | null>(null);',
    'const [editor, setEditor] = useState<',
    'const [modeMenu, setModeMenu] = useState<MenuAnchor | null>(null);',
    'const tileRefs = useRef<Array<HTMLButtonElement | null>>([]);',
    'const nameDraft = tab === \'edit\' && material !== null && editDraft !== null',
    'const noticeKind: MaterialsPanelNoticeKind | null = state.phase === \'error\'',
    '? \'error\'',
    ": documentLabel === null",
    "? 'no_document'",
    'state.phase === \'loading\' && state.answer === null',
    "? 'loading'",
    'const changeName = (name: string) => {',
    'updateDraft({ ...nameDraft, name });',
    'const switchTab = (next: \'select\' | \'edit\') => {',
    'if (next !== tab) setEditor(null);',
    'const selectThumbnailMode = (option: MaterialThumbnailMode) => {',
    'setMaterialThumbnailMode(option);',
    'setModeMenu(null);',
    'const toggleModeMenu = (event: React.MouseEvent<HTMLButtonElement>) => {',
    'const onGridContextMenu = (event: React.MouseEvent<HTMLUListElement>) => {',
    'const onGridKeyDown = (event: React.KeyboardEvent<HTMLUListElement>) => {',
    'function clampedMenuPosition(anchor: MenuAnchor)',
    'const modeMenuPoint = modeMenu === null ? null : clampedMenuPosition(modeMenu);',
    "setModeMenu({ x: rect.left, y: rect.bottom + 2 });",
    'setModeMenu({ x: event.clientX, y: event.clientY });',
    'const documentEmpty =',
    'materialPanelNewCommand(knownNames)',
    'materialPanelCopyCommand(selectedEntry.name, knownNames)',
    'materialEditCommands(material, editDraft)',
    'materialDeleteCommand(material.name)',
    'readMaterials(invoke)',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 7, 'panel keeps its state owners plus the local query');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 3, 'panel keeps its effects plus the search reset');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 1, 'only the tile ref array');
  assert.equal((panel.match(/\buseMemo\(/g) ?? []).length, 2, 'the entry and name derivations stay');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared mode store stays');
});

test('the split components are display-only with exact imports and no cycle back', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const tabs = await readModule(TABS);
  const notice = await readModule(NOTICE);
  const actions = await readModule(ACTIONS);
  const modeMenu = await readModule(MODE_MENU);

  assert.deepEqual(importSet(header), ['../../context.ts', './materials.ts']);
  assert.deepEqual(importSet(tabs), ['../../context.ts']);
  assert.deepEqual(importSet(notice), ['../../context.ts']);
  assert.deepEqual(importSet(actions), ['../../context.ts']);
  assert.deepEqual(importSet(modeMenu), ['../../context.ts', './materials-panel.ts']);

  // Explicit relative extensions and type-only imports.
  for (const [name, source] of [
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
  }
  assert.match(header, /import type \{ MaterialDraft \} from '\.\/materials\.ts';/);
  assert.doesNotMatch(header, /^import \{[^}]*\} from ['"]\.\/materials\.ts['"]/m);
  assert.match(modeMenu, /import type \{ MaterialThumbnailMode \} from '\.\/materials-panel\.ts';/);
  assert.match(header, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(tabs, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(notice, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(actions, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(modeMenu, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);

  // No cycle: no new display module imports the body or any sibling, and the
  // body imports each of them exactly once.
  for (const [name, source] of [
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.doesNotMatch(source, /from ['"][^'"]*MaterialsPanel[^'"]*['"]/, `${name}: never imports the body`);
    assert.doesNotMatch(
      source,
      /MaterialsGallery|MaterialsPreview|MaterialsPanelEdit/,
      `${name}: no sibling cycle`,
    );
  }
  for (const file of [
    './MaterialsPanelHeader.tsx',
    './MaterialsPanelTabs.tsx',
    './MaterialsPanelNotice.tsx',
    './MaterialsPanelActions.tsx',
    './MaterialsPanelModeMenu.tsx',
  ]) {
    const valueImports = panel.split('\n').filter(
      line => line.startsWith('import {') && line.endsWith(`from '${file}';`),
    ).length;
    assert.equal(
      valueImports,
      1,
      `panel imports ${file} once`,
    );
  }

  // Display-only: no state, refs, shared writes, shell, commands, IPC,
  // storage, listeners or global DOM access in any moved module.
  for (const [name, source] of [
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.doesNotMatch(source, HOOKS, `${name}: display-only module owns no hooks`);
    assert.doesNotMatch(source, FORBIDDEN, `${name}: no shell, command, IPC or storage path`);
    assert.doesNotMatch(source, STATE_WRITES, `${name}: no shared state writes`);
    assert.equal((source.match(/\buseI18n\(/g) ?? []).length, 1, `${name}: only the i18n read hook`);
  }

  for (const [name, source] of [
    ['header', header],
    ['tabs', tabs],
    ['notice', notice],
    ['actions', actions],
    ['modeMenu', modeMenu],
  ]) {
    assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 0, `${name}: no state`);
    assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 0, `${name}: no effect`);
  }
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 7, 'the shared state owners and the local query stay in the panel');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 3, 'the shared effects plus the search reset stay in the panel');
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const tabs = await readModule(TABS);
  const notice = await readModule(NOTICE);
  const actions = await readModule(ACTIONS);
  const modeMenu = await readModule(MODE_MENU);

  const panelLines = physicalLines(panel);
  const headerLines = physicalLines(header);
  const tabsLines = physicalLines(tabs);
  const noticeLines = physicalLines(notice);
  const actionsLines = physicalLines(actions);
  const modeMenuLines = physicalLines(modeMenu);
  assert.ok(panelLines >= 350 && panelLines <= 440, `MaterialsPanel.tsx is ${panelLines} lines`);
  assert.ok(panelLines < 1000, 'panel body under the code-file ceiling');
  assert.ok(headerLines > 0 && headerLines <= 200, `MaterialsPanelHeader.tsx is ${headerLines} lines`);
  assert.ok(tabsLines > 0 && tabsLines <= 200, `MaterialsPanelTabs.tsx is ${tabsLines} lines`);
  assert.ok(noticeLines > 0 && noticeLines <= 200, `MaterialsPanelNotice.tsx is ${noticeLines} lines`);
  assert.ok(actionsLines > 0 && actionsLines <= 200, `MaterialsPanelActions.tsx is ${actionsLines} lines`);
  assert.ok(modeMenuLines > 0 && modeMenuLines <= 200, `MaterialsPanelModeMenu.tsx is ${modeMenuLines} lines`);

  for (const [name, source] of [
    ['MaterialsPanel.tsx', panel],
    ['MaterialsPanelHeader.tsx', header],
    ['MaterialsPanelTabs.tsx', tabs],
    ['MaterialsPanelNotice.tsx', notice],
    ['MaterialsPanelActions.tsx', actions],
    ['MaterialsPanelModeMenu.tsx', modeMenu],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the panel and new display modules render exists in
  // both catalogs and stays in the Materials namespace.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set();
  for (const source of [panel, header, tabs, notice, actions, modeMenu]) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size >= 10, 'the split modules render catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  for (const key of [
    'concept.materials.edit_name',
    'concept.panel.materials',
    'concept.materials.select',
    'concept.materials.edit',
    'concept.materials.error',
    'concept.materials.no_document',
    'concept.materials.loading',
    'concept.materials.browser',
    'concept.materials.report',
    'concept.materials.panel.mode_menu',
  ]) {
    assert.ok(keys.has(key), `the moved markup still uses ${key}`);
  }
});
