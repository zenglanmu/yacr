// Window > Default Tray submenu (round 126).
//
// The official menu exposes Show/Hide Tray plus one checkable row per tray
// panel. This suite locks the data (the row list is `CONCEPT_TRAY`'s own
// order), the wiring (every panel row resolves to a real chrome-local store
// transition), the checked resolver (it reads the live stores, and a floating
// panel still counts as visible), and the shared renderer's opt-in checkbox
// contract (other domains and the default AutoCAD menu keep `menuitem`).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptTrayMenuItemId,
  conceptTrayMenuChecked,
  conceptTrayPanelAction,
} from '../src/domains/concept/tray-menu.ts';
import {
  conceptTrayLayoutSnapshot,
  floatConceptTrayPanel,
  isConceptTrayPanelVisible,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
} from '../src/domains/concept/tray-layout.ts';
import { resetDomainStore, setTrayHidden, trayHidden } from '../src/domains/store.ts';
import { ribbonMenuEntriesFor } from '../src/ribbon/ribbon-menu.ts';
import { CONCEPT_TRAY_PANEL_ACTION_PREFIX, SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

const TRAY_ROW_IDS = [
  'TRAY_ENTITY_INFO', 'TRAY_MATERIALS', 'TRAY_COMPONENTS', 'TRAY_STYLES', 'TRAY_TAGS',
  'TRAY_SCENES', 'TRAY_SHADOWS', 'TRAY_FOG', 'TRAY_MATCH_PHOTO', 'TRAY_MAKE2D',
  'TRAY_SOFTEN_EDGES', 'TRAY_OVERLAYS', 'TRAY_INSTRUCTOR', 'TRAY_OUTLINER',
];

function windowTab() {
  const tab = CONCEPT_MENUS.find(entry => entry.id === 'window');
  assert.ok(tab, 'the Window menu must exist');
  return tab;
}

function defaultTrayPanel() {
  const panel = windowTab().panels.find(entry => entry.id === 'concept.window.default_tray');
  assert.ok(panel, 'the Window Default Tray submenu panel must exist');
  return panel;
}

function trayRows() {
  return [...defaultTrayPanel().items];
}

test('Window > Default Tray is a real submenu parent in the official order', () => {
  const tab = windowTab();
  assert.deepEqual(tab.panels.slice(0, 2).map(panel => panel.id), [
    'concept.window.default_tray',
    'concept.window.trays',
  ]);

  const panel = defaultTrayPanel();
  assert.equal(panel.titleKey, 'concept.tool.default_tray');
  assert.equal(panel.items.length, 1 + CONCEPT_TRAY.length, 'Show/Hide Tray plus every tray panel');

  const entries = ribbonMenuEntriesFor(tab, true);
  const entry = entries.find(candidate => candidate.id === 'concept.window.default_tray');
  assert.ok(entry, 'the Default Tray panel must project to a menu entry');
  assert.equal(entry.kind, 'panel', 'fifteen rows must render as a submenu parent, not an inline section');
  assert.equal(entry.caption, false, 'a submenu row never prints a section caption');
  assert.deepEqual(entry.rows.map(row => row.id), ['DEFAULTTRAY', ...TRAY_ROW_IDS]);
  assert.deepEqual(entry.rows.map(row => row.item.labelKey), [
    'concept.tray.toggle',
    ...CONCEPT_TRAY.map(conceptPanel => conceptPanel.titleKey),
  ]);
  assert.deepEqual(
    entry.rows.slice(1).map(row => row.item.action),
    CONCEPT_TRAY.map(conceptPanel => conceptTrayPanelAction(conceptPanel.id)),
  );
  assert.deepEqual(entry.rows.slice(1).map(row => row.id), CONCEPT_TRAY.map(conceptPanel => conceptTrayMenuItemId(conceptPanel.id)));
});

test('Show/Hide Tray and every panel row are real actions wired to the live stores', () => {
  resetConceptTrayPanels();
  resetDomainStore();
  try {
    const rows = trayRows();
    const showHide = rows[0];
    assert.equal(showHide.id, 'DEFAULTTRAY');
    assert.equal(showHide.labelKey, 'concept.tray.toggle');
    assert.equal(showHide.action, SHELL_ACTIONS.domainTray);
    assert.equal(showHide.pendingKey, undefined);
    assert.equal(showHide.command, undefined);
    assert.equal(typeof PANEL_ACTIONS[showHide.action], 'function', 'the Show/Hide row resolves in the shell action table');

    const before = trayHidden();
    PANEL_ACTIONS[showHide.action]();
    assert.equal(trayHidden(), !before, 'the Show/Hide row flips the real tray visibility store');
    PANEL_ACTIONS[showHide.action]();
    assert.equal(trayHidden(), before);

    rows.slice(1).forEach((row, index) => {
      const panel = CONCEPT_TRAY[index];
      assert.ok(panel, `unexpected extra Default Tray row ${row.id}`);
      assert.equal(row.id, conceptTrayMenuItemId(panel.id));
      assert.equal(row.labelKey, panel.titleKey, `${row.id} must use the tray panel title`);
      assert.equal(row.action, conceptTrayPanelAction(panel.id));
      assert.ok(row.action.startsWith(CONCEPT_TRAY_PANEL_ACTION_PREFIX));
      assert.equal(row.command, undefined);
      assert.equal(row.standardView, undefined);
      assert.equal(row.pendingKey, undefined);
      assert.equal(typeof PANEL_ACTIONS[row.action], 'function', `${row.action} must be a real action`);

      assert.equal(isConceptTrayPanelVisible(panel.id), true);
      PANEL_ACTIONS[row.action]();
      assert.equal(isConceptTrayPanelVisible(panel.id), false, `${row.action} must hide ${panel.id}`);
      assert.deepEqual(conceptTrayLayoutSnapshot().hidden, [panel.id]);
      PANEL_ACTIONS[row.action]();
      assert.equal(isConceptTrayPanelVisible(panel.id), true, `${row.action} must restore ${panel.id}`);
      assert.deepEqual(conceptTrayLayoutSnapshot().hidden, []);
    });

    // Every panel row and only those panels gets an action entry: the menu list
    // and the tray's panel list cannot drift.
    const trayActions = Object.keys(PANEL_ACTIONS).filter(key => key.startsWith(CONCEPT_TRAY_PANEL_ACTION_PREFIX));
    assert.deepEqual(
      trayActions,
      CONCEPT_TRAY.map(panel => conceptTrayPanelAction(panel.id)),
      'one real action per tray panel, in CONCEPT_TRAY order',
    );
  } finally {
    resetConceptTrayPanels();
    resetDomainStore();
  }
});

test('checked state follows the live stores and a floating panel still counts as visible', () => {
  resetConceptTrayPanels();
  resetDomainStore();
  try {
    const rows = trayRows();
    const showHide = rows[0];
    const materials = rows.find(row => row.id === conceptTrayMenuItemId('concept.materials'));
    const preferences = windowTab().panels
      .find(panel => panel.id === 'concept.window.preferences')?.items[0];
    assert.ok(materials, 'the Materials row must exist');
    assert.ok(preferences, 'a non-tray Window row must exist');

    assert.equal(conceptTrayMenuChecked(showHide), true, 'Show/Hide Tray is checked while the tray is shown');
    setTrayHidden(true);
    assert.equal(conceptTrayMenuChecked(showHide), false, 'hiding the tray clears the Show/Hide check');
    setTrayHidden(false);
    assert.equal(conceptTrayMenuChecked(showHide), true);

    assert.equal(conceptTrayMenuChecked(materials), true);
    floatConceptTrayPanel('concept.materials', { x: 40, y: 60 });
    assert.deepEqual(conceptTrayLayoutSnapshot().floating, ['concept.materials']);
    assert.equal(conceptTrayMenuChecked(materials), true, 'a floating panel still counts as visible');

    setConceptTrayPanelVisible('concept.materials', false);
    assert.equal(conceptTrayMenuChecked(materials), false, 'the resolver reads the hidden store, not a mirror');
    assert.deepEqual(conceptTrayLayoutSnapshot().floating, [], 'hiding closes the floating window');

    PANEL_ACTIONS[materials.action]();
    assert.equal(conceptTrayMenuChecked(materials), true, 'the real restore action updates the resolver');

    assert.equal(conceptTrayMenuChecked(preferences), undefined, 'non-tray menu rows stay plain menuitems');
    assert.equal(
      conceptTrayMenuChecked({ id: 'PLAIN', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' }),
      undefined,
    );
    // An action that merely looks like the prefix for an unknown panel is not
    // turned into a fake checkbox row.
    assert.equal(
      conceptTrayMenuChecked({
        id: 'UNKNOWN',
        labelKey: 'draw.kind.line',
        icon: 'line',
        action: `${CONCEPT_TRAY_PANEL_ACTION_PREFIX}concept.not_a_panel`,
      }),
      undefined,
    );
  } finally {
    resetConceptTrayPanels();
    resetDomainStore();
  }
});

test('Manage Trays and New Tray stay after the Default Tray submenu as live rows', () => {
  const entries = ribbonMenuEntriesFor(windowTab(), true);
  assert.deepEqual(entries.slice(0, 2).map(entry => entry.id), [
    'concept.window.default_tray',
    'concept.window.trays',
  ]);
  const traysEntry = entries[1];
  assert.equal(traysEntry.kind, 'section');
  assert.deepEqual(traysEntry.rows.map(row => row.id), ['MANAGETRAYS', 'NEWTRAY']);
  assert.equal(traysEntry.rows[0].item.action, SHELL_ACTIONS.conceptManageTrays);
  assert.equal(traysEntry.rows[0].item.pendingKey, undefined);
  assert.equal(traysEntry.rows[1].item.action, SHELL_ACTIONS.conceptNewTray);
  assert.equal(traysEntry.rows[1].item.pendingKey, undefined);
  assert.equal(traysEntry.rows[1].item.command, undefined);
  assert.equal(typeof PANEL_ACTIONS[SHELL_ACTIONS.conceptNewTray], 'function');
});

test('the shared renderer treats checks as opt-in and keeps other rows as menuitem', async () => {
  const bar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(bar.includes('readonly menuChecked?: (item: RibbonItem) => boolean | undefined;'));
  assert.ok(bar.includes('levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('tabViews(shell, ribbonMenuEntriesFor(tab, shell.palettesAvailable), 0, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('[state, shell, t, menuChecked, menuShortcut, menuLabel]'));
  // The default AutoCAD ribbon does not pass a resolver at all.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.match(ribbon, /<RibbonMenuBar tabs=\{tabs\} onMenuOpenChange=\{setMenubarOpen\} \/>/);

  const views = await readModule('components/ribbon-menu-views.ts');
  assert.ok(views.includes('const checked = menuChecked?.(row.item);'));
  assert.ok(views.includes('...(checked === undefined ? {} : { checked }),'));
  assert.ok(views.includes('readonly checked?: boolean;'));

  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes("role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(surface.includes('aria-checked={view.checked === undefined ? undefined : view.checked}'));
  assert.ok(surface.includes("view.checked === undefined ? '' : 'has-check',"));
  assert.ok(surface.includes('<span className="ribbon-menu__check" aria-hidden="true">{view.checked ? \'✓\' : \'\'}</span>'));

  const css = await readCss();
  assert.match(css, /\.ribbon-menu__check\s*\{[^}]*width:\s*15px[^}]*\}/);
  assert.match(css, /\.ribbon-menu__check\s*\{[^}]*justify-content:\s*center/);
});

test('the concept menubar subscribes to the live stores and passes the checked resolver', async () => {
  const source = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.ok(source.includes('useSyncExternalStore('));
  assert.ok(source.includes('subscribeDomainStore'));
  assert.ok(source.includes('domainStoreSnapshot'));
  assert.ok(source.includes('subscribeConceptTrayLayout'));
  assert.ok(source.includes('conceptTrayLayoutSnapshot'));
  assert.ok(source.includes("menuChecked={domain === 'mechanical' ? mechanicalMenuChecked : conceptChecked}"));
  assert.ok(source.includes('conceptMenuChecked(item, shell.status)'));
  assert.ok(source.includes("domain === 'concept'"));
  assert.ok(source.includes('<RibbonMenuBar'));
  assert.doesNotMatch(source, /canCommand\(/, 'the wrapper must not re-derive admission');
  assert.doesNotMatch(source, /useState|useReducer/, 'checked state is never a local mirror');
});

test('the Default Tray submenu copy is user-facing in both catalogs', async () => {
  const keys = [
    'concept.tool.default_tray',
    'concept.tray.toggle',
    ...CONCEPT_TRAY.map(panel => panel.titleKey),
  ];
  const brandOrDev = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], brandOrDev, `${locale} ${key}: ${catalog[key]}`);
    }
  }
  assert.equal((await readCatalog('zh-CN'))['concept.tray.toggle'], '显示/隐藏默认面板');
  assert.equal((await readCatalog('en'))['concept.tray.toggle'], 'Show/Hide Tray');
});
