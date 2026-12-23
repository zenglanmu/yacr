// Round 146: the Getting Started top bar's trailing Extension Manager button.
//
// The button reuses the existing chrome-local `conceptExtensionManager` shell
// action and the Extensions menu row's label/icon: it opens the shared Options
// dialog on its real Plugins page. It is a top-bar-only action row, so it stays
// out of the left tool column, the command catalog and the bindable shortcut
// table, and it sends no command or IPC.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_TOP_EXTENSIONS_ID,
  CONCEPT_TOP_TOOLBAR,
} from '../src/domains/concept/toolbar.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { CONCEPT_SHORTCUTS } from '../src/domains/concept/shortcut-defaults.ts';

const TOP_ITEMS = CONCEPT_TOP_TOOLBAR.flatMap(group => [...group.items]);
const TOOL_ITEMS = CONCEPT_TOOLBAR.flatMap(group => [...group.items]);
const BANNED_COPY = /SketchUp|Trimble|2026|2027|not implemented|pending|not modeled|未建模|尚未实现|ADR|contract|stub/i;
const BANNED_CODE = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b/i;

function codeOnly(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('the Getting Started top bar ends with the shared Extension Manager action row', () => {
  const last = CONCEPT_TOP_TOOLBAR.at(-1);
  assert.equal(last.id, 'extensions', 'Extension Manager is the rightmost group');
  assert.equal(last.items.length, 1);
  const extensions = last.items[0];
  assert.equal(extensions.id, CONCEPT_TOP_EXTENSIONS_ID);
  assert.equal(CONCEPT_TOP_EXTENSIONS_ID, 'concept.extensions');
  assert.equal(extensions.icon, 'plugins', 'the button reuses the Extensions menu glyph');
  assert.equal(extensions.labelKey, 'concept.tool.extension_manager', 'the button reuses the Extensions menu label');
  assert.equal(extensions.action, SHELL_ACTIONS.conceptExtensionManager);
  assert.equal(SHELL_ACTIONS.conceptExtensionManager, 'conceptExtensionManager');
  assert.equal(extensions.command, undefined, 'Extension Manager is not a command');
  assert.equal(extensions.standardView, undefined);
  assert.equal(extensions.viewPreset, undefined);
  assert.equal(extensions.variants, undefined, 'Extension Manager carries no dropdown caret');
  assert.equal(extensions.pendingKey, undefined, 'Extension Manager is live, not a placeholder');

  // The bar keeps the documented Search | tools | Extension Manager order.
  assert.deepEqual(CONCEPT_TOP_TOOLBAR.map(group => group.id), [
    'search', 'select', 'draw', 'edit', 'measure', 'navigate', 'extensions',
  ]);
  assert.equal(TOP_ITEMS[0].id, 'concept.search');
  assert.equal(TOP_ITEMS.at(-1), extensions);
  assert.equal(TOP_ITEMS.at(-2).id, 'FIT', 'Extension Manager follows the navigation row');
});

test('Extension Manager stays out of the left tool column, command catalog and shortcut table', () => {
  assert.equal(TOOL_ITEMS.includes(TOP_ITEMS.at(-1)), false, 'Extension Manager must not enter CONCEPT_TOOLBAR');
  assert.equal(TOOL_ITEMS.some(item => item.id === CONCEPT_TOP_EXTENSIONS_ID), false);
  assert.equal(
    TOOL_ITEMS.some(item => item.action === SHELL_ACTIONS.conceptExtensionManager),
    false,
    'no left-column tool may share the Extension Manager action',
  );
  const catalogIds = new Set(COMMAND_CATALOG.map(entry => entry.id));
  assert.equal(catalogIds.has(CONCEPT_TOP_EXTENSIONS_ID), false);
  assert.equal(catalogIds.has('conceptExtensionManager'), false);
  const shortcutCommands = new Set(Object.values(CONCEPT_SHORTCUTS));
  assert.equal(shortcutCommands.has(CONCEPT_TOP_EXTENSIONS_ID), false);
  assert.equal(shortcutCommands.has('conceptExtensionManager'), false);
});

test('the top bar carries only the two real top-only actions and no warehouse or layout fake button', () => {
  const topActions = TOP_ITEMS.filter(item => typeof item.action === 'string').map(item => item.action).sort();
  // `select` is the existing active-tool action; the two `concept*` rows are
  // the only top-only actions added for Search / Extension Manager.
  assert.deepEqual(topActions, ['conceptExtensionManager', 'conceptSearch', 'select']);
  const ids = new Set(TOP_ITEMS.map(item => item.id));
  for (const id of ['EXTENSIONWAREHOUSE', '3DWAREHOUSE', 'WAREHOUSE', 'LAYOUT', 'EXTENSIONMANAGER']) {
    assert.equal(ids.has(id), false, `${id} must not become a top-bar row`);
  }
  assert.equal(TOP_ITEMS.some(item => item.pendingKey !== undefined), false, 'no pending row in the top bar');
});

test('the Extension Manager row dispatches the existing conceptExtensionManager shell action to the real Plugins page', async () => {
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  // The button is the shared TopToolButton path: no bespoke click handler.
  assert.ok(top.includes('onClick={enabled ? () => runItem(shell, item) : undefined}'));
  assert.ok(top.includes('itemEnabled(shell, item)'));
  assert.equal(top.includes('invoke('), false, 'no direct host call');
  assert.ok(top.includes('CONCEPT_TOP_TOOLBAR.map'));

  const ribbon = await readModule('components/Ribbon.tsx');
  const actionBranch = ribbon.indexOf('if (item.action) return shell.runAction(item.action);');
  const commandBranch = ribbon.indexOf('if (item.command) return shell.runCommand(item.command);');
  assert.ok(actionBranch > 0, 'an action row rides the shell action funnel');
  assert.ok(commandBranch > 0);
  assert.ok(actionBranch < commandBranch, 'the action token is checked before any command');
  assert.ok(ribbon.includes('return item.action ? true'));

  const shell = await readModule('shell/shell-value.ts');
  assert.ok(shell.includes("import { openOptionsDialog } from '../options/open-options.ts';"));
  assert.ok(shell.includes("action === 'conceptExtensionManager'"));
  assert.equal((shell.match(/action === 'conceptExtensionManager'/g) ?? []).length, 1, 'one branch for the shared token');
  const branchAt = shell.indexOf("action === 'conceptExtensionManager'");
  const branch = shell.slice(branchAt, branchAt + 160);
  assert.ok(branch.includes("openOptionsDialog(requestOpenPopup, 'plugins')"), 'the token opens the real Plugins page');
  assert.equal(branch.includes('invoke('), false, 'no new IPC');
  assert.equal(branch.includes('submitCommand'), false, 'no fake command');
  assert.equal(branch.includes('runCommand'), false, 'no command funnel');

  // The Extensions menu row and the top-bar button share one action token.
  const menus = await readModule('domains/concept/menus.ts');
  assert.ok(menus.includes("id: 'EXTENSIONMANAGER'"));
  assert.ok(menus.includes('action: SHELL_ACTIONS.conceptExtensionManager'));
  assert.ok(menus.includes("icon: 'plugins'"));
  assert.ok(menus.includes('labelKey: \'concept.tool.extension_manager\''));

  // The token is declared once in the shared action table.
  const actions = await readModule('ribbon/actions.ts');
  assert.equal((actions.match(/conceptExtensionManager: 'conceptExtensionManager'/g) ?? []).length, 1);
});

test('the Extension Manager button labels are the existing neutral Extensions copy in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['concept.tool.extension_manager'], '扩展管理器');
  assert.equal(en['concept.tool.extension_manager'], 'Extension Manager');
  for (const catalog of [zh, en]) {
    for (const item of TOP_ITEMS) {
      const label = catalog[item.labelKey];
      assert.ok(label, `missing ${item.labelKey}`);
      assert.doesNotMatch(label, BANNED_COPY, `${item.labelKey} carries brand or developer wording`);
    }
  }
  const sourceTop = await readModule('domains/concept/ConceptTopToolbar.tsx');
  const sourceBar = await readModule('domains/concept/toolbar.ts');
  for (const source of [sourceTop, sourceBar]) {
    assert.doesNotMatch(codeOnly(source), BANNED_CODE, 'toolbar source carries no brand or developer wording');
  }
});

test('Extension Manager reuses the existing top-bar button style without a new rule', async () => {
  const css = await readCss();
  assert.ok(css.includes('.concept-topbar__button {'));
  assert.equal(css.includes('.concept-topbar__extensions'), false, 'no bespoke Extension Manager style is added');
  const at = css.indexOf('.concept-topbar__button {');
  const rule = css.slice(at, css.indexOf('}', at));
  assert.match(rule, /width:\s*31px/);
  assert.match(rule, /height:\s*31px/);
  assert.match(rule, /border-radius:\s*3px/);
});
