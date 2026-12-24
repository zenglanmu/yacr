// Concept Outliner row keyboard context-menu contract (round 173).
//
// A focused selectable row name button opens the same row context menu as a
// right-click with Shift+F10 or the dedicated ContextMenu key. Only the name
// button itself handles the key (never the row's nested controls, a rename
// field or the open menu), an open rename editor or row menu keeps it inert,
// the menu anchors at the button's left/bottom edge and focus returns to that
// button through the existing dismiss/run paths. No new command, IPC, state or
// storage path is added; the existing menu model, items and mouse right-click
// stay intact.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { isOutlinerRowMenuKey } from '../src/domains/concept/outliner.ts';

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const noGuards = { renaming: false, rowMenu: false };

function keyOpens(key, options = {}) {
  return isOutlinerRowMenuKey(
    key,
    options.composing ?? false,
    { ...noModifiers, ...(options.modifiers ?? {}) },
    { ...noGuards, ...(options.guards ?? {}) },
  );
}

test('only Shift+F10 and the ContextMenu key open the row menu', () => {
  assert.equal(keyOpens('F10', { modifiers: { shift: true } }), true);
  assert.equal(keyOpens('ContextMenu'), true);
  for (const key of [
    'F10', 'F2', 'Delete', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
    'Home', 'End', 'Enter', ' ', 'Spacebar', 'Tab', 'Escape', 'a', 'F10 ',
    'contextmenu', 'ContextMenu ',
  ]) {
    assert.equal(keyOpens(key), false, key);
  }
});

test('modifier, IME and open-panel guards keep the row menu key inert', () => {
  // Shift is the required modifier for F10; ContextMenu takes no modifier.
  assert.equal(keyOpens('ContextMenu', { modifiers: { shift: true } }), false);
  for (const modifier of ['ctrl', 'alt', 'meta']) {
    assert.equal(keyOpens('ContextMenu', { modifiers: { [modifier]: true } }), false, modifier);
    assert.equal(keyOpens('F10', {
      modifiers: { shift: true, [modifier]: true },
    }), false, `F10 + shift + ${modifier}`);
  }
  for (const key of ['ContextMenu', 'F10']) {
    const shift = key === 'F10' ? { shift: true } : {};
    assert.equal(keyOpens(key, { modifiers: shift, composing: true }), false, `${key} composing`);
    assert.equal(keyOpens(key, { modifiers: shift, guards: { renaming: true } }), false,
      `${key} renaming`);
    assert.equal(keyOpens(key, { modifiers: shift, guards: { rowMenu: true } }), false,
      `${key} rowMenu`);
  }
});

