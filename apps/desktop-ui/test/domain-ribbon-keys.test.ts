// Ctrl+Page Up / Ctrl+Page Down on the mechanical CommandManager.
//
// SolidWorks 2026's CommandManager help records the official shortcut. The
// pure key/cycle rules are imported directly; the band's listener wiring is a
// source-level contract because the Node test runner has no JSX loader.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { nextRibbonTabId, ribbonTabCycleKey } from '../src/domains/ui/ribbon-tab-cycle.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';

const realIds = MECHANICAL_RIBBON_TABS.map(tab => tab.id);

test('Ctrl+Page Down/Up cycle the real mechanical CommandManager tabs in order', () => {
  assert.ok(realIds.length > 1, 'the cycle needs more than one real tab');
  assert.equal(realIds[0], 'mechanical.features');
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[0], 'next'), realIds[1]);
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[1], 'prev'), realIds[0]);
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[2], 'next'), realIds[3]);
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[3], 'prev'), realIds[2]);
  // Both ends wrap.
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[realIds.length - 1], 'next'), realIds[0]);
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, realIds[0], 'prev'), realIds[realIds.length - 1]);
  // The input order is untouched (the band passes frozen tab rows).
  assert.deepEqual(MECHANICAL_RIBBON_TABS.map(tab => tab.id), realIds);
});

test('an unknown active tab starts from the first tab before stepping', () => {
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, 'mechanical.unknown', 'next'), realIds[1]);
  assert.equal(nextRibbonTabId(MECHANICAL_RIBBON_TABS, 'mechanical.unknown', 'prev'), realIds[realIds.length - 1]);
});

test('an empty tab list has no next id and a one-tab list stays put', () => {
  assert.equal(nextRibbonTabId([], 'x', 'next'), '');
  assert.equal(nextRibbonTabId([], '', 'prev'), '');
  const one = [{ id: 'only' }];
  assert.equal(nextRibbonTabId(one, 'only', 'next'), 'only');
  assert.equal(nextRibbonTabId(one, 'only', 'prev'), 'only');
  assert.equal(nextRibbonTabId(one, 'unknown', 'next'), 'only');
});

test('only bare Ctrl+PageDown and Ctrl+PageUp map to a direction', () => {
  assert.equal(ribbonTabCycleKey({ ctrlKey: true, key: 'PageDown' }), 'next');
  assert.equal(ribbonTabCycleKey({ ctrlKey: true, key: 'PageUp' }), 'prev');
  const rejected = [
    { ctrlKey: true, altKey: true, key: 'PageDown' },
    { ctrlKey: true, altKey: true, key: 'PageUp' },
    { ctrlKey: true, metaKey: true, key: 'PageDown' },
    { ctrlKey: true, metaKey: true, key: 'PageUp' },
    { ctrlKey: true, shiftKey: true, key: 'PageDown' },
    { ctrlKey: true, shiftKey: true, key: 'PageUp' },
    { ctrlKey: false, key: 'PageDown' },
    { ctrlKey: false, key: 'PageUp' },
    { key: 'PageDown' },
    { key: 'PageUp' },
    { ctrlKey: true, key: 'Tab' },
    { ctrlKey: true, key: 'ArrowRight' },
    { ctrlKey: true, key: 'ArrowLeft' },
    { ctrlKey: true, key: 'PAGEDOWN' },
    { ctrlKey: true, key: 'Page' },
    { ctrlKey: true, key: '' },
    { ctrlKey: true },
    null,
    undefined,
  ];
  for (const event of rejected) {
    assert.equal(ribbonTabCycleKey(event), null, `rejected ${JSON.stringify(event)}`);
  }
});

test('DomainRibbonBand registers the chord listener only for the below placement', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.ok(source.includes("import { nextRibbonTabId, ribbonTabCycleKey } from './ribbon-tab-cycle.ts';"));
  assert.ok(source.includes("import { isTextEntryTarget } from '../../defaults.ts';"), 'reuses the shell text-entry guard');
  assert.ok(source.includes("const below = tabsPosition === 'below';"));
  assert.ok(source.includes('if (!below || !commandManagerEnabled) return undefined;'), 'above placements and a disabled CommandManager register no listener');
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown)"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown)"), 'the listener is cleaned up');
  assert.ok(source.includes('if (event.defaultPrevented) return;'), 'an already handled event is ignored');
  assert.ok(source.includes('if (shell.popupOpen) return;'), 'a live dialog keeps the key');
  assert.ok(source.includes('isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement)'), 'text entry keeps the key');
  assert.ok(source.includes('const direction = ribbonTabCycleKey(event);'));
  assert.ok(source.includes("}, [below, commandManagerEnabled, visibleTabs, activeId, shell.popupOpen, tabMenu]);"), 'latest visible tabs/activeId/enabled/menu state, no stale closure');
  // Hooks run before the band can bail out on an empty tab set.
  assert.ok(
    source.indexOf("window.addEventListener('keydown', onKeyDown)") < source.indexOf('if (!active) return null;'),
    'the effect is unconditional and sits before the render early-return',
  );
});

