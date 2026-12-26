// ConfigurationManager Tree Order contracts (round 98).
//
// The pure ordering model, the chrome-local preference store and the catalogs
// are imported and executed; the component, its stylesheet and the source files
// are read as text (there is no JSX loader in the Node test runner). The
// official ConfigurationManager right-click `Tree Order` lists Numeric /
// Literal / Manual (Drag and Drop) / History-Based (plus Design Table, which
// this build cannot offer without an Excel model; the round-110 Design Table
// section is a separate parameter x configuration matrix, not a Tree Order
// mode). Every test here checks that the four real modes only reorder the
// host's existing rows and that no command, IPC channel or document write is
// added.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONFIGURATION_ORDER_DEFAULT_MODE,
  CONFIGURATION_ORDER_LABEL_KEY,
  CONFIGURATION_ORDER_MODES,
  compareConfigurationNamesLiteral,
  compareConfigurationNamesNumeric,
  isConfigurationOrderMode,
  orderConfigurations,
  reorderManual,
} from '../src/domains/mechanical/configuration-order.ts';
import {
  CONFIGURATION_ORDER_STORAGE_KEY,
  CONFIGURATION_ORDER_STORAGE_VERSION,
  configurationOrderSnapshot,
  parseConfigurationOrderStorage,
  reloadConfigurationOrderForTests,
  resetConfigurationOrder,
  setConfigurationManualOrder,
  setConfigurationOrderMode,
  setConfigurationOrderStorageForTests,
  subscribeConfigurationOrder,
} from '../src/domains/mechanical/configuration-order-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/ConfigurationManager.tsx';
const MODEL_PATH = 'domains/mechanical/configuration-order.ts';
const STORE_PATH = 'domains/mechanical/configuration-order-store.ts';
const CSS_PATH = 'domains/mechanical/mechanical-configuration-order.css';

const KEY = CONFIGURATION_ORDER_STORAGE_KEY;

function rows(names, parentPrefix = 'host') {
  return names.map((name, index) => ({
    name,
    parent: `${parentPrefix}-${index}`,
    active: index === 0,
    overrides: index,
    suppressed: 0,
  }));
}

function namesOf(list) {
  return list.map(row => row.name);
}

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

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

const noCjk = /[\u3400-\u4dbf\u4e00-\u9fff]/;

test('the four Tree Order modes are declared in menu order with catalog keys', async () => {
  assert.deepEqual(
    CONFIGURATION_ORDER_MODES.map(option => option.id),
    ['numeric', 'literal', 'manual', 'history'],
  );
  assert.deepEqual(
    CONFIGURATION_ORDER_MODES.map(option => option.labelKey),
    [
      'configurations.order.numeric',
      'configurations.order.literal',
      'configurations.order.manual',
      'configurations.order.history',
    ],
  );
  assert.equal(CONFIGURATION_ORDER_LABEL_KEY, 'configurations.order.label');
  assert.equal(CONFIGURATION_ORDER_DEFAULT_MODE, 'history');
  for (const mode of ['numeric', 'literal', 'manual', 'history']) {
    assert.equal(isConfigurationOrderMode(mode), true, mode);
  }
  for (const value of ['design', 'Design Table', '', 'Numeric', 1, null, undefined, {}]) {
    assert.equal(isConfigurationOrderMode(value), false, String(value));
  }
  const model = stripComments(await readModule(MODEL_PATH));
  assert.deepEqual(
    [...model.matchAll(/labelKey: '([^']+)'/g)].map(match => match[1]),
    [
      'configurations.order.numeric',
      'configurations.order.literal',
      'configurations.order.manual',
      'configurations.order.history',
    ],
    'Design Table is never declared as a fifth mode',
  );
});

