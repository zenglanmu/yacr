// Mechanical Simplified Interface (round 39).
//
// The reference's Simplified Interface is an abridged shell; this build adds a
// real, switchable subset: one chrome-local preference, a View > Display row,
// a real 10-row heads-up toolbar subset (appearances, scenes and view settings
// omitted) and a read-only status-bar chip. It adds no CAD command, IPC or
// second data path. Round 40 adds the real Task Pane subset (View Palette and
// Appearance(s)); the official 3DEXPERIENCE / Design Library tabs have no real
// content in this build and are not invented. Round 41 adds the real
// CommandManager subset (Basic Modeling Tools plus the ordinary Features,
// Sketch and Evaluate tabs) on the same band and display store; it is covered
// by `mechanical-simplified-commandmanager.test.ts`.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { mechanicalMenuChecked } from '../src/domains/mechanical/menu-state.ts';
import {
  MECHANICAL_HEADSUP_GROUPS,
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS,
  headsupEntries,
  headsupOrderedItems,
  headsupSimplifiedExcluded,
  headsupSimplifiedItems,
} from '../src/domains/mechanical/headsup.ts';
import {
  SIMPLIFIED_INTERFACE_STORAGE_KEY,
  SIMPLIFIED_INTERFACE_STORAGE_VERSION,
  hydrateSimplifiedInterface,
  parseSimplifiedInterfaceStorage,
  resetSimplifiedInterfaceState,
  setSimplifiedInterface,
  simplifiedInterfaceEnabled,
  simplifiedInterfaceSnapshot,
  subscribeSimplifiedInterface,
  toggleSimplifiedInterface,
} from '../src/domains/mechanical/simplified-interface-store.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';

const STORE = 'domains/mechanical/simplified-interface-store.ts';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const DIALOG = 'domains/mechanical/HeadsUpCustomizeDialog.tsx';
const DATA = 'domains/mechanical/headsup.ts';
const MENU = 'domains/mechanical/menu.ts';
const MENU_STATE = 'domains/mechanical/menu-state.ts';
const DOMAIN_MENU = 'domains/ui/DomainMenuBar.tsx';
const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
const STATUS_BAR = 'components/StatusBar.tsx';
const STATUS_CSS = 'domains/mechanical/mechanical-status.css';
const ROW_ID = 'mechanical.menu.simplified_interface';
const SIMPLIFIED_IDS = [
  'mechanical.headsup.fit',
  'mechanical.headsup.previous',
  'mechanical.headsup.section',
  'mechanical.headsup.isometric',
  'mechanical.headsup.style',
  'mechanical.headsup.hide_show',
  'mechanical.headsup.orbit',
  'mechanical.headsup.pan',
  'mechanical.headsup.zoomin',
  'mechanical.headsup.zoomout',
];

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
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

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function viewWorkspace() {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  return workspace;
}

function simplifiedRow() {
  const item = viewWorkspace().items.find(entry => entry.id === ROW_ID);
  assert.ok(item, 'the Simplified Interface row exists');
  return item;
}

beforeEach(() => {
  resetSimplifiedInterfaceState();
});

afterEach(() => {
  resetSimplifiedInterfaceState();
});

test('the store defaults off, publishes frozen snapshots and ignores repeated writes', () => {
  resetSimplifiedInterfaceState();
  const first = simplifiedInterfaceSnapshot();
  assert.deepEqual(first, { simplified: false }, 'the default is off');
  assert.equal(Object.isFrozen(first), true, 'the published snapshot is frozen');
  assert.equal(simplifiedInterfaceSnapshot(), first, 'an unchanged store keeps its snapshot');
  assert.equal(typeof simplifiedInterfaceEnabled(), 'boolean', 'the gate selector returns a boolean');
  assert.equal(simplifiedInterfaceEnabled(), false);

  let calls = 0;
  const unsubscribe = subscribeSimplifiedInterface(() => { calls += 1; });
  setSimplifiedInterface(false);
  assert.equal(calls, 0, 'repeating the default publishes nothing');
  setSimplifiedInterface(true);
  assert.equal(calls, 1, 'turning the mode on publishes one notification');
  const on = simplifiedInterfaceSnapshot();
  assert.deepEqual(on, { simplified: true });
  assert.equal(Object.isFrozen(on), true, 'the new snapshot is frozen too');
  assert.notEqual(on, first, 'a change publishes a fresh snapshot');
  assert.deepEqual(first, { simplified: false }, 'the old snapshot is never mutated');
  assert.equal(simplifiedInterfaceEnabled(), true);
  setSimplifiedInterface(true);
  assert.equal(calls, 1, 'repeating on publishes nothing');

  toggleSimplifiedInterface();
  assert.equal(calls, 2, 'toggling off publishes one notification');
  assert.deepEqual(simplifiedInterfaceSnapshot(), { simplified: false });
  toggleSimplifiedInterface();
  assert.equal(calls, 3, 'toggling on publishes one notification');
  assert.deepEqual(simplifiedInterfaceSnapshot(), { simplified: true });

  unsubscribe();
  setSimplifiedInterface(false);
  assert.equal(calls, 3, 'unsubscribed listeners stay silent');
  assert.equal(simplifiedInterfaceEnabled(), false);

  resetSimplifiedInterfaceState();
  assert.deepEqual(simplifiedInterfaceSnapshot(), { simplified: false }, 'reset restores the off default');
  assert.equal(Object.isFrozen(simplifiedInterfaceSnapshot()), true);
});

