// View > Interface GRID and UCSICON checked states (round 137).
//
// The concept View menu shows real checkmarks on two rows whose state is a host
// fact (`cad_status.gridEnabled` and `cad_status.ucs.iconVisible`). This suite
// locks the row data (the existing GRID/UCS commands, no new action or
// pending), the pure resolver's honesty (known false is unchecked, missing or
// non-boolean is `undefined` rather than a fabricated check), the combination
// with the Default Tray resolver, the concept-only wiring of the menubar, and
// the absence of local mirrors or new IPC.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import {
  conceptMenuChecked,
  conceptViewMenuChecked,
} from '../src/domains/concept/view-menu-state.ts';
import {
  conceptTrayMenuChecked,
  conceptTrayMenuItemId,
} from '../src/domains/concept/tray-menu.ts';
import {
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
} from '../src/domains/concept/tray-layout.ts';
import { resetDomainStore, setTrayHidden, trayHidden } from '../src/domains/store.ts';

function viewPanel() {
  const view = CONCEPT_MENUS.find(tab => tab.id === 'view');
  assert.ok(view, 'the View menu must exist');
  const panel = view.panels.find(entry => entry.id === 'concept.view.interface');
  assert.ok(panel, 'the View Interface panel must exist');
  return panel;
}

function interfaceRow(id) {
  const row = viewPanel().items.find(entry => entry.id === id);
  assert.ok(row, `the View Interface ${id} row must exist`);
  return row;
}

test('GRID and UCSICON stay real commands with unchanged labels and no new action', () => {
  const panel = viewPanel();
  assert.deepEqual(panel.items.map(item => item.id), ['TOOLBAR', 'GRID', 'UCSICON']);

  const grid = interfaceRow('GRID');
  assert.equal(grid.labelKey, 'overlay.grid');
  assert.equal(grid.icon, 'grid');
  assert.equal(grid.command, 'GRID');
  assert.equal(grid.action, undefined, 'GRID stays the real router command');
  assert.equal(grid.pendingKey, undefined);
  assert.equal(grid.standardView, undefined);

  const ucs = interfaceRow('UCSICON');
  assert.equal(ucs.labelKey, 'draw.kind.ucs');
  assert.equal(ucs.icon, 'axes');
  assert.equal(ucs.command, 'UCS');
  assert.equal(ucs.action, undefined, 'UCSICON stays the real router command');
  assert.equal(ucs.pendingKey, undefined);
  assert.equal(ucs.standardView, undefined);
});

test('the GRID check reads the live gridEnabled boolean and never fabricates one', () => {
  const grid = interfaceRow('GRID');
  assert.equal(conceptViewMenuChecked(grid, { gridEnabled: true }), true);
  assert.equal(conceptViewMenuChecked(grid, { gridEnabled: false }), false, 'a known false is an unchecked box');
  assert.equal(conceptViewMenuChecked(grid, { gridEnabled: false, documentLabel: null }), false);
  assert.equal(conceptViewMenuChecked(grid, {}), undefined, 'a missing field stays a plain menuitem');
  assert.equal(conceptViewMenuChecked(grid, { gridEnabled: null }), undefined);
  assert.equal(conceptViewMenuChecked(grid, { gridEnabled: 'true' }), undefined, 'only a real boolean counts');
  assert.equal(conceptViewMenuChecked(grid, null), undefined, 'no status yet is not a fake check');
  assert.equal(conceptViewMenuChecked(grid, undefined), undefined);
});

test('the UCSICON check reads the real UCS icon visibility field', () => {
  const ucs = interfaceRow('UCSICON');
  assert.equal(conceptViewMenuChecked(ucs, { ucs: { iconVisible: true } }), true);
  assert.equal(conceptViewMenuChecked(ucs, { ucs: { iconVisible: false } }), false);
  assert.equal(conceptViewMenuChecked(ucs, {}), undefined, 'no UCS block (no drawing or older host) stays neutral');
  assert.equal(conceptViewMenuChecked(ucs, { ucs: null }), undefined);
  assert.equal(conceptViewMenuChecked(ucs, { ucs: {} }), undefined);
  assert.equal(conceptViewMenuChecked(ucs, { ucs: { iconVisible: 'yes' } }), undefined);
  assert.equal(conceptViewMenuChecked(ucs, null), undefined);
});

test('every other View row stays a plain menuitem', () => {
  const status = { gridEnabled: true, ucs: { iconVisible: true } };
  assert.equal(conceptViewMenuChecked(interfaceRow('TOOLBAR'), status), undefined);
  assert.equal(
    conceptViewMenuChecked(interfaceRow('UCSICON'), { gridEnabled: true }),
    undefined,
    'a GRID-only status cannot make UCSICON checked',
  );
  // A non-checkable row with another command never borrows the two rows' state.
  assert.equal(
    conceptViewMenuChecked({ id: 'SECTIONPLANE ON', labelKey: 'concept.tool.section_plane_on', icon: 'eye', command: 'SECTIONPLANE ON' }, status),
    undefined,
  );
});

