// Menu-row shortcut hints (round 130).
//
// The shared menu projection can carry an optional `menuShortcut` resolver;
// the concept profile is the only domain that passes one. This suite locks the
// live binding resolution (defaults, user overrides, disabled null, Shift+Z,
// unbound, pending/action rows), the threading through every menu level, the
// opt-in DOM (no shortcut markup without a resolver), the concept-only wiring
// and subscription, the CSS hint column and its accessibility contract.
// Plain Node: no DOM, source checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCss, readModule } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import {
  EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
  activeShortcutForCommandIn,
  clearShortcut,
  itemShortcutLabel,
  resetAllShortcuts,
  resetConceptShortcutStoreForTests,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutKeyLabel,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../src/domains/concept/shortcut-overrides.ts';

function fakeStorage(initial = {}) {
  const store = { ...initial };
  return {
    store,
    getItem(key) {
      return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null;
    },
    setItem(key, value) {
      store[key] = String(value);
    },
  };
}

function freshStore() {
  const storage = fakeStorage();
  setConceptShortcutStorageForTests(storage);
  resetConceptShortcutStoreForTests();
  return storage;
}

function conceptItems() {
  return CONCEPT_MENUS.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]));
}

function withCommand(command) {
  const item = conceptItems().find(candidate => 'command' in candidate && candidate.command === command);
  assert.ok(item, `the concept menus must expose the ${command} command`);
  return item;
}

test('real concept menu commands show their documented default shortcut', () => {
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('OFFSET')), 'F');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('MATERIALS')), 'B');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('ORBIT')), 'O');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('ZOOMIN')), 'Z');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('LINE')), 'L');
  // Shift chords keep their exact spelling.
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('FIT')), 'Shift+Z');
  // The same composition the round-nine toolbar tooltip uses.
  assert.equal(shortcutKeyLabel(activeShortcutForCommandIn(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, 'OFFSET')), 'F');
  assert.equal(shortcutKeyLabel(activeShortcutForCommandIn(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, 'FIT')), 'Shift+Z');
});

test('user overrides win, disabled bindings show nothing, and unbound commands are not guessed', () => {
  const offset = withCommand('OFFSET');
  assert.equal(itemShortcutLabel({ OFFSET: 'y' }, offset), 'Y', 'a custom single key renders uppercase');
  assert.equal(itemShortcutLabel({ OFFSET: 'Shift+Y' }, offset), 'Shift+Y', 'a custom chord stays verbatim');
  assert.equal(itemShortcutLabel({ OFFSET: null }, offset), undefined, 'a disabled default has no suffix');
  assert.equal(
    itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, withCommand('UNDO')),
    undefined,
    'a real command with no default and no user entry is not guessed',
  );
  const unknown = { id: 'UNKNOWN', labelKey: 'draw.kind.line', icon: 'line', command: 'NOT_A_COMMAND' };
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, unknown), undefined);
  assert.equal(itemShortcutLabel({ NOT_A_COMMAND: 'y' }, unknown), undefined,
    'an override cannot bind a token outside the command table');
});

test('pending, action, standard-view and set-view rows never get a shortcut', () => {
  const pending = conceptItems().find(item => 'pendingKey' in item);
  assert.ok(pending, 'the concept menus expose a pending row');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, pending), undefined);

  const action = conceptItems().find(item => 'action' in item);
  assert.ok(action, 'the concept menus expose an action row');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, action), undefined);
  assert.equal(
    itemShortcutLabel({ SELECT: 'x', DEFAULTTRAY: 'y' }, action),
    undefined,
    'an override entry for a real command cannot leak onto an action row',
  );

  const standard = conceptItems().find(item => 'standardView' in item);
  assert.ok(standard, 'the concept menus expose a standard-view row');
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, standard), undefined);

  const preset = { id: 'PLAN', labelKey: 'draw.kind.line', icon: 'line', viewPreset: 'plan' };
  assert.equal(itemShortcutLabel({ PLAN: 'p' }, preset), undefined);
});

test('the shortcut store subscription feeds the menu resolver live', () => {
  freshStore();
  const offset = withCommand('OFFSET');
  assert.equal(itemShortcutLabel(shortcutOverridesSnapshot(), offset), 'F');
  let calls = 0;
  const off = subscribeConceptShortcuts(() => { calls += 1; });
  try {
    const beforeSet = calls;
    assert.deepEqual(setShortcut('OFFSET', 'y'), { ok: true, changed: true, persisted: true });
    assert.ok(calls > beforeSet, 'binding a key notifies the subscribed menu');
    assert.deepEqual(shortcutOverridesSnapshot(), { OFFSET: 'y' });
    assert.equal(itemShortcutLabel(shortcutOverridesSnapshot(), offset), 'Y');
    assert.equal(
      itemShortcutLabel(shortcutOverridesSnapshot(), withCommand('LINE')),
      'L',
      'other rows keep their defaults',
    );

    const beforeClear = calls;
    assert.deepEqual(clearShortcut('OFFSET'), { ok: true, changed: true, persisted: true });
    assert.ok(calls > beforeClear, 'removing the custom entry notifies again');
    assert.equal(itemShortcutLabel(shortcutOverridesSnapshot(), offset), 'F', 'restoring the default is live');

    assert.deepEqual(clearShortcut('OFFSET', 'f'), { ok: true, changed: true, persisted: true });
    assert.deepEqual(shortcutOverridesSnapshot(), { OFFSET: null });
    assert.equal(itemShortcutLabel(shortcutOverridesSnapshot(), offset), undefined);

    assert.deepEqual(resetAllShortcuts(), { ok: true, changed: true, persisted: true });
    assert.deepEqual(shortcutOverridesSnapshot(), {});
    assert.equal(itemShortcutLabel(shortcutOverridesSnapshot(), offset), 'F');
  } finally {
    off();
    resetAllShortcuts();
    resetConceptShortcutStoreForTests();
    setConceptShortcutStorageForTests(undefined);
  }
});

