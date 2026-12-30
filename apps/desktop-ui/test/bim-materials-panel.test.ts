// Round-30 BIM materials browser contracts: the BIM domain exposes the shared
// Materials tray panel through its left dock and a Manage > Settings row. The
// panel reuses the existing `cad_materials` host read and the shared
// `MATERIAL`/`MATERIALS` command funnel, so no new command, IPC channel,
// catalog key or i18n key is added; the fixture tray follows BIM_TRAY in order.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import { registerDomainUi, resetDomainUi, uiLayoutFor } from '../src/domains/ui/registry.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

const DOC_STATUS = {
  documentLabel: 'untitled',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
};

setCommandCatalog(HOST_NAMES);

test('the BIM tray registers the shared materials panel after Families and the fixture follows', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.materials');
  assert.equal(matches.length, 1, 'bim.materials appears once in BIM_TRAY');
  const panel = matches[0];
  assert.equal(panel.kind, 'materials', 'the tray reuses the shared materials body');
  assert.equal(panel.titleKey, 'concept.panel.materials', 'the title reuses the existing panel key');
  assert.equal(panel.pendingKey, undefined, 'bim.materials is a live panel');

  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.families') < ids.indexOf('bim.materials'), 'materials follows families');
  assert.ok(ids.indexOf('bim.materials') < ids.indexOf('bim.link'), 'materials precedes link');
  assert.ok(ids.indexOf('bim.materials') < ids.indexOf('bim.instructor'), 'materials sits before instructor');

  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the tray dispatcher, slot union and UI registry accept the shared materials kind in BIM', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("case 'materials': return <MaterialsBody />;"), 'Body renders the shared MaterialsBody');
  const trayPanels = await readModule('domains/ui/tray-panels.tsx');
  assert.ok(trayPanels.includes("export { MaterialsBody } from '../concept/MaterialsPanel.tsx';"));

  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'materials'"), 'TrayPanelKind includes materials');
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'materials'"), 'registry accepts materials');

  resetDomainUi();
  try {
    registerDomainUi('bim', {
      tray: [{ id: 'bim.materials', titleKey: 'concept.panel.materials', kind: 'materials' }],
    });
    assert.deepEqual(
      uiLayoutFor('bim').tray?.map(entry => [entry.id, entry.kind]),
      [['bim.materials', 'materials']],
      'the registry accepts a materials-kind tray panel in the BIM domain',
    );
  } finally {
    resetDomainUi();
  }
});

test('the Manage > Settings materials row opens the tray panel through its unique action', () => {
  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  assert.ok(manage, 'the Manage tab is registered');
  const settings = manage.panels.find(panel => panel.id === 'bim.settings');
  assert.ok(settings, 'bim.manage > bim.settings exists');
  const matches = settings.items.filter(item => item.id === 'bim.materials');
  assert.equal(matches.length, 1, 'bim.materials appears once in Settings');
  const row = matches[0];
  assert.equal(row.labelKey, 'concept.panel.materials', 'the row reuses the existing panel label key');
  assert.equal(row.icon, 'bimMaterialTag', 'the row uses an existing BIM color glyph');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.materials, 'the row opens the panel');
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    BIM_RIBBON_TABS.flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .filter(item => item.id === 'bim.materials').length,
    1,
    'bim.materials ribbon row appears once',
  );

  assert.equal(SHELL_ACTIONS.materials, 'materials', 'materials action token');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'materials').length,
    1,
    'the materials action token is unique',
  );
  assert.equal(typeof PANEL_ACTIONS.materials, 'function', 'materials panel action');
  assert.equal(
    PANEL_ACTIONS[SHELL_ACTIONS.materials],
    PANEL_ACTIONS.materials,
    'materials resolves through the action token',
  );
  resetDomainStore();
  try {
    PANEL_ACTIONS[SHELL_ACTIONS.materials]();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.materials', 'materials focuses the BIM tray panel');
    assert.equal(snapshot.trayHidden, false, 'materials shows the tray');
  } finally {
    resetDomainStore();
  }
});

test('the materials row icon and both panel title keys resolve without new catalog keys', async () => {
  const icons = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(icons);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  assert.match(map[1], /\n  bimMaterialTag:/, 'bimMaterialTag resolves in the icon map');
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.equal(
      typeof catalog['concept.panel.materials'],
      'string',
      `${locale} carries the existing concept.panel.materials title`,
    );
    assert.ok(catalog['concept.panel.materials'].length > 0, `${locale} panel title is not empty`);
  }
});

