// Round-13 BIM UI registry contracts: the view templates, opening tools and
// placement tables panels are wired to tray entries, ribbon rows and shell
// actions, their fixture entry is recorded, and every new key is translated in
// both catalogs with the exact copy the panels name.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';

const PANELS = [
  {
    id: 'bim.view_templates',
    kind: 'bimViewTemplates',
    titleKey: 'bim.viewtemplates.title',
    action: 'viewTemplates',
    icon: 'bimVisualStyle',
    tab: 'bim.manage',
    panel: 'bim.project_settings',
    large: true,
  },
  {
    id: 'bim.opening_tools',
    kind: 'bimOpeningTools',
    titleKey: 'bim.openingtools.title',
    action: 'openingTools',
    icon: 'bimOpening',
    tab: 'bim.architecture',
    panel: 'bim.model',
    large: undefined,
  },
  {
    id: 'bim.placement_tables',
    kind: 'bimPlacementTables',
    titleKey: 'bim.placement.tables.title',
    action: 'placementTables',
    icon: 'bimSchedule',
    tab: 'bim.analyze',
    panel: 'bim.schedules',
    large: undefined,
  },
];

const NEW_KEYS = {
  'bim.viewtemplates.title': { zh: '视图样板', en: 'View Templates' },
  'bim.viewtemplates.hint': {
    zh: '输入样板名称，保存当前视图设置或应用/删除已有样板。',
    en: 'Enter a template name to save the current view settings or apply/delete an existing template.',
  },
  'bim.viewtemplates.name': { zh: '样板名称', en: 'Template name' },
  'bim.viewtemplates.save': { zh: '保存样板', en: 'Save Template' },
  'bim.viewtemplates.apply': { zh: '应用样板', en: 'Apply Template' },
  'bim.viewtemplates.delete': { zh: '删除样板', en: 'Delete Template' },
  'bim.viewtemplates.empty': { zh: '暂无视图样板', en: 'No view templates' },
  'bim.viewtemplates.invalid': { zh: '请输入样板名称。', en: 'Enter a template name.' },
  'bim.openingtools.title': { zh: '洞口工具', en: 'Opening Tools' },
  'bim.openingtools.hint': {
    zh: '创建非矩形墙面洞口、楼板/屋顶洞口或自由洞口。',
    en: 'Create a non-rectangular wall opening, a floor/roof opening or a freestanding opening.',
  },
  'bim.openingtools.profile': { zh: '墙面洞口', en: 'Wall Opening Profile' },
  'bim.openingtools.slab': { zh: '楼板/屋顶洞口', en: 'Slab Opening Profile' },
  'bim.openingtools.free': { zh: '自由洞口', en: 'Freestanding Opening' },
  'bim.openingtools.offset': { zh: '偏移', en: 'Offset' },
  'bim.openingtools.x': { zh: 'X', en: 'X' },
  'bim.openingtools.y': { zh: 'Y', en: 'Y' },
  'bim.openingtools.z': { zh: 'Z', en: 'Z' },
  'bim.openingtools.width': { zh: '宽度', en: 'Width' },
  'bim.openingtools.height': { zh: '高度', en: 'Height' },
  'bim.openingtools.depth': { zh: '深度', en: 'Depth' },
  'bim.openingtools.sill': { zh: '窗台高', en: 'Sill' },
  'bim.openingtools.host': { zh: '宿主', en: 'Host' },
  'bim.openingtools.shape': { zh: '形状', en: 'Shape' },
  'bim.openingtools.apply': { zh: '应用', en: 'Apply' },
  'bim.openingtools.invalid': { zh: '请输入有效的数值与形状。', en: 'Enter valid numbers and shape.' },
  'bim.placement.tables.title': { zh: '放置表格', en: 'Place Table' },
  'bim.placement.tables.hint': {
    zh: '在模型空间放置独立明细表或图例表。',
    en: 'Place an independent schedule or legend table in model space.',
  },
  'bim.placement.tables.x': { zh: 'X', en: 'X' },
  'bim.placement.tables.y': { zh: 'Y', en: 'Y' },
  'bim.placement.tables.title_field': { zh: '标题（可选）', en: 'Title (optional)' },
  'bim.placement.tables.schedule': { zh: '放置明细表', en: 'Place Schedule' },
  'bim.placement.tables.legend': { zh: '放置图例', en: 'Place Legend' },
  'bim.placement.tables.invalid': { zh: '请输入有效的 X、Y 坐标。', en: 'Enter valid X and Y coordinates.' },
  'bim.placement.tables.title_invalid': { zh: '标题包含非法字符。', en: 'Title contains invalid characters.' },
  'bim.placement.tables.refresh_name': { zh: '明细表名称', en: 'Schedule name' },
  'bim.placement.tables.refresh': { zh: '刷新明细表', en: 'Refresh Schedule' },
  'bim.placement.tables.refresh_invalid': {
    zh: '请输入有效的明细表名称。',
    en: 'Enter a valid schedule name.',
  },
  'bim.placement.tables.legend_refresh_name': { zh: '图例名称', en: 'Legend name' },
  'bim.placement.tables.legend_refresh': { zh: '刷新图例', en: 'Refresh Legend' },
  'bim.placement.tables.legend_refresh_invalid': {
    zh: '请输入有效的图例名称。',
    en: 'Enter a valid legend name.',
  },
};

function rowInBimTabs(id) {
  for (const tab of BIM_RIBBON_TABS) {
    for (const panel of tab.panels) {
      const item = panel.items.find(entry => entry.id === id);
      if (item) return { tab, panel, item };
    }
  }
  return null;
}

