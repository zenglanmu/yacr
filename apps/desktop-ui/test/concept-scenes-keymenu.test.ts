// Concept Scenes panel row keyboard context-menu contract (round 173).
//
// Shift+F10 and the dedicated ContextMenu key on a focused real row main button
// open the existing controlled row menu, anchored at that button's own painted
// box and restoring focus to it when dismissed. Only the main button answers;
// IME, modifier variants, nested controls and open rename/confirmation/menu
// surfaces neither open the menu nor steal F10/ContextMenu from globals. The
// menu model, actions, keyboard traversal and focus restore are reused as-is,
// with no new command, IPC, host field, local scene state or DOM shim in Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  sceneRowContextMenuKey,
  sceneRowMenuAllowed,
  sceneRowMenuAnchor,
} from '../src/domains/concept/scenes-panel.ts';
import { sceneTabMenuItems, buildSceneTabMenu } from '../src/domains/concept/scene-tabs.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const MENU_HOOK = 'domains/concept/useScenePanelMenu.ts';
const ROW = 'domains/concept/ScenePanelRow.tsx';
const MENU = 'domains/concept/ScenePanelContextMenu.tsx';
const CSS = 'domains/concept/concept-scenes-panel.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|宿主|\bhost\b/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function keyOf(key: string, modifiers = {}, composing = false) {
  return sceneRowContextMenuKey(key, composing, { ...noModifiers, ...modifiers });
}

function gate(overrides = {}) {
  return {
    playing: false,
    restoreDisabled: false,
    renaming: false,
    confirming: false,
    menuOpen: false,
    ...overrides,
  };
}

function keyboardOpenSlice(source: string): string {
  const start = source.indexOf('const openRowMenuByKey =');
  const end = source.indexOf('const openRowMenu =');
  assert.ok(start >= 0 && end > start, 'keyboard entry sits before the pointer entry');
  return source.slice(start, end);
}

test('Shift+F10 and the ContextMenu key are the only row menu gestures', () => {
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
  // IME composition keeps both gestures inert, including the legacy keyCode.
  assert.equal(keyOf('F10', { shift: true }, true), null);
  assert.equal(keyOf('ContextMenu', {}, true), null);
});

test('the keyboard anchor is the row button box, never a fake zero point', () => {
  assert.deepEqual(sceneRowMenuAnchor({ left: 280, bottom: 190 }), { x: 280, y: 190 });
  assert.deepEqual(sceneRowMenuAnchor({ left: 0, bottom: 0 }), { x: 0, y: 0 });
  // The real rect-derived point still flows through the shared placement flip.
  const anchor = sceneRowMenuAnchor({ left: 290, bottom: 300 });
  assert.deepEqual(
    placeContextMenu({
      anchor,
      size: { width: 100, height: 100 },
      viewport: { width: 320, height: 320 },
    }),
    { left: 190, top: 200 },
  );
});

test('the row menu opens only with no playback, unavailable row or open surface', () => {
  assert.equal(sceneRowMenuAllowed(gate()), true);
  for (const blocked of ['playing', 'restoreDisabled', 'renaming', 'confirming', 'menuOpen']) {
    assert.equal(sceneRowMenuAllowed(gate({ [blocked]: true })), false, blocked);
  }
});

