// Drawing-tab Section View / Detail View buttons (round 289).
//
// The Drawing tab's Views panel now owns two real tool rows that open the
// pre-existing Section and Detail tray panels. The rows carry shell actions
// (never value-less commands); the panels keep their own coordinate/scale
// inputs and dispatch the real `SECTIONVIEW`/`DETAILVIEW` lines. This suite
// pins the exact row order and fields, the shell/panel action tokens, the tray
// panel kinds, the Help Center first occurrences and the unchanged panel
// command funnels.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';
import {
  currentModelViewTool,
  resetModelViewToolStore,
} from '../src/domains/drawing/model-view-tool.ts';

const DRAWING_VIEW_ROW_IDS = [
  'mechanical.make_drawing',
  'mechanical.new_sheet',
  'mechanical.projected_view',
  'mechanical.projected_right',
  'mechanical.projected_left',
  'mechanical.projected_back',
  'mechanical.projected_bottom',
  'mechanical.projected_iso',
  'mechanical.standard_3_view',
  'mechanical.section_view',
  'mechanical.detail_view',
  'mechanical.model_view_base',
  'mechanical.model_view_proj',
  'mechanical.model_view_update',
  'mechanical.model_view_detail',
  'mechanical.model_view_section',
  'mechanical.view_palette',
  'mechanical.vports',
];

function drawingViewsPanel() {
  const tab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === 'mechanical.drawing');
  assert.ok(tab, 'the Drawing tab exists');
  const panel = tab.panels.find(entry => entry.id === 'mechanical.drawing.views');
  assert.ok(panel, 'the Drawing Views panel exists');
  return panel;
}

test('the Drawing Views panel carries the Section View and Detail View action rows', () => {
  const panel = drawingViewsPanel();
  assert.deepEqual(
    panel.items.map(item => item.id),
    DRAWING_VIEW_ROW_IDS,
    'Section View and Detail View sit after the standard three-view row and before View Palette',
  );
  assert.equal(panel.items.length, 18, 'the Drawing Views panel has eighteen rows');
  const ids = panel.items.map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'the Drawing row ids are unique');

  const section = panel.items.find(item => item.id === 'mechanical.section_view');
  assert.ok(section, 'the Section View row exists');
  assert.equal(section.labelKey, 'draw.kind.sectionview');
  assert.equal(section.icon, 'cut');
  assert.equal(section.action, SHELL_ACTIONS.drawingSection);
  assert.equal(section.command, undefined, 'the Section panel owns the typed SECTIONVIEW line');
  assert.equal(section.pendingKey, undefined, 'the row is a real tool, not pending');

  const detail = panel.items.find(item => item.id === 'mechanical.detail_view');
  assert.ok(detail, 'the Detail View row exists');
  assert.equal(detail.labelKey, 'draw.kind.detailview');
  assert.equal(detail.icon, 'zoomIn');
  assert.equal(detail.action, SHELL_ACTIONS.drawingDetail);
  assert.equal(detail.command, undefined, 'the Detail panel owns the typed DETAILVIEW line');
  assert.equal(detail.pendingKey, undefined, 'the row is a real tool, not pending');

  const viewPalette = panel.items.find(item => item.id === 'mechanical.view_palette');
  assert.ok(viewPalette, 'the View Palette row stays');
  assert.equal(viewPalette.action, SHELL_ACTIONS.viewPalette);
});

// Round 63: the five model-document view rows open the Model Views panel,
// each asking it to show only its own tool section.
test('the Drawing Views panel carries the five model-document view action rows', () => {
  const items = drawingViewsPanel().items;
  const expected = [
    ['mechanical.model_view_base', 'drawingViewBase', 'draw.kind.viewbase', 'view', 'base'],
    ['mechanical.model_view_proj', 'drawingViewProj', 'draw.kind.viewproj', 'viewFront', 'proj'],
    ['mechanical.model_view_update', 'drawingViewUpdate', 'draw.kind.viewupdate', 'refresh', 'update'],
    ['mechanical.model_view_detail', 'drawingViewDetail', 'draw.kind.viewdetail', 'zoomIn', 'detail'],
    ['mechanical.model_view_section', 'drawingViewSection', 'draw.kind.viewsection', 'cut', 'section'],
  ] as const;
  for (const [id, token, labelKey, icon, tool] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.labelKey, labelKey, id);
    assert.equal(item.icon, icon, id);
    assert.equal(item.action, SHELL_ACTIONS[token], `${id} carries its own shell action`);
    assert.equal(item.command, undefined, `${id} opens the panel instead of firing a value-less command`);
    assert.equal(item.hintKey, `${labelKey}.hint`, `${id} carries the command hint`);
    assert.equal(item.pendingKey, undefined, `${id} is a real tool, not pending`);
    resetDomainStore();
    PANEL_ACTIONS[token as keyof typeof PANEL_ACTIONS]();
    assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.model_views', id);
    assert.equal(domainStoreSnapshot().trayHidden, false, id);
    assert.equal(currentModelViewTool(), tool, `${id} requests its own tool section`);
    resetDomainStore();
    resetModelViewToolStore();
  }
  for (const [id, token] of expected) {
    assert.equal(SHELL_ACTIONS[token], token, id);
    assert.equal(typeof PANEL_ACTIONS[token], 'function', id);
  }
  const tray = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.model_views');
  assert.ok(tray, 'the Model Views tray panel exists');
  assert.equal(tray.kind, 'drawingModelViews');
  assert.equal(tray.titleKey, 'drawing.panel.model_views');
});