test('numeric order compares digit runs by value and is stable for case and prefixes', () => {
  const original = rows(['C10', 'C2', 'C1']);
  const copy = original.map(row => ({ ...row }));
  assert.deepEqual(
    namesOf(orderConfigurations(original, 'numeric', [])),
    ['C1', 'C2', 'C10'],
  );
  assert.deepEqual(original, copy, 'the input rows are not mutated');
  const result = orderConfigurations(original, 'numeric', []);
  assert.equal(result[0], original[2], 'rows keep their host object identity');

  assert.equal(compareConfigurationNamesNumeric('C2', 'C10') < 0, true);
  assert.equal(compareConfigurationNamesNumeric('C10', 'C2') > 0, true);
  assert.equal(compareConfigurationNamesNumeric('C2', 'C2'), 0);
  assert.equal(compareConfigurationNamesNumeric('C02', 'C2') < 0, true, 'raw name breaks numeric ties');

  assert.deepEqual(
    namesOf(orderConfigurations(rows(['b', 'A', 'a', 'ab', 'a2', 'A10', 'A2']), 'numeric', [])),
    ['A', 'A2', 'A10', 'a', 'a2', 'ab', 'b'],
  );
  assert.deepEqual(
    namesOf(orderConfigurations(rows(['A2', '2A']), 'numeric', [])),
    ['2A', 'A2'],
    'a digit run sorts before a non-digit run at the same position',
  );
  assert.deepEqual(
    namesOf(orderConfigurations(rows(['C2', 'C02']), 'numeric', [])),
    ['C02', 'C2'],
    'names with the same natural key fall back to the raw string',
  );

  const duplicate = rows(['X', 'X', 'A']);
  const ordered = orderConfigurations(duplicate, 'numeric', []);
  assert.deepEqual(namesOf(ordered), ['A', 'X', 'X']);
  assert.deepEqual(ordered.slice(1).map(row => row.parent), ['host-0', 'host-1'], 'host order breaks full ties');
  assert.equal(compareConfigurationNamesNumeric('X', 'X'), 0);
});

test('literal order uses exact code units and history returns the host order unchanged', () => {
  assert.deepEqual(
    namesOf(orderConfigurations(rows(['b', 'A', 'a', 'B', 'a2', 'A2', '_', '0']), 'literal', [])),
    ['0', 'A', 'A2', 'B', '_', 'a', 'a2', 'b'],
  );
  assert.equal(compareConfigurationNamesLiteral('A', 'a') < 0, true);
  assert.equal(compareConfigurationNamesLiteral('a', 'b') < 0, true);
  assert.equal(compareConfigurationNamesLiteral('same', 'same'), 0);

  const duplicate = rows(['X', 'X', 'A']);
  const ordered = orderConfigurations(duplicate, 'literal', []);
  assert.deepEqual(namesOf(ordered), ['A', 'X', 'X']);
  assert.deepEqual(ordered.slice(1).map(row => row.parent), ['host-0', 'host-1']);

  const host = rows(['C10', 'A', 'C2']);
  const history = orderConfigurations(host, 'history', []);
  assert.equal(history, host, 'history returns the host array itself');
  assert.deepEqual(namesOf(history), ['C10', 'A', 'C2']);
});

test('manual order lists named rows first and appends new or unknown rows in host order', () => {
  const host = rows(['C', 'A', 'B', 'D']);
  assert.deepEqual(
    namesOf(orderConfigurations(host, 'manual', ['B', 'X', 'A'])),
    ['B', 'A', 'C', 'D'],
    'unknown names are ignored and unlisted host rows are appended without loss',
  );
  assert.deepEqual(
    namesOf(orderConfigurations(host, 'manual', ['B', 'B', 'A'])),
    ['B', 'A', 'C', 'D'],
    'the first occurrence of a manual name wins',
  );
  assert.deepEqual(
    namesOf(orderConfigurations(host, 'manual', [])),
    ['C', 'A', 'B', 'D'],
    'an empty manual list keeps host order',
  );
  assert.deepEqual(
    namesOf(orderConfigurations(host, 'manual', ['D', 'C', 'B', 'A'])),
    ['D', 'C', 'B', 'A'],
  );
  const added = rows(['C', 'A', 'B', 'D', 'New']);
  assert.deepEqual(
    namesOf(orderConfigurations(added, 'manual', ['B', 'A'])),
    ['B', 'A', 'C', 'D', 'New'],
    'a new configuration is appended, never dropped',
  );
  assert.deepEqual(namesOf(host), ['C', 'A', 'B', 'D'], 'the input is never mutated');
});