test('the row main button opens the existing row menu from a real button rect', async () => {
  const source = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const menuHook = await readModule(MENU_HOOK);
  const row = await readModule(ROW);
  const menu = await readModule(MENU);
  const helper = keyboardOpenSlice(menuHook);

  for (const needle of [
    'sceneRowContextMenuKey(',
    'sceneRowMenuAllowed({',
    'sceneRowMenuAnchor(',
  ]) {
    assert.ok(menuHook.includes(needle), `menu hook imports/uses ${needle}`);
  }
  // The pure key mapping gets the real event facts: IME guard and all four
  // modifiers, so only the documented gestures pass.
  assert.ok(helper.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(helper.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  // Only the main button itself: key events from nested controls or another
  // element return without consuming anything.
  assert.ok(helper.includes('event.target !== event.currentTarget'));
  assert.ok(helper.includes("if (!event.currentTarget.classList.contains('concept-scenespanel__scene')) return false;"));
  // A recognized gesture is consumed before the guard so the browser cannot
  // open its own menu while a surface is already open.
  assert.ok(helper.indexOf('key === null') < helper.indexOf('event.preventDefault();'));
  assert.ok(helper.indexOf('event.preventDefault();') < helper.indexOf('event.stopPropagation();'));
  assert.ok(helper.indexOf('event.stopPropagation();') < helper.indexOf('const allowed = sceneRowMenuAllowed({'));
  for (const gateField of [
    'playing: playingRef.current,',
    'restoreDisabled,',
    'renaming,',
    'confirming: confirmDelete !== null,',
    'menuOpen: menu !== null',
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
    'rowName,',
    'x: anchor.x,',
    'y: anchor.y,',
    "phase: 'main',",
    'trigger: event.currentTarget',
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
    'setRenaming',
    'setConfirmDelete',
    'setProblem',
    'localStorage',
  ]) {
    assert.ok(!helper.includes(forbidden), `keyboard entry must not ${forbidden}`);
  }

  // The row keyboard handler tries navigation, then the keyboard menu, then
  // the existing F2/Delete rules; Enter/Space and click restore stay untouched.
  const handler = source.slice(
    source.indexOf('const rowKeyTargetAllowed ='),
    source.indexOf('const problemText ='),
  );
  const navAt = handler.indexOf('if (navigateRow(rowName, event)) return;');
  const menuAt = handler.indexOf('if (openRowMenuByKey(rowName, event)) return;');
  const keysAt = handler.indexOf("if (event.key !== 'F2' && event.key !== 'Delete') return;");
  assert.ok(navAt >= 0 && menuAt > navAt && keysAt > menuAt, 'key ordering');
  assert.ok(handler.includes("if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;"));
  assert.ok(handler.includes('if (restoreDisabled || renaming !== null || confirmDelete !== null || menu !== null) return;'));
  assert.ok(handler.includes('if (restoreDisabled || renaming !== null || menu !== null) return;'));
  assert.equal(handler.split('event.preventDefault();').length - 1, 2);
  assert.equal(handler.split('event.stopPropagation();').length - 1, 2);
  assert.ok(handler.includes('beginRename(rowName);'));
  assert.ok(handler.includes('requestDeleteConfirm(rowName);'));
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('readScenes(invoke)'), 'the read site lives in the data hook');

  // Only the row main button carries the row keyboard handler; the delete
  // button, confirm strip, rename editor and row menu keep their own keys.
  assert.equal(row.split('onRowKeyDown={event => { onRowKeyDown(scene.name, event); }}').length - 1, 1);
  assert.equal(row.split('onRowKeyDown={').length - 1, 1);
  assert.equal(row.split('onKeyDown={onRowKeyDown}').length - 1, 1);
  assert.equal(row.split('onKeyDown={onRenameKeyDown}').length - 1, 1);
  assert.ok(menu.includes('rootRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(!menu.includes('openRowMenuByKey'));
});

test('the existing row menu actions and keyboard/focus behaviour stay unchanged', async () => {
  const source = await readModule(PANEL);
  const menuHook = await readModule(MENU_HOOK);
  const menu = await readModule(MENU);

  // Focus returns to the stored trigger through the existing dismiss path,
  // which works for both a mouse-opened and a keyboard-opened menu.
  for (const needle of [
    'const trigger = menu?.trigger ?? null;',
    'setMenu(null);',
    'if (restoreFocus) trigger?.focus?.({ preventScroll: true });',
    'const trigger = event.currentTarget.querySelector<HTMLButtonElement>(',
    "'.concept-scenespanel__scene',",
    'trigger,',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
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
  // The menu model still offers the same four row actions, and the delete
  // phase still requires its own confirm item before dispatch.
  const model = buildSceneTabMenu({
    name: 'Overview', activeName: 'Overview', canScene: true, busy: false, ready: true,
  });
  assert.deepEqual(
    sceneTabMenuItems(model).map(item => item.id),
    ['scene_tab.menu.restore', 'scene_tab.menu.update', 'scene_tab.menu.rename', 'scene_tab.menu.delete'],
  );
  const runBody = menuHook.slice(
    menuHook.indexOf('const runRowMenu ='),
    menuHook.indexOf('const runDeleteConfirm ='),
  );
  for (const needle of [
    "if (current.phase === 'confirmDelete') {",
    'dismissRowMenu(true);',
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
  // Opening a keyboard menu never runs a restore, rename or delete by itself.
  assert.ok(!keyboardOpenSlice(menuHook).includes('beginRename('));
  assert.ok(!keyboardOpenSlice(menuHook).includes('setConfirmDelete('));
});

test('the Scenes panel copy and stylesheet stay neutral and bilingual', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tEn = createTranslator({ en }, 'en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scenes keys');
  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.doesNotMatch(zh[key], BANNED, `zh ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  // The panel keeps its existing bilingual hint; no new copy was invented.
  assert.equal(typeof tEn('concept.scenes.hint'), 'string');
  assert.equal(typeof tEn('concept.scenes.row_nav_hint'), 'string');

  const css = await readModule(CSS);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.doesNotMatch(withoutComments, /SketchUp|Trimble|2026|2027|url\(|data:image/i);
  const selectors = [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim());
  for (const selectorList of selectors) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(
        selector.includes('.concept-scenespanel') || selector.includes('.concept-tray--default'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});
