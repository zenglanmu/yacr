// Concept Materials panel local search: the pure name filter, the filtered
// tile grid wiring, filtered-only grid keyboard navigation, honest no-match
// states, the search field's ARIA/clear/Escape/IME contract, the full-entry
// selection/edit/command paths, and the bilingual/scoped source contracts.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  filteredMaterialEntries,
  materialGridFocus,
  materialNameMatches,
} from '../src/domains/concept/materials-panel.ts';
import { readCatalog, readModule } from './helpers.ts';

const KEY = '4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png';
const PANEL = 'domains/concept/MaterialsPanel.tsx';
const GALLERY = 'domains/concept/MaterialsGallery.tsx';
const SEARCH = 'domains/concept/MaterialsSearch.tsx';
const CSS = 'domains/concept/concept-materials.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bstub\b|\bADR\b|\bcontract\b/;
const HOOKS = /\buse(State|Ref|Effect|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore)\b/;
const FORBIDDEN = /useShell|shell\.|invoke\(|runCommand|submitCommand|readMaterials|cad_command|cad_set_|localStorage|sessionStorage|addEventListener|window\.|document\./;

const ENTRIES = [
  { name: 'Glass', color: '#aadcf0', transparency: 0.6, texture: null, origin: 'document' },
  { name: 'Red', color: '#b22222', transparency: 0, texture: KEY, origin: 'document' },
  { name: 'Red Brick', color: '#8b0000', transparency: 0, texture: null, origin: 'builtin' },
  { name: 'Zinc', color: '#808080', transparency: 0.2, texture: null, origin: 'document' },
];

test('the local filter matches only the material name, case-insensitively with trim', () => {
  assert.equal(materialNameMatches('Glass', 'gla'), true);
  assert.equal(materialNameMatches('Glass', ' LASS '), true);
  assert.equal(materialNameMatches('Red Brick', 'brick'), true);
  assert.equal(materialNameMatches('Glass', ''), true);
  assert.equal(materialNameMatches('Glass', '   '), true);
  assert.equal(materialNameMatches('Glass', 'zinc'), false);

  assert.deepEqual(
    filteredMaterialEntries(ENTRIES, 'red').map(entry => entry.name),
    ['Red', 'Red Brick'],
  );
  assert.deepEqual(
    filteredMaterialEntries(ENTRIES, '  BRICK  ').map(entry => entry.name),
    ['Red Brick'],
  );
  // A blank query changes nothing and keeps the same list reference.
  assert.equal(filteredMaterialEntries(ENTRIES, ''), ENTRIES);
  assert.equal(filteredMaterialEntries(ENTRIES, '   '), ENTRIES);
  assert.deepEqual(filteredMaterialEntries(ENTRIES, 'does-not-exist'), []);

  // Only the real name is searched: colour, transparency and texture keys
  // never match and no row is invented.
  assert.deepEqual(filteredMaterialEntries(ENTRIES, '#aadcf0'), []);
  assert.deepEqual(filteredMaterialEntries(ENTRIES, 'aadcf0'), []);
  assert.deepEqual(filteredMaterialEntries(ENTRIES, KEY), []);
  assert.deepEqual(filteredMaterialEntries(ENTRIES, '0.6'), []);
});

test('the panel filters only the gallery tiles while selection, edit and commands read the full list', async () => {
  const panel = await readModule(PANEL);
  const gallery = await readModule(GALLERY);
  const search = await readModule(SEARCH);

  assert.match(panel, /const filteredEntries = filteredMaterialEntries\(entries, query\);/);
  assert.match(panel, /const \[query, setQuery\] = useState\(''\);/);
  assert.match(panel, /entries=\{filteredEntries\}/);
  assert.match(panel, /query=\{query\}/);
  assert.match(panel, /noMatches=\{noMatches\}/);
  assert.match(panel, /onSearch=\{setQuery\}/);

  // The selected entry, the Edit draft, preview and every command still read
  // the complete entry list, never the filtered grid list.
  assert.match(panel, /const selectedEntry = entries\.find\(entry => entry\.name === selectedName\) \?\? entries\[0\] \?\? null;/);
  assert.match(panel, /materialPanelEntries\(documentMaterials, paletteSource\)/);
  assert.doesNotMatch(panel, /selectedEntry\s*=\s*filteredEntries/);
  assert.doesNotMatch(panel, /materialPanelCopyCommand\(filteredEntries/);
  assert.match(panel, /materialPanelCopyCommand\(selectedEntry\.name, knownNames\)/);
  assert.match(panel, /materialPanelNewCommand\(knownNames\)/);
  assert.match(panel, /const material: DocumentMaterial \| null = selectedEntry !== null/);
  assert.match(panel, /const previewEntry = tab === 'edit' && material !== null && editDraft !== null/);
  assert.match(panel, /shell\.runCommand\(paintCommand\(selectedEntry\.name\)\)/);
  assert.match(panel, /const saveCommands = material === null \|\| editDraft === null/);
  assert.match(panel, /const deleteCommand = material === null \? null : materialDeleteCommand\(material\.name\);/);

  // Only the gallery gets the filtered entries; the Edit view keeps every
  // full-list prop and the preview receives the full selected/preview entry.
  assert.match(gallery, /entries\.map\(\(entry, index\) =>/);
  assert.match(gallery, /isSelected = selectedEntry !== null && selectedEntry\.name === entry\.name/);
  assert.match(panel, /<MaterialsPreview entry=\{previewEntry\}/);

  // The query is local state: no storage, no host write and no command.
  assert.doesNotMatch(panel, /localStorage|sessionStorage/);
  assert.equal((panel.match(/\binvoke\b/g) ?? []).length, 3, 'only the existing materials read');
  assert.doesNotMatch(search, /invoke\(|cad_command|cad_set_|fetch\(/);
  assert.doesNotMatch(panel, /setSelectedName\([^)]*query/);
});

test('switching documents resets only the local search query and keeps other panel state', async () => {
  const panel = await readModule(PANEL);

  const reset = panel.match(
    /useEffect\(\(\) => \{ setQuery\(''\); \}, \[documentLabel\]\);/,
  );
  assert.ok(reset !== null, 'document-label effect clears the local query');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 3,
    'the reset joins the read and mode-menu dismissal effects');

  const effect = reset[0];
  for (const untouched of [
    'setSelectedName', 'setEditor', 'setTab', 'setPaletteSource', 'setModeMenu',
    'setState', 'readMaterials', 'invoke', 'runCommand',
    'localStorage', 'sessionStorage',
  ]) {
    assert.ok(!effect.includes(untouched), `document switch must not ${untouched}`);
  }
  assert.ok(panel.includes("const [query, setQuery] = useState('');"));
  assert.equal((panel.match(/setQuery\(''\)/g) ?? []).length, 1,
    'only the document-label effect clears the query directly');
});

test('the tile grid keyboard navigation counts only the filtered visible tiles', async () => {
  const panel = await readModule(PANEL);
  const filtered = filteredMaterialEntries(ENTRIES, 'red');
  assert.equal(filtered.length, 2);
  assert.equal(materialGridFocus(0, 'End', filtered.length), 1);
  assert.equal(materialGridFocus(0, 'End', ENTRIES.length), 3, 'the full list is not the grid count');
  assert.equal(materialGridFocus(1, 'ArrowRight', filtered.length), 1);

  const start = panel.indexOf('const onGridKeyDown');
  const end = panel.indexOf('const noticeKind', start);
  assert.ok(start > 0 && end > start, 'the grid key handler exists');
  const handler = panel.slice(start, end);
  assert.match(handler, /materialGridFocus\(/);
  assert.match(handler, /filteredEntries\.length/);
  assert.doesNotMatch(handler, /\bentries\.length/, 'the handler never navigates hidden tiles');
  assert.match(handler, /tileRefs\.current\.indexOf\(target\)/);
  assert.doesNotMatch(
    handler,
    /runCommand|paintCommand|setSelectedName|setEditor|setQuery|invoke\(|localStorage/,
    'moving focus never selects, filters, dispatches or stores',
  );

  // Search changes never rewrite the selected name or editor state.
  assert.doesNotMatch(panel, /const changeQuery/);
  assert.match(panel, /onSearch=\{setQuery\}/);
});

test('no matches is neutral, while empty, loading and no-document states stay intact', async () => {
  const panel = await readModule(PANEL);
  const gallery = await readModule(GALLERY);

  assert.match(panel, /const noMatches = entries\.length > 0 && filteredEntries\.length === 0;/);
  assert.match(
    panel,
    /const showEmpty = documentLabel !== null && state\.phase === 'ready' && entries\.length === 0;/,
  );
  assert.match(panel, /const documentEmpty = documentLabel !== null && state\.phase === 'ready'/);
  assert.match(panel, /state\.phase === 'loading' && state\.answer === null/);
  assert.match(panel, /: documentLabel === null/);

  const noMatchesBlock = gallery.slice(
    gallery.indexOf('{noMatches ? ('),
    gallery.indexOf('{showEmpty ? ('),
  );
  assert.ok(noMatchesBlock.length > 0, 'the no-match line renders before the empty line');
  assert.match(noMatchesBlock, /role="status"/);
  assert.match(noMatchesBlock, /t\('concept\.materials\.no_matches'\)/);
  assert.doesNotMatch(noMatchesBlock, /concept\.materials\.empty|concept\.materials\.loading|role="alert"/);
  assert.match(gallery, /\{showEmpty \? \(/);
  assert.match(gallery, /t\('concept\.materials\.empty'\)/);
});

test('the search field owns ARIA, clear, Escape and IME behavior without touching the panel Escape path', async () => {
  const search = await readModule(SEARCH);
  const gallery = await readModule(GALLERY);

  for (const needle of [
    'role="search"',
    "aria-label={t('concept.materials.search')}",
    '<Icon name="search" size={13} />',
    'type="search"',
    'value={query}',
    "placeholder={t('concept.materials.search')}",
    'autoComplete="off"',
    'spellCheck={false}',
    'onChange={event => onSearch(event.currentTarget.value)}',
    'event.nativeEvent.isComposing || event.keyCode === 229',
    'if (composing(event)) return;',
    'if (event.defaultPrevented) return;',
    "event.key === 'Escape' && query !== ''",
    'event.preventDefault();',
    'event.stopPropagation();',
    'onSearch(\'\');',
    'query !== \'\' ? (',
    "title={t('concept.materials.search_clear')}",
    "aria-label={t('concept.materials.search_clear')}",
    'onClick={() => onSearch(\'\')}',
    '<Icon name="close" size={11} />',
  ]) {
    assert.ok(search.includes(needle), needle);
  }
  assert.doesNotMatch(search, /event\.key === 'Enter'/, 'Enter never activates or clears anything');
  assert.doesNotMatch(search, /event\.key === 'Enter'[\s\S]{0,80}onSearch/, 'no hidden Enter submit');

  // The gallery renders the field once, between the toolbar and the grid, and
  // the grid keeps its own single key handler.
  assert.ok(gallery.includes("import { MaterialsSearch } from './MaterialsSearch.tsx';"));
  assert.equal((gallery.match(/<MaterialsSearch\b/g) ?? []).length, 1);
  assert.ok(gallery.indexOf('<MaterialsSearch') > gallery.indexOf('concept-materialsPanel__toolbar'));
  assert.ok(gallery.indexOf('<MaterialsSearch') < gallery.indexOf('concept-materialsPanel__grid'));
  assert.equal((gallery.match(/onKeyDown=/g) ?? []).length, 1, 'only the grid owns a key handler in the gallery');
});

test('the search module is display-only with explicit imports and no state or side effects', async () => {
  const search = await readModule(SEARCH);
  const imports = [...new Set([...search.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
  assert.deepEqual(imports, ['../../context.ts', '../../icons.tsx', 'react'].sort());
  assert.match(search, /import type \{ KeyboardEvent \} from 'react';/);
  assert.doesNotMatch(search, /import \{[^}]*\} from 'react';/, 'only the type import from react');
  assert.match(search, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  for (const match of search.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(search, /^import ['"]/m, 'no side-effect import');
  assert.doesNotMatch(search, HOOKS, 'no state, ref, effect or memo');
  assert.doesNotMatch(search, FORBIDDEN, 'no shell, command, IPC or storage path');
  assert.doesNotMatch(search, /MaterialsGallery|MaterialsPanel|materials\.ts/, 'no cycle to the panel or gallery');
  assert.equal((search.match(/\buseI18n\(/g) ?? []).length, 1, 'only the i18n read hook');
  assert.doesNotMatch(search, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(search, BANNED, 'neutral wording');
  assert.ok(search.split('\n').length <= 200, 'search module stays small');
});

test('the search copy and scoped styles stay bilingual, neutral and complete', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of ['concept.materials.search', 'concept.materials.search_clear', 'concept.materials.no_matches']) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
    assert.doesNotMatch(zh[key], /\{[^}]+\}|placeholder|TODO/i, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], /\{[^}]+\}|placeholder|TODO/i, `en ${key}`);
  }
  assert.match(zh['concept.materials.search'], /材质/);
  assert.match(en['concept.materials.search'], /materials/i);
  assert.match(zh['concept.materials.no_matches'], /材质/);
  assert.match(en['concept.materials.no_matches'], /material/i);

  const css = await readModule(CSS);
  for (const selector of [
    '.concept-materialsPanel__search {',
    '.concept-materialsPanel__search:focus-within {',
    '.concept-materialsPanel__searchInput {',
    '.concept-materialsPanel__searchInput::placeholder {',
    '.concept-materialsPanel__searchInput::-webkit-search-cancel-button {',
    '.concept-materialsPanel__searchClear {',
    '.concept-materialsPanel__searchClear:hover {',
    '.concept-materialsPanel__searchClear:focus-visible {',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const searchSelectors = stripped
    .split('}')
    .map(rule => rule.split('{')[0].trim())
    .filter(Boolean)
    .flatMap(selector => selector.split(',').map(one => one.trim()))
    .filter(selector => selector.includes('__search'));
  assert.ok(searchSelectors.length >= 8);
  for (const selector of searchSelectors) {
    assert.ok(
      selector.startsWith('.concept-tray--default .concept-tray__body .concept-materialsPanel'),
      selector,
    );
  }
  assert.doesNotMatch(css, /SketchUp|Trimble|2026|2027|url\(|data:image/i);

  const panel = await readModule(PANEL);
  const gallery = await readModule(GALLERY);
  const helper = await readModule('domains/concept/materials-panel.ts');
  for (const [name, source] of [['panel', panel], ['gallery', gallery], ['helper', helper]]) {
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, BANNED, `${name}: neutral wording`);
  }
  assert.match(helper, /export function filteredMaterialEntries\(/);
  assert.match(helper, /export function materialNameMatches\(/);

  // Existing state ownership grows only by the one local query state.
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 7);
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 1);
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 3);
  assert.equal((panel.match(/\buseMemo\(/g) ?? []).length, 2);
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1);
});