test('the chord only claims the key when a real tab changes', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.equal(
    (source.match(/event\.preventDefault\(\)/g) ?? []).length,
    6,
    'only the chord, below-only tab context menu, two float drag pointer handlers, the float handle keyboard handler and the tab strip arrow/Home/End handler claim events',
  );

  const chordStart = source.indexOf('const onKeyDown = (event: KeyboardEvent) => {');
  const chordEnd = source.indexOf("window.addEventListener('keydown', onKeyDown);", chordStart);
  assert.ok(chordStart > 0 && chordEnd > chordStart, 'the chord handler slice is present');
  const chord = source.slice(chordStart, chordEnd);
  assert.equal(
    (chord.match(/event\.preventDefault\(\)/g) ?? []).length,
    1,
    'the chord handler claims its event exactly once',
  );
  const changeCheck = chord.indexOf('if (!nextId || nextId === currentId) return;');
  const prevent = chord.indexOf('event.preventDefault();');
  assert.ok(changeCheck > 0 && prevent > changeCheck, 'preventDefault follows the actual-change check');
  assert.ok(chord.indexOf('setOpenMenu(null);') > prevent);
  assert.ok(chord.indexOf('setActiveId(nextId);') > prevent);

  const menuStart = source.indexOf('onContextMenu={event => {');
  const menuEnd = source.indexOf('}}', menuStart);
  assert.ok(menuStart > 0 && menuEnd > menuStart, 'the below-only tab context menu slice is present');
  const menu = source.slice(menuStart, menuEnd);
  assert.equal(
    (menu.match(/event\.preventDefault\(\)/g) ?? []).length,
    1,
    'the below-only tab context menu claims its event exactly once',
  );

  const dragStart = source.indexOf('const startRibbonFloatDrag');
  const dragEnd = source.indexOf('// Arrow keys move the focused handle', dragStart);
  assert.ok(dragStart > 0 && dragEnd > dragStart, 'the float drag handler slice is present');
  const drag = source.slice(dragStart, dragEnd);
  assert.equal(
    (drag.match(/event\.preventDefault\(\)/g) ?? []).length,
    2,
    'the float drag pointerdown and pointermove handlers each claim their pointer event',
  );

  const keyStart = source.indexOf('const keyRibbonFloatMove');
  const keyEnd = source.indexOf('// Left/Right walk the rendered strip', keyStart);
  assert.ok(keyStart > 0 && keyEnd > keyStart, 'the float handle keyboard handler slice is present');
  const keys = source.slice(keyStart, keyEnd);
  assert.equal(
    (keys.match(/event\.preventDefault\(\)/g) ?? []).length,
    1,
    'the float handle keyboard handler claims its handled arrow/Home key exactly once',
  );
  const keyGuard = keys.indexOf('if (!floating || ribbonFloat.locked) return;');
  const keyUnhandled = keys.indexOf('if (next === null) return;');
  const keyPrevent = keys.indexOf('event.preventDefault();');
  assert.ok(keyGuard >= 0 && keyGuard < keyPrevent, 'the keyboard guard runs before the key is claimed');
  assert.ok(keyUnhandled >= 0 && keyUnhandled < keyPrevent, 'unhandled keys keep their default action');
  assert.ok(keys.indexOf('event.stopPropagation();') > keyPrevent, 'the handled key also stops bubbling to the tab chord');
  assert.ok(source.includes("visibleTabs.find(entry => entry.id === activeId)?.id ?? visibleTabs[0]?.id ?? ''"));

  const tabKeysStart = source.indexOf('const onTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>) => {');
  const tabKeysEnd = source.indexOf('// One tab strip', tabKeysStart);
  assert.ok(tabKeysStart > 0 && tabKeysEnd > tabKeysStart, 'the tab strip keyboard handler slice is present');
  const tabKeys = source.slice(tabKeysStart, tabKeysEnd);
  assert.equal(
    (tabKeys.match(/event\.preventDefault\(\)/g) ?? []).length,
    1,
    'the horizontal tab strip claims arrow/Home/End exactly once',
  );
  const tabUnhandled = tabKeys.indexOf('if (next === null) return;');
  const tabPrevent = tabKeys.indexOf('event.preventDefault();');
  assert.ok(tabUnhandled >= 0 && tabUnhandled < tabPrevent, 'unrelated keys keep their default action');
  assert.ok(tabKeys.includes("if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;"),
    'modified chords stay with the shell and the Ctrl+Page chord');
});

test('the chord cycles over the shared visibility snapshot, not component state', async () => {
  const source = await readModule('domains/ui/DomainRibbonBand.tsx');
  const store = await readModule('domains/ui/ribbon-display-store.ts');
  assert.ok(
    source.includes('const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);'),
    'the band reads the shared session display store',
  );
  assert.ok(
    source.includes('const hiddenIds = below ? ribbonDisplay.hiddenIds : EMPTY_HIDDEN;'),
    'the keyboard cycle uses the same store-derived visible tabs',
  );
  assert.equal(
    source.includes('const [hiddenIds, setHiddenIds] = useState'),
    false,
    'the band keeps no local hidden-tab state',
  );
  for (const name of [
    'ribbonDisplaySnapshot',
    'subscribeRibbonDisplay',
    'setHiddenIds',
    'toggleLargeButtons',
    'resetRibbonDisplayState',
  ]) {
    assert.ok(store.includes(`export function ${name}`), `the store exports ${name}`);
  }
});

test('the shortcut is band-local: no command, IPC or storage side effects', async () => {
  const band = await readModule('domains/ui/DomainRibbonBand.tsx');
  const cycle = await readModule('domains/ui/ribbon-tab-cycle.ts');
  const store = await readModule('domains/ui/ribbon-display-store.ts');
  for (const [label, source] of [['band', band], ['cycle', cycle], ['store', store]]) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  // Above-placement bands (BIM and any future domain-ribbon profile) stay out.
  const chrome = await readModule('domains/chrome.tsx');
  assert.ok(chrome.includes("const tabsPosition = domain === 'mechanical' ? 'below' : 'above';"));
  assert.equal((chrome.match(/tabsPosition=/g) ?? []).length, 1, 'one band call site');
});
