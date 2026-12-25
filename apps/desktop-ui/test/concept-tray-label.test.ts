// Window > Default Tray dynamic Show/Hide label (round 133).
//
// The shared menu projection can carry an optional `menuLabel` resolver; the
// concept profile is the only one that passes it. This suite locks the live
// label (visible tray => Hide, hidden tray => Show, in both locales), the
// real store notification behind an open menu, the opt-in DOM of the shared
// renderer (no resolver means no label change), the concept-only wiring, the
// remeasure key, and the catalog copy.
// Plain Node: no DOM, source checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { conceptTrayMenuChecked, conceptTrayMenuLabel } from '../src/domains/concept/tray-menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { ribbonMenuEntriesFor } from '../src/ribbon/ribbon-menu.ts';
import {
  resetDomainStore,
  setTrayHidden,
  subscribeDomainStore,
  trayHidden,
} from '../src/domains/store.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

const BRAND_OR_DEV = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;

function windowTab() {
  const tab = CONCEPT_MENUS.find(entry => entry.id === 'window');
  assert.ok(tab, 'the Window menu must exist');
  return tab;
}

function trayRows() {
  const panel = windowTab().panels.find(entry => entry.id === 'concept.window.default_tray');
  assert.ok(panel, 'the Window Default Tray submenu panel must exist');
  return [...panel.items];
}

function traySubmenuRow() {
  const entry = ribbonMenuEntriesFor(windowTab(), true)
    .find(candidate => candidate.id === 'concept.window.default_tray');
  assert.ok(entry, 'the Default Tray panel must project to a menu entry');
  const row = entry.rows.find(candidate => candidate.id === 'DEFAULTTRAY');
  assert.ok(row, 'the Default Tray toggle row must exist');
  return row;
}

test('the Default Tray row label describes the next click and follows the live store', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tZh = key => zh[key] ?? key;
  const tEn = key => en[key] ?? key;
  const row = trayRows()[0];
  const labelZh = conceptTrayMenuLabel(tZh);
  const labelEn = conceptTrayMenuLabel(tEn);
  resetDomainStore();
  try {
    setTrayHidden(false);
    assert.equal(trayHidden(), false);
    assert.equal(conceptTrayMenuChecked(row), true, 'checked still means the tray is visible');
    assert.equal(labelZh(row), '隐藏默认面板');
    assert.equal(labelEn(row), 'Hide Default Tray');

    setTrayHidden(true);
    assert.equal(trayHidden(), true);
    assert.equal(conceptTrayMenuChecked(row), false, 'hidden tray clears the checked state');
    assert.equal(labelZh(row), '显示默认面板');
    assert.equal(labelEn(row), 'Show Default Tray');
  } finally {
    resetDomainStore();
  }
});

