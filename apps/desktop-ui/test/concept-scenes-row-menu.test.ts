// Concept Scenes panel row context menu contract (round 142).
//
// Right-clicking a real scene row opens the same controlled menu the Scene
// Tabs strip uses: restore (`SCENE RESTORE`), update the active row through the
// shared `SCENE SAVE` helper, the existing inline rename editor, and delete
// (`SCENE DELETE`) behind a confirming second step. These contracts pin the
// reused pure menu model and its gates in the panel context, the component
// wiring (one command funnel, real row only, no active change on opening), the
// keyboard/focus/aria/placement semantics, the scoped stylesheet and the
// bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  buildSceneTabMenu,
  sceneTabDeleteConfirmMenu,
  sceneTabMenuItems,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
  SCENE_TAB_MENU_SECTIONS,
} from '../src/domains/concept/scene-tabs.ts';
import {
  activeSceneNameFor,
  bindActiveSceneDocument,
  renameActiveScene,
  resetActiveSceneStore,
  setActiveScene,
  syncActiveSceneScenes,
} from '../src/domains/concept/active-scene.ts';
import { scenePanelFailureText } from '../src/domains/concept/scenes-panel.ts';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../src/commands/context-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|宿主|\bhost\b/i;

const baseInput = {
  name: 'Overview',
  activeName: 'Overview',
  canScene: true,
  busy: false,
  ready: true,
};

function itemOf(model, id) {
  const found = sceneTabMenuItems(model).find(item => item.id === id);
  assert.ok(found, `missing menu item ${id}`);
  return found;
}

test('the panel row menu offers restore, update, rename and delete from real row facts', () => {
  const activeMenu = buildSceneTabMenu(baseInput);
  assert.deepEqual(
    activeMenu.sections.map(section => section.id),
    [SCENE_TAB_MENU_SECTIONS.scene, SCENE_TAB_MENU_SECTIONS.edit],
  );
  assert.deepEqual(
    sceneTabMenuItems(activeMenu).map(item => item.id),
    [
      SCENE_TAB_MENU_ITEMS.restore,
      SCENE_TAB_MENU_ITEMS.update,
      SCENE_TAB_MENU_ITEMS.rename,
      SCENE_TAB_MENU_ITEMS.delete,
    ],
  );

  const restore = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.restore);
  assert.equal(restore.enabled, true);
  assert.equal(restore.command, 'SCENE RESTORE Overview');
  const update = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.update);
  assert.equal(update.enabled, true);
  assert.equal(update.command, 'SCENE SAVE Overview');
  const rename = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.rename);
  assert.equal(rename.enabled, true);
  assert.equal(rename.command, null, 'rename reuses the inline editor, not a command');
  const remove = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.delete);
  assert.equal(remove.enabled, true);
  assert.equal(remove.command, 'SCENE DELETE Overview');

  // Every label and disabled-title key is a real bilingual catalog entry.
  for (const item of sceneTabMenuItems(activeMenu)) {
    for (const key of [item.key, item.titleKey]) {
      assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
      assert.equal(typeof en[key], 'string', `en missing ${key}`);
      assert.doesNotMatch(zh[key], BANNED, `zh ${key}`);
      assert.doesNotMatch(en[key], BANNED, `en ${key}`);
    }
  }
});

