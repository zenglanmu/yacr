// Mechanical Help Center (round 21).
//
// The catalog is checked against the real command/action-bearing ribbon and
// menu rows, the session store, the Help menu row and the shell action are
// pinned, and the window itself is source-checked because this suite runs plain
// Node with no DOM. Run goes through the shared shell (`runCommand` behind
// `canCommand`, `runAction` for chrome-local actions) and closes the window.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readAppSource, readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HELP_ALL,
  MECHANICAL_HELP_CATEGORIES,
  MECHANICAL_HELP_ENTRIES,
  filterMechanicalHelpEntries,
  mechanicalHelpEntryEnabled,
  mechanicalHelpEntryFor,
  mechanicalHelpEntryMatches,
} from '../src/domains/mechanical/mechanical-help.ts';
import {
  closeHelpCenter,
  helpCenterSnapshot,
  openHelpCenter,
  resetHelpCenter,
  subscribeHelpCenter,
  toggleHelpCenter,
} from '../src/domains/mechanical/help-center-store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const HELP_KEYS = [
  'mechanical.menu.help_center',
  'mechanical.help.title',
  'mechanical.help.categories',
  'mechanical.help.category.all',
  'mechanical.help.search',
  'mechanical.help.search_placeholder',
  'mechanical.help.results',
  'mechanical.help.empty',
  'mechanical.help.run',
];

const BRAND_OR_DEV_COPY = /SolidWorks|Dassault|SketchUp|Revit|AutoCAD|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|(?<!\.)\bpending\b/i;

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function localizer(catalog: Record<string, string>): (key: string) => string {
  return key => catalog[key] ?? key;
}

async function catalogs(): Promise<{ en: Record<string, string>; zh: Record<string, string> }> {
  return {
    en: await readCatalog('en') as Record<string, string>,
    zh: await readCatalog('zh-CN') as Record<string, string>,
  };
}

function expectedEntries() {
  const entries: Array<{
    id: string;
    labelKey: string;
    icon: string;
    kind: string;
    value: string;
    category: string;
  }> = [];
  const seen = new Set<string>();
  const visitItem = (item: any, category: string) => {
    if (item.pendingKey === undefined) {
      let kind: 'command' | 'action' | null = null;
      let value = '';
      if (typeof item.command === 'string' && item.command.trim() !== '') {
        kind = 'command';
        value = item.command.trim().toUpperCase();
      } else if (typeof item.action === 'string' && item.action.trim() !== '') {
        kind = 'action';
        value = item.action.trim();
      }
      if (kind !== null) {
        const key = `${kind}:${value}`;
        if (!seen.has(key)) {
          seen.add(key);
          entries.push({
            id: item.id,
            labelKey: item.labelKey,
            icon: item.icon,
            kind,
            value,
            category,
          });
        }
      }
    }
    for (const variant of item.variants ?? []) visitItem(variant, category);
  };
  for (const tab of [...MECHANICAL_RIBBON_TABS, ...MECHANICAL_MENU]) {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        visitItem(item, tab.labelKey);
      }
    }
  }
  return entries;
}