test('other menu rows never get a dynamic label', async () => {
  const en = await readCatalog('en');
  const tEn = key => en[key] ?? key;
  const resolver = conceptTrayMenuLabel(tEn);
  const rows = trayRows();
  const materials = rows.find(row => row.id === 'TRAY_MATERIALS');
  const preferences = windowTab().panels
    .find(panel => panel.id === 'concept.window.preferences')?.items[0];
  assert.ok(materials, 'the Materials row must exist');
  assert.ok(preferences, 'a non-tray Window row must exist');

  assert.equal(resolver(materials), undefined, 'tray panel rows keep their catalog labels');
  assert.equal(resolver(preferences), undefined, 'non-tray Window rows keep their catalog labels');
  assert.equal(
    resolver({ id: 'PLAIN', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' }),
    undefined,
  );
  assert.equal(
    resolver({
      id: 'OTHER_ACTION',
      labelKey: 'draw.kind.line',
      icon: 'line',
      action: 'some.other.action',
    }),
    undefined,
  );
});

test('the real toggle action notifies a subscribed menubar and flips the label', async () => {
  const en = await readCatalog('en');
  const tEn = key => en[key] ?? key;
  const resolver = conceptTrayMenuLabel(tEn);
  const row = trayRows()[0];
  assert.equal(row.action, SHELL_ACTIONS.domainTray);
  resetDomainStore();
  setTrayHidden(false);
  let calls = 0;
  const off = subscribeDomainStore(() => { calls += 1; });
  try {
    let before = calls;
    PANEL_ACTIONS[row.action]();
    assert.ok(calls > before, 'hiding the tray notifies the subscribed menu bar');
    assert.equal(trayHidden(), true);
    assert.equal(resolver(row), 'Show Default Tray');
    assert.equal(conceptTrayMenuChecked(row), false);

    before = calls;
    PANEL_ACTIONS[row.action]();
    assert.ok(calls > before, 'showing the tray notifies the subscribed menu bar');
    assert.equal(trayHidden(), false);
    assert.equal(resolver(row), 'Hide Default Tray');
    assert.equal(conceptTrayMenuChecked(row), true);
  } finally {
    off();
    resetDomainStore();
  }
});

test('the shared menu model threads the label resolver through every level', async () => {
  const bar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(bar.includes('readonly menuLabel?: (item: RibbonItem) => string | undefined;'));
  assert.ok(bar.includes('menuLabel,'));
  assert.ok(bar.includes('levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('tabViews(shell, ribbonMenuEntriesFor(tab, shell.palettesAvailable), 0, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('[state, shell, t, menuChecked, menuShortcut, menuLabel]'));
  // A longer localized label must trigger a fresh placement measure.
  assert.ok(bar.includes('row.label === undefined ? id : `${id}|${row.label}`'));

  const views = await readModule('components/ribbon-menu-views.ts');
  assert.ok(views.includes('readonly label?: string;'));
  assert.ok(views.includes('menuLabel?: (item: RibbonItem) => string | undefined,'));
  assert.ok(views.includes('const label = row.item.label ?? menuLabel?.(row.item);'));
  assert.ok(views.includes('...(label === undefined ? {} : { label }),'));
  assert.ok(views.includes('itemView(shell, row, depth, position, false, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(views.includes('itemView(shell, row, depth, views.length, startsGroup, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(views.includes('tabViews(shell, entries, 0, menuChecked, menuShortcut, menuLabel)'));
  // The resolver is asked in `itemView` only: caption and panel rows never call it.
  assert.equal((views.match(/menuLabel\?\.\(/g) ?? []).length, 1);
});

test('the surface renders the resolved label, keeps the aria contract, and other domains opt out', async () => {
  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes('<span className="ribbon-menu__label">{view.label ?? t(view.labelKey)}</span>'));
  assert.ok(surface.includes("role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(surface.includes('aria-checked={view.checked === undefined ? undefined : view.checked}'));
  assert.ok(surface.includes('aria-keyshortcuts={view.shortcut}'));
  assert.ok(surface.includes('aria-haspopup={view.hasSubmenu ? \'menu\' : undefined}'));

  // The default AutoCAD ribbon passes no label resolver at all.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.match(ribbon, /<RibbonMenuBar tabs=\{tabs\} onMenuOpenChange=\{setMenubarOpen\} \/>/);
  assert.doesNotMatch(ribbon, /menuLabel/);

  const css = await readCss();
  assert.match(css, /\.ribbon-menu__label\s*\{[^}]*overflow:\s*hidden[^}]*text-overflow:\s*ellipsis/);
});

test('only the concept menubar passes the dynamic label resolver and keeps the live subscription', async () => {
  const source = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.ok(source.includes('useI18n'));
  assert.ok(source.includes('subscribeDomainStore'));
  assert.ok(source.includes('domainStoreSnapshot'));
  assert.ok(source.includes("menuLabel={domain === 'concept' ? conceptTrayMenuLabel(t) : undefined}"));
  assert.ok(source.includes("menuChecked={domain === 'mechanical' ? mechanicalMenuChecked : conceptChecked}"));
  assert.ok(source.includes('conceptMenuChecked(item, shell.status)'));
  assert.ok(source.includes("domain === 'concept'"));
  assert.doesNotMatch(source, /canCommand\(/, 'the wrapper must not re-derive admission');
  assert.doesNotMatch(source, /useState|useReducer/, 'the label reads the live store, never a local mirror');

  // The resolver reads the same chrome-local store the checkmark reads.
  const helper = await readModule('domains/concept/tray-menu.ts');
  assert.ok(helper.includes('export function conceptTrayMenuLabel(t: Translator)'));
  assert.ok(helper.includes("t(trayHidden() ? 'concept.tray.show_default' : 'concept.tray.hide_default')"));
});

test('the static Default Tray labelKey stays as the no-resolver fallback', () => {
  const row = traySubmenuRow();
  assert.equal(row.item.id, 'DEFAULTTRAY');
  assert.equal(row.item.labelKey, 'concept.tray.toggle');
  assert.equal(row.item.action, SHELL_ACTIONS.domainTray);
  assert.equal(row.item.pendingKey, undefined);
});

test('the dynamic Show/Hide copy exists in both catalogs without brand or development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.tray.toggle',
    'concept.tray.show_default',
    'concept.tray.hide_default',
  ];
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV, `${locale} ${key}: ${catalog[key]}`);
    }
  }
  assert.equal(zh['concept.tray.show_default'], '显示默认面板');
  assert.equal(zh['concept.tray.hide_default'], '隐藏默认面板');
  assert.equal(en['concept.tray.show_default'], 'Show Default Tray');
  assert.equal(en['concept.tray.hide_default'], 'Hide Default Tray');
});