test('reorderManual moves one entry and rejects invalid or no-op moves', () => {
  const source = ['a', 'b', 'c', 'd'];
  assert.deepEqual(reorderManual(source, 0, 2), ['b', 'c', 'a', 'd']);
  assert.deepEqual(reorderManual(source, 3, 0), ['d', 'a', 'b', 'c']);
  assert.deepEqual(reorderManual(source, 1, 1), source);
  assert.equal(reorderManual(source, 1, 1), source);
  assert.deepEqual(source, ['a', 'b', 'c', 'd'], 'the input array is not mutated');
  for (const [from, to] of [[-1, 0], [4, 0], [0, -1], [0, 4], [0.5, 1], [0, Number.NaN]]) {
    const result = reorderManual(source, from, to);
    assert.equal(result, source, `(${from}, ${to}) is a no-op`);
  }
  const empty = [];
  assert.equal(reorderManual(empty, 0, 0), empty);
  const single = ['only'];
  assert.equal(reorderManual(single, 0, 0), single);
});

test('the order store defaults to history, persists one versioned key and rehydrates', () => {
  const storage = memoryStorage();
  setConfigurationOrderStorageForTests(storage);
  const initial = configurationOrderSnapshot();
  assert.deepEqual(initial, { mode: 'history', manual: [] });
  assert.equal(Object.isFrozen(initial), true);
  assert.equal(Object.isFrozen(initial.manual), true);
  assert.equal(storage.writes.length, 0);
  assert.equal(storage.removes.length, 0);

  let calls = 0;
  const unsubscribe = subscribeConfigurationOrder(() => { calls += 1; });
  setConfigurationOrderMode('numeric');
  assert.equal(calls, 1);
  assert.equal(storage.writes.length, 1);
  assert.equal(storage.writes[0].key, KEY);
  assert.deepEqual(JSON.parse(storage.writes[0].value), { version: 1, mode: 'numeric', manual: [] });
  const numeric = configurationOrderSnapshot();
  assert.notEqual(numeric, initial);
  assert.equal(initial.mode, 'history', 'the previous snapshot is not mutated');
  assert.equal(Object.isFrozen(numeric), true);
  assert.equal(Object.isFrozen(numeric.manual), true);

  setConfigurationOrderMode('numeric');
  assert.equal(calls, 1, 'selecting the active mode is a no-op');
  assert.equal(storage.writes.length, 1);

  setConfigurationManualOrder(['B', 'A', 'B', '']);
  assert.equal(calls, 2);
  assert.equal(storage.writes.length, 2);
  assert.deepEqual(JSON.parse(storage.writes[1].value), {
    version: 1,
    mode: 'numeric',
    manual: ['B', 'A'],
  });
  assert.deepEqual(configurationOrderSnapshot().manual, ['B', 'A']);
  assert.equal(Object.isFrozen(configurationOrderSnapshot().manual), true);
  setConfigurationManualOrder(['B', 'A']);
  assert.equal(calls, 2, 'an equal manual list is a no-op');
  assert.equal(storage.writes.length, 2);

  assert.deepEqual([...storage.entries.keys()], [KEY], 'only the one preference key exists');
  assert.equal(storage.entries.get(KEY).includes('localStorage'), false);

  reloadConfigurationOrderForTests();
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'numeric', manual: ['B', 'A'] });
  assert.equal(calls, 2, 'hydration does not notify');
  assert.equal(storage.writes.length, 2, 'hydration never writes');

  unsubscribe();
  setConfigurationOrderMode('literal');
  assert.equal(calls, 2, 'unsubscribed listeners are not called');
});