test('the store persists one versioned key and writes only on a real change', () => {
  const storage = memoryStorage({ 'unrelated.key': 'kept' });
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    assert.equal(storage.entries.get(SIMPLIFIED_INTERFACE_STORAGE_KEY), undefined);

    setSimplifiedInterface(false);
    assert.equal(storage.writes.length, 0, 'repeating off writes nothing');

    setSimplifiedInterface(true);
    assert.equal(storage.writes.length, 1, 'turning on writes the preference once');
    assert.equal(storage.writes[0].key, SIMPLIFIED_INTERFACE_STORAGE_KEY);
    assert.deepEqual(
      JSON.parse(storage.entries.get(SIMPLIFIED_INTERFACE_STORAGE_KEY)),
      { version: SIMPLIFIED_INTERFACE_STORAGE_VERSION, simplified: true },
    );
    setSimplifiedInterface(true);
    assert.equal(storage.writes.length, 1, 'repeating on writes nothing');

    toggleSimplifiedInterface();
    assert.equal(storage.writes.length, 2, 'toggling off writes once');
    assert.deepEqual(
      JSON.parse(storage.entries.get(SIMPLIFIED_INTERFACE_STORAGE_KEY)),
      { version: SIMPLIFIED_INTERFACE_STORAGE_VERSION, simplified: false },
    );
    assert.deepEqual(
      [...new Set(storage.writes.map(entry => entry.key))],
      [SIMPLIFIED_INTERFACE_STORAGE_KEY],
      'no other key is written',
    );

    resetSimplifiedInterfaceState();
    assert.deepEqual(storage.removes, [SIMPLIFIED_INTERFACE_STORAGE_KEY], 'reset removes only this key');
    assert.equal(storage.entries.has(SIMPLIFIED_INTERFACE_STORAGE_KEY), false);
    assert.equal(storage.entries.get('unrelated.key'), 'kept', 'unrelated storage is untouched');
  } finally {
    restore();
  }
});

test('hydrate accepts only a version-1 boolean and falls back off for bad data', () => {
  const storage = memoryStorage();
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    resetSimplifiedInterfaceState();
    hydrateSimplifiedInterface();
    assert.equal(simplifiedInterfaceEnabled(), false, 'absent data falls back off');

    storage.entries.set(
      SIMPLIFIED_INTERFACE_STORAGE_KEY,
      JSON.stringify({ version: SIMPLIFIED_INTERFACE_STORAGE_VERSION, simplified: true }),
    );
    hydrateSimplifiedInterface();
    assert.equal(simplifiedInterfaceEnabled(), true, 'a valid stored true hydrates');

    const badPayloads = [
      'not json',
      '[]',
      'null',
      JSON.stringify({ version: 2, simplified: true }),
      JSON.stringify({ version: 1, simplified: 'true' }),
      JSON.stringify({ version: 1, simplified: 1 }),
      JSON.stringify({ version: 1 }),
      JSON.stringify({ simplified: true }),
    ];
    for (const raw of badPayloads) {
      storage.entries.set(SIMPLIFIED_INTERFACE_STORAGE_KEY, raw);
      hydrateSimplifiedInterface();
      assert.equal(simplifiedInterfaceEnabled(), false, `bad payload falls back off: ${raw}`);
    }
    assert.equal(storage.writes.length, 0, 'hydrate never writes storage');

    assert.equal(parseSimplifiedInterfaceStorage(JSON.stringify({ version: 1, simplified: true })), true);
    assert.equal(parseSimplifiedInterfaceStorage(JSON.stringify({ version: 1, simplified: false })), false);
    assert.equal(parseSimplifiedInterfaceStorage(null), null);
    assert.equal(parseSimplifiedInterfaceStorage(''), null);
    assert.equal(parseSimplifiedInterfaceStorage('x'.repeat(2048)), null, 'oversized payload is refused');
  } finally {
    restore();
  }
});

