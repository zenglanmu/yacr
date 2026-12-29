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
import { ACTIONS, DATA, DIALOG, DOMAIN_MENU, MENU, MENU_STATE, ROW_ID, SHELL_VALUE, SIMPLIFIED_IDS, STATUS_BAR, STATUS_CSS, STORE, TOOLBAR, between, memoryStorage, physicalLines, replaceLocalStorage, simplifiedRow, viewWorkspace } from "./store-defaults-publishes.ts";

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