test('bad, foreign or oversized payloads fall back to history without writing', () => {
  const invalid = [
    '{not json',
    '[]',
    'null',
    '"manual"',
    JSON.stringify({ version: 2, mode: 'numeric', manual: [] }),
    JSON.stringify({ version: 1, mode: 'design', manual: [] }),
    JSON.stringify({ version: 1, mode: 1, manual: [] }),
    JSON.stringify({ version: 1, mode: 'manual' }),
    JSON.stringify({ version: 1, mode: 'manual', manual: 'A' }),
    JSON.stringify({ version: 1, mode: 'manual', manual: ['A', 7] }),
    JSON.stringify({ version: 1, mode: 'manual', manual: ['A', ''] }),
    JSON.stringify({ version: 1, mode: 'manual', manual: ['A'.repeat(2000)] }),
    JSON.stringify({ version: 1, mode: 'manual', manual: new Array(5000).fill('A') }),
    'x'.repeat(70000),
    '',
  ];
  for (const raw of invalid) {
    assert.equal(parseConfigurationOrderStorage(raw), null);
    const storage = memoryStorage({ [KEY]: raw });
    setConfigurationOrderStorageForTests(storage);
    assert.deepEqual(configurationOrderSnapshot(), { mode: 'history', manual: [] }, 'defaults on invalid');
    assert.equal(storage.writes.length, 0, 'invalid hydration never writes');
    assert.equal(storage.removes.length, 0, 'invalid hydration never removes');
  }
  assert.equal(parseConfigurationOrderStorage(42), null);

  const valid = memoryStorage({
    [KEY]: JSON.stringify({ version: 1, mode: 'manual', manual: ['B', 'B', 'A'] }),
  });
  setConfigurationOrderStorageForTests(valid);
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'manual', manual: ['B', 'A'] });
  assert.equal(valid.writes.length, 0);
  assert.equal(valid.removes.length, 0);
  assert.equal(CONFIGURATION_ORDER_STORAGE_VERSION, 1);
  assert.equal(KEY, 'yacr.mechanical.configurationOrder');
});

test('blocked storage reads and writes never throw and reset clears the single key', () => {
  const getterThrows = {
    getItem() { throw new Error('blocked'); },
    setItem() {},
    removeItem() {},
  };
  setConfigurationOrderStorageForTests(getterThrows);
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'history', manual: [] });

  const base = memoryStorage();
  const writerThrows = {
    ...base,
    setItem() { throw new Error('quota'); },
  };
  setConfigurationOrderStorageForTests(writerThrows);
  setConfigurationOrderMode('literal');
  assert.equal(configurationOrderSnapshot().mode, 'literal', 'a refused write keeps the in-memory state');

  const storage = memoryStorage();
  setConfigurationOrderStorageForTests(storage);
  let calls = 0;
  const unsubscribe = subscribeConfigurationOrder(() => { calls += 1; });
  setConfigurationOrderMode('manual');
  setConfigurationManualOrder(['A', 'B']);
  const beforeReset = calls;
  resetConfigurationOrder();
  assert.equal(calls, beforeReset + 1);
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'history', manual: [] });
  assert.equal(storage.entries.has(KEY), false);
  assert.deepEqual(storage.removes, [KEY], 'reset removes only the one key');
  const afterReset = calls;
  resetConfigurationOrder();
  assert.equal(calls, afterReset, 'reset at the default does not notify');
  assert.equal(storage.removes.length, 2, 'stale entries are still cleared');
  unsubscribe();

  const clearThrows = memoryStorage();
  setConfigurationOrderStorageForTests({
    ...clearThrows,
    removeItem() { throw new Error('refused'); },
  });
  setConfigurationOrderMode('manual');
  resetConfigurationOrder();
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'history', manual: [] });

  // A stale stored entry is cleared by reset even when the session is default.
  const stale = memoryStorage();
  setConfigurationOrderStorageForTests(stale);
  stale.entries.set(KEY, JSON.stringify({ version: 1, mode: 'numeric', manual: [] }));
  assert.equal(configurationOrderSnapshot().mode, 'history');
  resetConfigurationOrder();
  assert.equal(stale.entries.has(KEY), false, 'reset clears the stale stored entry');
  assert.deepEqual(configurationOrderSnapshot(), { mode: 'history', manual: [] });
});