test('update is enabled only on the exact active row and every gate is neutral', () => {
  // A real non-active row keeps restore/rename/delete but never update.
  const inactive = buildSceneTabMenu({ ...baseInput, activeName: 'Massing' });
  const inactiveUpdate = itemOf(inactive, SCENE_TAB_MENU_ITEMS.update);
  assert.equal(inactiveUpdate.enabled, false);
  assert.equal(inactiveUpdate.command, null);
  assert.equal(inactiveUpdate.titleKey, 'concept.scene_tabs.menu_update_inactive');
  assert.equal(itemOf(inactive, SCENE_TAB_MENU_ITEMS.restore).enabled, true);
  assert.equal(itemOf(inactive, SCENE_TAB_MENU_ITEMS.rename).enabled, true);
  assert.equal(itemOf(inactive, SCENE_TAB_MENU_ITEMS.delete).enabled, true);

  // Navigation skips the disabled update row and wraps at both ends.
  const items = sceneTabMenuItems(inactive);
  assert.equal(nextEnabledIndex(items, 0, 1), 2);
  assert.equal(nextEnabledIndex(items, 2, -1), 0);
  assert.equal(edgeEnabledIndex(items, 'first'), 0);
  assert.equal(edgeEnabledIndex(items, 'last'), 3);

  // No active scene at all behaves the same way: update is never guessed.
  for (const activeName of [null, 'overview', '  Overview']) {
    const noActive = buildSceneTabMenu({ ...baseInput, activeName });
    assert.equal(itemOf(noActive, SCENE_TAB_MENU_ITEMS.update).enabled, false, String(activeName));
    assert.equal(
      itemOf(noActive, SCENE_TAB_MENU_ITEMS.update).titleKey,
      'concept.scene_tabs.menu_update_inactive',
    );
  }

  // Closed gates disable every item with a neutral title and no command.
  for (const override of [
    { canScene: false },
    { busy: true },
    { ready: false },
    { renaming: true },
  ]) {
    const menu = buildSceneTabMenu({ ...baseInput, ...override });
    for (const item of sceneTabMenuItems(menu)) {
      assert.equal(item.enabled, false, `${item.id}: ${JSON.stringify(override)}`);
      assert.equal(item.command, null, `${item.id}: no command while disabled`);
      assert.equal(item.titleKey, 'concept.scene_tabs.menu_unavailable', `${item.id}: neutral title`);
    }
    assert.equal(nextEnabledIndex(sceneTabMenuItems(menu), -1, 1), -1);
  }

  // A row name that cannot be sent as a command disables every item.
  for (const name of ['', '   ', 'Bad\nName']) {
    const menu = buildSceneTabMenu({ ...baseInput, name });
    for (const item of sceneTabMenuItems(menu)) {
      assert.equal(item.enabled, false, `${JSON.stringify(name)}: ${item.id}`);
      assert.equal(item.command, null, `${JSON.stringify(name)}: ${item.id}`);
    }
  }
});

test('delete asks for confirmation and only the confirm item carries the command', () => {
  const confirm = sceneTabDeleteConfirmMenu(baseInput);
  assert.deepEqual(confirm.sections.map(section => section.id), ['confirm']);
  assert.deepEqual(
    sceneTabMenuItems(confirm).map(item => item.id),
    [SCENE_TAB_MENU_CONFIRM_ITEMS.confirm, SCENE_TAB_MENU_CONFIRM_ITEMS.cancel],
  );
  const yes = itemOf(confirm, SCENE_TAB_MENU_CONFIRM_ITEMS.confirm);
  const no = itemOf(confirm, SCENE_TAB_MENU_CONFIRM_ITEMS.cancel);
  assert.equal(yes.enabled, true);
  assert.equal(yes.command, 'SCENE DELETE Overview');
  assert.equal(no.enabled, true);
  assert.equal(no.command, null, 'cancel never carries a command');

  // Busy or invalid rows disable the destructive item; Cancel stays available.
  for (const override of [{ busy: true }, { canScene: false }, { ready: false }, { name: '' }]) {
    const blocked = sceneTabDeleteConfirmMenu({ ...baseInput, ...override });
    const blockedYes = itemOf(blocked, SCENE_TAB_MENU_CONFIRM_ITEMS.confirm);
    assert.equal(blockedYes.enabled, false, JSON.stringify(override));
    assert.equal(blockedYes.command, null, JSON.stringify(override));
    assert.equal(blockedYes.titleKey, 'concept.scene_tabs.menu_unavailable');
    assert.equal(itemOf(blocked, SCENE_TAB_MENU_CONFIRM_ITEMS.cancel).enabled, true);
  }
});