test('help entries are exactly the real deduplicated command and action rows', () => {
  const expected = expectedEntries();
  assert.ok(expected.length >= 80, `expected the real mechanical catalog, got ${expected.length}`);
  const projected = MECHANICAL_HELP_ENTRIES.map(entry => ({
    id: entry.id,
    labelKey: entry.labelKey,
    icon: entry.icon,
    kind: entry.kind,
    value: entry.kind === 'command' ? entry.command : entry.action,
    category: entry.category,
  }));
  assert.deepEqual(projected, expected, 'the catalog adds no invented row and keeps the first occurrence');

  const seen = new Set<string>();
  for (const entry of MECHANICAL_HELP_ENTRIES) {
    const value = entry.kind === 'command' ? entry.command : entry.action;
    const key = `${entry.kind}:${value}`;
    assert.equal(seen.has(key), false, `${key} appears once`);
    seen.add(key);
    assert.ok(entry.id.length > 0);
    assert.ok(entry.labelKey.length > 0);
    assert.ok(entry.icon.length > 0);
    assert.ok(entry.category.length > 0);
    assert.ok(entry.search.includes(entry.id.toLowerCase()), 'the row id is searchable');
    assert.ok(entry.search.includes(entry.labelKey.toLowerCase()), 'the label key is searchable');
    assert.ok(entry.search.includes(value.toLowerCase()), 'the dispatch token is searchable');
    assert.ok(['command', 'action'].includes(entry.kind));
    assert.match(value, /^[A-Za-z0-9][A-Za-z0-9 .-]*$/);
  }

  const commands = MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command');
  const actions = MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'action');
  assert.ok(commands.length >= 1);
  assert.ok(actions.length >= 1);

  const line = mechanicalHelpEntryFor('command', ' line ');
  assert.ok(line, 'lookup canonicalizes the command token');
  assert.equal(line.kind, 'command');
  assert.equal(line.kind === 'command' ? line.command : '', 'LINE');
  assert.equal(line.id, 'mechanical.line', 'the ribbon row wins over the menu row');
  assert.equal(line.labelKey, 'draw.kind.line');
  assert.equal(line.icon, 'line');
  assert.equal(line.category, 'mechanical.tab.sketch');
  assert.equal(mechanicalHelpEntryFor('action', 'line'), null, 'dispatch kinds do not cross');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command' && entry.command === 'LINE').length,
    1,
    'the shared LINE row appears once',
  );

  const materials = MECHANICAL_HELP_ENTRIES
    .filter(entry => entry.kind === 'command' && entry.command === 'MATERIALS');
  assert.equal(materials.length, 1, 'the shared MATERIALS command appears once');
  assert.equal(materials[0].id, 'mechanical.material', 'the first ribbon row wins');
  assert.equal(materials[0].icon, 'palette');

  const about = mechanicalHelpEntryFor('action', 'about');
  assert.ok(about, 'the Help menu About action is a real row');
  assert.equal(about.kind, 'action');
  assert.equal(about.kind === 'action' ? about.action : '', 'about');
  assert.equal(about.labelKey, 'file.about');
  assert.equal(about.icon, 'app');
  assert.equal(about.category, 'ribbon.file', 'first occurrence is the shared File panel row');

  const helpCenter = mechanicalHelpEntryFor('action', SHELL_ACTIONS.helpCenter);
  assert.ok(helpCenter, 'the Help Center chrome action is a real row');
  assert.equal(helpCenter.kind, 'action');
  assert.equal(helpCenter.kind === 'action' ? helpCenter.action : '', 'helpCenter');
  assert.equal(helpCenter.labelKey, 'mechanical.menu.help_center');
  assert.equal(helpCenter.icon, 'info');
  assert.equal(helpCenter.category, 'mechanical.menu.help');

  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'action' && entry.action === 'domainTray').length,
    1,
    'a repeated action token appears once',
  );
  for (const id of ['mechanical.pierce', 'mechanical.new_part']) {
    assert.equal(
      MECHANICAL_HELP_ENTRIES.some(entry => entry.id === id),
      false,
      `${id} has no dispatch token and never becomes a help row`,
    );
  }
  assert.equal(mechanicalHelpEntryFor('command', 'NOT_A_REAL_COMMAND'), null);
  assert.equal(mechanicalHelpEntryFor('action', 'notARealAction'), null);
  assert.equal(mechanicalHelpEntryFor('command', '   '), null);
  assert.equal(mechanicalHelpEntryFor('action', null), null);
});