test('the store uses one versioned key, immutable snapshots and no IPC or DOM', async () => {
  const store = stripComments(await readModule(STORE_PATH));
  assert.ok(store.includes('storage.getItem(CONFIGURATION_ORDER_STORAGE_KEY)'));
  assert.ok(store.includes('storage.setItem(CONFIGURATION_ORDER_STORAGE_KEY'));
  assert.ok(store.includes('storage.removeItem(CONFIGURATION_ORDER_STORAGE_KEY)'));
  assert.ok(store.includes('CONFIGURATION_ORDER_STORAGE_KEY = \'yacr.mechanical.configurationOrder\''));
  assert.ok(store.includes('CONFIGURATION_ORDER_STORAGE_VERSION = 1'));
  assert.ok(store.includes('Object.freeze'));
  assert.ok(store.includes('hydrateConfigurationOrder();'));
  for (const banned of [
    'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest', '@tauri-apps', 'invoke(',
    'cad_command', 'runCommand', 'document.', 'window.', 'storage.clear(', 'storage.key(',
    'Storage.clear', 'Storage.key',
  ]) {
    assert.equal(store.includes(banned), false, `store must not reference ${banned}`);
  }
  assert.equal(store.includes('localStorage'), true, 'localStorage is the only host surface');
  assert.doesNotMatch(store, noCjk, 'store has no hardcoded CJK');
  assert.doesNotMatch(store, /\b(enum|namespace)\b/);
  for (const match of store.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, 'relative imports carry an extension');
  }
});

