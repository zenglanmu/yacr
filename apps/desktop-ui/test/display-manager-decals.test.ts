// The mechanical DisplayManager's Decals page (round 115).
//
// The document and renderer have no decal data model, so Decals is an
// explicit not-yet-available page: one neutral sentence, no fake rows, no
// thumbnails, no controls and no document, IPC or storage access. The tab is
// part of the shared strip model, so the existing page store accepts and
// persists it through its one versioned key. These tests import the pure tab
// model and page store, and read the shipped source and catalogs; they do not
// render React or touch a host.
import test, { afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  DISPLAY_MANAGER_DEFAULT_TAB,
  DISPLAY_MANAGER_TABS,
  nextDisplayManagerTab,
} from '../src/domains/mechanical/display-manager.ts';
import {
  DISPLAY_MANAGER_PAGE_STORAGE_KEY,
  DISPLAY_MANAGER_PAGE_STORAGE_VERSION,
  displayManagerTabSnapshot,
  parseDisplayManagerTabStorage,
  resetDisplayManagerTab,
  setDisplayManagerTab,
  setDisplayManagerTabStorageForTests,
} from '../src/domains/mechanical/display-manager-store.ts';

const COMPONENT = 'domains/mechanical/MechanicalDisplayManager.tsx';
const DECALS_COMPONENT = 'domains/mechanical/DisplayDecalsBody.tsx';
const MODEL = 'domains/mechanical/display-manager.ts';
const STORE = 'domains/mechanical/display-manager-store.ts';
const CSS = 'domains/mechanical/mechanical-display.css';

afterEach(() => {
  setDisplayManagerTabStorageForTests(null);
  resetDisplayManagerTab();
  setDisplayManagerTabStorageForTests(undefined);
  resetDisplayManagerTab();
});

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const writes = [];
  const removes = [];
  return {
    entries,
    writes,
    removes,
    getItem(key) {
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem(key, value) {
      writes.push({ key, value });
      entries.set(key, value);
    },
    removeItem(key) {
      removes.push(key);
      entries.delete(key);
    },
  };
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('Decals is the second of seven DisplayManager pages, directly after Appearances', () => {
  assert.equal(DISPLAY_MANAGER_DEFAULT_TAB, 'appearance');
  assert.equal(DISPLAY_MANAGER_TABS.length, 7);
  assert.equal(DISPLAY_MANAGER_TABS[0].id, 'appearance');
  assert.equal(DISPLAY_MANAGER_TABS[1].id, 'decals');
  assert.deepEqual(
    DISPLAY_MANAGER_TABS.map(tab => tab.id),
    ['appearance', 'decals', 'lights', 'cameras', 'scenes', 'shadows', 'fog'],
  );
  assert.equal(
    DISPLAY_MANAGER_TABS.find(tab => tab.id === 'decals')?.labelKey,
    'mechanical.manager.decals',
  );
});

test('the keyboard model walks through Decals and keeps Home/End on the strip ends', () => {
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowRight'), 'decals');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowRight'), 'lights');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowRight'), 'cameras');
  assert.equal(nextDisplayManagerTab('decals', 'ArrowLeft'), 'appearance');
  assert.equal(nextDisplayManagerTab('lights', 'ArrowLeft'), 'decals');
  assert.equal(nextDisplayManagerTab('appearance', 'ArrowLeft'), 'fog');
  assert.equal(nextDisplayManagerTab('fog', 'ArrowRight'), 'appearance');
  assert.equal(nextDisplayManagerTab('decals', 'Home'), 'appearance');
  assert.equal(nextDisplayManagerTab('decals', 'End'), 'fog');
  assert.equal(nextDisplayManagerTab('appearance', 'End'), 'fog');
  for (const key of ['Enter', ' ', 'Tab', 'Escape']) {
    assert.equal(nextDisplayManagerTab('decals', key), null, `${key} leaves the selection alone`);
  }
});

test('the page store hydrates, selects and persists Decals through its one key', () => {
  const raw = JSON.stringify({ version: DISPLAY_MANAGER_PAGE_STORAGE_VERSION, tab: 'decals' });
  const hydrated = memoryStorage({ [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: raw });
  setDisplayManagerTabStorageForTests(hydrated);
  assert.equal(displayManagerTabSnapshot().tab, 'decals', 'Decals hydrates from the versioned key');
  assert.equal(hydrated.writes.length, 0, 'hydration never writes');
  assert.equal(hydrated.removes.length, 0, 'hydration never removes');

  const storage = memoryStorage();
  setDisplayManagerTabStorageForTests(storage);
  assert.equal(displayManagerTabSnapshot().tab, 'appearance');
  setDisplayManagerTab('decals');
  assert.equal(displayManagerTabSnapshot().tab, 'decals');
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, DISPLAY_MANAGER_PAGE_STORAGE_KEY);
  assert.deepEqual(JSON.parse(storage.writes[0].value), { version: 1, tab: 'decals' });
  assert.deepEqual([...storage.entries.keys()], [DISPLAY_MANAGER_PAGE_STORAGE_KEY]);
});