test('the combined resolver keeps the Default Tray store checks and adds the View ones', () => {
  resetConceptTrayPanels();
  resetDomainStore();
  try {
    const windowTab = CONCEPT_MENUS.find(tab => tab.id === 'window');
    const defaultTray = windowTab.panels.find(entry => entry.id === 'concept.window.default_tray');
    assert.ok(defaultTray);
    const showHide = defaultTray.items[0];
    const materials = defaultTray.items.find(row => row.id === conceptTrayMenuItemId('concept.materials'));
    assert.ok(materials);

    assert.equal(conceptTrayMenuChecked(showHide), true);
    assert.equal(conceptMenuChecked(showHide, { gridEnabled: true }), true);
    setTrayHidden(true);
    assert.equal(trayHidden(), true);
    assert.equal(conceptMenuChecked(showHide, { gridEnabled: true }), false, 'tray state still drives its row');
    setTrayHidden(false);

    setConceptTrayPanelVisible('concept.materials', false);
    assert.equal(conceptTrayMenuChecked(materials), false);
    assert.equal(conceptMenuChecked(materials, { gridEnabled: true }), false);
    setConceptTrayPanelVisible('concept.materials', true);
    assert.equal(conceptMenuChecked(materials, null), true, 'tray rows resolve without any host status');

    const grid = interfaceRow('GRID');
    const ucs = interfaceRow('UCSICON');
    assert.equal(conceptMenuChecked(grid, { gridEnabled: true }), true);
    assert.equal(conceptMenuChecked(grid, { gridEnabled: false }), false);
    assert.equal(conceptMenuChecked(ucs, { ucs: { iconVisible: false } }), false);
    assert.equal(conceptMenuChecked(grid, null), undefined);
    assert.equal(conceptMenuChecked(interfaceRow('TOOLBAR'), { gridEnabled: true }), undefined);
  } finally {
    resetConceptTrayPanels();
    resetDomainStore();
  }
});

test('only the concept menubar passes the status-backed resolver and keeps no local mirror', async () => {
  const source = await readModule('domains/ui/DomainMenuBar.tsx');
  assert.ok(source.includes("import { conceptMenuChecked } from '../concept/view-menu-state.ts';"));
  assert.match(
    source,
    /const conceptChecked = domain === 'concept'\s*\?\s*\(item: RibbonItem\) => conceptMenuChecked\(item, shell\.status\)\s*:\s*undefined;/,
  );
  assert.ok(source.includes('menuChecked={conceptChecked}'));
  assert.ok(source.includes('menuShortcut={domain === \'concept\' ? conceptMenuShortcut(overrides) : undefined}'));
  assert.ok(source.includes('menuLabel={domain === \'concept\' ? conceptTrayMenuLabel(t) : undefined}'));
  assert.doesNotMatch(source, /useState|useReducer/, 'checked state is never a local mirror');
  assert.doesNotMatch(source, /invoke\(|cad_command|@tauri-apps/);
  assert.doesNotMatch(source, /canCommand\(/, 'the wrapper must not re-derive admission');

  // The default AutoCAD ribbon passes no checked resolver at all.
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.match(ribbon, /<RibbonMenuBar tabs=\{tabs\} onMenuOpenChange=\{setMenubarOpen\} \/>/);
  assert.doesNotMatch(ribbon, /menuChecked/);
});

test('the shared renderer passes the resolved boolean through to role and aria-checked', async () => {
  const bar = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(bar.includes('readonly menuChecked?: (item: RibbonItem) => boolean | undefined;'));
  assert.ok(bar.includes('levelViews(shell, tabs, state.tab, state.path, menuChecked, menuShortcut, menuLabel)'));
  assert.ok(bar.includes('itemView(shell, row, depth + 1, position, false, menuChecked, menuShortcut, menuLabel)'));

  const views = await readModule('components/ribbon-menu-views.ts');
  assert.ok(views.includes('const checked = menuChecked?.(row.item);'));
  assert.ok(views.includes('...(checked === undefined ? {} : { checked }),'));

  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes("role={view.checked === undefined ? 'menuitem' : 'menuitemcheckbox'}"));
  assert.ok(surface.includes('aria-checked={view.checked === undefined ? undefined : view.checked}'));
  assert.ok(surface.includes("view.checked === undefined ? '' : 'has-check',"));
});

test('the View check helper only reads the status and adds no state, command or IPC', async () => {
  const helper = await readModule('domains/concept/view-menu-state.ts');
  assert.ok(helper.includes('status?.gridEnabled'));
  assert.ok(helper.includes('status?.ucs'));
  assert.ok(helper.includes('iconVisible'));
  assert.ok(helper.includes('export function conceptViewMenuChecked('));
  assert.ok(helper.includes('export function conceptMenuChecked('));
  assert.ok(helper.includes('conceptTrayMenuChecked(item)'));
  assert.doesNotMatch(helper, /useState|useReducer|localStorage|sessionStorage/);
  assert.doesNotMatch(helper, /invoke\(|runCommand\(|cad_command|cad_set_|@tauri-apps/);
  assert.doesNotMatch(helper, /SHELL_ACTIONS|PANEL_ACTIONS|dispatch/i, 'the resolver never dispatches a command');
});

test('the Grid/UCS row copy exists in both catalogs without brand or development wording', async () => {
  const keys = ['overlay.grid', 'draw.kind.ucs', 'concept.section.interface', 'concept.menu.view'];
  const brandOrDev = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], brandOrDev, `${locale} ${key}: ${catalog[key]}`);
    }
  }
  assert.equal((await readCatalog('zh-CN'))['overlay.grid'], '网格');
  assert.equal((await readCatalog('en'))['overlay.grid'], 'Grid');
  assert.equal((await readCatalog('zh-CN'))['draw.kind.ucs'], '用户坐标系（UCS）');
  assert.equal((await readCatalog('en'))['draw.kind.ucs'], 'User coordinate system (UCS)');
});
