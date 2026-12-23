// Concept Scene Tabs keyboard context-menu contract (round 174).
//
// Shift+F10 and the dedicated ContextMenu key on a focused scene tab button
// open the strip's existing controlled tab menu, anchored at that button's own
// painted box and restoring focus to it when dismissed. Only the tab button
// itself answers; IME composition, modifier variants, nested controls and an
// open rename editor or menu neither open the menu nor steal F10/ContextMenu
// from globals. The menu model, actions, delete confirmation, keyboard
// traversal and focus restore are reused as-is, with no new command, IPC, host
// field, local state or DOM shim in Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  sceneTabContextMenuKey,
  sceneTabMenuAllowed,
  sceneTabMenuAnchor,
} from '../src/domains/concept/scene-tabs.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';

const TABS = 'domains/concept/ConceptSceneTabs.tsx';
const HOOK = 'domains/concept/useSceneTabMenu.ts';
const MENU = 'domains/concept/SceneTabContextMenu.tsx';
const CSS = 'domains/concept/concept-scene-tabs.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|宿主|\bhost\b/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function keyOf(key: string, modifiers = {}, composing = false) {
  return sceneTabContextMenuKey(key, composing, { ...noModifiers, ...modifiers });
}

function gate(overrides = {}) {
  return {
    busy: false,
    restoreDisabled: false,
    renaming: false,
    menuOpen: false,
    ...overrides,
  };
}

function keyboardOpenSlice(source: string): string {
  const start = source.indexOf('const openTabMenuByKey =');
  const end = source.indexOf('const openTabMenu =');
  assert.ok(start >= 0 && end > start, 'keyboard entry sits before openTabMenu');
  return source.slice(start, end);
}

test('Shift+F10 and the ContextMenu key are the only tab menu gestures', () => {
  assert.equal(keyOf('F10', { shift: true }), 'shift-f10');
  assert.equal(keyOf('F10'), null, 'plain F10 stays the application polar key');
  for (const modifier of ['ctrl', 'alt', 'meta']) {
    assert.equal(keyOf('F10', { shift: true, [modifier]: true }), null, `Shift+${modifier}+F10`);
    assert.equal(keyOf('F10', { [modifier]: true }), null, `${modifier}+F10`);
  }
  assert.equal(keyOf('ContextMenu'), 'context-menu');
  for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
    assert.equal(keyOf('ContextMenu', { [modifier]: true }), null, `${modifier}+ContextMenu`);
  }
  for (const key of ['F2', 'Delete', 'Enter', ' ', 'ArrowUp', 'ArrowDown', 'Home', 'End', 'Tab', 'F11', 'ContextMenu2']) {
    assert.equal(keyOf(key, { shift: true }), null, `shifted ${key}`);
    assert.equal(keyOf(key), null, key);
  }
  // IME composition keeps both gestures inert.
  assert.equal(keyOf('F10', { shift: true }, true), null);
  assert.equal(keyOf('ContextMenu', {}, true), null);
});

test('the keyboard anchor is the tab button box, never a fake zero point', () => {
  assert.deepEqual(sceneTabMenuAnchor({ left: 280, bottom: 190 }), { x: 280, y: 190 });
  assert.deepEqual(sceneTabMenuAnchor({ left: 0, bottom: 0 }), { x: 0, y: 0 });
  // The real rect-derived point still flows through the shared placement flip.
  const anchor = sceneTabMenuAnchor({ left: 290, bottom: 300 });
  assert.deepEqual(
    placeContextMenu({
      anchor,
      size: { width: 100, height: 100 },
      viewport: { width: 320, height: 320 },
    }),
    { left: 190, top: 200 },
  );
});

test('the tab menu opens only with an available tab, no editor and no open menu', () => {
  assert.equal(sceneTabMenuAllowed(gate()), true);
  for (const blocked of ['busy', 'restoreDisabled', 'renaming', 'menuOpen']) {
    assert.equal(sceneTabMenuAllowed(gate({ [blocked]: true })), false, blocked);
  }
});