test('blocked or throwing storage never breaks the in-memory session', () => {
  resetSimplifiedInterfaceState();
  const restoreGetter = replaceLocalStorage({
    get() { throw new Error('blocked storage'); },
  });
  try {
    hydrateSimplifiedInterface();
    assert.equal(simplifiedInterfaceEnabled(), false, 'a throwing storage getter falls back off');
    setSimplifiedInterface(true);
    assert.equal(simplifiedInterfaceEnabled(), true, 'the in-memory change still applies');
    toggleSimplifiedInterface();
    assert.equal(simplifiedInterfaceEnabled(), false);
    resetSimplifiedInterfaceState();
    assert.equal(simplifiedInterfaceEnabled(), false);
  } finally {
    restoreGetter();
  }

  const throwing = {
    getItem() { throw new Error('get blocked'); },
    setItem() { throw new Error('set blocked'); },
    removeItem() { throw new Error('remove blocked'); },
  };
  const restoreThrowing = replaceLocalStorage({ writable: true, value: throwing });
  try {
    hydrateSimplifiedInterface();
    assert.equal(simplifiedInterfaceEnabled(), false, 'throwing getItem falls back off');
    setSimplifiedInterface(true);
    assert.equal(simplifiedInterfaceEnabled(), true, 'throwing setItem keeps the in-memory state');
    resetSimplifiedInterfaceState();
    assert.equal(simplifiedInterfaceEnabled(), false, 'throwing removeItem still resets in memory');
  } finally {
    restoreThrowing();
  }
});

test('the store module names only its one key and adds no React, DOM or IPC surface', async () => {
  assert.equal(SIMPLIFIED_INTERFACE_STORAGE_KEY, 'yacr.mechanical.simplifiedInterface');
  assert.equal(SIMPLIFIED_INTERFACE_STORAGE_VERSION, 1);
  const source = await readModule(STORE);
  for (const name of [
    'simplifiedInterfaceSnapshot',
    'simplifiedInterfaceEnabled',
    'subscribeSimplifiedInterface',
    'setSimplifiedInterface',
    'toggleSimplifiedInterface',
    'resetSimplifiedInterfaceState',
    'hydrateSimplifiedInterface',
    'parseSimplifiedInterfaceStorage',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  for (const banned of [
    'invoke(',
    'queueCadCommand',
    'cad_command',
    "from 'react'",
    "from 'react-dom'",
    'document.',
    'window.',
    'fetch(',
    'sessionStorage',
    'indexedDB',
    'storage.clear(',
    'storage.key(',
  ]) {
    assert.equal(source.includes(banned), false, `the store must not reference ${banned}`);
  }
  assert.ok(source.includes('localStorage'), 'the store uses localStorage');
  assert.deepEqual(
    [...new Set(source.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [SIMPLIFIED_INTERFACE_STORAGE_KEY],
    'the store names no other browser key',
  );
  assert.ok(source.includes('version: SIMPLIFIED_INTERFACE_STORAGE_VERSION'));
  assert.ok(source.includes("typeof record.simplified !== 'boolean'"), 'non-boolean simplified is rejected');
  assert.ok(source.includes('catch {'), 'every storage access is guarded');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the store has no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, `the store is ${physicalLines(source)} lines`);
});

test('the View menu row is a chrome-local Simplified Interface action with no command', async () => {
  assert.equal(SHELL_ACTIONS.simplifiedInterface, 'simplifiedInterface');
  const item = simplifiedRow();
  assert.equal(item.labelKey, 'mechanical.menu.simplified_interface');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.simplifiedInterface);
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.variants, undefined);
  const workspace = viewWorkspace();
  assert.equal(workspace.items.length, 7, 'the View workspace panel has seven rows');
  assert.equal(
    workspace.items[workspace.items.length - 1].id,
    'mechanical.menu.toolbar',
    'the real TOOLBAR command is last',
  );
  const headsupAt = workspace.items.findIndex(entry => entry.id === 'mechanical.menu.headsup_toolbar');
  assert.equal(workspace.items[headsupAt + 1].id, ROW_ID, 'the row follows the heads-up toolbar row');
  assert.equal(workspace.items[headsupAt + 2].id, 'mechanical.menu.toolbar', 'the TOOLBAR row follows Simplified Interface');
  assert.equal(
    COMMAND_CATALOG.some(command => command.id === 'simplifiedInterface' || command.id === 'SIMPLIFIEDINTERFACE'),
    false,
    'no CAD command is added',
  );
  assert.equal(
    LOCAL_CHROME_COMMANDS.includes('simplifiedInterface'),
    false,
    'the toggle is a shell action, not a command-line selector',
  );
  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("simplifiedInterface: 'simplifiedInterface'"), 'the action token is declared');
  const menu = await readModule(MENU);
  assert.ok(
    menu.includes("id: 'mechanical.menu.simplified_interface', labelKey: 'mechanical.menu.simplified_interface', icon: 'view', action: SHELL_ACTIONS.simplifiedInterface"),
    'the row carries the new label key and shared action',
  );
});

