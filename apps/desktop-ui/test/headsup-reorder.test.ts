// Mechanical heads-up view toolbar drag reorder: the 13 real rows keep their
// data and dispatch, only their left-to-right order is persisted in one
// versioned localStorage key. The store is executed with an injected global
// localStorage; the toolbar and stylesheet contracts read the shipped source.
// Pure data/source checks: no DOM and no browser.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  HEADSUP_DEFAULT_ORDER,
  HEADSUP_ORDER_STORAGE_KEY,
  HEADSUP_ORDER_STORAGE_VERSION,
  headsupOrderSnapshot,
  hydrateHeadsUpOrder,
  moveHeadsUpItem,
  parseHeadsUpOrderStorage,
  resetHeadsUpOrder,
  subscribeHeadsUpOrder,
} from '../src/domains/mechanical/headsup-order-store.ts';
import {
  MECHANICAL_HEADSUP_ITEMS,
  headsupEntries,
  headsupOrderedItems,
} from '../src/domains/mechanical/headsup.ts';

const ORDER_STORE = 'domains/mechanical/headsup-order-store.ts';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const DATA = 'domains/mechanical/headsup.ts';
const CSS = 'domains/mechanical/mechanical-chrome.css';
const SCOPE = ':root[data-domain="mechanical"]';

const FIT = 'mechanical.headsup.fit';
const PREVIOUS = 'mechanical.headsup.previous';
const SECTION = 'mechanical.headsup.section';
const ZOOMOUT = 'mechanical.headsup.zoomout';
const ZOOMIN = 'mechanical.headsup.zoomin';

beforeEach(() => {
  resetHeadsUpOrder();
});
afterEach(() => {
  resetHeadsUpOrder();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: 0,
    removes: 0,
    getItem: key => (entries.has(key) ? entries.get(key) : null),
    setItem: (key, value) => {
      storage.writes += 1;
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      entries.delete(key);
    },
  };
  return storage;
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function withLocalStorage(storage, body) {
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    return body();
  } finally {
    restore();
  }
}

function without(...ids) {
  return HEADSUP_DEFAULT_ORDER.filter(id => !ids.includes(id));
}

function rules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

test('the default order is the 13 registered real ids and the snapshot is immutable', () => {
  assert.equal(HEADSUP_ORDER_STORAGE_KEY, 'yacr.mechanical.headsupOrder');
  assert.equal(HEADSUP_ORDER_STORAGE_VERSION, 1);
  assert.equal(HEADSUP_DEFAULT_ORDER.length, 13);
  assert.deepEqual(
    [...HEADSUP_DEFAULT_ORDER],
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
  );
  assert.equal(new Set(HEADSUP_DEFAULT_ORDER).size, 13);
  const snapshot = headsupOrderSnapshot();
  assert.deepEqual([...snapshot.order], [...HEADSUP_DEFAULT_ORDER]);
  assert.equal(Object.isFrozen(snapshot), true, 'the published snapshot is frozen');
  assert.equal(Object.isFrozen(snapshot.order), true, 'the published order is frozen');
  assert.equal(headsupOrderSnapshot(), snapshot, 'an unchanged store keeps its snapshot');
});

test('moveHeadsUpItem moves before a target or to the end and refuses no-ops', () => {
  let calls = 0;
  const unsubscribe = subscribeHeadsUpOrder(() => { calls += 1; });

  assert.equal(moveHeadsUpItem(ZOOMOUT, FIT), true, 'moving before the first row');
  assert.deepEqual(
    [...headsupOrderSnapshot().order],
    [ZOOMOUT, ...without(ZOOMOUT)],
  );
  assert.equal(calls, 1);
  assert.equal(Object.isFrozen(headsupOrderSnapshot().order), true);

  assert.equal(moveHeadsUpItem(FIT, ZOOMOUT), true, 'moving before the leading row');
  assert.deepEqual(
    [...headsupOrderSnapshot().order],
    [FIT, ZOOMOUT, PREVIOUS, SECTION, ...without(FIT, ZOOMOUT, PREVIOUS, SECTION)],
  );
  assert.equal(calls, 2);

  const before = headsupOrderSnapshot();
  assert.equal(moveHeadsUpItem(FIT, ZOOMOUT), false, 'already directly before the target');
  assert.equal(moveHeadsUpItem(ZOOMOUT, PREVIOUS), false, 'already directly before the next row');
  assert.equal(moveHeadsUpItem(ZOOMIN, null), false, 'the last row is already at the end');
  assert.equal(moveHeadsUpItem('mechanical.headsup.unknown', FIT), false, 'unknown source');
  assert.equal(moveHeadsUpItem(FIT, 'mechanical.headsup.unknown'), false, 'unknown target');
  assert.equal(moveHeadsUpItem(FIT, FIT), false, 'self target');
  assert.equal(calls, 2, 'refused moves publish nothing');
  assert.equal(headsupOrderSnapshot(), before, 'refused moves keep the snapshot object');

  unsubscribe();
  assert.equal(moveHeadsUpItem(SECTION, null), true, 'move the section row to the end');
  assert.equal(calls, 2, 'unsubscribed listeners stay silent');
  assert.equal(headsupOrderSnapshot().order[headsupOrderSnapshot().order.length - 1], SECTION);
});

