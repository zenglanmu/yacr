// Concept Scene Tabs context menu contract (round 135).
//
// Right-clicking a real tab opens a controlled menu with the strip's real
// capabilities: restore (`SCENE RESTORE`), update the active row through the
// shared `SCENE SAVE` helper, the existing inline rename editor, and delete
// (`SCENE DELETE`) behind a confirming second step. These contracts pin the
// pure menu model and its gates, the shared active store's delete cleanup, the
// component wiring (one command funnel, no real-row invention, no optimistic
// active change), the keyboard/focus/aria semantics, the scoped stylesheet and
// the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  buildSceneTabMenu,
  sceneTabDeleteConfirmMenu,
  sceneTabMenuItems,
  sceneTabsFailureText,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
  SCENE_TAB_MENU_SECTIONS,
} from '../src/domains/concept/scene-tabs.ts';
import {
  activeSceneNameFor,
  bindActiveSceneDocument,
  resetActiveSceneStore,
  setActiveScene,
  syncActiveSceneScenes,
} from '../src/domains/concept/active-scene.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;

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

test('the tab menu offers restore, update, rename and delete from real row facts', () => {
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
  assert.equal(restore.key, 'concept.scene_tabs.menu_restore');
  assert.equal(restore.titleKey, 'concept.scene_tabs.menu_restore');

  const update = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.update);
  assert.equal(update.enabled, true);
  assert.equal(update.command, 'SCENE SAVE Overview');
  assert.equal(update.key, 'concept.scene_tabs.menu_update');

  const rename = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.rename);
  assert.equal(rename.enabled, true);
  assert.equal(rename.command, null, 'rename reuses the inline editor, not a command');
  assert.equal(rename.key, 'concept.scene_tabs.menu_rename');

  const remove = itemOf(activeMenu, SCENE_TAB_MENU_ITEMS.delete);
  assert.equal(remove.enabled, true);
  assert.equal(remove.command, 'SCENE DELETE Overview');
  assert.equal(remove.key, 'concept.scene_tabs.menu_delete');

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

  // No active scene at all behaves the same way: update is never guessed.
  const noActive = buildSceneTabMenu({ ...baseInput, activeName: null });
  assert.equal(itemOf(noActive, SCENE_TAB_MENU_ITEMS.update).enabled, false);
  assert.equal(
    itemOf(noActive, SCENE_TAB_MENU_ITEMS.update).titleKey,
    'concept.scene_tabs.menu_update_inactive',
  );

  // The active name must be the row's own stored name, not a case-fold guess.
  const caseOnly = buildSceneTabMenu({ ...baseInput, activeName: 'overview' });
  assert.equal(itemOf(caseOnly, SCENE_TAB_MENU_ITEMS.update).enabled, false);
  assert.equal(itemOf(caseOnly, SCENE_TAB_MENU_ITEMS.update).command, null);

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
  assert.equal(yes.key, 'concept.scene_tabs.delete_confirm_action');
  assert.equal(no.enabled, true);
  assert.equal(no.command, null);
  assert.equal(no.key, 'concept.scene_tabs.cancel');

  // Busy or invalid rows disable the destructive item; Cancel stays available.
  for (const override of [{ busy: true }, { canScene: false }, { ready: false }, { name: '' }]) {
    const blocked = sceneTabDeleteConfirmMenu({ ...baseInput, ...override });
    const blockedYes = itemOf(blocked, SCENE_TAB_MENU_CONFIRM_ITEMS.confirm);
    assert.equal(blockedYes.enabled, false, JSON.stringify(override));
    assert.equal(blockedYes.command, null, JSON.stringify(override));
    assert.equal(blockedYes.titleKey, 'concept.scene_tabs.menu_unavailable');
    assert.equal(itemOf(blocked, SCENE_TAB_MENU_CONFIRM_ITEMS.cancel).enabled, true);
  }
  assert.match(zh['concept.scene_tabs.delete_confirm'], /\{name\}/);
  assert.match(en['concept.scene_tabs.delete_confirm'], /\{name\}/);
});