test('the menu checkmark follows the store and the View action toggles it', async () => {
  const item = simplifiedRow();
  assert.equal(mechanicalMenuChecked(item), false, 'the default off state is unchecked');
  assert.equal(mechanicalMenuChecked(item, { gridEnabled: false }), false, 'the row ignores host grid status');
  setSimplifiedInterface(true);
  assert.equal(mechanicalMenuChecked(item), true, 'the checked state reads the live store');
  assert.equal(mechanicalMenuChecked(item, { gridEnabled: false }), true, 'still independent of host status');
  toggleSimplifiedInterface();
  assert.equal(mechanicalMenuChecked(item), false);
  assert.equal(simplifiedInterfaceSnapshot().simplified, false);

  const helper = await readModule(MENU_STATE);
  assert.ok(helper.includes("item.id === 'mechanical.menu.simplified_interface'"));
  assert.ok(helper.includes('simplifiedInterfaceSnapshot().simplified'));
  assert.match(
    helper,
    /import \{ simplifiedInterfaceSnapshot \} from '\.\/simplified-interface-store\.ts';/,
  );
  const menuBar = await readModule(DOMAIN_MENU);
  assert.match(
    menuBar,
    /import \{[\s\S]*?subscribeSimplifiedInterface[\s\S]*?simplifiedInterfaceSnapshot[\s\S]*?\} from '\.\.\/mechanical\/simplified-interface-store\.ts';/,
  );
  assert.ok(menuBar.includes('mechanical ? subscribeSimplifiedInterface : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(menuBar.includes('mechanical ? simplifiedInterfaceSnapshot : NO_MECHANICAL_SNAPSHOT'));

  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import \{ toggleSimplifiedInterface \} from '\.\.\/domains\/mechanical\/simplified-interface-store\.ts';/,
  );
  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  assert.ok(run.includes("else if (action === 'simplifiedInterface') toggleSimplifiedInterface();"));
  for (const banned of [
    'submitCommand',
    'queueCadCommand',
    'cad_command',
    'invoke(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
  ]) {
    assert.equal(run.includes(banned), false, `the simplifiedInterface branch must not add ${banned}`);
  }
  const sceneAt = run.indexOf("action === 'sceneManager'");
  const simplifiedAt = run.indexOf("action === 'simplifiedInterface'");
  assert.ok(sceneAt >= 0 && simplifiedAt > sceneAt, 'the new branch is its own action after the Scenes branch');
});

test('the Simplified Interface heads-up subset omits exactly the three real groups', () => {
  assert.deepEqual(
    [...MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS],
    ['appearance', 'scene', 'viewSettings'],
  );
  for (const group of MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS) {
    assert.ok(MECHANICAL_HEADSUP_GROUPS.includes(group), `${group} is a real heads-up group`);
  }
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the registered model keeps all 13 rows');
  const omitted = MECHANICAL_HEADSUP_ITEMS.filter(headsupSimplifiedExcluded);
  assert.deepEqual(
    omitted.map(item => item.id),
    ['mechanical.headsup.appearance', 'mechanical.headsup.scene', 'mechanical.headsup.view_settings'],
    'the omitted rows are the three real appearance/scene/view-settings rows',
  );
  const kept = headsupSimplifiedItems(MECHANICAL_HEADSUP_ITEMS);
  assert.deepEqual(kept.map(item => item.id), SIMPLIFIED_IDS, 'the simplified toolbar keeps exactly 10 real rows');
  assert.equal(kept.length, 10);
  assert.equal(kept.some(item => MECHANICAL_HEADSUP_SIMPLIFIED_EXCLUDED_GROUPS.includes(item.group)), false);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'filtering never mutates the model');
  assert.notEqual(kept, MECHANICAL_HEADSUP_ITEMS, 'the filtered list is a fresh array');

  const entries = headsupEntries(kept);
  const buttons = entries.filter(entry => entry.kind === 'button');
  assert.equal(buttons.length, 10);
  const groups = kept.map(item => item.group);
  assert.equal(
    entries.filter(entry => entry.kind === 'separator').length,
    groups.slice(1).filter((group, index) => groups[index] !== group).length,
    'separators are recomputed for the remaining groups only',
  );
});

