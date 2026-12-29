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
import { BANNED, baseInput, en, itemOf, tEn, tZh, zh } from "./panel-offers.ts";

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
