// Docked named tray menu hook split (round 193).
//
// The menu open state and placed coordinates, the menu and trigger refs, the
// checked panel rows, the title/panel keyboard triggers, the placement effect,
// the dismissal listeners, focus return, menu keyboard navigation and the
// toggle/dock/manage actions live in `useDockedTrayMenu.ts`; the docked column
// keeps the panel list, collapse arms, drag/drop coordination, docking,
// hiding, Alt+Arrow reorder and the title bar/panel rendering. This suite pins
// the hook exports, the column import and call, the exact import sets, the
// no-cycle rule, state and effect ownership, effect timing, the
// trigger/open/gate/dismiss/focus/action ordering, the rendered DOM contract,
// the line budget and the absence of a second command, IPC, storage, copy or
// stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, DOCKED, HOOK, between, count, hookReturn, importSet, physicalLines, withoutComments } from "./named-module-imported.ts";

test('the hook keeps the trigger, open, gate, dismiss and focus-return ordering', async () => {
  const hook = await readModule(HOOK);
  const docked = await readModule(DOCKED);

  // Target qualification: the docked titlebar itself or its own title text;
  // the panel header itself or its own collapse toggle (a toggle target also
  // qualifies when the toggle itself is the keydown target).
  const titleTrigger = between(hook, 'export function titleMenuTrigger(', '/**\n * The panel header',
    'the title trigger sits before the panel trigger');
  assert.ok(titleTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(titleTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(titleTrigger.includes("target.closest<HTMLElement>('.concept-docked-tray__title')"));
  assert.ok(titleTrigger.includes('if (title === null || !currentTarget.contains(title)) return null;'));
  assert.ok(titleTrigger.includes('return currentTarget;'));
  assert.doesNotMatch(titleTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the titlebar');
  assert.doesNotMatch(titleTrigger, /__undock|__close|button/);

  const panelTrigger = between(hook, 'export function panelMenuTrigger(', '/** The docked tray identity',
    'the panel trigger sits before the options interface');
  assert.ok(panelTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(panelTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(panelTrigger.includes("target.closest<HTMLElement>('button.concept-tray__toggle')"));
  assert.ok(panelTrigger.includes('if (toggle === null) return null;'));
  assert.ok(panelTrigger.includes("if (currentTarget.classList.contains('concept-tray__toggle')) {"));
  assert.ok(panelTrigger.includes('return currentTarget === toggle ? currentTarget : null;'));
  assert.ok(panelTrigger.includes('return currentTarget.contains(toggle) ? toggle : null;'));
  assert.doesNotMatch(panelTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');

  // Mouse path: clientX/clientY and clears any keyboard trigger.
  const openMenu = between(hook, 'const openMenu = useCallback', 'const closeMenu = useCallback',
    'openMenu sits before closeMenu');
  const mouseOpen = [
    'event.preventDefault();',
    'event.stopPropagation();',
    'menuTriggerRef.current = null;',
    'setMenuPlaced(null);',
    'setMenu({ x: event.clientX, y: event.clientY });',
  ];
  let previous = -1;
  for (const needle of mouseOpen) {
    const at = openMenu.indexOf(needle);
    assert.ok(at > previous, `mouse open order: ${needle}`);
    previous = at;
  }

  // Close path: clear state and return focus only to a connected keyboard trigger.
  const closeMenu = between(hook, 'const closeMenu = useCallback', '// Shift+F10 / ContextMenu on a focused titlebar',
    'closeMenu sits before the placement effect');
  const closeOrder = [
    'const trigger = menuTriggerRef.current;',
    'menuTriggerRef.current = null;',
    'setMenu(null);',
    'setMenuPlaced(null);',
    'if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });',
  ];
  previous = -1;
  for (const needle of closeOrder) {
    const at = closeMenu.indexOf(needle);
    assert.ok(at > previous, `close order: ${needle}`);
    previous = at;
  }
  assert.equal(closeMenu.split('trigger.focus({ preventScroll: true })').length - 1, 1, 'one focus return');

  // Shared keyboard opener: IME/keyCode 229 guard, helper key recognition,
  // modifier object, real rect anchor, existing menu state, no fake zero point.
  const openByKey = between(hook, 'const openMenuByKey = useCallback', 'useLayoutEffect(() => {',
    'openMenuByKey sits before the placement effect');
  assert.ok(openByKey.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, false, modifiers, { menuOpen: false })'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, false, modifiers, { menuOpen: menu !== null })'));
  assert.ok(openByKey.includes('trayPanelMenuAnchor(trigger.getBoundingClientRect())'));
  assert.match(openByKey, /setMenu\(\{ x: anchor\.x, y: anchor\.y \}\)/);
  assert.doesNotMatch(openByKey, /x:\s*0,\s*y:\s*0/);
  assert.doesNotMatch(openByKey, /openMenu\(event\)/);
  for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
    assert.ok(openByKey.includes(`${modifier}: event.${modifier}Key`), `${modifier} modifier is forwarded`);
  }
  const composingAt = openByKey.indexOf('event.nativeEvent.isComposing || event.keyCode === 229');
  const recognizeAt = openByKey.indexOf('{ menuOpen: false }');
  const preventAt = openByKey.indexOf('event.preventDefault();');
  const stopAt = openByKey.indexOf('event.stopPropagation();');
  const gateAt = openByKey.indexOf('{ menuOpen: menu !== null }');
  const anchorAt = openByKey.indexOf('trayPanelMenuAnchor(');
  const recordAt = openByKey.indexOf('menuTriggerRef.current = trigger;');
  const placedAt = openByKey.indexOf('setMenuPlaced(null);');
  const openAt = openByKey.indexOf('setMenu({');
  assert.ok(composingAt >= 0 && composingAt < recognizeAt);
  assert.ok(recognizeAt < preventAt && preventAt < stopAt);
  assert.ok(stopAt < gateAt, 'the open-menu gate is checked after consuming the key');
  assert.ok(gateAt < anchorAt && anchorAt < recordAt && recordAt < placedAt && placedAt < openAt);
  assert.ok(openByKey.includes('}, [menu]);'), 'the keyboard opener keeps its menu dependency');

  // Titlebar: target gate first, then the same opener.
  const titleKey = between(hook, 'function onTitleKeyDown(', 'function onMenuKeyDown(',
    'onTitleKeyDown sits before onMenuKeyDown');
  assert.ok(titleKey.includes('titleMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(titleKey.indexOf('if (trigger === null) return;') < titleKey.indexOf('openMenuByKey(event, trigger)'));
  assert.doesNotMatch(titleKey, /openMenu\(event\)|openMenu\(event, /);

  // Panel header/toggle: Alt+Arrow reorder stays ahead of the menu gesture in
  // the column, which shares the trigger helper and opener with the hook.
  const move = between(docked, 'function movePanelByKey(', '  return (',
    'movePanelByKey sits before the render return');
  assert.ok(move.includes('if (event.altKey) {'));
  assert.ok(move.includes("event.key !== 'ArrowUp' && event.key !== 'ArrowDown'"));
  assert.ok(move.indexOf("moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1)")
    < move.indexOf('panelMenuTrigger('));
  assert.ok(move.includes('panelMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(move.indexOf('if (trigger === null) return;') < move.indexOf('openMenuByKey(event, trigger)'));
  assert.ok(move.indexOf('return;') < move.indexOf('panelMenuTrigger('), 'Alt+Arrow returns before the menu path');
  assert.doesNotMatch(move, /openMenu\(event\)/);

  // Menu keyboard navigation: Escape/Tab close, arrows/Home/End move focus.
  const menuKey = between(hook, 'function onMenuKeyDown(', 'function toggleMenuRow(',
    'onMenuKeyDown sits before toggleMenuRow');
  const escapeAt = menuKey.indexOf("if (event.key === 'Escape')");
  const tabAt = menuKey.indexOf("if (event.key === 'Tab')");
  const itemsAt = menuKey.indexOf("querySelectorAll<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]')");
  assert.ok(escapeAt >= 0 && escapeAt < tabAt && tabAt < itemsAt, 'Escape, Tab and item query keep their order');
  for (const needle of [
    "if (event.key === 'ArrowDown')",
    "else if (event.key === 'ArrowUp')",
    "else if (event.key === 'Home')",
    "else if (event.key === 'End')",
    'items[next]?.focus();',
  ]) {
    assert.ok(menuKey.includes(needle), needle);
  }

  // Placement layout effect: the menu box is placed with the shared helper.
  const placement = between(hook, 'useLayoutEffect(() => {', 'useEffect(() => {',
    'the placement layout effect sits before the dismissal effect');
  for (const needle of [
    'if (menu === null) return;',
    'const node = menuRef.current;',
    'if (node === null) return;',
    'const rect = node.getBoundingClientRect();',
    'placeContextMenu({',
    'anchor: { x: menu.x, y: menu.y },',
    'size: { width: rect.width, height: rect.height },',
    'viewport: { width: window.innerWidth, height: window.innerHeight },',
    '}, [menu, menuRows, t]);',
  ]) {
    assert.ok(placement.includes(needle), needle);
  }
  assert.ok(placement.indexOf('getBoundingClientRect()') < placement.indexOf('placeContextMenu({'));
  assert.ok(placement.includes('setMenuPlaced(placeContextMenu({'));

  // Dismissal effect: first item focus and every existing listener registration
  // and removal are unchanged.
  const dismissal = between(hook, 'useEffect(() => {', 'function onTitleKeyDown(',
    'the dismissal effect sits before the handlers');
  for (const needle of [
    'if (menu === null) return undefined;',
    'const root = menuRef.current;',
    "const first = root?.querySelector<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]');",
    '(first ?? root)?.focus({ preventScroll: true });',
    'const dismiss = () => closeMenu();',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    "window.addEventListener('keydown', onKeyDown, true);",
    "window.addEventListener('blur', dismiss);",
    "window.addEventListener('resize', dismiss);",
    "window.addEventListener('scroll', onScroll, true);",
    "document.removeEventListener('pointerdown', onPointerDown, true);",
    "window.removeEventListener('keydown', onKeyDown, true);",
    "window.removeEventListener('blur', dismiss);",
    "window.removeEventListener('resize', dismiss);",
    "window.removeEventListener('scroll', onScroll, true);",
    "if (event.key !== 'Escape') return;",
    '}, [menu, closeMenu]);',
  ]) {
    assert.ok(dismissal.includes(needle), needle);
  }
  assert.ok(
    dismissal.indexOf('(first ?? root)?.focus({ preventScroll: true });') < dismissal.indexOf("document.addEventListener('pointerdown'"),
    'the first item focuses before the listeners register',
  );
});

test('the hook keeps the menu action order and the column keeps its DOM and effect timing', async () => {
  const docked = await readModule(DOCKED);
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

  // The hook call is mounted once at the top of the docked column, before the
  // column-local state and handlers, and the hook keeps its handlers in the
  // original order.
  const columnMarkers = [
    'const { t } = useI18n();',
    'const titleId = useId();',
    '} = useDockedTrayMenu({ tray });',
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{',
    'const panels: TrayPanel[] = [];',
    'function togglePanel(id: string): void {',
    'function beginPanelDrag(event: React.DragEvent<HTMLElement>, id: string): void {',
    'function overPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function dropOnPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function endPanelDrag(): void {',
    'function movePanelByKey(event: React.KeyboardEvent<HTMLElement>, id: string): void {',
    '  return (',
  ];
  let previous = -1;
  for (const marker of columnMarkers) {
    const at = docked.indexOf(marker);
    assert.ok(at > previous, `column order: ${marker}`);
    previous = at;
  }
  const hookMarkers = [
    'export function titleMenuTrigger(',
    'export function panelMenuTrigger(',
    'export interface DockedTrayMenuOptions {',
    'export interface DockedTrayMenuController {',
    'export function useDockedTrayMenu(',
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'const openMenuByKey = useCallback(',
    'useLayoutEffect(() => {',
    'useEffect(() => {',
    'function onTitleKeyDown(',
    'function onMenuKeyDown(',
    'function toggleMenuRow(',
    'function dockMenu(',
    'function openManageMenu(',
    '  return {',
  ];
  previous = -1;
  for (const marker of hookMarkers) {
    const at = hook.indexOf(marker);
    assert.ok(at > previous, `hook order: ${marker}`);
    previous = at;
  }

  // The column renders the titlebar with the menu triggers, the panel body and
  // then the menu overlay without moving any DOM contract.
  for (const needle of [
    'className="concept-tray concept-tray--default concept-docked-tray"',
    'data-tray={tray.id}',
    'data-dock={side}',
    'role="region"',
    'aria-labelledby={titleId}',
    'className="concept-docked-tray__titlebar"',
    'onContextMenu={openMenu}',
    'onKeyDown={onTitleKeyDown}',
    'onClick={() => setConceptTrayDock(tray.id, null)}',
    'onClick={() => setConceptTrayVisible(tray.id, false)}',
    'className="concept-tray__body concept-docked-tray__body"',
    'onToggle={() => togglePanel(panel.id)}',
    'onOpenMenu={openMenu}',
    'onMoveKey={movePanelByKey}',
    '{menu !== null ? (',
    'ref={menuRef}',
    "['concept-tray__menu', 'concept-custom-tray__menu', menuPlaced === null ? 'is-unplaced' : '']",
    'role="menu"',
    'tabIndex={-1}',
    "aria-label={t('concept.traywindow.menu_named', { name: tray.name })}",
    'style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}',
    'onKeyDown={onMenuKeyDown}',
    'onContextMenu={event => event.preventDefault()}',
    'className="concept-custom-tray__menu-title"',
    'role="presentation">{tray.name}',
    'role="menuitemcheckbox"',
    'aria-checked={row.checked}',
    'className="concept-tray__menu-item"',
    'onClick={() => toggleMenuRow(row.id)}',
    "{row.checked ? '✓' : ''}",
    '{row.title ?? t(row.titleKey)}',
    'role="menuitem"',
    "data-dock={entry.dock ?? 'float'}",
    "aria-current={tray.dock === entry.dock ? 'true' : undefined}",
    'concept-custom-tray__dock-item',
    "tray.dock === entry.dock ? '✓' : ''",
    'onClick={() => dockMenu(entry.dock)}',
    't(entry.labelKey)',
    "t('concept.trays.manage')",
    'onClick={openManageMenu}',
  ]) {
    assert.ok(docked.includes(needle), needle);
  }
  assert.equal(count(docked, /^\s*role="menuitemcheckbox"\s*$/gm), 1, 'one checked panel row list');
  assert.equal(count(docked, /^\s*role="menuitem"\s*$/gm), 2, 'dock choices and Manage Trays');
  assert.equal(count(docked, /role="separator"/g), 2, 'two section separators');
  assert.equal(count(docked, /\{ dock: 'left', labelKey: 'concept\.tray\.dock_left' \}/g), 1);
  assert.equal(count(docked, /\{ dock: 'right', labelKey: 'concept\.tray\.dock_right' \}/g), 1);
  assert.equal(count(docked, /\{ dock: null, labelKey: 'concept\.tray\.dock_float' \}/g), 1);
  const titlebarAt = docked.indexOf('className="concept-docked-tray__titlebar"');
  const bodyAt = docked.indexOf('className="concept-tray__body concept-docked-tray__body"');
  const menuAt = docked.indexOf('{menu !== null ? (');
  assert.ok(titlebarAt > 0 && bodyAt > titlebarAt && menuAt > bodyAt, 'titlebar, body, menu order');
  const menuCheckbox = docked.indexOf('role="menuitemcheckbox"\n');
  assert.ok(docked.indexOf('concept-custom-tray__menu-title') < menuCheckbox);
  assert.ok(menuCheckbox < docked.indexOf('DOCK_ROWS.map'));
  assert.ok(docked.indexOf('DOCK_ROWS.map') < docked.indexOf('onClick={openManageMenu}'));

  // The hook effects keep their original relative registration order (menu
  // placement layout effect before dismissal effect); the column registers no
  // effect of its own, so the hook's order is the component's order.
  assert.equal(count(docked, /\buseEffect\(/g), 0);
  assert.equal(count(docked, /\buseLayoutEffect\(/g), 0);
  const placementAt = hook.indexOf('useLayoutEffect(() => {');
  const dismissalAt = hook.indexOf('useEffect(() => {');
  assert.ok(placementAt > 0 && placementAt < dismissalAt, 'the placement layout effect precedes the dismissal effect');
});

test('both split files stay within the line budget and carry no brand or development wording', async () => {
  const docked = await readModule(DOCKED);
  const hook = await readModule(HOOK);

  const dockedLines = physicalLines(docked);
  assert.ok(dockedLines >= 300 && dockedLines <= 370, `ConceptDockedTrays.tsx is ${dockedLines} lines`);
  assert.ok(physicalLines(hook) > 0 && physicalLines(hook) <= 1000, `useDockedTrayMenu.ts is ${physicalLines(hook)} lines`);

  for (const [name, source] of [['ConceptDockedTrays.tsx', docked], ['useDockedTrayMenu.ts', hook]] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), BANNED, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
    assert.ok(!source.includes('@tauri-apps'), `${name}: no Tauri API`);
    assert.ok(!source.includes('createPortal'), `${name}: no portal`);
  }
  assert.ok(!hook.includes('.css'), 'menu hook mounts no stylesheet');
  assert.ok(docked.includes("import './concept-docked-trays.css';"), 'column keeps the stylesheet');

  // Every literal copy key the column renders exists in both catalogs; the
  // menu hook renders no copy and adds no key.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const match of docked.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  for (const key of [
    'concept.tray.dock_float',
    'concept.traywindow.close',
    'concept.traywindow.menu_named',
    'concept.trays.manage',
    'concept.trays.empty',
  ]) {
    assert.ok(keys.has(key), `the column keeps t('${key}')`);
  }
  for (const key of keys) {
    assert.ok(
      key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.'),
      key,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }

  // The dock choice label keys also exist in both catalogs.
  const dockKeys = [...new Set([...docked.matchAll(/labelKey: '([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(dockKeys, [
    'concept.tray.dock_float',
    'concept.tray.dock_left',
    'concept.tray.dock_right',
  ]);
  for (const key of dockKeys) {
    assert.ok((zh[key] ?? '').trim().length > 0, `zh-CN ${key}`);
    assert.ok((en[key] ?? '').trim().length > 0, `en ${key}`);
  }
});