test('the simplified subset still follows the persisted order and hidden state', () => {
  const reversed = [...MECHANICAL_HEADSUP_ITEMS].map(item => item.id).reverse();
  const ordered = headsupOrderedItems(reversed);
  assert.equal(ordered.length, 13, 'the order store still resolves all 13 rows');
  const simplified = headsupSimplifiedItems(ordered);
  const expected = reversed.filter(id => SIMPLIFIED_IDS.includes(id));
  assert.deepEqual(
    simplified.map(item => item.id),
    expected,
    'the simplified rows keep the persisted left-to-right order',
  );
  assert.equal(simplified.length, 10);

  const hiddenIds = new Set(['mechanical.headsup.fit', 'mechanical.headsup.scene']);
  const visible = ordered.filter(item => !hiddenIds.has(item.id));
  const afterHidden = headsupSimplifiedItems(visible);
  assert.equal(afterHidden.length, 9, 'the hidden-row filter is applied before the simplified subset');
  assert.equal(afterHidden.some(item => item.id === 'mechanical.headsup.fit'), false);
  assert.equal(afterHidden.some(item => item.id === 'mechanical.headsup.scene'), false);
  assert.equal(afterHidden.some(item => item.id === 'mechanical.headsup.view_settings'), false);
  assert.equal(headsupSimplifiedItems(visible).length, 9, 'hidden state is not mutated');

  // Turning the mode off restores the 13-row model: the subset is a derived
  // render filter, not a destructive store transition.
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    headsupOrderedItems([]).map(item => item.id),
    'the default order remains all 13 rows',
  );
});