test('the tab button opens the existing tab menu from a real button rect', async () => {
  const source = await readModule(TABS);
  const hook = await readModule(HOOK);
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const helper = keyboardOpenSlice(hook);

  for (const needle of [
    'sceneTabContextMenuKey(',
    'sceneTabMenuAllowed({',
    'sceneTabMenuAnchor(',
  ]) {
    assert.ok(hook.includes(needle), `tabs import/use ${needle}`);
  }
  // The pure key mapping gets the real event facts: IME guard and all four
  // modifiers, so only the documented gestures pass.
  assert.ok(helper.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(helper.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  // Only the tab button itself: key events from nested controls or another
  // element return without consuming anything.
  assert.ok(helper.includes('event.target !== event.currentTarget'));
  assert.ok(helper.includes("if (!event.currentTarget.classList.contains('concept-scene-tabs__tab')) return false;"));
  // A recognized gesture is consumed before the gate so the browser and the
  // global F10 handler never see it while a surface is already open.
  assert.ok(helper.indexOf('key === null') < helper.indexOf('event.preventDefault();'));
  assert.ok(helper.indexOf('event.preventDefault();') < helper.indexOf('event.stopPropagation();'));
  assert.ok(helper.indexOf('event.stopPropagation();') < helper.indexOf('const allowed = sceneTabMenuAllowed({'));
  for (const gateField of [
    'busy,',
    'restoreDisabled,',
    'renaming,',
    'menuOpen: menu !== null,',
  ]) {
    assert.ok(helper.includes(gateField), `gate ${gateField}`);
  }
  assert.ok(helper.includes('if (!allowed) return true;'), 'blocked gestures are still consumed');
  // The menu state is the existing one: row model, phase, trigger and the
  // button-rect anchor, with no command and no focus change.
  assert.ok(helper.includes('event.currentTarget.getBoundingClientRect()'));
  assert.ok(helper.indexOf('getBoundingClientRect()') < helper.indexOf('setMenu({'));
  const setMenu = helper.slice(helper.indexOf('setMenu({'), helper.indexOf('return true;', helper.indexOf('setMenu({')));
  for (const needle of [
    'rowName: name,',
    'x: anchor.x,',
    'y: anchor.y,',
    "phase: 'main',",
    'trigger: event.currentTarget,',
  ]) {
    assert.ok(setMenu.includes(needle), `menu model ${needle}`);
  }
  assert.ok(!setMenu.includes('x: 0'), 'no fake zero x anchor');
  assert.ok(!setMenu.includes('y: 0'), 'no fake zero y anchor');
  for (const forbidden of [
    'submitAction',
    'submitCommand',
    'shell.',
    'invoke',
    'readScenes',
    'setActiveScene',
    'renameActiveScene',
    'queueRestore',
    'beginRename',
    'setRename',
    'setProblem',
    'setPending',
    'localStorage',
  ]) {
    assert.ok(!helper.includes(forbidden), `keyboard entry must not ${forbidden}`);
  }

  // The tab keyboard handler tries the keyboard menu before the existing F2
  // branch; click, double-click and right-click stay untouched.
  const buttonKeyDownAt = strip.indexOf('onKeyDown={event => {', strip.indexOf('onDoubleClick={event => {'));
  assert.ok(buttonKeyDownAt > 0, 'tab button keydown exists');
  const handler = strip.slice(buttonKeyDownAt, strip.indexOf('</button>', buttonKeyDownAt));
  const menuAt = handler.indexOf('if (openTabMenuByKey(scene.name, event)) return;');
  const f2At = handler.indexOf("if (event.key === 'F2')");
  assert.ok(menuAt >= 0 && f2At > menuAt, 'keyboard menu runs before F2');
  assert.ok(handler.includes('beginRename(scene.name);'));
  assert.equal(handler.split('event.preventDefault();').length - 1, 1);
  assert.equal(handler.split('event.stopPropagation();').length - 1, 1);
  assert.ok(strip.includes('onClick={event => { queueRestore(scene.name, event.detail); }}'));
  assert.ok(strip.includes('onContextMenu={event => { openTabMenu(scene.name, event); }}'));
  assert.ok(strip.includes('onDoubleClick={event => {'));
  assert.equal(strip.split('openTabMenuByKey(scene.name, event)').length - 1, 1);
  assert.equal(strip.split('onKeyDown={').length - 1, 2, 'rename input and tab button keep their own handlers');
  // The add control and the blank strip carry no keyboard menu handler.
  const addBranch = strip.slice(
    strip.indexOf('className="concept-scene-tabs__add"'),
    strip.indexOf('</button>', strip.indexOf('className="concept-scene-tabs__add"')),
  );
  assert.ok(addBranch.length > 0);
  assert.ok(!addBranch.includes('onKeyDown'));
  assert.ok(!addBranch.includes('openTabMenuByKey'));

  // The mouse path keeps its own coordinates and guards.
  const openBody = hook.slice(
    hook.indexOf('const openTabMenu ='),
    hook.indexOf('const dismissTabMenu ='),
  );
  for (const needle of [
    'event.preventDefault();',
    'event.stopPropagation();',
    'if (restoreDisabled || renaming) return;',
    'clearRestoreTimer();',
    'setMenu({',
    'x: event.clientX,',
    'y: event.clientY,',
    'trigger: event.currentTarget,',
  ]) {
    assert.ok(openBody.includes(needle), `mouse path ${needle}`);
  }
  assert.ok(!openBody.includes('getBoundingClientRect'));
});

test('the keyboard entry adds no state, command, IPC or persistence site', async () => {
  const source = await readModule(TABS);
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const hook = await readModule(HOOK);
  const menu = await readModule(MENU);
  assert.equal((source.match(/\buseState\b/g) ?? []).length, 2, 'one body state owner plus its import');
  assert.equal((dataHook.match(/\buseState\b/g) ?? []).length, 5, 'four data state owners plus their import');
  assert.equal((hook.match(/\buseState\b/g) ?? []).length, 2, 'menu hook keeps only its one state owner');
  assert.equal((menu.match(/\buseState\b/g) ?? []).length, 3, 'overlay keeps only placement and active-row state');
  assert.equal(
    ((source + dataHook + hook + menu).match(/useState[(<]/g) ?? []).length,
    8,
    'no new state hook across the strip body, data hook, menu hook and overlay',
  );
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.equal(source.split('readScenes(invoke)').length - 1, 0);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!hook.includes('shell.submitCommand('));
  assert.ok(!hook.includes('readScenes(invoke)'));
  const code = source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
  assert.ok(!code.includes("invoke('"));
  assert.ok(!code.includes('cad_command'));
  assert.ok(!code.includes('localStorage'));
  assert.ok(!code.includes('window.confirm'));
});

test('the existing tab menu actions, keyboard, focus and aria stay unchanged', async () => {
  const source = await readModule(TABS);
  const hook = await readModule(HOOK);
  const menu = await readModule(MENU);

  // Focus returns to the stored trigger through the existing dismiss path,
  // which works for both a mouse-opened and a keyboard-opened menu.
  for (const needle of [
    'const trigger = menu?.trigger ?? null;',
    'setMenu(null);',
    'if (restoreFocus) trigger?.focus?.({ preventScroll: true });',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal(hook.split('if (restoreFocus) trigger?.focus?.({ preventScroll: true });').length - 1, 1);
  // Menu traversal/aria/outside dismissal stays in the overlay module.
  for (const needle of [
    "if (key === 'Escape' || key === 'Tab')",
    "if (key === 'ArrowDown' || key === 'ArrowUp')",
    "if (key === 'Home' || key === 'End')",
    "if (key === 'Enter' || key === ' ' || key === 'Spacebar')",
    'onDismiss(true);',
    'role="menu"',
    'role="menuitem"',
    'aria-activedescendant={activeId}',
    'placeContextMenu({',
    'anchor,',
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // The menu model still offers the same four tab actions, and the delete
  // phase still requires its own confirm item before dispatch.
  const runBody = hook.slice(
    hook.indexOf('const runTabMenu ='),
    hook.indexOf('return {', hook.indexOf('const runTabMenu =')),
  );
  for (const needle of [
    "if (current.phase === 'confirmDelete') {",
    'dismissTabMenu(true);',
    'if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {',
    "submitAction('delete', row.name);",
    'case SCENE_TAB_MENU_ITEMS.restore:',
    "submitAction('restore', row.name);",
    'case SCENE_TAB_MENU_ITEMS.update:',
    "submitAction('update', row.name);",
    'case SCENE_TAB_MENU_ITEMS.rename:',
    'beginRename(row.name);',
    'case SCENE_TAB_MENU_ITEMS.delete:',
    "setMenu({ ...current, phase: 'confirmDelete' });",
  ]) {
    assert.ok(runBody.includes(needle), needle);
  }
  assert.ok(!keyboardOpenSlice(hook).includes('submitAction('));
  assert.ok(!keyboardOpenSlice(hook).includes('setConfirmDelete('));
});

test('the Scene Tabs copy and stylesheet stay neutral and bilingual', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tEn = createTranslator({ en }, 'en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scene Tabs keys');
  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], BANNED, `zh ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.equal(typeof tEn('concept.scene_tabs.menu_label'), 'string');

  const css = await readModule(CSS);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(withoutComments, /SketchUp|Trimble|2026|2027|url\(|data:image/i);
  const selectors = [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim());
  for (const selectorList of selectors) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(selector.startsWith('.concept-scene-tabs'), `unscoped selector: ${selector}`);
    }
  }
});