test('categories follow the first-use tab/menu label keys and filter the real rows', async () => {
  const expected = expectedEntries();
  const seen = new Set<string>();
  const categoryIds = [MECHANICAL_HELP_ALL, ...expected
    .map(entry => entry.category)
    .filter(category => {
      if (seen.has(category)) return false;
      seen.add(category);
      return true;
    })];
  assert.deepEqual(MECHANICAL_HELP_CATEGORIES.map(category => category.id), categoryIds);
  assert.equal(MECHANICAL_HELP_CATEGORIES[0].labelKey, 'mechanical.help.category.all');
  for (const category of MECHANICAL_HELP_CATEGORIES.slice(1)) {
    assert.equal(category.id, category.labelKey, 'a category reuses the real tab/menu label key');
  }

  const { en, zh } = await catalogs();
  const tEn = localizer(en);
  const tZh = localizer(zh);
  assert.equal(
    filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, '', tEn).length,
    MECHANICAL_HELP_ENTRIES.length,
  );
  for (const category of MECHANICAL_HELP_CATEGORIES.slice(1)) {
    const rows = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category.id, '', tEn);
    assert.ok(rows.length > 0, `${category.id} has real rows`);
    assert.ok(rows.every(row => row.category === category.id));
  }

  const lower = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'line', tEn);
  const upper = filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'LINE', tEn);
  assert.deepEqual(upper.map(entry => entry.id), lower.map(entry => entry.id));
  assert.ok(lower.some(entry => entry.kind === 'command' && entry.command === 'LINE'));

  const zhRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES,
    MECHANICAL_HELP_ALL,
    zh['draw.kind.line'],
    tZh,
  );
  assert.ok(zhRows.some(entry => entry.kind === 'command' && entry.command === 'LINE'),
    'the localized label is searchable');

  const commandRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'extrude', tEn,
  );
  assert.ok(commandRows.some(entry => entry.kind === 'command' && entry.command === 'EXTRUDE'));

  const actionRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'about', tEn,
  );
  assert.ok(actionRows.some(entry => entry.kind === 'action' && entry.action === 'about'));

  const categoryScoped = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, 'mechanical.tab.sketch', 'about', tEn,
  );
  assert.deepEqual(categoryScoped, [], 'the selected category scopes the search');

  const empty = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, '__no_such_command__', tEn,
  );
  assert.deepEqual(empty, []);

  const line = mechanicalHelpEntryFor('command', 'LINE');
  assert.ok(line);
  assert.equal(mechanicalHelpEntryMatches(line, '', tEn), true);
  assert.equal(mechanicalHelpEntryMatches(line, zh['draw.kind.line'], tZh), true);
  assert.equal(mechanicalHelpEntryMatches(line, '__no_such_command__', tEn), false);

  assert.equal(MECHANICAL_HELP_CATEGORIES[0].labelKey, 'mechanical.help.category.all');
  assert.equal(en[MECHANICAL_HELP_CATEGORIES[0].labelKey], 'All commands');
  assert.equal(zh[MECHANICAL_HELP_CATEGORIES[0].labelKey], '全部命令');
});

test('Run enablement uses the shared command admission and leaves real actions enabled', () => {
  const line = mechanicalHelpEntryFor('command', 'LINE');
  const about = mechanicalHelpEntryFor('action', 'about');
  assert.ok(line && about);
  assert.equal(mechanicalHelpEntryEnabled(line, () => true), true);
  assert.equal(mechanicalHelpEntryEnabled(line, () => false), false);
  assert.equal(mechanicalHelpEntryEnabled(about, () => false), true,
    'chrome-local actions have no command admission');
});

test('the Help Center store is session-only with no-op notifications and a test reset', async () => {
  resetHelpCenter();
  assert.deepEqual(helpCenterSnapshot(), { open: false });
  const first = helpCenterSnapshot();
  assert.equal(helpCenterSnapshot(), first, 'the snapshot is referentially stable');

  let calls = 0;
  const off = subscribeHelpCenter(() => { calls += 1; });
  try {
    openHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: true });
    assert.equal(calls, 1);
    openHelpCenter();
    assert.equal(calls, 1, 'opening an open window is a no-op');
    const opened = helpCenterSnapshot();
    toggleHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: false });
    assert.equal(calls, 2);
    assert.notEqual(helpCenterSnapshot(), opened, 'a change publishes a new snapshot');
    toggleHelpCenter();
    assert.equal(helpCenterSnapshot().open, true);
    assert.equal(calls, 3);
    closeHelpCenter();
    assert.deepEqual(helpCenterSnapshot(), { open: false });
    assert.equal(calls, 4);
    closeHelpCenter();
    assert.equal(calls, 4, 'closing a closed window is a no-op');
    off();
    openHelpCenter();
    assert.equal(calls, 4, 'unsubscribed listeners stop receiving notifications');
  } finally {
    off();
    resetHelpCenter();
  }
  assert.deepEqual(helpCenterSnapshot(), { open: false });

  const store = await readModule('domains/mechanical/help-center-store.ts');
  for (const forbidden of ['localStorage', 'sessionStorage', 'indexedDB', 'window.', 'document.', 'invoke(', 'react']) {
    assert.equal(store.includes(forbidden), false, `the store must not reference ${forbidden}`);
  }
});

