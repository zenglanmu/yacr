// Concept named custom tray window menu hook split (round 190).
//
// The menu state, placed coordinates, menu and trigger refs, checked panel
// rows, placement effect, dismissal listeners, focus return, menu keyboard
// navigation and the toggle/dock/manage actions live in
// `useCustomTrayMenu.ts`; `ConceptCustomTrays.tsx` keeps the tray layout read,
// window state, panel collapse arms, drag/drop coordination, floating geometry,
// clamping, hiding, raising, the keyboard reorder and the panel rendering.
// This suite pins the hook exports, the window import and call, the exact
// import set, the no-cycle rule, state and effect ownership, the effect timing,
// the trigger/open/gate/dismiss/focus/action ordering, the rendered DOM
// contract, the line budget and the absence of a second command, IPC, storage,
// copy or stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { BANNED, HOOK, HOST, MENU, PANEL, between, count, hookBody, importSet, physicalLines, withoutComments } from "./named-module.ts";

test('the hook keeps the menu action order and the window keeps its DOM and effect timing', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);

  // The menu actions keep their original order: mutate, then close, and the
  // manage entry closes the menu before selecting the tray and opening it.
  const toggle = between(hook, 'function toggleMenuRow(', 'function dockMenu(', 'toggleMenuRow sits before dockMenu');
  assert.ok(toggle.indexOf('toggleConceptCustomTrayPanel(tray.id, rowId);') < toggle.indexOf('closeMenu();'));
  const dock = between(hook, 'function dockMenu(', 'function openManageMenu(', 'dockMenu sits before openManageMenu');
  assert.ok(dock.indexOf('setConceptTrayDock(tray.id, dock);') < dock.indexOf('closeMenu();'));
  const manage = between(hook, 'function openManageMenu(', '  return {', 'openManageMenu precedes the hook return');
  assert.ok(manage.indexOf('closeMenu();') < manage.indexOf('selectManageTraysTray(tray.id);'));
  assert.ok(manage.indexOf('selectManageTraysTray(tray.id);') < manage.indexOf('openManageTraysDialog();'));

  // The window wires both menu entries, the panel menu entry and the checked
  // menu view without moving any DOM contract.
  for (const needle of [
    'className="concept-floating-tray__titlebar"',
    'onContextMenu={openMenu}',
    'onKeyDown={onTitleKeyDown}',
    'onOpenMenu={openMenu}',
    'onMoveKey={movePanelByKey}',
    'data-tray={tray.id}',
    'role="dialog"',
    'aria-modal="false"',
    'aria-labelledby={titleId}',
    'role="region"',
    'menuRef={menuRef}',
    'tray={tray}',
    'rows={menuRows}',
    'menuPlaced={menuPlaced}',
    'onKeyDown={onMenuKeyDown}',
    'onTogglePanel={toggleMenuRow}',
    'onSelectDock={dockMenu}',
    'onManage={openManageMenu}',
    '{menu !== null ? (',
  ]) {
    assert.ok(host.includes(needle), needle);
  }
  const titlebar = host.indexOf('className="concept-floating-tray__titlebar"');
  const body = host.indexOf('className="concept-tray__body concept-floating-tray__body concept-custom-tray__body"');
  const menuAt = host.indexOf('<CustomTrayMenu');
  assert.ok(titlebar > 0 && body > titlebar && menuAt > body, 'titlebar, body, menu order');

  // The section Escape hide stays gated on the open menu from the hook.
  const hide = between(host, 'function onKeyDown(event: React.KeyboardEvent<HTMLElement>): void {', 'function togglePanel(',
    'the section key handler sits before togglePanel');
  assert.ok(hide.indexOf('if (menu !== null) return;') < hide.indexOf("if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;"));
  assert.ok(hide.indexOf("if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;") < hide.indexOf('setConceptTrayVisible(tray.id, false);'));

  // Effect registration order is unchanged: the window focus, resize and size
  // layout effects register before the hook, whose placement layout effect and
  // dismissal effect register last.
  const focusAt = host.indexOf('trayRef.current?.focus({ preventScroll: true });');
  const resizeAt = host.indexOf("window.addEventListener('resize', onResize);");
  const sizeAt = host.indexOf('const node = trayRef.current;');
  const hookAt = host.indexOf('} = useCustomTrayMenu({ tray });');
  assert.ok(
    focusAt > 0 && focusAt < resizeAt && resizeAt < sizeAt && sizeAt < hookAt,
    'the window effects precede the menu hook call, keeping the effect order',
  );
  const placementAt = hook.indexOf('useLayoutEffect(() => {');
  const dismissalAt = hook.indexOf('useEffect(() => {');
  assert.ok(placementAt > 0 && placementAt < dismissalAt, 'the placement layout effect precedes the dismissal effect');
  assert.equal(count(host, /\buseEffect\(/g), 2, 'two window effects');
  assert.equal(count(host, /\buseLayoutEffect\(/g), 1, 'one window layout effect');
  assert.equal(count(hook, /\buseEffect\(/g), 1, 'one dismissal effect');
  assert.equal(count(hook, /\buseLayoutEffect\(/g), 1, 'one placement layout effect');
});

test('both split files stay within the line budget and carry no brand or development wording', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const hostLines = physicalLines(host);
  const hookLines = physicalLines(hook);
  assert.ok(hostLines >= 380 && hostLines <= 460, `ConceptCustomTrays.tsx is ${hostLines} lines`);
  assert.ok(hostLines < 1000, 'window under the code-file ceiling');
  assert.ok(hookLines > 0 && hookLines <= 1000, `useCustomTrayMenu.ts is ${hookLines} lines`);
  for (const [name, source] of [['CustomTrayPanel.tsx', panel], ['CustomTrayMenu.tsx', menu]] as const) {
    assert.ok(physicalLines(source) <= 1000, `${name} under the code-file ceiling`);
  }

  for (const [name, source] of [
    ['ConceptCustomTrays.tsx', host],
    ['useCustomTrayMenu.ts', hook],
    ['CustomTrayPanel.tsx', panel],
    ['CustomTrayMenu.tsx', menu],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), BANNED, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
  }
  assert.ok(!hook.includes('.css'), 'menu hook mounts no stylesheet');
  assert.ok(host.includes("import './concept-custom-trays.css';"), 'window keeps the stylesheet');
});
