// Custom toolbars in the concept profile: the persisted store, the Toolbars
// window's New / Rename / Delete wiring, the top-chrome renderer and the
// bilingual copy.
//
// The store contract is exercised directly. The React wiring is source-checked
// because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_CUSTOM_TOOLBAR_TOOLS,
  createCustomToolbar,
  customToolbarToolItem,
  customToolbarsSnapshot,
  deleteCustomToolbar,
  isCustomToolbarToolId,
  isCustomToolbarVisible,
  moveEditorTool,
  orderedEditorTools,
  removeCustomToolbarTool,
  renameCustomToolbar,
  resetCustomToolbarVisibility,
  resetCustomToolbars,
  setCustomToolbarTools,
  setCustomToolbarVisible,
  subscribeCustomToolbars,
} from '../src/domains/concept/custom-toolbars.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_TOOL_ICON_PX,
  CONCEPT_TOOL_ICON_PX_LARGE,
} from '../src/domains/concept/toolbar.ts';
import { BANNED, FIXTURE, fixture, restoreEmpty } from "./store-starts.ts";

test('the fixture names real tools and the new copy exists in both catalogs', async () => {
  const fx = await fixture();
  for (const id of [...fx.toolbar.tools, ...fx.emptyToolbar.tools]) {
    assert.equal(isCustomToolbarToolId(id), true, `${id} must be a real toolbar tool`);
  }
  assert.equal(fx.emptyToolbar.tools.length, 0);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  for (const key of fx.i18nKeys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses brand or developer wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses brand or developer wording`);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of Object.keys(catalog).filter(name => name.startsWith('concept.toolbars.'))) {
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key} uses brand or developer wording`);
    }
  }
});

test('custom toolbar layout and editor selectors match the stylesheet', async () => {
  const fx = await fixture();
  const css = await readCss();
  const dialogCss = await readModule('domains/concept/toolbars-dialog.css');

  for (const selector of [fx.selectors.container, fx.selectors.name]) {
    assert.ok(css.includes(`${selector} {`), `${selector} is styled`);
  }
  const nameRule = css.slice(css.indexOf(`${fx.selectors.name} {`));
  assert.match(nameRule, /line-height:\s*34px/);
  assert.match(nameRule, /text-overflow:\s*ellipsis/);
  assert.match(nameRule, /white-space:\s*nowrap/);

  for (const selector of [fx.selectors.modal, fx.selectors.modalLayer, fx.selectors.error]) {
    assert.ok(dialogCss.includes(`${selector} {`), `${selector} is styled`);
  }
  for (const selector of [
    fx.selectors.toolList,
    fx.selectors.toolOption,
    fx.selectors.orderList,
    fx.selectors.orderRow,
    fx.selectors.orderButton,
  ]) {
    assert.ok(dialogCss.includes(`${selector} {`), `${selector} is styled`);
  }
  assert.match(dialogCss, /\.concept-toolbars__modal \{[\s\S]*?max-height:\s*calc\(100dvh - 32px\)/);
  assert.match(dialogCss, /\.concept-toolbars__modal-layer \{[\s\S]*?z-index:\s*71/);
  assert.match(dialogCss, /\.concept-toolbars__error \{[\s\S]*?color:\s*#b3261e/);
  assert.match(dialogCss, /\.concept-toolbars__tool-list \{[\s\S]*?overflow-y:\s*auto/);
  assert.match(dialogCss, /\.concept-toolbars__order-list \{[\s\S]*?overflow-y:\s*auto/);
  assert.match(dialogCss, /\.concept-toolbars__order-name \{[\s\S]*?text-overflow:\s*ellipsis/);
  assert.match(dialogCss, /\.concept-toolbars__order-button \{[\s\S]*?height:\s*18px/);
  assert.match(dialogCss, /\.concept-toolbars__order-button:disabled \{[\s\S]*?cursor:\s*not-allowed/);

  for (const file of [
    'domains/concept/custom-toolbars.ts',
    'domains/concept/ConceptCustomToolbars.tsx',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'domains/concept/useToolbarsDialogState.ts',
    'domains/concept/ToolbarsDialogList.tsx',
    'domains/concept/ToolbarsDialogEditor.tsx',
    'domains/concept/toolbars-dialog.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