test('the three new panels are tray entries with live bodies and focus actions', async () => {
  const registry = await readModule('domains/ui/registry.ts');
  const slots = await readModule('domains/ui/slots.ts');
  const body = await readModule('domains/ui/tray-body.tsx');
  for (const expected of PANELS) {
    const matches = BIM_TRAY.filter(panel => panel.id === expected.id);
    assert.equal(matches.length, 1, `${expected.id} tray panel appears once`);
    const panel = matches[0];
    assert.equal(panel.kind, expected.kind, `${expected.id} kind`);
    assert.equal(panel.titleKey, expected.titleKey, `${expected.id} titleKey`);
    assert.equal(panel.pendingKey, undefined, `${expected.id} is live, not pending`);
    assert.ok(registry.includes(`'${expected.kind}'`), `registry accepts ${expected.kind}`);
    assert.ok(slots.includes(`'${expected.kind}'`), `TrayPanelKind includes ${expected.kind}`);
    assert.match(body, new RegExp(`case '${expected.kind}': return <`), `${expected.kind} body case`);
    assert.equal(SHELL_ACTIONS[expected.action], expected.action, `${expected.action} shell action`);
    assert.equal(typeof PANEL_ACTIONS[expected.action], 'function', `${expected.action} panel action`);
    assert.equal(
      PANEL_ACTIONS[SHELL_ACTIONS[expected.action]],
      PANEL_ACTIONS[expected.action],
      `${expected.action} resolves through the action token`,
    );
    resetDomainStore();
    try {
      PANEL_ACTIONS[expected.action]();
      const snapshot = domainStoreSnapshot();
      assert.equal(snapshot.focusedPanel, expected.id, `${expected.action} focuses ${expected.id}`);
      assert.equal(snapshot.trayHidden, false, `${expected.action} reveals the tray`);
    } finally {
      resetDomainStore();
    }
  }
  for (const action of ['viewTemplates', 'openingTools', 'placementTables']) {
    assert.equal(Object.values(SHELL_ACTIONS).filter(value => value === action).length, 1);
  }
});

test('the three new ribbon rows sit in their existing panels and open the panels', () => {
  for (const expected of PANELS) {
    const found = rowInBimTabs(expected.id);
    assert.ok(found, `${expected.id} ribbon row`);
    assert.equal(found.tab.id, expected.tab, `${expected.id} tab`);
    assert.equal(found.panel.id, expected.panel, `${expected.id} panel`);
    assert.equal(found.item.labelKey, expected.titleKey, `${expected.id} labelKey`);
    assert.equal(found.item.icon, expected.icon, `${expected.id} icon`);
    assert.ok(found.item.icon.startsWith('bim'), `${expected.id} keeps a color glyph`);
    assert.equal(found.item.action, SHELL_ACTIONS[expected.action], `${expected.id} action`);
    assert.equal(found.item.command, undefined, `${expected.id} opens a panel, not a bare command`);
    assert.equal(found.item.pendingKey, undefined, `${expected.id} is live`);
    assert.equal(found.item.large, expected.large, `${expected.id} large flag`);
    assert.equal(
      BIM_RIBBON_TABS.flatMap(tab => tab.panels)
        .flatMap(panel => panel.items)
        .filter(item => item.id === expected.id).length,
      1,
      `${expected.id} row appears once`,
    );
  }
});

test('the fixture keeps the tray order and has no pending BIM tool', async () => {
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
  assert.deepEqual(fixture.tray, BIM_TRAY.map(panel => panel.id), 'fixture tray follows BIM_TRAY');
  for (const expected of PANELS) {
    assert.ok(fixture.tray.includes(expected.id), `${expected.id} in fixture tray`);
  }
});

test('the 40 new keys exist in both catalogs with the exact contracted copy', async () => {
  assert.equal(Object.keys(NEW_KEYS).length, 40, 'the round adds exactly 40 keys');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11511, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11511, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  const product = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
    assert.doesNotMatch(copy.zh, product, `zh-CN ${key} names no product`);
    assert.doesNotMatch(copy.en, product, `en ${key} names no product`);
  }
});

test('every new key used by the three panels and models resolves in both catalogs', async () => {
  const files = [
    'domains/bim/BimViewTemplates.tsx',
    'domains/bim/view-templates-model.ts',
    'domains/bim/BimOpeningTools.tsx',
    'domains/bim/opening-tools-model.ts',
    'domains/bim/BimPlacementTables.tsx',
    'domains/bim/placement-tables-model.ts',
  ];
  const referenced = new Set();
  for (const file of files) {
    const source = await readModule(file);
    for (const match of source.matchAll(/bim\.(?:viewtemplates|openingtools|placement\.tables)\.[a-z0-9_]+/g)) {
      referenced.add(match[0]);
    }
  }
  const titles = new Set(Object.keys(NEW_KEYS).filter(key => key.endsWith('.title')));
  const expected = new Set(Object.keys(NEW_KEYS).filter(key => !titles.has(key)));
  assert.deepEqual(
    [...referenced].sort(),
    [...expected].sort(),
    'the panels and models reference the 37 non-title new keys',
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of referenced) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0, `zh-CN ${key} is not empty`);
    assert.ok(en[key].length > 0, `en ${key} is not empty`);
  }
  for (const key of Object.keys(NEW_KEYS)) {
    assert.ok(key in zh && key in en, `${key} is declared in both catalogs`);
  }
});