test('Decals is accepted while the six earlier pages stay valid and unknown pages fall back', () => {
  for (const tab of ['appearance', 'lights', 'cameras', 'scenes', 'shadows', 'fog']) {
    assert.equal(
      parseDisplayManagerTabStorage(JSON.stringify({ version: 1, tab })),
      tab,
      `${tab} from the six-page era is still accepted`,
    );
  }
  assert.equal(
    parseDisplayManagerTabStorage(JSON.stringify({ version: 1, tab: 'decals' })),
    'decals',
  );
  for (const raw of [
    JSON.stringify({ version: 1, tab: 'not-a-page' }),
    JSON.stringify({ version: 1, tab: 'decal' }),
    JSON.stringify({ version: 1, tab: 7 }),
    JSON.stringify({ version: 0, tab: 'decals' }),
  ]) {
    assert.equal(parseDisplayManagerTabStorage(raw), null, `${raw} is rejected`);
  }

  const storage = memoryStorage({
    [DISPLAY_MANAGER_PAGE_STORAGE_KEY]: JSON.stringify({ version: 1, tab: 'not-a-page' }),
  });
  setDisplayManagerTabStorageForTests(storage);
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'an unknown stored page falls back');
  assert.equal(storage.writes.length, 0);
  assert.equal(storage.removes.length, 0);

  setDisplayManagerTab('not-a-page');
  assert.equal(displayManagerTabSnapshot().tab, 'appearance', 'an unknown selected page is ignored');
  assert.equal(storage.writes.length, 0);
});

test('the Decals body is one explicit empty state with no data, call or control', async () => {
  const component = await readModule(DECALS_COMPONENT);
  const code = withoutComments(component);
  assert.match(code, /import \{ useI18n \} from '\.\.\/\.\.\/context\.ts';/);
  assert.match(code, /export function DisplayDecalsBody\(\)/);
  assert.match(code, /const \{ t \} = useI18n\(\);/);
  assert.match(code, /<div className="display-decals">/);
  assert.match(code, /<p className="display-decals__empty" role="status">/);
  assert.match(code, /\{t\('mechanical\.manager\.decals\.empty'\)\}/);
  for (const banned of [
    'invoke(',
    'useShell',
    'shell.',
    'cad_command',
    'runCommand(',
    'submitCommand(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    '@tauri-apps',
    'useState',
    'useEffect',
    '.map(',
    '<ul',
    '<li',
    '<img',
    '<button',
    '<input',
    '= [',
  ]) {
    assert.equal(code.includes(banned), false, `the Decals body must not add ${banned}`);
  }
  assert.doesNotMatch(code, /[\u4e00-\u9fff]/, 'the Decals body carries no hard-coded Chinese copy');
});

test('the manager renders the Decals body and builds every tab from the shared list', async () => {
  const [manager, model, store] = await Promise.all([
    readModule(COMPONENT),
    readModule(MODEL),
    readModule(STORE),
  ]);
  assert.match(manager, /import \{ DisplayDecalsBody \} from '\.\/DisplayDecalsBody\.tsx';/);
  assert.match(manager, /tab === 'decals' \? \(\s*<DisplayDecalsBody \/>/);
  assert.match(manager, /<DisplayDecalsBody \/>/);
  assert.match(manager, /\{DISPLAY_MANAGER_TABS\.map\(entry => \(/);
  assert.ok(model.includes("id: 'decals'"), 'the pure tab model declares Decals');
  assert.ok(model.includes("labelKey: 'mechanical.manager.decals'"), 'the tab uses its catalog key');
  assert.ok(
    store.includes('DISPLAY_MANAGER_TABS.find(entry => entry.id === tab)'),
    'hydration derives the legal tabs from the shared strip model',
  );
  assert.ok(
    store.includes('DISPLAY_MANAGER_TABS.some(entry => entry.id === tab)'),
    'selection derives the legal tabs from the shared strip model',
  );
  const keyLiterals = [...withoutComments(store).matchAll(/'(yacr\.[^']+)'/g)]
    .map(match => match[1]);
  assert.deepEqual(keyLiterals, ['yacr.mechanical.displayPage'], 'no storage key is added');
});

test('both catalogs carry the two Decals keys with neutral user-facing copy', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of ['mechanical.manager.decals', 'mechanical.manager.decals.empty']) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, `${key} is not empty`);
  }
  assert.equal(zh['mechanical.manager.decals'], '贴花');
  assert.equal(en['mechanical.manager.decals'], 'Decals');
  assert.equal(zh['mechanical.manager.decals.empty'], '尚未提供贴花列表。');
  assert.equal(en['mechanical.manager.decals.empty'], 'The decal list is not available yet.');
  for (const key of ['mechanical.manager.decals', 'mechanical.manager.decals.empty']) {
    for (const value of [zh[key], en[key]]) {
      assert.doesNotMatch(value, /SolidWorks|Dassault|SketchUp|Revit|AutoCAD/i);
      assert.doesNotMatch(value, /TODO|未实现|尚未实现|未建模|待定|\bpending\b|not implemented|not modeled|not modelled|宿主|\bhost\b/i);
    }
  }
});

test('the Decals styles stay mechanical-scoped and cover the empty block', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  for (const token of ['.display-decals', '.display-decals__empty']) {
    assert.ok(stripped.includes(token), `${token} is styled`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
});

test('every changed Decals code file stays under the 1000-line ceiling', async () => {
  const files = [
    ['DisplayDecalsBody.tsx', await readModule(DECALS_COMPONENT)],
    ['MechanicalDisplayManager.tsx', await readModule(COMPONENT)],
    ['display-manager.ts', await readModule(MODEL)],
    ['display-manager-store.ts', await readModule(STORE)],
    ['mechanical-display.css', await readModule(CSS)],
    ['display-manager-decals.test.ts', await readFile(
      new URL('./display-manager-decals.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-manager.test.ts', await readFile(
      new URL('./mechanical-display-manager.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-cameras.test.ts', await readFile(
      new URL('./mechanical-display-cameras.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-display-lights.test.ts', await readFile(
      new URL('./mechanical-display-lights.test.ts', import.meta.url),
      'utf8',
    )],
    ['mechanical-manager-drag.test.ts', await readFile(
      new URL('./mechanical-manager-drag.test.ts', import.meta.url),
      'utf8',
    )],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
