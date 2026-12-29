// CommandManager Customize dialog: the Commands tab and its pure browser.
//
// The browser is pure data over the same RibbonTab[] the dialog receives; the
// TSX wiring is a source-level contract because the Node test runner has no
// JSX loader. Run reuses the shared shell (`runCommand` behind `canCommand`,
// `runAction` for chrome-local actions) and closes the dialog. No command,
// IPC, storage or network path is added; the shared context-toolbar store owns
// its own versioned persistence key.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  filterRibbonCommandEntries,
  ribbonCommandEntries,
  ribbonCommandEntryEnabled,
  ribbonCommandEntryMatches,
} from '../src/domains/ui/ribbon-command-browser.ts';
import { CSS, DIALOG, HELPER, between, fixtureTabs, localize } from "./browser-collects.ts";

test('the new catalog keys exist in both catalogs with the requested values', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.customize_commandmanager_tab'], 'CommandManager');
  assert.equal(en['ribbon.customize_commandmanager_tab'], 'CommandManager');
  assert.equal(zh['ribbon.customize_commands_tab'], '命令');
  assert.equal(en['ribbon.customize_commands_tab'], 'Commands');
  assert.equal(zh['ribbon.customize_toolbars_tab'], '工具栏');
  assert.equal(en['ribbon.customize_toolbars_tab'], 'Toolbars');
  assert.equal(zh['ribbon.command_search'], '搜索命令');
  assert.equal(en['ribbon.command_search'], 'Search commands');
  assert.equal(zh['ribbon.command_search_placeholder'], '搜索命令或操作');
  assert.equal(en['ribbon.command_search_placeholder'], 'Search commands or actions');
  assert.equal(zh['ribbon.command_run'], '运行');
  assert.equal(en['ribbon.command_run'], 'Run');
  assert.equal(zh['ribbon.command_empty'], '没有匹配的命令。');
  assert.equal(en['ribbon.command_empty'], 'No commands match your search.');
  assert.equal(zh['ribbon.customize_commandmanager'], '自定义 CommandManager...', 'the existing title key is unchanged');
  assert.equal(en['ribbon.customize_commandmanager'], 'Customize CommandManager...');
  assert.equal(zh['ribbon.reset_toolbars_defaults'], '恢复默认值');
  assert.equal(en['ribbon.reset_toolbars_defaults'], 'Reset to Defaults');
  assert.equal(zh['ribbon.lock_commandmanager'], '锁定 CommandManager 和工具栏');
  assert.equal(en['ribbon.lock_commandmanager'], 'Lock CommandManager and toolbars');
});

test('the customize stylesheet stays mechanical-scoped with tabs, scroll, focus and disabled states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const customizeSelectors = selectors.filter(selector => selector.includes('.cm-customize'));
  assert.ok(customizeSelectors.length > 0);
  for (const selector of customizeSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every customize selector is mechanical-scoped: ${selector}`,
    );
  }
  for (const selector of [
    '.cm-customize__tabs',
    '.cm-customize__tab',
    '.cm-customize__tab:focus-visible',
    '.cm-customize__tab.is-selected',
    '.cm-customize__page',
    '.cm-customize__search',
    '.cm-customize__empty',
    '.cm-customize__commands-list',
    '.cm-customize__command',
    '.cm-customize__command-token',
    '.cm-customize__run:disabled',
  ]) {
    assert.ok(clean.includes(selector), `the stylesheet styles ${selector}`);
  }
  assert.ok(clean.includes(':focus-visible'), 'keyboard focus is visible');
  assert.ok(clean.includes(':disabled'), 'disabled controls are styled');
  assert.ok(clean.includes('overflow-y: auto;'), 'the command list scrolls');
  assert.ok(clean.includes('max-height:'), 'tall lists stay within the viewport');
  assert.ok(clean.includes('@media (max-width: 1024px)'), 'compact layout keeps the list usable');
  assert.equal(/--ribbon-[a-z0-9-]+\s*:/.test(clean), false, 'no shared ribbon token is redefined');
});

test('the helper, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    ['ribbon-command-browser.ts', await readModule(HELPER)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['commandmanager-customize.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