test('the panel builds the shared menu from the shared active store and row facts', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const menuSource = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  const required = [
    "import { useScenePanelMenu, useScenePanelMenuState } from './useScenePanelMenu.ts';",
    'const ready = state.phase === \'ready\' && hasAnswer;',
    'renaming: renaming !== null,',
    'menu !== null && menuRow !== null && menuModel !== null',
    "label={t('concept.scenes.menu_label')}",
    'message={menuMessage}',
    'onRun={runRowMenu}',
    'onDismiss={dismissRowMenu}',
    "t('concept.scenes.delete_confirm', { name: menuRow.name })",
    'setMenu(null);',
  ];
  for (const needle of required) assert.ok(source.includes(needle), needle);
  const hookRequired = [
    'buildSceneTabMenu,',
    'sceneTabDeleteConfirmMenu,',
    'SCENE_TAB_MENU_CONFIRM_ITEMS,',
    'SCENE_TAB_MENU_ITEMS,',
    'const menuRow = menu === null',
    'scenes.find(scene => scene.name === menu.rowName)',
    'activeName: active,',
    'renaming,',
    'name: menuRow.name,',
    'canScene,',
    'busy,',
    'ready,',
    'if (!readState.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);',
    'setMenu(null);',
  ];
  for (const needle of hookRequired) assert.ok(menuHook.includes(needle), needle);
  // The overlay's own pure helper imports live with the overlay module; the
  // menu hook builds the shared menu model and the body hands it over as props.
  for (const needle of [
    "import { sceneTabMenuItems } from './scene-tabs.ts';",
    'edgeEnabledIndex,',
    'nextEnabledIndex,',
    'placeContextMenu,',
  ]) {
    assert.ok(menuSource.includes(needle), needle);
  }

  // The menu reads a row that still exists in the fresh answer; a row that
  // disappeared closes its menu. A document switch also clears the menu.
  const menuRowBlock = menuHook.slice(
    menuHook.indexOf('const menuRow = menu === null'),
    menuHook.indexOf('const menuModel ='),
  );
  assert.ok(menuRowBlock.includes('?? null'));
  const documentResetStart = source.indexOf('// A new drawing starts with no local selection');
  assert.ok(documentResetStart >= 0, 'document reset effect');
  const documentReset = source.slice(
    documentResetStart,
    source.indexOf('}, [documentLabel]);', documentResetStart),
  );
  assert.ok(documentReset.includes('setMenu(null);'));

  // Opening the menu settles any open delete confirmation bar first, so the
  // row's existing confirmation strip and the menu confirmation never overlap.
  const openBody = menuHook.slice(
    menuHook.indexOf('const openRowMenu ='),
    menuHook.indexOf('const dismissRowMenu ='),
  );
  assert.ok(openBody.includes('setConfirmDelete(null);'));
});

test('a real row opens the controlled menu without restoring or changing active', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const menuSource = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  // Only the real row and the overlay itself carry a context-menu handler.
  assert.equal(source.split('onContextMenu={').length - 1, 1);
  assert.ok(source.includes('onContextMenu={openRowMenu}'));
  assert.equal(menuSource.split('onContextMenu={').length - 1, 1);
  assert.ok(menuSource.includes('onContextMenu={event => event.preventDefault()}'));
  assert.equal(row.split('onContextMenu={event => { onContextMenu(scene.name, event); }}').length - 1, 1);
  assert.equal(row.split('onContextMenu={').length - 1, 2);
  assert.equal(source.split('openRowMenu(scene.name, event)').length - 1, 0);
  assert.match(
    row,
    /<li[\s\S]*?className="concept-scenespanel__row"[\s\S]*?onContextMenu=\{onContextMenu\}/,
  );

  const openBody = menuHook.slice(
    menuHook.indexOf('const openRowMenu ='),
    menuHook.indexOf('const dismissRowMenu ='),
  );
  assert.ok(openBody.length > 0);
  for (const needle of [
    'event.preventDefault();',
    'event.stopPropagation();',
    'if (restoreDisabled || renaming) return;',
    "const button = target.closest('button');",
    "if (button !== null && !button.classList.contains('concept-scenespanel__scene')) return;",
    "if (target.closest('input, textarea, select') !== null) return;",
    "if (target.closest('.concept-scenespanel__confirm') !== null) return;",
    "if (target.closest('.concept-scenespanel__rename-editor') !== null) return;",
    'querySelector<HTMLButtonElement>(',
    "'.concept-scenespanel__scene',",
    'rowName,',
    'x: event.clientX,',
    'y: event.clientY,',
    "phase: 'main',",
    'trigger,',
  ]) {
    assert.ok(openBody.includes(needle), needle);
  }
  for (const forbidden of [
    'submitAction',
    'submitCommand',
    'setActiveScene',
    'renameActiveScene',
    'invoke(',
    'setRenaming',
    'setConfirmDelete(scene.name)',
  ]) {
    assert.ok(!openBody.includes(forbidden), `open must not ${forbidden}`);
  }

  // The row's own restore and delete buttons keep their existing handlers; the
  // inline confirm strip and rename editor are the row's other controls.
  assert.ok(source.includes("onRestore={name => { submitAction('restore', name); }}"));
  assert.ok(row.includes('onClick={onRestore}'));
  assert.ok(source.includes('onDeleteRequest={requestDeleteConfirm}'));
  assert.ok(row.includes('onClick={onDeleteRequest}'));
  assert.ok(row.includes('confirming={confirmDelete === scene.name}'));
  assert.ok(row.includes('{confirming ? ('));
  assert.ok(source.includes('onConfirmDelete={runDeleteConfirm}'));
  assert.ok(row.includes('onClick={onConfirmDelete}'));
  assert.ok(source.includes('onCancelDelete={cancelDeleteConfirm}'));
  assert.ok(row.includes('onClick={onCancelDelete}'));
});

