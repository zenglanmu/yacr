// Concept Scenes panel local search/filter contract (round 195).
//
// The search box only filters which saved scene rows the list paints. The
// local query is not persisted and never reaches a command, IPC call, active
// selection, playback walk or the row menu model; the full list still drives
// every existing action and gate. This suite pins the pure filter, the
// no-matches/loading/error/empty states, the visible-row keyboard scope, the
// input aria/IME/Escape/clear behaviour, the hidden-row transient cleanup and
// the neutral bilingual copy and scoped stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  filteredSceneRows,
  sceneNameMatches,
  sceneRowNavigation,
} from '../src/domains/concept/scenes-panel.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const HEADER = 'domains/concept/ScenesPanelHeader.tsx';
const LIST = 'domains/concept/ScenesPanelList.tsx';
const CSS = 'domains/concept/concept-scenes-panel.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主|\bstub\b/i;
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const noGuards = { renaming: false, confirming: false, menuOpen: false };

const rows = [
  { name: 'Overview', is3d: false, space: 'Model', style: 'SHADED' },
  { name: 'Massing Plan', is3d: true, space: 'A1', style: 'WIREFRAME' },
  { name: 'Detail', is3d: false, space: 'Model', style: 'SHADED' },
  { name: '首层平面', is3d: false, space: 'Model', style: 'SHADED' },
];

function withoutComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('filteredSceneRows trims, folds case and searches only the stored scene name', () => {
  assert.equal(sceneNameMatches('Massing Plan', '  massing  '), true);
  assert.equal(sceneNameMatches('  Massing Plan  ', 'PLAN'), true);
  assert.equal(sceneNameMatches('Overview', ''), true);
  assert.equal(sceneNameMatches('Overview', '   '), true);
  assert.equal(sceneNameMatches('Detail', 'plan'), false);
  // Space/style/3D metadata never participates in the match.
  assert.equal(sceneNameMatches('Detail', 'Model'), false);
  assert.equal(sceneNameMatches('Detail', 'SHADED'), false);
  assert.equal(sceneNameMatches('Overview', '3D'), false);
  assert.equal(sceneNameMatches('首层平面', '平面'), true);

  assert.deepEqual(filteredSceneRows(rows, 'over'), [rows[0]]);
  assert.deepEqual(filteredSceneRows(rows, '  PLAN '), [rows[1]]);
  assert.deepEqual(filteredSceneRows(rows, 'detail'), [rows[2]]);
  assert.equal(filteredSceneRows(rows, '   '), rows, 'empty query keeps the original list');
  assert.equal(filteredSceneRows(rows, ''), rows);
  assert.deepEqual(filteredSceneRows(rows, 'missing'), []);
  assert.equal(rows.length, 4, 'filtering never mutates the stored rows');
  assert.equal(rows[0].name, 'Overview');
});