test('update and delete failures carry the real reason and the unconfirmed sentence', () => {
  assert.equal(
    sceneTabsFailureText(tEn, 'update', { kind: 'host', detail: 'scene.unknown: Overview' }),
    'Could not update the scene: scene.unknown: Overview',
  );
  assert.equal(
    sceneTabsFailureText(tZh, 'delete', { kind: 'host', detail: 'scene.unknown: A' }),
    '删除场景失败：scene.unknown: A',
  );
  const unsupported = {
    kind: 'unsupported',
    command: 'SCENE DELETE A',
    reasonKey: 'command.unsupported',
  };
  assert.equal(
    sceneTabsFailureText(tEn, 'delete', { kind: 'result', result: unsupported }),
    'Could not delete the scene: Command SCENE DELETE A is not supported yet.',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'update', { kind: 'unconfirmed' }),
    en['concept.scene_tabs.update_unconfirmed'],
  );
  assert.equal(
    sceneTabsFailureText(tZh, 'delete', { kind: 'unconfirmed' }),
    zh['concept.scene_tabs.delete_unconfirmed'],
  );
});

test('a confirmed delete clears only the deleted active scene from the shared store', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Overview');

  // Deleting a non-active row leaves the active name in place.
  syncActiveSceneScenes('fixture.dwg', ['Overview', 'Massing']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  syncActiveSceneScenes('fixture.dwg', ['Overview']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');

  // Deleting the active row clears the shared active name.
  syncActiveSceneScenes('fixture.dwg', ['Massing']);
  assert.equal(activeSceneNameFor('fixture.dwg'), null);

  // A fresh active name in another document never leaks into this one.
  bindActiveSceneDocument('other.dwg');
  setActiveScene('other.dwg', 'Massing');
  assert.equal(activeSceneNameFor('other.dwg'), 'Massing');
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  resetActiveSceneStore();
});

test('a real tab opens the controlled menu without restoring or changing active', async () => {
  const source = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const hook = await readModule('domains/concept/useSceneTabMenu.ts');
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const overlay = await readModule('domains/concept/SceneTabContextMenu.tsx');

  // The handlers share the one scene command funnel and the panel's builders.
  assert.match(
    source,
    /import \{\s*sceneDeleteCommand,\s*sceneRenameValidationError,\s*sceneUpdateCommand,\s*\} from '\.\/scenes-panel\.ts';/,
  );
  assert.match(
    strip,
    /import \{ sceneRenameProblemText \} from '\.\/scenes-panel\.ts';/,
  );
  for (const needle of [
    'buildSceneTabMenu,',
    'sceneTabDeleteConfirmMenu,',
    'SCENE_TAB_MENU_CONFIRM_ITEMS,',
    'SCENE_TAB_MENU_ITEMS,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    "import { sceneTabMenuItems } from './scene-tabs.ts';",
    'edgeEnabledIndex,',
    'nextEnabledIndex,',
    'placeContextMenu,',
  ]) {
    assert.ok(overlay.includes(needle), needle);
  }

  // Only the real tab button carries the context-menu handler.
  assert.ok(
    strip.includes('onContextMenu={event => { openTabMenu(scene.name, event); }}'),
  );
  assert.equal(strip.split('openTabMenu(scene.name, event)').length - 1, 1);
  assert.equal(strip.split('onContextMenu={').length - 1, 1);
  assert.equal(overlay.split('onContextMenu={').length - 1, 1);
  assert.ok(overlay.includes('onContextMenu={event => event.preventDefault()}'));
  // The inline rename editor replaces the tab before the button branch, so a
  // right-click inside the editor never opens the menu.
  assert.ok(
    strip.indexOf('if (rename !== null && rename.from === scene.name)')
      < strip.indexOf('onContextMenu={event => { openTabMenu'),
  );
  // The add control and the blank strip carry no handler.
  const addBranch = strip.slice(
    strip.indexOf('className="concept-scene-tabs__add"'),
    strip.indexOf('</button>', strip.indexOf('className="concept-scene-tabs__add"')),
  );
  assert.ok(addBranch.length > 0);
  assert.ok(!addBranch.includes('onContextMenu'));

  const openBody = hook.slice(
    hook.indexOf('const openTabMenu ='),
    hook.indexOf('const dismissTabMenu ='),
  );
  assert.ok(openBody.includes('event.preventDefault();'));
  assert.ok(openBody.includes('event.stopPropagation();'));
  assert.ok(openBody.includes('if (restoreDisabled || renaming) return;'));
  assert.ok(openBody.includes('clearRestoreTimer();'));
  assert.ok(openBody.includes('setMenu({'));
  assert.ok(openBody.includes('rowName: name,'));
  assert.ok(openBody.includes('x: event.clientX,'));
  assert.ok(openBody.includes('y: event.clientY,'));
  assert.ok(openBody.includes("phase: 'main',"));
  assert.ok(openBody.includes('trigger: event.currentTarget,'));
  assert.ok(!openBody.includes('queueRestore'));
  assert.ok(!openBody.includes('submitAction'));
  assert.ok(!openBody.includes('submitCommand'));
  assert.ok(!openBody.includes('setActiveScene'));
  assert.ok(!openBody.includes('renameActiveScene'));
  assert.ok(!openBody.includes('beginRename'));

  // The menu reads a row that still exists in the fresh answer; a row that
  // disappeared closes its menu.
  assert.match(
    hook,
    /const menuRow = menu === null\s*\? null\s*: \(scenes\.find\(scene => scene\.name === menu\.rowName\) \?\? null\);/,
  );
  assert.ok(
    hook.includes('if (!data.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);'),
  );
  assert.ok(source.includes('menu !== null && menuRow !== null && menuModel !== null'));
  assert.ok(hook.includes('buildSceneTabMenu({'));
  assert.ok(hook.includes('sceneTabDeleteConfirmMenu({'));
  assert.ok(hook.includes('activeName: active,'));
  assert.ok(source.includes('renaming: rename !== null,'));
  assert.ok(source.includes('label={t(\'concept.scene_tabs.menu_label\')}'));
  assert.ok(source.includes('onRun={runTabMenu}'));
  assert.ok(source.includes('onDismiss={dismissTabMenu}'));
  assert.ok(source.includes("t('concept.scene_tabs.delete_confirm', { name: menuRow.name })"));
  // Opening the rename editor from the menu closes any menu first.
  const beginBody = source.slice(
    source.indexOf('const beginRename ='),
    source.indexOf('const queueRestore ='),
  );
  assert.ok(beginBody.includes('setMenu(null);'));
});

test('the tab menu keeps the shared keyboard, focus, placement and aria contract', async () => {
  const source = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const hook = await readModule('domains/concept/useSceneTabMenu.ts');
  const overlay = await readModule('domains/concept/SceneTabContextMenu.tsx');
  // Focus restore to the stored trigger stays with the menu state owner.
  assert.ok(hook.includes('trigger?.focus?.({ preventScroll: true })'));
  const required = [
    'rootRef.current?.focus?.({ preventScroll: true })',
    'role="menu"',
    'role="menuitem"',
    'role="separator"',
    'aria-label={label}',
    'aria-activedescendant={activeId}',
    'aria-disabled={disabled ? \'true\' : undefined}',
    'title={t(item.titleKey)}',
    'placeContextMenu({',
    'anchor,',
    'size: { width: rect.width, height: rect.height },',
    'viewport: { width: window.innerWidth, height: window.innerHeight },',
    'nextEnabledIndex(items, index, key === \'ArrowDown\' ? 1 : -1)',
    'edgeEnabledIndex(items, key === \'Home\' ? \'first\' : \'last\')',
    'if (key === \'Escape\' || key === \'Tab\')',
    'if (item?.enabled === true) onRun(item)',
    'if (event.isComposing || event.keyCode === 229) return;',
    'document.addEventListener(\'pointerdown\', onPointerDown, true)',
    'window.addEventListener(\'blur\', dismiss)',
    'window.addEventListener(\'resize\', dismiss)',
    'window.addEventListener(\'scroll\', onScroll, true)',
    'const dismiss = () => onDismiss(false);',
    'onDismiss(true);',
    'data-yacr-scene-tab-menu="row"',
  ];
  for (const needle of required) assert.ok(overlay.includes(needle), needle);
  for (const [label, file] of [
    ['tabs body', source],
    ['menu hook', hook],
    ['menu overlay', overlay],
  ]) {
    assert.ok(!file.includes('concept-scene-tabs__menu-backdrop'), label);
    assert.ok(!file.includes('role="presentation"'), label);
  }
  // Arrow/Enter only run enabled items; the click path checks the same gate.
  assert.ok(overlay.includes('if (!disabled) onRun(item);'));
  assert.ok(overlay.includes('if (!disabled) setActiveIndex(index);'));
});

test('the menu run path reuses real handlers and only deletes after confirmation', async () => {
  const source = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const hook = await readModule('domains/concept/useSceneTabMenu.ts');
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const runBody = hook.slice(
    hook.indexOf('const runTabMenu ='),
    hook.indexOf('return {', hook.indexOf('const runTabMenu =')),
  );
  assert.ok(runBody.length > 0);
  for (const needle of [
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
  assert.ok(!runBody.includes('setActiveScene'));
  assert.ok(!runBody.includes('renameActiveScene'));
  assert.ok(!runBody.includes('submitCommand'));

  const confirmBranch = hook.slice(
    hook.indexOf("if (current.phase === 'confirmDelete') {"),
    hook.indexOf('switch (item.id)', hook.indexOf("if (current.phase === 'confirmDelete') {")),
  );
  assert.ok(confirmBranch.includes('dismissTabMenu(true);'));
  assert.ok(confirmBranch.includes('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {'));
  assert.ok(confirmBranch.includes("submitAction('delete', row.name);"));
  assert.ok(!confirmBranch.includes("submitAction('restore'"));
  // Cancel reaches the same dismiss with no command branch.
  assert.equal(confirmBranch.split('submitAction(').length - 1, 1);

  // The submit action builds every real line through the existing helpers.
  const actionStart = source.indexOf("const command = kind === 'save'");
  const actionEnd = source.indexOf('if (command === null) return false;', actionStart);
  const mapping = source.slice(actionStart, actionEnd);
  assert.ok(mapping.includes('sceneSaveCommand(name)'));
  assert.ok(mapping.includes("sceneRenameCommand(name, targetName ?? '')"));
  assert.ok(mapping.includes('sceneUpdateCommand(name)'));
  assert.ok(mapping.includes('sceneDeleteCommand(name)'));
  assert.ok(mapping.includes('sceneRestoreCommand(name)'));

  // One funnel site and one read site; no second IPC, browser confirm or
  // local scene persistence.
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.equal(source.split('readScenes(invoke)').length - 1, 0);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!hook.includes('shell.submitCommand('));
  assert.ok(!hook.includes('readScenes(invoke)'));
  assert.ok(!hook.includes("invoke('"));
  // The file header names the predecessor `cad_command` site; scan the shipped
  // code (comments stripped) so only real calls count.
  const code = `${source}\n${dataHook}`
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
  assert.ok(!code.includes("invoke('"));
  assert.ok(!code.includes('cad_command'));
  assert.ok(!code.includes('window.confirm'));
  assert.ok(!code.includes('globalThis.confirm'));
  assert.ok(!code.includes('localStorage'));

  // Delete is confirmed only by the fresh list no longer showing the row; an
  // unconfirmed delete keeps the row and never touches the active name.
  const readDelete = dataHook.slice(
    dataHook.indexOf("} else if (current !== null && current.kind === 'delete' && current.accepted) {"),
    dataHook.indexOf('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'),
  );
  assert.ok(readDelete.length > 0);
  assert.ok(readDelete.includes('findSceneName(answer.scenes, current.name)'));
  assert.ok(readDelete.includes('remaining === null'));
  assert.ok(readDelete.includes("{ action: 'delete', failure: { kind: 'unconfirmed' } }"));
  assert.ok(!readDelete.includes('setActiveScene'));
  const readEnd = dataHook.slice(
    dataHook.indexOf('const remaining = findSceneName(answer.scenes, current.name);'),
    dataHook.indexOf('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'),
  );
  assert.ok(
    readEnd.indexOf('remaining === null') < readEnd.indexOf('setProblem(null);'),
    'success clears the problem only after the row is gone',
  );
  assert.ok(dataHook.includes('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));'));

  // An accepted update refreshes the row facts and never changes active.
  const updateStart = dataHook.indexOf("if (current.kind === 'update') {");
  const updateEnd = dataHook.indexOf('// A save or rename waits', updateStart);
  const updateBranch = dataHook.slice(updateStart, updateEnd);
  assert.ok(updateBranch.includes('pendingRef.current = null;'));
  assert.ok(updateBranch.includes('setProblem(null);'));
  assert.ok(updateBranch.includes('setRefreshNonce(value => value + 1);'));
  assert.ok(!updateBranch.includes('setActiveScene'));
  assert.ok(!updateBranch.includes('renameActiveScene'));
  // A failed transition surfaces the real failure text for every action kind.
  assert.ok(strip.includes('sceneTabsFailureText(t, problem.action, problem.failure)'));
});

test('the tab menu stylesheet is scoped with neutral disabled states', async () => {
  const css = await readModule('domains/concept/concept-scene-tabs.css');
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-scene-tabs__menu'));
  assert.match(css, /\.concept-scene-tabs__menu \{[^}]*position: fixed/);
  assert.match(css, /\.concept-scene-tabs__menu-item\[aria-disabled='true'\]/);
  assert.match(css, /\.concept-scene-tabs__menu-item\.is-active/);
  assert.match(css, /\.concept-scene-tabs__menu-separator/);
  assert.match(css, /\.concept-scene-tabs__menu-message/);
  assert.match(css, /cursor: not-allowed;/);
  assert.match(css, /background: transparent;/);
  // Comments cite the measured reference fixture, so scan only shipped rules.
  assert.doesNotMatch(withoutComments, /SketchUp|Trimble|2026|2027|url\(|data:image/i);
  const selectors = [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim());
  for (const selectorList of selectors) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(selector.startsWith('.concept-scene-tabs'), `unscoped selector: ${selector}`);
    }
  }
});

test('the tab menu copy is bilingual and free of product or development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scene Tabs keys');
  const added = [
    'concept.scene_tabs.menu_label',
    'concept.scene_tabs.menu_restore',
    'concept.scene_tabs.menu_update',
    'concept.scene_tabs.menu_rename',
    'concept.scene_tabs.menu_delete',
    'concept.scene_tabs.menu_unavailable',
    'concept.scene_tabs.menu_update_inactive',
    'concept.scene_tabs.delete_confirm',
    'concept.scene_tabs.delete_confirm_action',
    'concept.scene_tabs.cancel',
    'concept.scene_tabs.update_failed',
    'concept.scene_tabs.update_unconfirmed',
    'concept.scene_tabs.delete_failed',
    'concept.scene_tabs.delete_unconfirmed',
  ];
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
  for (const key of [
    'concept.scene_tabs.update_failed',
    'concept.scene_tabs.delete_failed',
  ]) {
    assert.match(zh[key], /\{reason\}/, `zh ${key}`);
    assert.match(en[key], /\{reason\}/, `en ${key}`);
  }
  assert.match(zh['concept.scene_tabs.delete_confirm'], /\{name\}/);
  assert.match(en['concept.scene_tabs.delete_confirm'], /\{name\}/);
  // No invented success sentence: the fresh list is the evidence.
  assert.ok(!zhKeys.some(key => /(update|delete)_(success|done)/.test(key)));
  assert.ok(!enKeys.some(key => /(update|delete)_(success|done)/.test(key)));
});