test('the mechanical Help menu row opens the help center and keeps About', async () => {
  const helpTab = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.help');
  assert.ok(helpTab, 'the mechanical Help menu exists');
  const panel = helpTab.panels.find(entry => entry.id === 'mechanical.menu.help_app');
  assert.ok(panel, 'the Help menu app panel exists');
  assert.deepEqual(panel.items.map(item => item.id), [
    'mechanical.menu.help_center',
    'mechanical.menu.about',
  ]);
  const row = panel.items[0];
  assert.equal(row.labelKey, 'mechanical.menu.help_center');
  assert.equal(row.icon, 'info');
  assert.equal(row.action, SHELL_ACTIONS.helpCenter);
  assert.equal(row.action, 'helpCenter');
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined, 'the row is a real action, not a pending placeholder');
  const about = panel.items[1];
  assert.equal(about.labelKey, 'file.about');
  assert.equal(about.action, SHELL_ACTIONS.about);
  assert.equal(about.command, undefined);

  const { en, zh } = await catalogs();
  assert.equal(en['mechanical.menu.help_center'], 'Help Center');
  assert.equal(zh['mechanical.menu.help_center'], '帮助中心');

  const actions = await readModule('ribbon/actions.ts');
  assert.ok(actions.includes("helpCenter: 'helpCenter'"));
  const shellValue = await readModule('shell/shell-value.ts');
  assert.ok(shellValue.includes(
    "import { toggleHelpCenter } from '../domains/mechanical/help-center-store.ts';",
  ));
  assert.ok(shellValue.includes("else if (action === 'helpCenter') toggleHelpCenter();"));
});

test('the Help Center window is mounted once and gated by profile, carrier and open state', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes(
    "import { MechanicalHelpCenter } from '../domains/mechanical/MechanicalHelpCenter.tsx';",
  ));
  assert.equal((workspace.match(/<MechanicalHelpCenter\s*\/>/g) ?? []).length, 1);
  const app = await readAppSource();
  assert.equal(
    (app.match(/<MechanicalHelpCenter\s*\/>/g) ?? []).length,
    1,
    'the dialog is mounted at exactly one point in the shipped tree',
  );

  const dialog = await readModule('domains/mechanical/MechanicalHelpCenter.tsx');
  for (const marker of [
    'role="dialog"',
    'aria-modal="true"',
    'aria-labelledby="mechanical-help-title"',
    "t('mechanical.help.title')",
    "t('layers.close')",
    'type="search"',
    "t('mechanical.help.search')",
    "t('mechanical.help.search_placeholder')",
    "t('mechanical.help.categories')",
    "t('mechanical.help.results')",
    "t('mechanical.help.empty')",
    "t('mechanical.help.run')",
    'filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, category, query, t)',
    'MECHANICAL_HELP_CATEGORIES.map',
    'shell.runCommand(entry.command)',
    'shell.runAction(entry.action)',
    'mechanicalHelpEntryEnabled(entry, shell.canCommand)',
    'disabled={!enabled}',
    'useSyncExternalStore(',
    'helpCenterSnapshot',
    'subscribeHelpCenter',
    "renderedDomain(shell.status) !== 'mechanical'",
    'shell.viewerMode',
    'shell.mobile',
    'createPortal(',
    'document.body',
    'searchRef.current?.focus',
    'document.activeElement',
    'previous instanceof HTMLElement',
    'previous.focus({ preventScroll: true })',
    "event.key === 'Escape'",
    "window.addEventListener('keydown', onKeyDown, true)",
    'event.target === event.currentTarget',
  ]) {
    assert.ok(dialog.includes(marker), `the dialog carries ${marker}`);
  }

  const runStart = dialog.indexOf('function runEntry');
  const runEnd = dialog.indexOf('return createPortal');
  assert.ok(runStart > 0 && runEnd > runStart, 'the run handler exists before the portal');
  const runBody = dialog.slice(runStart, runEnd);
  const guardAt = runBody.indexOf('if (!mechanicalHelpEntryEnabled(entry, shell.canCommand)) return;');
  const commandAt = runBody.indexOf("entry.kind === 'command'");
  const runCommandAt = runBody.indexOf('shell.runCommand(entry.command)');
  const runActionAt = runBody.indexOf('shell.runAction(entry.action)');
  const closeAt = runBody.indexOf('closeHelpCenter();');
  assert.ok(guardAt >= 0, 'the shared admission gates the dispatch');
  assert.ok(commandAt > guardAt && runCommandAt > commandAt, 'commands use the shared command funnel');
  assert.ok(runActionAt > runCommandAt, 'actions use the shared action funnel');
  assert.ok(closeAt > runActionAt, 'the window closes after the shared dispatch');
  assert.equal(dialog.includes("runCommand('"), false, 'no hard-coded command token');
  assert.equal(dialog.includes("runAction('"), false, 'no hard-coded action token');

  for (const source of [dialog, await readModule('domains/mechanical/mechanical-help.ts')]) {
    assert.equal(source.includes('invoke('), false, 'no second host call');
    assert.equal(source.includes("'cad_command'"), false, 'no direct router command');
    assert.equal(source.includes('localStorage'), false, 'no browser storage');
    assert.equal(source.includes('sessionStorage'), false, 'no browser storage');
    assert.equal(source.includes('indexedDB'), false, 'no browser storage');
    assert.equal(source.includes('fetch('), false, 'no network call');
    assert.equal(source.includes('WebSocket'), false, 'no network call');
  }
});