test('unknown, self and unchanged moves write nothing to storage', () => {
  resetHeadsUpOrder();
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(moveHeadsUpItem('mechanical.headsup.unknown', FIT), false);
    assert.equal(moveHeadsUpItem(FIT, 'mechanical.headsup.unknown'), false);
    assert.equal(moveHeadsUpItem(FIT, FIT), false);
    assert.equal(moveHeadsUpItem(FIT, PREVIOUS), false, 'the first row already precedes previous');
    assert.equal(moveHeadsUpItem(ZOOMOUT, null), false, 'the last row is already at the end');
    assert.equal(storage.writes, 0, 'no refused move writes the preference');
    assert.equal(storage.removes, 0);
    assert.equal(storage.entries.size, 0);
    assert.deepEqual([...headsupOrderSnapshot().order], [...HEADSUP_DEFAULT_ORDER]);
  });
});

test('a move persists {version:1, order:[...]} in the one key and survives a restart', () => {
  resetHeadsUpOrder();
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(moveHeadsUpItem(FIT, null), true);
    const expected = [...without(FIT), FIT];
    assert.deepEqual([...headsupOrderSnapshot().order], expected);
    assert.equal(storage.entries.size, 1, 'only the order key is written');
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(HEADSUP_ORDER_STORAGE_KEY)), {
      version: HEADSUP_ORDER_STORAGE_VERSION,
      order: expected,
    });

    const persisted = storage.entries.get(HEADSUP_ORDER_STORAGE_KEY);
    resetHeadsUpOrder();
    assert.equal(storage.entries.has(HEADSUP_ORDER_STORAGE_KEY), false, 'reset clears the key');
    assert.deepEqual([...headsupOrderSnapshot().order], [...HEADSUP_DEFAULT_ORDER]);

    storage.entries.set(HEADSUP_ORDER_STORAGE_KEY, persisted);
    hydrateHeadsUpOrder();
    assert.deepEqual([...headsupOrderSnapshot().order], expected, 'a restart hydrates the same order');
    assert.equal(storage.writes, 1, 'hydrate never rewrites a valid payload');
  });
});

test('bad, wrong-version, unknown, duplicate and missing ids fall back or repair safely', () => {
  const defaultOrder = [...HEADSUP_DEFAULT_ORDER];
  const cases = [
    ['malformed JSON', '{', defaultOrder],
    ['empty string', '', defaultOrder],
    ['top-level array', '[]', defaultOrder],
    ['wrong version', JSON.stringify({ version: 2, order: [ZOOMOUT] }), defaultOrder],
    ['non-array order', JSON.stringify({ version: 1, order: 'fit' }), defaultOrder],
    ['unknown ids only', JSON.stringify({ version: 1, order: ['mechanical.headsup.unknown'] }), defaultOrder],
    ['missing ids are appended', JSON.stringify({ version: 1, order: [SECTION] }), [SECTION, ...without(SECTION)]],
    [
      'unknown and duplicates are dropped',
      JSON.stringify({ version: 1, order: ['mechanical.headsup.unknown', ZOOMOUT, ZOOMOUT, FIT] }),
      [ZOOMOUT, FIT, ...without(ZOOMOUT, FIT)],
    ],
  ];
  for (const [label, raw, expected] of cases) {
    resetHeadsUpOrder();
    const storage = memoryStorage({ [HEADSUP_ORDER_STORAGE_KEY]: raw });
    withLocalStorage(storage, () => {
      hydrateHeadsUpOrder();
      assert.deepEqual([...headsupOrderSnapshot().order], expected, label);
      assert.equal(storage.writes, 0, `${label}: hydrate writes nothing`);
      assert.equal(storage.removes, 0, `${label}: hydrate removes nothing`);
    });
  }
  assert.deepEqual(parseHeadsUpOrderStorage(null), null);
  assert.deepEqual(parseHeadsUpOrderStorage('null'), null);
});