test('the pure model performs no DOM, React, storage or command work', async () => {
  const model = stripComments(await readModule(MODEL_PATH));
  assert.ok(model.includes('export type ConfigurationOrderMode'));
  assert.ok(model.includes('export function orderConfigurations'));
  assert.ok(model.includes('export function reorderManual'));
  assert.ok(model.includes('CONFIGURATION_ORDER_MODES: readonly ConfigurationOrderOption[]'));
  for (const banned of [
    'document', 'window', 'localStorage', 'sessionStorage', 'indexedDB', 'React', 'useState',
    'invoke', '@tauri-apps', 'fetch(', 'XMLHttpRequest', 'runCommand', 'cad_command',
    'localeCompare', 'design_table', 'designTable', 'Design Table',
  ]) {
    assert.equal(model.includes(banned), false, `model must not reference ${banned}`);
  }
  assert.doesNotMatch(model, noCjk);
  assert.doesNotMatch(model, /\b(enum|namespace)\b/);
  for (const match of model.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('ConfigurationManager renders host rows through orderConfigurations and keeps real writes', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  assert.ok(component.includes('const displayed = orderConfigurations(configs, order.mode, order.manual);'));
  assert.ok(component.includes('const [configs, setConfigs] = useState<readonly ParamConfigRow[]>([]);'));
  assert.ok(component.includes('setConfigs(parsed.configurations);'));
  assert.ok(component.includes('{displayed.map((config, index) => row(config.name, config.name, config, index))}'));
  assert.ok(component.includes("{row(null, t('configurations.base'), null, null)}"));
  assert.ok(component.includes('subscribeConfigurationOrder'));
  assert.ok(component.includes('configurationOrderSnapshot'));

  // Activation, create, rename and delete still go through the existing lines.
  assert.ok(component.includes('configActivationCommand(name)'));
  assert.ok(component.includes('createConfigCommand(draftName, parent)'));
  assert.ok(component.includes('renameConfigCommand(name, renameValue)'));
  assert.ok(component.includes('deleteConfigCommand(name)'));
  assert.ok(component.includes('PARAM_LIST_COMMAND'));
  assert.ok(component.includes("invoke('cad_command', { command })"));
  assert.ok(component.includes('setConfigs(parsed.configurations);'));
  assert.equal(component.includes('const [active, setActive]'), true);
});

test('the Tree Order menu is a four-item accessible radio menu with no Design Table row', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  assert.ok(component.includes("aria-haspopup=\"menu\""));
  assert.ok(component.includes('aria-expanded={orderMenuOpen}'));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemradio"'));
  assert.ok(component.includes('aria-checked={order.mode === option.id}'));
  assert.ok(component.includes('CONFIGURATION_ORDER_MODES.map(option =>'));
  assert.ok(component.includes('t(CONFIGURATION_ORDER_LABEL_KEY)'));
  assert.ok(component.includes('t(option.labelKey)'));
  assert.equal(component.includes('design_table'), false);
  assert.equal(component.includes('designTable'), false);
  assert.equal(component.includes('Design Table'), false);
  // The round-110 Design Table is a separate section below the list, not a
  // fifth Tree Order menu item; the menu still renders only the four modes.
  assert.ok(component.includes('<DesignTable'), 'the separate Design Table section is rendered');
  assert.ok(
    component.indexOf('<DesignTable') > component.indexOf('</ul>'),
    'the Design Table is below the configuration list, outside the Tree Order menu',
  );
  const menuStart = component.indexOf('role="menu"');
  const menuEnd = component.indexOf('</ul>');
  assert.ok(menuStart >= 0 && menuEnd > menuStart);
  assert.equal(/design\s*table/i.test(component.slice(menuStart, menuEnd)), false);

  // Escape closes and returns focus; arrow keys cycle; pointer outside closes.
  for (const key of ["'Escape'", "'ArrowDown'", "'ArrowUp'", "'Home'", "'End'"]) {
    assert.ok(component.includes(key), `menu handles ${key}`);
  }
  assert.ok(component.includes("document.addEventListener('pointerdown', onPointerDown, true);"));
  assert.ok(component.includes("document.removeEventListener('pointerdown', onPointerDown, true);"));
  assert.ok(component.includes('orderTriggerRef.current?.focus();'));
  assert.ok(component.includes('orderMenuRef.current'));
  assert.ok(component.includes('role="menuitemradio"'));
});

test('manual mode seeds the order, drags rows and offers accessible move buttons; other modes do not', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  // Entering manual mode seeds a missing or stale manual list from the display.
  assert.ok(component.includes('const manualMatchesConfigs = (manual: readonly string[]): boolean =>'));
  assert.ok(component.includes('if (mode === \'manual\' && !manualMatchesConfigs(order.manual)) {'));
  assert.ok(component.includes('setConfigurationManualOrder(displayedNames);'));
  assert.ok(component.includes('setConfigurationOrderMode(mode);'));

  // HTML5 drag and drop reorder through the helper.
  assert.ok(component.includes('draggable={draggable}'));
  assert.ok(component.includes('onDragStart={event => {'));
  assert.ok(component.includes('onDragOver={event => {'));
  assert.ok(component.includes('onDrop={event => {'));
  assert.ok(component.includes('onDragEnd={() => {'));
  assert.ok(component.includes("event.dataTransfer.setData('text/plain', config.name);"));
  assert.ok(component.includes("event.dataTransfer.dropEffect = 'move';"));
  assert.ok(component.includes('reorderManual(displayedNames, from, to)'));
  assert.ok(component.includes('dropConfiguration(dragged, config.name)'));
  assert.ok(component.includes('const draggable = manualMode && config !== null && index !== null;'));
  assert.ok(component.includes('{draggable ? ('));

  // Accessible up/down buttons exist only in manual mode with real boundaries.
  assert.ok(component.includes('{manualMode && config !== null && index !== null ? ('));
  assert.ok(component.includes('reorderManual(displayedNames, from, from + delta)'));
  assert.ok(component.includes('moveConfiguration(config.name, -1)'));
  assert.ok(component.includes('moveConfiguration(config.name, 1)'));
  assert.ok(component.includes('disabled={index === 0}'));
  assert.ok(component.includes('disabled={index === displayed.length - 1}'));
  assert.ok(component.includes("t('configurations.order.move_up')"));
  assert.ok(component.includes("t('configurations.order.move_down')"));
  assert.ok(component.includes("t('configurations.order.drag_hint')"));
  assert.ok(component.includes('<Icon name="chevronUp" size={12} />'));
  assert.ok(component.includes('<Icon name="chevronDown" size={12} />'));

  // No new command/IPC path, no storage access in the component and no CJK.
  assert.deepEqual(
    [...new Set([...component.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
    'the panel only reaches the existing cad_command funnel',
  );
  assert.equal(component.includes('localStorage'), false, 'the store owns persistence');
  assert.equal(component.includes('@tauri-apps'), false);
  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  assert.ok(component.includes("import './mechanical-configuration-order.css';"));
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('both catalogs carry the same Tree Order keys with the requested copy', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.order.label': ['排序方式', 'Tree Order'],
    'configurations.order.numeric': ['数字', 'Numeric'],
    'configurations.order.literal': ['字面', 'Literal'],
    'configurations.order.manual': ['手动（拖放）', 'Manual (Drag and Drop)'],
    'configurations.order.history': ['历史', 'History-Based'],
    'configurations.order.move_up': ['上移', 'Move up'],
    'configurations.order.move_down': ['下移', 'Move down'],
    'configurations.order.drag_hint': ['拖动以重排', 'Drag to reorder'],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('configurations.order.')).sort(),
      Object.keys(expected).sort(),
      'exactly these order keys exist — no Design Table order key',
    );
    assert.equal(
      Object.keys(catalog).some(
        key =>
          /design.*table/i.test(key) &&
          !key.startsWith('configurations.design_table.') &&
          !key.startsWith('draw.kind.'),
      ),
      false,
      'Design Table panel keys live only under the separate design_table namespace (command labels live under draw.kind)',
    );
  }
  // The existing configuration panel copy is untouched.
  assert.equal(zh['configurations.base'], '基础（无配置）');
  assert.equal(en['configurations.base'], 'Base (no configuration)');
  assert.equal(zh['configurations.runtime_only'], '活动配置只在本次会话生效（不随文档保存）。');
  assert.equal(
    en['configurations.not_undoable'],
    'Configuration table edits are saved with the document and are not undoable.',
  );
});

test('the new stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS_PATH);
  const component = await readModule(COMPONENT_PATH);
  assert.ok(component.includes("import './mechanical-configuration-order.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 8);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  for (const className of [
    '.configuration-manager__order',
    '.configuration-manager__order-trigger',
    '.configuration-manager__order-menu',
    '.configuration-manager__order-option',
    '.configuration-manager__order-check',
    '.configuration-manager__drag',
    '.configuration-manager__row.is-dragging',
    '.configuration-manager__row.is-drop-target',
    '.configuration-manager__move:disabled',
  ]) {
    assert.ok(clean.includes(className), `stylesheet styles ${className}`);
  }
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the new files stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['configuration-order.ts', await readModule(MODEL_PATH)],
    ['configuration-order-store.ts', await readModule(STORE_PATH)],
    ['ConfigurationManager.tsx', await readModule(COMPONENT_PATH)],
    ['mechanical-configuration-order.css', await readModule(CSS_PATH)],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
  assert.ok(
    physicalLines(
      await readFile(new URL('./mechanical-configuration-order.test.ts', import.meta.url), 'utf8'),
    ) <= 1000,
    'the test suite stays within 1000 lines',
  );
});