test('the list shows no matches instead of empty or loading for a filtered non-empty list', async () => {
  const list = await readModule(LIST);
  const panel = await readModule(PANEL);

  for (const needle of [
    'sceneCount > 0',
    '!errorPhase',
    "t('concept.scenes.no_matches')",
    'role="status"',
    "loading ? t('concept.scenes.loading') : t('concept.scenes.empty')",
    "t('concept.scenes.truncated', { shown: scenes.length, total })",
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.indexOf('!errorPhase') < list.indexOf("t('concept.scenes.no_matches')"));
  assert.ok(list.indexOf('sceneCount > 0') < list.indexOf("t('concept.scenes.no_matches')"));
  assert.ok(list.indexOf("t('concept.scenes.no_matches')") < list.indexOf("t('concept.scenes.loading')"));
  assert.ok(list.indexOf("t('concept.scenes.empty')") < list.indexOf('<ScenePanelRows'));
  // An empty stored list keeps loading/empty; an error keeps the existing
  // error presentation without a no-matches claim.
  assert.ok(panel.includes('const filteredScenes = filteredSceneRows(scenes, query);'));
  assert.ok(panel.includes('scenes={filteredScenes} sceneCount={scenes.length}'));
});

test('active, rename, playback, menu and commands keep reading the full scene list', async () => {
  const panel = await readModule(PANEL);

  assert.ok(panel.includes("const [query, setQuery] = useState('');"));
  assert.ok(panel.includes('const filteredScenes = filteredSceneRows(scenes, query);'));
  assert.ok(panel.includes('const activeInList = active !== null && scenes.some(scene => scene.name === active);'));
  assert.ok(panel.includes('const updateDisabled = !canScene || busy || active === null || !activeInList'));

  const rename = panel.slice(
    panel.indexOf('} = useScenePanelRename({'),
    panel.indexOf('const editing ='),
  );
  assert.ok(rename.includes('    t, scenes, active,\n'), 'rename validation reads the full list');
  const playback = panel.slice(
    panel.indexOf('} = useScenesPlayback({'),
    panel.indexOf('const busy = actionBusy || playing;'),
  );
  assert.ok(playback.includes('    scenes,\n'), 'playback walks the full list');
  const menu = panel.slice(
    panel.indexOf('} = useScenePanelMenu({'),
    panel.indexOf('// Settle the in-flight request'),
  );
  assert.ok(menu.includes('    scenes,\n'), 'the menu model reads the full list');
  assert.ok(menu.includes('    active,\n'));
  const submit = panel.slice(
    panel.indexOf('const submitAction = ('),
    panel.indexOf('const addScene'),
  );
  assert.ok(!submit.includes('query'));
  assert.ok(!submit.includes('filteredScenes'));
  assert.equal(panel.split('filteredScenes').length - 1, 2, 'filtered rows only define and feed the list');
});

test('row keyboard navigation reads only the painted filtered rows', async () => {
  const panel = await readModule(PANEL);
  const nav = panel.slice(
    panel.indexOf('const navigateRow ='),
    panel.indexOf('const rowKeyTargetAllowed ='),
  );
  assert.ok(nav.includes("event.currentTarget.closest('.concept-scenespanel__list')"));
  assert.ok(nav.includes("querySelectorAll<HTMLButtonElement>('button.concept-scenespanel__scene:not(:disabled)')"));
  assert.ok(!nav.includes('filteredScenes'));
  assert.ok(!nav.includes('scenes.filter'));

  const visible = filteredSceneRows(rows, 'a').map(scene => scene.name);
  assert.deepEqual(visible, ['Massing Plan', 'Detail']);
  const down = sceneRowNavigation(visible, 'Massing Plan', 'ArrowDown', false, noModifiers, noGuards);
  assert.deepEqual(down, { handled: true, target: 'Detail' });
  const up = sceneRowNavigation(visible, 'Massing Plan', 'ArrowUp', false, noModifiers, noGuards);
  assert.deepEqual(up, { handled: true, target: null }, 'the hidden first row is not a focus target');
  const end = sceneRowNavigation(visible, 'Massing Plan', 'End', false, noModifiers, noGuards);
  assert.deepEqual(end, { handled: true, target: 'Detail' });
  assert.deepEqual(
    sceneRowNavigation(visible, 'Overview', 'ArrowDown', false, noModifiers, noGuards),
    { handled: true, target: null },
    'a filtered-out current row stays put instead of targeting an absent row',
  );
});

test('the search input is controlled, labelled, clearable and IME/Escape aware', async () => {
  const header = await readModule(HEADER);
  for (const needle of [
    'className="concept-scenespanel__search"',
    'role="search"',
    "aria-label={t('concept.scenes.search')}",
    'Icon name="search" size={13}',
    'type="search"',
    'className="concept-scenespanel__search-input"',
    'value={query}',
    "placeholder={t('concept.scenes.search')}",
    "title={t('concept.scenes.search')}",
    'autoComplete="off"',
    'spellCheck={false}',
    'onChange={event => { onQueryChange(event.currentTarget.value); }}',
    "if (event.nativeEvent.isComposing || event.keyCode === 229) return;",
    "if (event.key === 'Escape' && query !== '') {",
    'event.preventDefault();',
    'event.stopPropagation();',
    "onQueryChange('');",
    "{query !== '' ? (",
    'className="concept-scenespanel__search-clear"',
    "title={t('concept.scenes.search_clear')}",
    "aria-label={t('concept.scenes.search_clear')}",
    "onClick={() => onQueryChange('')}",
    'Icon name="close" size={11}',
  ]) {
    assert.ok(header.includes(needle), needle);
  }
  // Escape only clears a non-empty query and stops there; an empty query is
  // left to the panel/global handling, and Enter stays native.
  const escape = header.slice(header.indexOf("if (event.key === 'Escape'"));
  assert.ok(escape.includes('query !== \'\''));
  assert.ok(escape.indexOf('event.preventDefault();') < escape.indexOf("onQueryChange('');"));
  assert.ok(!header.includes("event.key === 'Enter'"));
  assert.ok(!header.includes('document.addEventListener'));
  assert.ok(!header.includes('window.'));
  assert.ok(!header.includes('setQuery'));
});

test('a query that hides a row closes only that hidden row transient surface', async () => {
  const panel = await readModule(PANEL);
  const change = panel.slice(
    panel.indexOf('const changeQuery = '),
    panel.indexOf('// Arrow Up/Down'),
  );
  for (const needle of [
    'setQuery(next);',
    'const visible = new Set(filteredSceneRows(scenes, next).map(scene => scene.name));',
    'if (renaming !== null && !visible.has(renaming)) cancelRename();',
    'if (confirmDelete !== null && !visible.has(confirmDelete)) setConfirmDelete(null);',
    'if (menu !== null && !visible.has(menu.rowName)) setMenu(null);',
  ]) {
    assert.ok(change.includes(needle), needle);
  }
  assert.ok(panel.includes('query={query} onQueryChange={changeQuery}'));
  for (const forbidden of ['submitAction', 'shell.', 'invoke(', 'setActiveScene', 'setRenaming', 'beginRename']) {
    assert.ok(!change.includes(forbidden), `search change must not ${forbidden}`);
  }
  // A document switch clears the local filter with the other local drafts.
  const resetStart = panel.indexOf('// A new drawing starts with no local selection');
  const resetEnd = panel.indexOf('}, [documentLabel]);', resetStart);
  assert.ok(resetStart > 0 && resetEnd > resetStart, 'the document-switch effect exists');
  const reset = panel.slice(resetStart, resetEnd);
  for (const needle of [
    "setQuery('');",
    'resetEditors();',
    'setConfirmDelete(null);',
    'setMenu(null);',
  ]) {
    assert.ok(reset.includes(needle), `document switch cleans up via ${needle}`);
  }
  assert.ok(!reset.includes('changeQuery'), 'the reset effect does not depend on the search closure');
  assert.ok(!reset.includes('filteredSceneRows'), 'the reset closes every transient, not only hidden ones');
  assert.equal((panel.match(/setQuery\(''\)/g) ?? []).length, 1,
    'only the document-label effect clears the query directly');
});

test('search is local state only: no persistence, IPC, extra command or shell call', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));

  assert.ok(body.includes("const [query, setQuery] = useState('');"));
  assert.ok(!body.includes('localStorage'));
  assert.ok(!body.includes('sessionStorage'));
  assert.ok(!body.includes("invoke('"));
  assert.equal(body.split('shell.submitCommand(').length - 1, 1, 'the one command funnel is unchanged');
  for (const source of [header, list]) {
    for (const forbidden of ['useState', 'useRef', 'useEffect', 'useShell', 'shell.', 'invoke(', 'localStorage', 'sessionStorage', 'submitCommand']) {
      assert.ok(!source.includes(forbidden), `search views must not ${forbidden}`);
    }
  }
  assert.ok(!list.includes("t('concept.scenes.search')"));
  assert.ok(!list.includes("t('concept.scenes.search_clear')"));
  assert.ok(!header.includes('onSubmit'));
});

test('search copy, stylesheet and source stay neutral and bilingual', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const css = await readModule(CSS);
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  for (const key of [
    'concept.scenes.search',
    'concept.scenes.search_clear',
    'concept.scenes.no_matches',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }

  for (const [name, source] of [['panel', panel], ['header', header], ['list', list]]) {
    assert.doesNotMatch(source, /[\u4e00-\u9fff]/, `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(withoutComments(source), CODE_BANNED, `${name}: no brand or development wording`);
  }

  for (const selector of [
    '.concept-scenespanel__search',
    '.concept-scenespanel__search-input',
    '.concept-scenespanel__search-input:focus-visible',
    '.concept-scenespanel__search-clear',
    '.concept-scenespanel__search-clear:hover',
    '.concept-scenespanel__search-clear:focus-visible',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
  const withoutCssComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(withoutCssComments, /SketchUp|Trimble|2026|2027|url\(|data:image/i);
  for (const selectorList of [...withoutCssComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim())) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(
        selector.includes('.concept-scenespanel') || selector.includes('.concept-tray--default'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});