test('the menu actions reuse the panel handlers and delete confirms before dispatch', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const runBody = menuHook.slice(
    menuHook.indexOf('const runRowMenu ='),
    menuHook.indexOf('const runDeleteConfirm ='),
  );
  assert.ok(runBody.length > 0);
  for (const needle of [
    'if (current === null || row === null || !item.enabled) {',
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
  for (const forbidden of ['setActiveScene', 'renameActiveScene', 'submitCommand', 'invoke(']) {
    assert.ok(!runBody.includes(forbidden), `run must not ${forbidden}`);
  }

  // Only the confirm item dispatches delete; Cancel and Escape only dismiss.
  const confirmBranch = menuHook.slice(
    menuHook.indexOf("if (current.phase === 'confirmDelete') {"),
    menuHook.indexOf('switch (item.id)', menuHook.indexOf("if (current.phase === 'confirmDelete') {")),
  );
  assert.ok(confirmBranch.includes('dismissRowMenu(true);'));
  assert.equal(confirmBranch.split('submitAction(').length - 1, 1);
  assert.ok(confirmBranch.includes('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm)'));
  assert.ok(!confirmBranch.includes("submitAction('restore'"));
  assert.ok(!confirmBranch.includes("submitAction('update'"));
  assert.ok(!confirmBranch.includes('renameActiveScene'));

  // Rename opens the existing inline editor for that row (active or not) and
  // never submits a command itself.
  const beginBody = renameHook.slice(
    renameHook.indexOf('const beginRename ='),
    renameHook.indexOf('const beginActiveRename ='),
  );
  for (const needle of [
    'if (restoreDisabled()) return;',
    'setMenu(null);',
    'setProblem(null);',
    'setRenaming(rowName);',
    'setRenameDraft(rowName);',
    'setRenameProblem(null);',
    'setConfirmDelete(null);',
  ]) {
    assert.ok(beginBody.includes(needle), needle);
  }
  assert.ok(!beginBody.includes('submitAction'));
  assert.ok(!beginBody.includes('submitCommand'));

  // Rename is now available on every row: the editor is keyed by the row name
  // only, while the confirmed read still re-keys only a matching active row.
  assert.ok(row.includes('{renaming ? ('));
  assert.ok(row.includes('renaming={renaming === scene.name}'));
  assert.ok(!source.includes('isActive && renaming === scene.name'));
  assert.ok(!row.includes('isActive && renaming === scene.name'));
  assert.ok(renameHook.includes('if (submitAction(\'rename\', renaming, target)) setRenameProblem(null);'));
  assert.ok(dataHook.includes('renameActiveScene(documentLabel, current.name, stored)'));
  // The bottom Rename button keeps its active-only gate and markup.
  assert.ok(renameHook.includes('const beginActiveRename = () => {'));
  assert.ok(renameHook.includes('if (active === null) return;'));
  assert.ok(renameHook.includes('setRenaming(active); setRenameDraft(active);'));

  // One funnel site and one read site; no second IPC, browser confirm or
  // local scene persistence. Comments name `cad_command`, so strip them.
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  const code = source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
  assert.ok(!code.includes("invoke('"));
  assert.ok(!code.includes('cad_command'));
  assert.ok(!code.includes('window.confirm'));
  assert.ok(!code.includes('globalThis.confirm'));
  assert.ok(!code.includes('localStorage'));

  // The menu path settles through the same panel failure copy with the host's
  // own words; no menu-specific success claim exists.
  assert.ok(source.includes('scenePanelFailureText(t, problem.action, problem.failure)'));
  assert.ok(!source.includes('menu_success'));
  assert.ok(!source.includes('menu_done'));
});

test('the menu failure copy keeps real reasons and unconfirmed states', () => {
  assert.equal(
    scenePanelFailureText(tEn, 'restore', { kind: 'host', detail: 'scene.unknown: Overview' }),
    'Could not restore the scene: scene.unknown: Overview',
  );
  assert.equal(
    scenePanelFailureText(tZh, 'update', { kind: 'host', detail: 'scene.unknown: A' }),
    '更新场景失败：scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'delete', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not delete the scene: scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'delete', { kind: 'unconfirmed' }),
    en['concept.scenes.delete_unconfirmed'],
  );
  assert.equal(
    scenePanelFailureText(tEn, 'update', { kind: 'unconfirmed' }),
    en['concept.scenes.update_unconfirmed'],
  );
});

test('non-active row renames and deletes leave the shared active scene alone', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Overview');

  // Renaming or deleting another row never moves or clears the active name.
  assert.equal(renameActiveScene('fixture.dwg', 'Massing', 'Massing 2'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  syncActiveSceneScenes('fixture.dwg', ['Overview', 'Massing 2']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');

  // Renaming the active row re-keys it; deleting the active row clears it.
  assert.equal(renameActiveScene('fixture.dwg', 'Overview', 'Overview 2'), true);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview 2');
  syncActiveSceneScenes('fixture.dwg', ['Overview 2', 'Massing 2']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview 2');
  syncActiveSceneScenes('fixture.dwg', ['Massing 2']);
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  resetActiveSceneStore();
});

test('the row menu overlay keeps the shared keyboard, focus, placement and aria contract', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const menuSource = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  // The menu hook still stores the trigger and restores focus from its dismiss
  // handler; the overlay module owns keyboard traversal, placement and aria.
  for (const needle of [
    'const trigger = menu?.trigger ?? null;',
    'if (restoreFocus) trigger?.focus?.({ preventScroll: true });',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  const required = [
    'rootRef.current?.focus?.({ preventScroll: true })',
    'role="menu"',
    'role="menuitem"',
    'role="separator"',
    'aria-label={label}',
    'aria-activedescendant={activeId}',
    "aria-disabled={disabled ? 'true' : undefined}",
    'title={t(item.titleKey)}',
    'placeContextMenu({',
    'anchor,',
    'size: { width: rect.width, height: rect.height },',
    'viewport: { width: window.innerWidth, height: window.innerHeight },',
    "nextEnabledIndex(items, index, key === 'ArrowDown' ? 1 : -1)",
    "edgeEnabledIndex(items, key === 'Home' ? 'first' : 'last')",
    "if (key === 'Escape' || key === 'Tab')",
    'if (item?.enabled === true) onRun(item)',
    'if (event.isComposing || event.keyCode === 229) return;',
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
    'const dismiss = () => onDismiss(false);',
    'onDismiss(true);',
    'data-yacr-scenes-panel-menu="row"',
    'message !== null ? (',
    'className="concept-scenespanel__menu-message"',
  ];
  for (const needle of required) assert.ok(menuSource.includes(needle), needle);
  assert.ok(!source.includes('concept-scenespanel__menu-backdrop'));
  assert.ok(!source.includes('role="presentation"'));
  assert.ok(!menuSource.includes('concept-scenespanel__menu-backdrop'));
  assert.ok(!menuSource.includes('role="presentation"'));
  // Arrow/Enter only run enabled items; the click path checks the same gate.
  assert.ok(menuSource.includes('if (!disabled) onRun(item);'));
  assert.ok(menuSource.includes('if (!disabled) setActiveIndex(index);'));

  // Placement reuses the shared helper: flip near an edge, clamp to margin.
  assert.deepEqual(
    placeContextMenu({
      anchor: { x: 290, y: 290 },
      size: { width: 100, height: 100 },
      viewport: { width: 320, height: 320 },
    }),
    { left: 190, top: 190 },
  );
  assert.deepEqual(
    placeContextMenu({
      anchor: { x: 10, y: 10 },
      size: { width: 100, height: 100 },
      viewport: { width: 320, height: 320 },
    }),
    { left: 10, top: 10 },
  );
});

test('the row menu stylesheet is scoped with neutral disabled states', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-scenespanel__menu'));
  assert.match(css, /\.concept-scenespanel__menu \{[^}]*position: fixed/);
  assert.match(css, /\.concept-scenespanel__menu-item\[aria-disabled='true'\]/);
  assert.match(css, /\.concept-scenespanel__menu-item\.is-active/);
  assert.match(css, /\.concept-scenespanel__menu-separator/);
  assert.match(css, /\.concept-scenespanel__menu-message/);
  assert.match(css, /cursor: not-allowed;/);
  assert.match(css, /background: transparent;/);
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

test('the row menu copy is bilingual and free of product or development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scenes keys');
  const needed = [
    'concept.scenes.menu_label',
    'concept.scenes.delete_confirm',
    'concept.scene_tabs.menu_restore',
    'concept.scene_tabs.menu_update',
    'concept.scene_tabs.menu_rename',
    'concept.scene_tabs.menu_delete',
    'concept.scene_tabs.menu_unavailable',
    'concept.scene_tabs.menu_update_inactive',
    'concept.scene_tabs.delete_confirm_action',
    'concept.scene_tabs.cancel',
  ];
  for (const key of needed) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
  assert.match(zh['concept.scenes.delete_confirm'], /\{name\}/);
  assert.match(en['concept.scenes.delete_confirm'], /\{name\}/);
  // No invented success sentence: the fresh list is the evidence.
  assert.ok(!zhKeys.some(key => /menu_(success|done)/.test(key)));
  assert.ok(!enKeys.some(key => /(update|delete)_(success|done)/.test(key)));
});

test('the existing delete confirmation strip and Scene Tabs menu do not regress', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  for (const needle of [
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'onClick={onDeleteRequest}',
    'onClick={onConfirmDelete}',
    'onClick={onCancelDelete}',
    'confirming={confirmDelete === scene.name}',
    '{confirming ? (',
    "t('concept.scenes.delete_confirm', { name })",
    "className=\"concept-scenespanel__confirm-yes\"",
    "className=\"concept-scenespanel__confirm-no\"",
  ]) {
    assert.ok(row.includes(needle), needle);
  }

  const tabs = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const tabMenuHook = await readModule('domains/concept/useSceneTabMenu.ts');
  const tabStrip = await readModule('domains/concept/SceneTabStrip.tsx');
  const tabMenu = await readModule('domains/concept/SceneTabContextMenu.tsx');
  for (const needle of [
    'buildSceneTabMenu,',
    'sceneTabDeleteConfirmMenu,',
    'if (restoreDisabled || renaming) return;',
    'const runTabMenu =',
    "setMenu({ ...current, phase: 'confirmDelete' });",
  ]) {
    assert.ok(tabMenuHook.includes(needle), needle);
  }
  assert.ok(
    tabStrip.includes('onContextMenu={event => { openTabMenu(scene.name, event); }}'),
    'the tab button carries the context-menu handler',
  );
  for (const needle of [
    "import { sceneTabMenuItems } from './scene-tabs.ts';",
    'edgeEnabledIndex,',
    'nextEnabledIndex,',
    'placeContextMenu,',
  ]) {
    assert.ok(tabMenu.includes(needle), needle);
  }
  assert.equal(tabs.split('shell.submitCommand(').length - 1, 1);
});
