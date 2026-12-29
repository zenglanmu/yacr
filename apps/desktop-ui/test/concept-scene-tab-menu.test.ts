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
import { BANNED, baseInput, en, itemOf, tEn, tZh, zh } from "./offers-restore.ts";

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