test('the shared menu model threads the shortcut resolver through every level', async () => {
  const bar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(bar.includes('readonly menuShortcut?: (item: RibbonItem) => string | undefined;'));
  assert.ok(bar.includes('menuShortcut,'));
  assert.ok(bar.includes('levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('tabViews(shell, ribbonMenuEntriesFor(tab, shell.palettesAvailable), 0, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('[state, shell, t, menuChecked, menuShortcut, menuLabel]'));
  // A shorter label widening to a chord must trigger a fresh placement measure.
  assert.ok(bar.includes('row.shortcut === undefined ? row.id : `${row.id}:${row.shortcut}`'));

  const views = await readModule('components/ribbon-menu-views.ts');
  assert.ok(views.includes('readonly shortcut?: string;'));
  assert.ok(views.includes('const shortcut = menuShortcut?.(row.item);'));
  assert.ok(views.includes("...(shortcut === undefined || shortcut === '' ? {} : { shortcut }),"));
  assert.ok(views.includes('itemView(shell, row, depth, position, false, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(views.includes('itemView(shell, row, depth, views.length, startsGroup, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(views.includes('tabViews(shell, entries, 0, menuChecked, menuShortcut, menuLabel)'));
  // The resolver is asked in `itemView` only: caption and panel rows never call it.
  assert.equal((views.match(/menuShortcut\?\.\(/g) ?? []).length, 1);
});

test('the surface renders a hint only when a row carries one, hidden from duplicate speech', async () => {
  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes('aria-keyshortcuts={view.shortcut}'));
  const branchAt = surface.indexOf('{view.shortcut === undefined');
  assert.ok(branchAt !== -1, 'the shortcut column is conditional');
  const branch = surface.slice(branchAt, branchAt + 260);
  assert.ok(branch.includes('? null'), 'no resolver/shortcut means no shortcut DOM');
  assert.ok(branch.includes('<span className="ribbon-menu__shortcut" aria-hidden="true">{view.shortcut}</span>'));
  // Checked rows, roles and the chevron keep their previous contract.
  assert.ok(surface.includes("role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(surface.includes('aria-checked={view.checked === undefined ? undefined : view.checked}'));
  assert.ok(surface.includes("aria-haspopup={view.hasSubmenu ? 'menu' : undefined}"));
  assert.ok(surface.includes('<span className="ribbon-menu__chevron" aria-hidden="true">'));

  // The default AutoCAD menu bar never passes a resolver.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.match(ribbon, /<RibbonMenuBar tabs=\{tabs\} onMenuOpenChange=\{setMenubarOpen\} \/>/);
  assert.doesNotMatch(ribbon, /menuShortcut/);
});

test('only the concept menu bar subscribes to the shortcut overlay and passes the resolver', async () => {
  const source = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.ok(source.includes('subscribeConceptShortcuts'));
  assert.ok(source.includes('shortcutOverridesSnapshot'));
  assert.ok(source.includes('itemShortcutLabel'));
  assert.ok(source.includes('useSyncExternalStore('));
  assert.match(source, /domain === 'concept' \? subscribeConceptShortcuts : NO_SHORTCUT_SUBSCRIBE/);
  assert.match(source, /domain === 'concept' \? shortcutOverridesSnapshot : NO_SHORTCUT_SNAPSHOT/);
  assert.match(source, /menuShortcut=\{domain === 'concept' \? conceptMenuShortcut\(overrides\) : undefined\}/);
  assert.ok(source.includes("menuChecked={domain === 'mechanical' ? mechanicalMenuChecked : conceptChecked}"));
  assert.ok(source.includes('conceptMenuChecked(item, shell.status)'));
  assert.ok(source.includes("domain === 'concept'"));
  assert.doesNotMatch(source, /canCommand\(/, 'the wrapper must not re-derive admission');
  assert.doesNotMatch(source, /useState|useReducer/, 'shortcut hints are never a local mirror');

  // The pure helper only resolves real command tokens from the live table.
  const overrides = await readModule('domains/concept/shortcut-overrides.ts');
  assert.ok(overrides.includes('export function itemShortcutLabel('));
  assert.ok(overrides.includes("const command = 'command' in item && typeof item.command === 'string' ? item.command : null;"));
});

test('the menu hint column is right-aligned and muted, and reserves no space without a hint', async () => {
  const css = await readCss();
  const rule = css.match(/\.ribbon-menu__shortcut\s*\{([^}]*)\}/);
  assert.ok(rule, 'expected a rule for .ribbon-menu__shortcut');
  assert.match(rule[1], /flex:\s*none/);
  assert.match(rule[1], /margin-left:\s*auto/);
  assert.match(rule[1], /color:\s*var\(--text-muted\)/);
  assert.match(rule[1], /white-space:\s*nowrap/);
  assert.match(
    css,
    /\.ribbon-menu__row\.is-disabled \.ribbon-menu__shortcut\s*\{[^}]*color:\s*var\(--text-disabled\)/,
  );
  // The concept menu keeps hiding the command token; the hint is its own column.
  assert.ok(css.includes('.domain-menubar[data-domain-menu="concept"] .ribbon-menu__command { display: none; }'));
  assert.ok(!css.includes('.ribbon-menu__shortcut::before'), 'no pseudo-element reserves a width on rows without a hint');
});