test('the toolbar applies the subset only when simplified is on and keeps the Corner and dialog', async () => {
  const source = await readModule(TOOLBAR);
  assert.match(
    source,
    /import \{[\s\S]*?\bsimplifiedInterfaceEnabled\b[\s\S]*?\bsubscribeSimplifiedInterface\b[\s\S]*?\} from '\.\/simplified-interface-store\.ts';/,
  );
  assert.ok(source.includes('const simplified = useSyncExternalStore('), 'the toolbar subscribes to the mode');
  assert.ok(source.includes('subscribeSimplifiedInterface,'));
  assert.ok(source.includes('simplifiedInterfaceEnabled,'));
  assert.equal(source.includes('simplifiedInterfaceSnapshot,'), false, 'the snapshot object is not used as a boolean');
  assert.ok(source.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(source.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'));
  assert.ok(
    source.includes('const renderedItems = simplified ? headsupSimplifiedItems(visibleItems) : visibleItems;'),
    'the simplified filter is layered after order and hidden state',
  );
  assert.ok(source.includes('{headsupEntries(renderedItems).map(entry => {'));
  assert.equal(
    /\.filter\([^\n]*simplified/.test(source),
    false,
    'the mode is not applied by mutating the hidden-row filter',
  );
  assert.ok(source.includes('const toolbarVisible = headsUpVisible && shellVisible;'));
  assert.ok(source.includes('<MechanicalConfirmationCorner />'));
  const hookAt = source.indexOf('useSyncExternalStore(');
  const shellGateAt = source.indexOf('if (!shellVisible) return null;');
  assert.ok(hookAt > 0 && shellGateAt > hookAt, 'the mode hook runs before the shell gate');
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const renderAt = source.indexOf('headsupEntries(renderedItems)');
  const cornerAt = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(gateStart > shellGateAt && renderAt > gateStart && gateEnd > renderAt, 'the toolbar rows stay inside the toolbar gate');
  assert.ok(cornerAt > gateEnd, 'the Confirmation Corner keeps its own gate');
  assert.ok(
    source.includes('{toolbarVisible && customizeOpen ? ('),
    'the Customize dialog keeps its own open condition',
  );
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupSimplifiedItems\b[\s\S]*?\} from '\.\/headsup\.ts';/,
  );

  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(dialog.includes('orderedItems.map(item => {'), 'the dialog still lists all 13 real rows');
  assert.equal(
    dialog.includes('simplified-interface-store'),
    false,
    'the Customize dialog does not hide real rows under Simplified Interface',
  );

  for (const path of [TOOLBAR, DATA]) {
    const text = await readModule(path);
    for (const banned of [
      'invoke(',
      '@tauri-apps',
      'localStorage',
      'sessionStorage',
      'indexedDB',
      "'cad_command'",
      '"cad_command"',
      'fetch(',
    ]) {
      assert.equal(text.includes(banned), false, `${path} must not add ${banned}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(text), false, `${path}: no hardcoded CJK`);
    assert.ok(physicalLines(text) <= 1000, `${path} is ${physicalLines(text)} lines`);
  }
});

test('the mechanical status bar shows a read-only Simplified Interface chip', async () => {
  const source = await readModule(STATUS_BAR);
  assert.match(
    source,
    /import \{[\s\S]*?\bsimplifiedInterfaceEnabled\b[\s\S]*?\bsubscribeSimplifiedInterface\b[\s\S]*?\} from '\.\.\/domains\/mechanical\/simplified-interface-store\.ts';/,
  );
  assert.ok(source.includes('const simplifiedInterface = useSyncExternalStore('));
  assert.ok(source.includes('subscribeSimplifiedInterface,'));
  assert.ok(source.includes('simplifiedInterfaceEnabled,'));
  assert.ok(source.includes("const mechanical = currentDomain(shell.status) === 'mechanical';"));
  assert.ok(source.includes('{mechanical && simplifiedInterface ? ('));
  assert.ok(source.includes('className="statusbar__mech-chip statusbar__mech-simplified"'));
  assert.ok(source.includes("title={t('mechanical.menu.simplified_interface')}"));
  assert.ok(source.includes("aria-label={t('mechanical.menu.simplified_interface')}"));
  assert.ok(source.includes('<span>{t(\'mechanical.menu.simplified_interface\')}</span>'));
  const chip = between(source, '{mechanical && simplifiedInterface ? (', ') : null}');
  assert.equal(chip.includes('onClick'), false, 'the chip is read-only, not a second toggle');
  const css = await readModule(STATUS_CSS);
  assert.match(
    css,
    /:root\[data-domain="mechanical"\] \.statusbar__mech-simplified \{/,
    'the chip style stays scoped to the mechanical profile',
  );
  assert.ok(css.includes('.statusbar__mech-chip'), 'the chip keeps the mechanical chip surface');
  assert.equal(/https?:|@import|url\(/.test(css), false, 'no external resource');
  assert.ok(physicalLines(css) <= 1000, `the status CSS is ${physicalLines(css)} lines`);
  assert.ok(physicalLines(source) <= 1000, `StatusBar.tsx is ${physicalLines(source)} lines`);
});

test('the new i18n key exists in both catalogs and the changed modules stay under the ceiling', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.menu.simplified_interface'], '简化界面');
  assert.equal(en['mechanical.menu.simplified_interface'], 'Simplified Interface');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');

  for (const path of [MENU, MENU_STATE, DOMAIN_MENU, SHELL_VALUE, ACTIONS, DATA, STORE]) {
    const text = await readModule(path);
    assert.ok(physicalLines(text) <= 1000, `${path} has ${physicalLines(text)} lines`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(text), false, `${path}: no hardcoded CJK`);
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `this suite has ${physicalLines(suite)} lines`);
});