test('the Help Center copy is bilingual, catalog-backed and resolves every row label', async () => {
  const { en, zh } = await catalogs();
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]] as const) {
    for (const key of HELP_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}`);
    }
    for (const category of MECHANICAL_HELP_CATEGORIES) {
      assert.equal(typeof catalog[category.labelKey], 'string',
        `${locale} is missing ${category.labelKey}`);
      assert.doesNotMatch(catalog[category.labelKey], BRAND_OR_DEV_COPY);
    }
    for (const entry of MECHANICAL_HELP_ENTRIES) {
      assert.equal(typeof catalog[entry.labelKey], 'string',
        `${locale} is missing ${entry.labelKey}`);
    }
  }
  assert.equal(en['mechanical.help.title'], 'Help Center');
  assert.equal(zh['mechanical.help.title'], '帮助中心');
  assert.equal(en['mechanical.help.search'], 'Search commands');
  assert.equal(zh['mechanical.help.search'], '搜索命令');
  assert.equal(en['mechanical.help.empty'], 'No commands match your search.');
  assert.equal(zh['mechanical.help.empty'], '没有匹配的命令。');
  assert.equal(en['mechanical.help.run'], 'Run');
  assert.equal(zh['mechanical.help.run'], '运行');
});

test('the Help Center stylesheet is mechanical-scoped, scrollable and keyboard-visible', async () => {
  const css = await readModule('domains/mechanical/mechanical-help-center.css');
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.match(clean, /\.sw-help-center__backdrop\s*\{[\s\S]*?position:\s*fixed;[\s\S]*?z-index:\s*74;/);
  assert.match(clean, /\.sw-help-center__list\s*\{[\s\S]*?overflow-y:\s*auto;/);
  assert.match(clean, /\.sw-help-center__search-input/);
  assert.match(clean, /\.sw-help-center__run:disabled/);
  assert.match(clean, /:focus-visible/);
  assert.doesNotMatch(clean, /https?:|@import|url\(|data:image/);
  for (const match of clean.matchAll(/([^{}]+)\{/g)) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector === '') continue;
      assert.ok(
        selector.startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${selector}`,
      );
    }
  }
});

test('the new Help Center files stay under the 1000-line code ceiling', async () => {
  for (const file of [
    'domains/mechanical/mechanical-help.ts',
    'domains/mechanical/help-center-store.ts',
    'domains/mechanical/MechanicalHelpCenter.tsx',
    'domains/mechanical/mechanical-help-center.css',
  ]) {
    const source = await readModule(file);
    assert.ok(physicalLines(source) <= 1000, `${file} has ${physicalLines(source)} lines`);
  }
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `the suite has ${physicalLines(suite)} lines`);
});