test('the shared MaterialsBody depends only on shared shell state, cad_materials and existing keys', async () => {
  const panel = await readModule('domains/concept/MaterialsPanel.tsx');
  assert.ok(panel.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(panel.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(panel.includes("import { openMaterialsBrowser } from '../../chrome/surfaces.ts';"));
  assert.ok(panel.includes('readMaterials(invoke)'), 'document rows come from the shared cad_materials read');
  assert.ok(panel.includes('shell.status?.documentLabel'), 'the panel watches the host status document');
  assert.ok(panel.includes("shell.canCommand('MATERIAL')"), 'material edits use the shared MATERIAL command');
  assert.ok(panel.includes("shell.canCommand('MATERIALS')"), 'the report uses the shared MATERIALS command');
  assert.ok(panel.includes("shell.runCommand('MATERIALS')"));
  assert.equal(panel.includes('cad_command'), false, 'writes stay on the shared shell.runCommand funnel');
  assert.equal(/cad_set_|fetch\(/.test(panel), false, 'no private IPC or network path');
  assert.equal(
    /from ['"][^'"]*(?:domains\/store|concept-store|concept\/store)/.test(panel),
    false,
    'the body imports no concept store',
  );
  assert.equal(
    /localStorage|sessionStorage/.test(panel.replace(/\/\*[\s\S]*?\*\//g, '')),
    false,
    'the body keeps no document rows in local storage',
  );

  const materials = await readModule('domains/concept/materials.ts');
  assert.ok(materials.includes("export const MATERIALS_COMMAND = 'cad_materials';"));
  assert.ok(materials.includes('await invoke(MATERIALS_COMMAND)'));
  assert.equal(materials.includes('cad_command'), false, 'the read module only calls the cad_materials read');

  for (const file of [
    'domains/concept/MaterialsPanel.tsx',
    'domains/concept/MaterialsPanelHeader.tsx',
    'domains/concept/MaterialsPanelTabs.tsx',
    'domains/concept/MaterialsPanelNotice.tsx',
    'domains/concept/MaterialsPanelActions.tsx',
    'domains/concept/MaterialsPanelModeMenu.tsx',
    'domains/concept/MaterialsPanelEdit.tsx',
    'domains/concept/MaterialsGallery.tsx',
    'domains/concept/MaterialsPreview.tsx',
    'domains/concept/MaterialsSearch.tsx',
  ]) {
    const source = await readModule(file);
    assert.equal(
      /from ['"][^'"]*domains\/store/.test(source),
      false,
      `${file}: must not import the concept store`,
    );
    assert.equal(/cad_command|cad_set_/.test(source), false, `${file}: no private IPC channel`);
  }

  // The panel's labels already exist in both catalogs (the row and the tray
  // reuse `concept.panel.materials`; the rest use the existing concept.materials
  // keys), so the BIM wiring adds no i18n key.
  const used = new Set();
  for (const file of [
    'domains/concept/MaterialsPanel.tsx',
    'domains/concept/MaterialsPanelHeader.tsx',
    'domains/concept/MaterialsPanelTabs.tsx',
    'domains/concept/MaterialsPanelNotice.tsx',
    'domains/concept/MaterialsPanelActions.tsx',
    'domains/concept/MaterialsPanelModeMenu.tsx',
    'domains/concept/MaterialsPanelEdit.tsx',
    'domains/concept/MaterialsGallery.tsx',
    'domains/concept/MaterialsPreview.tsx',
    'domains/concept/MaterialsSearch.tsx',
    'domains/concept/materials-panel.ts',
  ]) {
    const source = await readModule(file);
    for (const match of source.matchAll(/'(concept\.(?:materials|panel\.materials)[A-Za-z0-9_.]*)'/g)) {
      used.add(match[1]);
    }
  }
  // Only the static key literals are listed here; the templated source/mode/
  // unavailable-field keys resolve through existing code tables in
  // `materials-panel.ts` and are already covered by the concept materials tests.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of used) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
});

test('browsing and editing ride shared commands admitted from BIM', () => {
  for (const line of [
    'MATERIAL "Red" RENAME "Dark Red"',
    'MATERIAL "Dark Red" COLOR 10 20 30',
    'MATERIAL "Dark Red" TRANSPARENCY 0.5',
    'MATERIAL "Red" TEXTURE NONE',
    'MATERIAL "Red" DELETE',
    'MATERIAL "Material 2" NEW 217 217 217',
    'MATERIAL "Glass" COPY "Glass Copy 2"',
    'MATERIALS',
  ]) {
    const command = line.split(' ')[0];
    assert.equal(
      commandOwnerDomains(command).includes('concept'),
      false,
      `${command} is a shared-base command`,
    );
    assert.equal(commandAllowedInDomain(command, 'bim'), true, `${command} is admitted in BIM`);
    const admission = admitCommandText(line, { status: DOC_STATUS, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.reasonKey, null, line);
  }
});