test('blocked or throwing storage keeps the in-memory order and never throws', () => {
  resetHeadsUpOrder();
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
    removeItem() { throw new Error('blocked'); },
  };
  withLocalStorage(throwing, () => {
    assert.equal(moveHeadsUpItem(ZOOMOUT, FIT), true);
    assert.equal(headsupOrderSnapshot().order[0], ZOOMOUT, 'the session order still moves');
    assert.doesNotThrow(() => hydrateHeadsUpOrder());
    assert.doesNotThrow(() => resetHeadsUpOrder());
    assert.deepEqual([...headsupOrderSnapshot().order], [...HEADSUP_DEFAULT_ORDER]);
  });
});

test('the ordered helper keeps all real rows once and headsupEntries regenerates separators', () => {
  const order = [
    FIT,
    PREVIOUS,
    ZOOMOUT,
    SECTION,
    ...HEADSUP_DEFAULT_ORDER.filter(id => ![FIT, PREVIOUS, ZOOMOUT, SECTION].includes(id)),
  ];
  const ordered = headsupOrderedItems(order);
  assert.deepEqual(ordered.map(item => item.id), order);
  assert.equal(ordered.length, 13);

  const entries = headsupEntries(ordered);
  const rendered = entries.map(entry => (entry.kind === 'separator'
    ? '|'
    : entry.item.id.replace('mechanical.headsup.', '')));
  assert.deepEqual(rendered, [
    'fit', 'previous', '|', 'zoomout', '|', 'section', '|',
    'isometric', 'style', '|', 'hide_show', '|', 'appearance', '|', 'scene', '|',
    'view_settings', '|', 'orbit', 'pan', 'zoomin',
  ]);
  const expectedSeparators = ordered
    .slice(1)
    .filter((item, index) => ordered[index].group !== item.group)
    .length;
  assert.equal(
    entries.filter(entry => entry.kind === 'separator').length,
    expectedSeparators,
    'a separator appears at every group change of the reordered rows',
  );
  assert.equal(new Set(entries.map(entry => entry.key)).size, entries.length);
  assert.deepEqual(
    entries.filter(entry => entry.kind === 'button').map(entry => entry.item.id),
    order,
  );

  const repaired = headsupOrderedItems(['unknown', ZOOMOUT, ZOOMOUT]);
  assert.equal(repaired.length, 13);
  assert.equal(repaired[0].id, ZOOMOUT);
  assert.equal(new Set(repaired.map(item => item.id)).size, 13);
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    [...HEADSUP_DEFAULT_ORDER],
    'the registered data keeps its default order',
  );
});