test('only the focused selectable name button opens the existing row menu by keyboard', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const rowSource = await readModule('domains/ui/outliner-row.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');

  // The body uses the pure guard and looks up the real row by its rendered key.
  assert.ok(source.includes('isOutlinerRowMenuKey,'));
  const helperStart = source.indexOf('const openRowMenuForKey =');
  const helperEnd = source.indexOf('const outlinerRowNameKeyDown =', helperStart);
  assert.ok(helperStart > 0 && helperEnd > helperStart, 'keyboard menu helper exists');
  const helper = source.slice(helperStart, helperEnd);
  assert.ok(helper.includes('if (!isOutlinerRowMenuKey(event.key, composing, modifiers, {'));
  assert.ok(helper.includes('renaming: renaming !== null,'));
  assert.ok(helper.includes('rowMenu: rowMenu !== null,'));
  assert.ok(helper.includes('const row = rows.find(candidate => outlinerRowKey(candidate) === key);'));
  assert.ok(helper.includes('if (row === undefined) return false;'));
  assert.ok(!helper.includes("'ContextMenu'"), 'key vocabulary lives in the pure helper');
  assert.ok(!helper.includes("'F10'"), 'key vocabulary lives in the pure helper');
  // Anchor comes from the focused button's real box, never fabricated zeros.
  assert.ok(helper.includes('const rect = event.currentTarget.getBoundingClientRect();'));
  assert.ok(helper.includes('x: rect.left,'));
  assert.ok(helper.includes('y: rect.bottom,'));
  assert.ok(helper.includes('trigger: event.currentTarget,'));
  assert.ok(helper.includes('key: outlinerRowKey(row),'));
  assert.ok(!helper.includes('clientX'));
  assert.ok(!helper.includes('clientY'));
  assert.ok(!helper.includes('x: 0'));
  assert.ok(!helper.includes('y: 0'));
  // Same selection contract as a right-click, through the existing wire.
  assert.ok(helper.includes(
    'if (row.selectable && !selected.has(outlinerRowKey(row))) select(row, false);',
  ));
  // The key is consumed before the menu state changes; no duplicate open.
  assert.ok(helper.indexOf('event.preventDefault();') < helper.indexOf('setRowMenu({'));
  assert.ok(helper.indexOf('event.stopPropagation();') < helper.indexOf('setRowMenu({'));
  assert.ok(helper.indexOf('setRowMenu({') < helper.indexOf('return true;'));

  // The name handler checks the exact target and treats the key before arrow
  // navigation; the existing F2/Delete/arrow/Enter/Space paths stay untouched.
  const handlerStart = source.indexOf('const outlinerRowNameKeyDown =');
  const handlerEnd = source.indexOf('const rowDeleteKeyDown =', handlerStart);
  assert.ok(handlerStart > 0 && handlerEnd > handlerStart, 'row name handler exists');
  const handler = source.slice(handlerStart, handlerEnd);
  assert.ok(handler.includes('if (event.defaultPrevented || event.target !== event.currentTarget) return;'));
  assert.ok(handler.includes('const composing = event.nativeEvent.isComposing || event.keyCode === 229;'));
  for (const modifier of ['ctrl: event.ctrlKey,', 'alt: event.altKey,', 'meta: event.metaKey,', 'shift: event.shiftKey,']) {
    assert.ok(handler.includes(modifier), modifier);
  }
  assert.ok(handler.includes('if (openRowMenuForKey(key, event, composing, modifiers)) return;'));
  assert.ok(handler.indexOf('if (openRowMenuForKey(key, event, composing, modifiers)) return;')
    < handler.indexOf('outlinerRowNameNavigation('));
  assert.ok(handler.includes('if (!navigation.handled) return;'));
  assert.ok(handler.includes('outlinerRowNameNavigation('));
  assert.ok(handler.includes('if (next !== undefined && !next.disabled) next.focus();'));

  // The selectable name button carries the only name-key binding; nested row
  // controls, the rename field and the non-selectable member span do not.
  assert.ok(source.includes('onNameKeyDown={outlinerRowNameKeyDown}'));
  assert.equal(
    rowSource.split('onKeyDown={event => onNameKeyDown(rowKey, event)}').length - 1,
    1,
  );
  const nameAt = rowSource.indexOf(
    'className="concept-rows__label concept-outliner__name concept-outlinerpanel__name"',
  );
  const nameStart = rowSource.lastIndexOf('<button', nameAt);
  const nameEnd = rowSource.indexOf('</button>', nameAt);
  const nameButton = rowSource.slice(nameStart, nameEnd);
  assert.ok(nameButton.includes('onKeyDown={event => onNameKeyDown(rowKey, event)}'));
  assert.ok(!nameButton.includes('onContextMenu'));
  const memberAt = rowSource.indexOf(
    'className="concept-outliner__name concept-outliner__member concept-outlinerpanel__name"',
  );
  const memberStart = rowSource.lastIndexOf('<span', memberAt);
  const memberEnd = rowSource.indexOf('</span>', memberAt);
  const memberSpan = rowSource.slice(memberStart, memberEnd);
  assert.ok(!memberSpan.includes('onKeyDown'));
  assert.ok(!memberSpan.includes('onNameKeyDown'));

  // The menu overlay is reused as-is: no second menu surface or item set.
  assert.ok(menuSource.includes('outlinerMenuItems(menu)'));
  assert.ok(source.includes('buildOutlinerRowMenu(menuRow, {'));
  assert.ok(source.includes('rowMenu !== null && menuRow !== null && menuModel !== null'));

  // No new state, command, IPC or storage path; the second ref is the document
  // identity guard for late async completions.
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 13);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 2);
  assert.doesNotMatch(source, /invoke\(\s*['"]/);
  assert.ok(!source.includes('cad_command'));
  assert.ok(!helper.includes('shell.'));
  assert.ok(!helper.includes('invoke('));
  assert.ok(!helper.includes('runCommand'));
  assert.ok(!helper.includes('submitCommand'));
  assert.ok(!helper.includes('localStorage'));
  assert.ok(!helper.includes('sessionStorage'));
  assert.ok(!helper.includes('window.'));
  assert.ok(!helper.includes('document.'));
});

test('keyboard-opened menus keep the shared focus return and mouse path', async () => {
  const source = await readModule('domains/ui/outliner-body.tsx');
  const menuSource = await readModule('domains/ui/outliner-row-menu.tsx');

  // The keyboard trigger is the focused name button, so the existing dismiss
  // and run paths return focus to it without new focus state.
  assert.ok(source.includes('trigger: event.currentTarget,'));
  const dismissStart = source.indexOf('const dismissRowMenu =');
  const dismissEnd = source.indexOf('const runRowMenu =', dismissStart);
  assert.ok(dismissStart > 0 && dismissEnd > dismissStart);
  const dismiss = source.slice(dismissStart, dismissEnd);
  assert.ok(dismiss.includes('const trigger = rowMenu?.trigger ?? null;'));
  assert.ok(dismiss.includes('setRowMenu(null);'));
  assert.ok(dismiss.includes('if (restoreFocus) trigger?.focus?.({ preventScroll: true });'));
  assert.ok(source.includes('if (restoreFocus) trigger?.focus?.({ preventScroll: true });'));
  // Escape/Tab dismissal restores focus; item activation focuses the trigger
  // (rename focuses its inline field through the existing early return).
  assert.ok(menuSource.includes("if (key === 'Escape' || key === 'Tab')"));
  assert.ok(menuSource.includes('onDismiss(true);'));
  assert.match(menuSource, /if \(key === 'ArrowDown' \|\| key === 'ArrowUp'\)/);
  assert.match(menuSource, /if \(key === 'Home' \|\| key === 'End'\)/);
  assert.match(menuSource, /if \(item\?\.enabled === true\) onRun\(item\)/);
  assert.match(menuSource, /placeContextMenu\(\{/);
  assert.ok(source.includes('anchor={{ x: rowMenu.x, y: rowMenu.y }}'));

  // The mouse right-click keeps its pointer anchor and row trigger resolution.
  const openStart = source.indexOf('const openRowMenu = (row: OutlinerRow');
  const openEnd = source.indexOf('const dismissRowMenu =', openStart);
  const open = source.slice(openStart, openEnd);
  assert.ok(open.includes('event.preventDefault();'));
  assert.ok(open.includes('event.stopPropagation();'));
  assert.ok(open.includes('const trigger = event.currentTarget.querySelector<HTMLElement>('));
  assert.ok(open.includes("'.concept-outlinerpanel__name',"));
  assert.ok(open.includes(
    'setRowMenu({ key: outlinerRowKey(row), x: event.clientX, y: event.clientY, trigger });',
  ));
  // The existing menu item dispatch stays the only run path.
  assert.ok(source.includes('const runRowMenu = (item: OutlinerMenuItem) => {'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.zoom:'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.erase:'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.rename:'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.visibility:'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.group:'));
  assert.ok(source.includes('case OUTLINER_MENU_ITEMS.removeFromGroup:'));
});

test('the Outliner copy and row menu stylesheet stay brand-free and neutral', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const css = await readModule('domains/concept/concept-outliner-panel.css');
  const branded = /SketchUp|Trimble|2026|2027/i;
  const devCopy = /未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bpending\b|宿主|\bhost\b/i;
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.outliner.'));
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.outliner.'));
  assert.deepEqual(zhKeys.sort(), enKeys.sort());
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.doesNotMatch(zh[key], branded, `zh ${key}`);
    assert.doesNotMatch(en[key], branded, `en ${key}`);
    assert.doesNotMatch(zh[key], devCopy, `zh ${key}`);
    assert.doesNotMatch(en[key], devCopy, `en ${key}`);
  }
  assert.doesNotMatch(css, branded);
});
