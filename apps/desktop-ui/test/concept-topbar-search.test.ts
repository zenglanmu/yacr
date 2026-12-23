// Round 145: the Getting Started top bar's leading Search button.
//
// The button reuses the existing title-bar InfoCenter search field: it is a
// top-bar-only `RibbonActionItem` carrying the chrome-local `conceptSearch`
// token, and the one shell-action chain focuses the shared input through
// `focusInfoCenterSearch()`. It never enters the command catalog, the left
// tool column or the bindable shortcut table, and it sends no command or IPC.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_EXTENSION_WAREHOUSE_ID,
  CONCEPT_LAYOUT_APP_ID,
  CONCEPT_TOP_SEARCH_ID,
  CONCEPT_TOP_TOOLBAR,
  CONCEPT_WAREHOUSE_3D_ID,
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

test('the Getting Started top bar starts with the shared Search action row', () => {
  const first = CONCEPT_TOP_TOOLBAR[0];
  assert.equal(first.id, 'search', 'Search is the leading group');
  assert.equal(first.items.length, 1);
  const search = first.items[0];
  assert.equal(search.id, CONCEPT_TOP_SEARCH_ID);
  assert.equal(search.icon, 'search');
  assert.equal(search.labelKey, 'infocenter.search_label', 'the button reuses the InfoCenter search label');
  assert.equal(search.action, SHELL_ACTIONS.conceptSearch);
  assert.equal(SHELL_ACTIONS.conceptSearch, 'conceptSearch');
  assert.equal(search.command, undefined, 'Search is not a command');
  assert.equal(search.standardView, undefined);
  assert.equal(search.viewPreset, undefined);
  assert.equal(search.variants, undefined, 'Search carries no dropdown caret');
  assert.equal(search.pendingKey, undefined, 'Search is live, not a placeholder');

  // The order behind Search stays the documented tool sequence.
  assert.deepEqual(CONCEPT_TOP_TOOLBAR.map(group => group.id), [
    'search', 'select', 'draw', 'edit', 'measure', 'navigate', 'services', 'extensions',
  ]);
  assert.equal(TOP_ITEMS[0], search);
  assert.equal(TOP_ITEMS[1].id, 'concept.select');
  assert.deepEqual(
    CONCEPT_TOP_TOOLBAR.find(group => group.id === 'services')?.items.map(item => item.id),
    [CONCEPT_WAREHOUSE_3D_ID, CONCEPT_EXTENSION_WAREHOUSE_ID, CONCEPT_LAYOUT_APP_ID],
    'Search keeps the documented services order ahead of Extension Manager',
  );
});

test('Search stays out of the left tool column, command catalog and shortcut table', () => {
  assert.equal(TOOL_ITEMS.includes(TOP_ITEMS[0]), false, 'Search must not enter CONCEPT_TOOLBAR');
  assert.equal(TOOL_ITEMS.some(item => item.id === CONCEPT_TOP_SEARCH_ID), false);
  assert.equal(
    CONCEPT_TOOLBAR.flatMap(group => [...group.items]).some(item => item.action === SHELL_ACTIONS.conceptSearch),
    false,
    'no left-column tool may share the Search action',
  );
  const catalogIds = new Set(COMMAND_CATALOG.map(entry => entry.id));
  assert.equal(catalogIds.has(CONCEPT_TOP_SEARCH_ID), false);
  assert.equal(catalogIds.has('conceptSearch'), false);
  const shortcutCommands = new Set(Object.values(CONCEPT_SHORTCUTS));
  assert.equal(shortcutCommands.has(CONCEPT_TOP_SEARCH_ID), false);
  assert.equal(shortcutCommands.has('conceptSearch'), false);
  // Shift+S resolves to the chrome-local search outcome, never a bindable command.
  assert.equal(Object.values(CONCEPT_SHORTCUTS).includes('SEARCH'), false);
});

test('the Search row dispatches the real conceptSearch shell action to the shared InfoCenter field', async () => {
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  // The button is the shared TopToolButton path: no bespoke click handler.
  assert.ok(top.includes('onClick={enabled ? () => runItem(shell, item) : undefined}'));
  assert.ok(top.includes('itemEnabled(shell, item)'));
  assert.equal(top.includes('<input'), false, 'no second search field');
  assert.equal(top.includes('INFO_CENTER_SEARCH_INPUT_ID'), false, 'no direct input lookup');
  assert.equal(top.includes('invoke('), false, 'no direct host call');
  // Every group, including the leading Search group, renders through the same loop.
  assert.ok(top.includes('CONCEPT_TOP_TOOLBAR.map'));
  assert.ok(top.includes('<span className="concept-topbar__separator" aria-hidden="true" />'));

  const ribbon = await readModule('components/Ribbon.tsx');
  const actionBranch = ribbon.indexOf('if (item.action) return shell.runAction(item.action);');
  const commandBranch = ribbon.indexOf('if (item.command) return shell.runCommand(item.command);');
  assert.ok(actionBranch > 0, 'an action row rides the shell action funnel');
  assert.ok(commandBranch > 0);
  assert.ok(actionBranch < commandBranch, 'the action token is checked before any command');
  assert.ok(ribbon.includes('export function itemEnabled(shell: ShellValue, item: RibbonItem): boolean'));
  assert.ok(ribbon.includes('return item.action ? true'));

  const shell = await readModule('shell/shell-value.ts');
  assert.ok(shell.includes("import { focusInfoCenterSearch } from '../components/InfoCenter.tsx';"));
  assert.ok(shell.includes("action === 'conceptSearch'"));
  const branchAt = shell.indexOf("action === 'conceptSearch'");
  const branch = shell.slice(branchAt, branchAt + 160);
  assert.ok(branch.includes('focusInfoCenterSearch()'), 'the token calls the shared focus helper');
  assert.equal(branch.includes('invoke('), false, 'no new IPC');
  assert.equal(branch.includes('submitCommand'), false, 'no fake command');
  assert.equal(branch.includes('runCommand'), false, 'no command funnel');
  assert.equal(shell.includes('INFO_CENTER_SEARCH_INPUT_ID'), false, 'the focus helper stays the one owner');

  const infoCenter = await readModule('components/InfoCenter.tsx');
  assert.ok(infoCenter.includes('export function focusInfoCenterSearch(): boolean'));
  assert.ok(infoCenter.includes('document.getElementById(INFO_CENTER_SEARCH_INPUT_ID)'));
  assert.ok(infoCenter.includes('input.select();'));
  assert.ok(infoCenter.includes("if (typeof document === 'undefined') return false;"));
});

test('the Search button labels are the existing neutral InfoCenter copy in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['infocenter.search_label'], '搜索命令');
  assert.equal(en['infocenter.search_label'], 'Search commands');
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

test('Search reuses the existing top-bar button style without a new rule', async () => {
  const css = await readCss();
  assert.ok(css.includes('.concept-topbar__button {'));
  assert.equal(css.includes('.concept-topbar__search'), false, 'no bespoke Search style is added');
  // The existing measured geometry stays intact.
  const at = css.indexOf('.concept-topbar__button {');
  const rule = css.slice(at, css.indexOf('}', at));
  assert.match(rule, /width:\s*31px/);
  assert.match(rule, /height:\s*31px/);
  assert.match(rule, /border-radius:\s*3px/);
});