test('the order store is one versioned key, safe and free of commands, IPC, React or DOM', async () => {
  const source = await readModule(ORDER_STORE);
  for (const name of [
    'headsupOrderSnapshot',
    'subscribeHeadsUpOrder',
    'moveHeadsUpItem',
    'resetHeadsUpOrder',
    'hydrateHeadsUpOrder',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.ok(source.includes('localStorage'), 'the store reads the browser preference');
  assert.ok(source.includes('JSON.parse(raw)'), 'the store parses the stored payload');
  assert.ok(source.includes('JSON.stringify({ version: HEADSUP_ORDER_STORAGE_VERSION, order })'), 'the store writes the versioned payload');
  assert.ok(source.includes('catch {'), 'every storage/parse failure is caught');
  assert.deepEqual(
    [...new Set(source.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_ORDER_STORAGE_KEY],
    'the order store names no other key',
  );
  for (const banned of [
    "from 'react'",
    'document.',
    'window.',
    'invoke(',
    '@tauri-apps',
    'sessionStorage',
    'indexedDB',
    "'cad_command'",
    '"cad_command"',
    'queueCadCommand',
    'fetch(',
    'storage.clear(',
    'storage.key(',
  ]) {
    assert.equal(source.includes(banned), false, `the order store must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the order store: no hardcoded CJK');
  const lines = physicalLines(source);
  assert.ok(lines > 0 && lines <= 1000, `the order store is ${lines} lines`);
});

test('all 13 toolbar buttons wire HTML5 drag reorder to the order store', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes("import type { DragEvent } from 'react';"));
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupOrderSnapshot\b[\s\S]*?\bmoveHeadsUpItem\b[\s\S]*?\bsubscribeHeadsUpOrder\b[\s\S]*?\} from '\.\/headsup-order-store\.ts';/,
  );
  assert.ok(source.includes('headsupOrderedItems,'));
  assert.ok(source.includes('const orderSnapshot = useSyncExternalStore('), 'the toolbar subscribes to the order store');
  assert.ok(source.includes('subscribeHeadsUpOrder,'), 'it subscribes to order changes');
  assert.ok(source.includes('headsupOrderSnapshot,'), 'the snapshot selector is stable');
  assert.ok(source.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(source.includes('headsupEntries(renderedItems).map(entry => {'));
  for (const token of [
    'draggable',
    'data-headsup-id={button.id}',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.effectAllowed = 'move';",
    "event.dataTransfer.setData('text/plain', button.id);",
    "event.dataTransfer.dropEffect = 'move';",
    "event.dataTransfer.getData('text/plain')",
    "const sourceId = transferred !== '' ? transferred : draggingId;",
    'if (draggingId === null || draggingId === button.id) return;',
    'moveHeadsUpItem(',
    'is-dragging',
    'is-drop-before',
    'is-drop-after',
    'suppressDragClickUntil',
    'dropBeforeId(button.id, isBeforeMidpoint(event))',
    'const rect = event.currentTarget.getBoundingClientRect();',
    'return event.clientY < rect.top + rect.height / 2;',
    'orderSnapshot.order[index + 1] ?? null',
    'setDraggingId(button.id);',
    'setDropTarget(current => (',
    'related instanceof Node && event.currentTarget.contains(related)',
    'if (Date.now() < suppressDragClickUntil.current) {',
    'suppressDragClickUntil.current = Number.POSITIVE_INFINITY;',
    'suppressDragClickUntil.current = Date.now() + 150;',
  ]) {
    assert.ok(source.includes(token), `the toolbar wires drag reorder: ${token}`);
  }
  assert.equal(source.split('clearDrag();').length - 1, 2, 'drop and drag end both clear the drag state');
  assert.match(
    source,
    /const clearDrag = \(\) => \{\s*setDraggingId\(null\);\s*setDropTarget\(null\);\s*\};/,
    'the drag state has a clear transition',
  );
  assert.match(
    source,
    /if \(!toolbarVisible\) \{[\s\S]*setDraggingId\(null\);[\s\S]*setDropTarget\(null\);[\s\S]*suppressDragClickUntil\.current = 0;/,
    'hiding the toolbar clears any pending drag state',
  );
  assert.match(
    source,
    /onClick=\{event => \{\s*if \(Date\.now\(\) < suppressDragClickUntil\.current\) \{\s*suppressDragClickUntil\.current = 0;\s*event\.preventDefault\(\);\s*event\.stopPropagation\(\);\s*return;\s*\}/,
    'a click trailing a drag is suppressed before any menu or command branch',
  );
  const suppressAt = source.indexOf('if (Date.now() < suppressDragClickUntil.current) {');
  const orientationAt = source.indexOf('if (isOrientation) {', suppressAt);
  assert.ok(suppressAt > 0 && orientationAt > suppressAt, 'the drag click guard precedes menu opening');
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  assert.ok(source.includes('shell.runAction(button.action)'));
  assert.equal(source.includes('MECHANICAL_HEADSUP_ITEMS.filter'), false, 'no row is filtered out');
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the toolbar keeps all 13 real rows');
  for (const banned of [
    "localStorage",
    "sessionStorage",
    "indexedDB",
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'queueCadCommand',
    'fetch(',
    'HEADSUP_ORDER_STORAGE_KEY',
  ]) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the toolbar: no hardcoded CJK');
  const lines = physicalLines(source);
  assert.ok(lines > 0 && lines <= 1000, `the toolbar is ${lines} lines`);
});

test('the drag styles stay mechanical-scoped and keep the accepted toolbar geometry', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  for (const token of [
    "cursor: grab;",
    "cursor: grabbing;",
    "opacity: .55;",
    '.sw-headsup__button.is-dragging',
    '.sw-headsup__button.is-drop-before::before',
    '.sw-headsup__button.is-drop-after::before',
    'background: var(--focus);',
    'pointer-events: none;',
    'position: relative;',
  ]) {
    assert.ok(clean.includes(token), `the drag styles provide ${token}`);
  }
  const button = rules(css).find(rule => rule.selector === `${SCOPE} .sw-headsup__button`);
  assert.ok(button, 'the accepted button rule stays');
  assert.ok(button.body.includes('width: 24px;'));
  assert.ok(button.body.includes('height: 24px;'));
  assert.ok(button.body.includes('margin-left: 0;'));
  assert.equal(clean.includes('nth-child(4)'), false, 'no positional divider hack');
  assert.equal(/https?:|@import|url\(/.test(clean), false, 'no external resource');
});

test('the reorder adds no new heads-up i18n keys and both catalogs stay aligned', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.headsup.')).sort(),
      [
        'mechanical.headsup.customize',
        'mechanical.headsup.customize_title',
        'mechanical.headsup.label',
        'mechanical.headsup.view_settings',
      ],
    );
  }
});

test('the changed heads-up reorder files stay within the code-file size gate', async () => {
  const files = [
    [ORDER_STORE, await readModule(ORDER_STORE)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [DATA, await readModule(DATA)],
    [CSS, await readModule(CSS)],
    ['test/headsup-reorder.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