test('SHELL_ACTIONS and PANEL_ACTIONS wire both drawing panels', () => {
  assert.equal(SHELL_ACTIONS.drawingSection, 'drawingSection');
  assert.equal(SHELL_ACTIONS.drawingDetail, 'drawingDetail');
  assert.equal(typeof PANEL_ACTIONS.drawingSection, 'function');
  assert.equal(typeof PANEL_ACTIONS.drawingDetail, 'function');

  resetDomainStore();
  PANEL_ACTIONS.drawingSection();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.section_panel');
  assert.equal(domainStoreSnapshot().trayHidden, false);

  resetDomainStore();
  PANEL_ACTIONS.drawingDetail();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.detail_panel');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the mechanical tray keeps the existing Section and Detail panel rows', () => {
  const section = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.section_panel');
  assert.ok(section, 'the Section tray panel exists');
  assert.equal(section.kind, 'drawingSection');
  assert.equal(section.titleKey, 'drawing.panel.section');
  const detail = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.detail_panel');
  assert.ok(detail, 'the Detail tray panel exists');
  assert.equal(detail.kind, 'drawingDetail');
  assert.equal(detail.titleKey, 'drawing.panel.detail');
});

test('Help Center first occurrences are the two Drawing tab action rows', async () => {
  const section = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingSection);
  assert.ok(section, 'drawingSection is a Help action row');
  assert.equal(section.id, 'mechanical.section_view');
  assert.equal(section.category, 'mechanical.tab.drawing');
  assert.equal(section.labelKey, 'draw.kind.sectionview');
  assert.equal(section.icon, 'cut');
  assert.equal(section.hintKey, 'draw.kind.sectionview.hint');

  const detail = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingDetail);
  assert.ok(detail, 'drawingDetail is a Help action row');
  assert.equal(detail.id, 'mechanical.detail_view');
  assert.equal(detail.category, 'mechanical.tab.drawing');
  assert.equal(detail.labelKey, 'draw.kind.detailview');
  assert.equal(detail.icon, 'zoomIn');
  assert.equal(detail.hintKey, 'draw.kind.detailview.hint');

  assert.deepEqual(
    MECHANICAL_HELP_ENTRIES
      .filter(entry => entry.kind === 'action' && (entry.action === 'drawingSection' || entry.action === 'drawingDetail'))
      .map(entry => [entry.action, entry.id, entry.category, entry.labelKey]),
    [
      ['drawingSection', 'mechanical.section_view', 'mechanical.tab.drawing', 'draw.kind.sectionview'],
      ['drawingDetail', 'mechanical.detail_view', 'mechanical.tab.drawing', 'draw.kind.detailview'],
    ],
    'each new action token appears once, in Drawing-tab order',
  );

  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const tEn = key => en[key] ?? key;
  const tZh = key => zh[key] ?? key;
  assert.equal(en['draw.kind.sectionview'], 'Section View');
  assert.equal(en['draw.kind.detailview'], 'Detail View');
  assert.equal(zh['draw.kind.sectionview'], '剖面视图');
  assert.equal(zh['draw.kind.detailview'], '局部视图');
  assert.equal(mechanicalHelpHintText(tEn, section), null, 'the Section row has no hint text');
  assert.equal(mechanicalHelpHintText(tZh, section), null);
  assert.equal(mechanicalHelpHintText(tEn, detail), null, 'the Detail row has no hint text');
  assert.equal(mechanicalHelpHintText(tZh, detail), null);
  assert.equal(en['draw.kind.sectionview.hint'], undefined, 'no hint key is added');
  assert.equal(en['draw.kind.detailview.hint'], undefined, 'no hint key is added');
  assert.equal(Object.keys(en).length, 11567, 'the catalog key count is unchanged');
  assert.equal(Object.keys(zh).length, 11567, 'the catalog key count is unchanged');
});

test('SECTIONVIEW and DETAILVIEW remain real commands dispatched by the panels', async () => {
  for (const command of ['SECTIONVIEW', 'DETAILVIEW']) {
    const row = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(row, `${command} stays in the command catalog`);
  }
  assert.equal(COMMAND_CATALOG.find(entry => entry.id === 'SECTIONVIEW')?.labelKey, 'draw.kind.sectionview');
  assert.equal(COMMAND_CATALOG.find(entry => entry.id === 'DETAILVIEW')?.labelKey, 'draw.kind.detailview');

  const sectionPanel = await readModule('domains/drawing/SectionPanel.tsx');
  assert.ok(sectionPanel.includes('sectionViewCommand('), 'the Section panel still builds SECTIONVIEW');
  assert.ok(sectionPanel.includes("invoke('cad_command'"), 'the Section panel submits through the shared funnel');
  const detailPanel = await readModule('domains/drawing/DetailPanel.tsx');
  for (const builder of [
    'detailViewCommand(',
    'detailRectCommand(',
    'detailPolyCommand(',
    'detailEllipseCommand(',
  ]) {
    assert.ok(detailPanel.includes(builder), `the Detail panel still builds ${builder}`);
  }
  assert.ok(detailPanel.includes("invoke('cad_command'"), 'the Detail panel submits through the shared funnel');
});
