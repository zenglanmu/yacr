// Round 63: the model-document view family (VIEWBASE / VIEWPROJ / VIEWUPDATE /
// VIEWDETAIL / VIEWSECTION) in the user-visible command catalog, the mechanical
// domain, the admission gates, the Model Views panel and the Help Center.
//
// The commands were already real router commands (Rounds 60/61) but had no
// catalog row, ribbon row, Help entry or `draw.kind.*` i18n key. This suite pins
// the wiring: one catalog row each, bilingual label + hint, shared base
// ownership, the VIEWBASE one-object minimum, the document-scoped start-page
// gates, the typed command builders and the panel dispatch path.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule, HOST_NAMES } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import {
  admitCommandText,
  NO_DOCUMENT_KEY,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import {
  mechanicalHelpEntryFor,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';
import {
  MODEL_VIEW_DIRECTION_OPTIONS,
  MODEL_VIEW_UPDATE_COMMAND,
  modelViewBaseCommand,
  modelViewDetailCommand,
  modelViewProjCommand,
  modelViewSectionCommand,
} from '../src/domains/drawing/model-view.ts';
import {
  MODEL_VIEW_TOOLS,
  clearModelViewTool,
  currentModelViewTool,
  modelViewToolSnapshot,
  requestModelViewTool,
  resetModelViewToolStore,
  subscribeModelViewToolStore,
} from '../src/domains/drawing/model-view-tool.ts';

setCommandCatalog(HOST_NAMES);

const ROWS = [
  ['VIEWBASE', 'draw.kind.viewbase', 'view', 'annotate'],
  ['VIEWPROJ', 'draw.kind.viewproj', 'viewFront', 'annotate'],
  ['VIEWUPDATE', 'draw.kind.viewupdate', 'refresh', 'annotate'],
  ['VIEWDETAIL', 'draw.kind.viewdetail', 'zoomIn', 'annotate'],
  ['VIEWSECTION', 'draw.kind.viewsection', 'cut', 'annotate'],
] as const;

const ROW_ACTIONS = [
  ['base', 'mechanical.model_view_base', 'drawingViewBase', SHELL_ACTIONS.drawingViewBase],
  ['proj', 'mechanical.model_view_proj', 'drawingViewProj', SHELL_ACTIONS.drawingViewProj],
  ['update', 'mechanical.model_view_update', 'drawingViewUpdate', SHELL_ACTIONS.drawingViewUpdate],
  ['detail', 'mechanical.model_view_detail', 'drawingViewDetail', SHELL_ACTIONS.drawingViewDetail],
  ['section', 'mechanical.model_view_section', 'drawingViewSection', SHELL_ACTIONS.drawingViewSection],
] as const;

const DOC = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1 },
};

const NO_SELECTION = { ...DOC, selection: { count: 0 } };
const EMPTY = { ...DOC, documentLabel: null, entityCount: null, selection: null };

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const DEV_COPY =
  /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;

test('the five model-document view commands are catalogued exactly once with bilingual labels and hints', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const labels = new Set<string>();
  for (const [id, labelKey, icon, group] of ROWS) {
    const rows = COMMAND_CATALOG.filter(row => row.id === id);
    assert.equal(rows.length, 1, `${id} must be catalogued exactly once`);
    const row = rows[0];
    assert.deepEqual({ ...row }, { id, labelKey, icon, group }, id);
    assert.equal(labelKey, `draw.kind.${id.toLowerCase()}`, id);
    assert.ok(!labels.has(labelKey), `${labelKey} is unique`);
    labels.add(labelKey);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      for (const key of [labelKey, `${labelKey}.hint`]) {
        assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
        assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
        assert.doesNotMatch(catalog[key], DEV_COPY, `${locale} ${key} uses development wording`);
      }
    }
    assert.match(zh[labelKey], CJK, `${labelKey} needs a Chinese label`);
    assert.doesNotMatch(en[labelKey], CJK, `${labelKey} needs an English label`);
    assert.doesNotMatch(en[`${labelKey}.hint`], CJK, `${labelKey}.hint needs English hint text`);
  }
});

test('the five model-document view commands stay shared base commands', () => {
  for (const [id] of ROWS) {
    assert.deepEqual([...commandOwnerDomains(id)], [], `${id} has no exclusive domain owner`);
    assert.deepEqual([...commandOwnerDomains(id.toLowerCase())], [], `${id} case-insensitive`);
    for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(id, domain), true, `${id} in ${domain}`);
    }
  }
  // The selector form resolves by its base name.
  assert.deepEqual([...commandOwnerDomains('VIEWBASE FRONT')], []);
  assert.deepEqual([...commandOwnerDomains('VIEWSECTION 0 0 10 0')], []);
});

test('VIEWBASE needs one selected object; the other four take no selection minimum', () => {
  assert.deepEqual({ ...SELECTION_REQUIREMENTS.VIEWBASE }, { count: 1, reasonKey: 'draw.kind.viewbase.hint' });
  for (const id of ['VIEWPROJ', 'VIEWUPDATE', 'VIEWDETAIL', 'VIEWSECTION']) {
    assert.equal(SELECTION_REQUIREMENTS[id], undefined, `${id} has no selection minimum`);
  }
});

test('the model views need an open drawing; VIEWPROJ/VIEWUPDATE/VIEWDETAIL/VIEWSECTION are document-scoped', () => {
  for (const id of ['VIEWPROJ', 'VIEWUPDATE', 'VIEWDETAIL', 'VIEWSECTION']) {
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), true, `${id} is document-scoped`);
  }
  // VIEWBASE is answered by its selection row instead (a document is not its
  // only precondition), exactly like CONVTOMESH.
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('VIEWBASE'), false, 'VIEWBASE is selection-gated, not only document-scoped');
  for (const line of ['VIEWBASE FRONT', 'VIEWPROJ FRONT', 'VIEWUPDATE', 'VIEWDETAIL 0 0 5', 'VIEWSECTION 0 0 10 0']) {
    const withSelection = admitCommandText(line, { status: DOC, domain: 'mechanical' });
    assert.equal(withSelection.kind, 'admitted', `${line} with a selection`);
    const noSelection = admitCommandText(line, { status: NO_SELECTION, domain: 'mechanical' });
    if (line.startsWith('VIEWBASE')) {
      assert.equal(noSelection.kind, 'unavailable', `${line} without a selection`);
      assert.equal(noSelection.reasonKey, 'draw.kind.viewbase.hint', line);
    } else {
      assert.equal(noSelection.kind, 'admitted', `${line} needs no selection`);
    }
    const startPage = admitCommandText(line, { status: EMPTY, domain: 'mechanical' });
    assert.equal(startPage.kind, 'unavailable', `${line} on the start page`);
    assert.equal(startPage.reasonKey, NO_DOCUMENT_KEY, line);
    for (const domain of ['cad2d', 'bim', 'concept']) {
      // The model-document views stay shared base commands, so other domains
      // admit the typed line too (the mechanical ribbon only places the UI).
      const shared = admitCommandText(line, { status: DOC, domain });
      assert.equal(shared.kind, 'admitted', `${line} in ${domain}`);
      assert.equal(shared.reasonKey, null, `${line} in ${domain}`);
    }
  }
});

test('the model view command builders compose the canonical typed lines', () => {
  assert.equal(MODEL_VIEW_UPDATE_COMMAND, 'VIEWUPDATE');
  assert.equal(modelViewBaseCommand('front'), 'VIEWBASE FRONT');
  assert.equal(modelViewBaseCommand('FRONT', '2', false), 'VIEWBASE FRONT SCALE 2');
  assert.equal(modelViewBaseCommand('TOP', '0.5', true), 'VIEWBASE TOP SCALE 0.5 HIDDEN');
  assert.equal(modelViewBaseCommand(' iso ', ' 1e2 '), 'VIEWBASE ISO SCALE 100');
  assert.equal(modelViewProjCommand('dimetric', '', true), 'VIEWPROJ DIMETRIC HIDDEN');
  assert.equal(modelViewProjCommand('RIGHT', '1000'), 'VIEWPROJ RIGHT SCALE 1000');
  for (const bad of ['SIDE', '', 'STANDARD', 'FRONT X']) {
    assert.equal(modelViewBaseCommand(bad), null, `VIEWBASE ${JSON.stringify(bad)}`);
    assert.equal(modelViewProjCommand(bad), null, `VIEWPROJ ${JSON.stringify(bad)}`);
  }
  for (const scale of ['0', '-1', '1000.1', 'abc', '1e4']) {
    assert.equal(modelViewBaseCommand('FRONT', scale), null, `VIEWBASE SCALE ${scale}`);
    assert.equal(modelViewProjCommand('FRONT', scale), null, `VIEWPROJ SCALE ${scale}`);
    assert.equal(modelViewDetailCommand('0', '0', '5', scale), null, `VIEWDETAIL SCALE ${scale}`);
    assert.equal(modelViewSectionCommand('0', '0', '10', '0', '', scale), null, `VIEWSECTION SCALE ${scale}`);
  }

  assert.equal(modelViewDetailCommand('0', '0', '5'), 'VIEWDETAIL 0 0 5');
  assert.equal(modelViewDetailCommand('-2.5', '3.25', '1.5'), 'VIEWDETAIL -2.5 3.25 1.5');
  assert.equal(modelViewDetailCommand('0', '0', '10', '', true), 'VIEWDETAIL 0 0 10 HIDDEN');
  assert.equal(modelViewDetailCommand('1', '2', '3', '0.5', true), 'VIEWDETAIL 1 2 3 SCALE 0.5 HIDDEN');
  for (const bad of [
    ['0', '0', '0'], ['0', '0', '-1'], ['0', '0', '10000.1'], ['0', '0', 'x'], ['nan', '0', '5'], ['0', '', '5'],
  ]) {
    assert.equal(modelViewDetailCommand(...bad), null, `VIEWDETAIL ${JSON.stringify(bad)}`);
  }

  assert.equal(modelViewSectionCommand('0', '0', '10', '0'), 'VIEWSECTION 0 0 10 0');
  assert.equal(modelViewSectionCommand('0', '0', '10', '0', '30'), 'VIEWSECTION 0 0 10 0 ANGLE 30');
  assert.equal(modelViewSectionCommand('0', '0', '10', '0', '-45', '2', true), 'VIEWSECTION 0 0 10 0 ANGLE -45 SCALE 2 HIDDEN');
  assert.equal(modelViewSectionCommand('0', '0', '10', '0', '', '', true), 'VIEWSECTION 0 0 10 0 HIDDEN');
  for (const bad of [
    ['0', '0', '10'], ['0', '0', '10', '0', 'abc'], ['1', '1', '1', '1'], ['0', '0', '10', 'x'],
  ]) {
    assert.equal(modelViewSectionCommand(...bad), null, `VIEWSECTION ${JSON.stringify(bad)}`);
  }
  // The nine directions match the nine standard-view labels (no invented label).
  assert.deepEqual(
    MODEL_VIEW_DIRECTION_OPTIONS.map(option => option.direction),
    ['FRONT', 'BACK', 'LEFT', 'RIGHT', 'TOP', 'BOTTOM', 'ISO', 'DIMETRIC', 'TRIMETRIC'],
  );
  assert.equal(new Set(MODEL_VIEW_DIRECTION_OPTIONS.map(option => option.labelKey)).size, 9);
  assert.equal(MODEL_VIEW_DIRECTION_OPTIONS.every(option => option.icon.length > 0), true);
});

test('the Model Views tool store tracks one requested section and notifies subscribers', () => {
  resetModelViewToolStore();
  assert.equal(currentModelViewTool(), null, 'the initial state shows every section');
  assert.equal(modelViewToolSnapshot().tool, null);
  assert.equal(modelViewToolSnapshot().revision, 0);
  let calls = 0;
  const unsubscribe = subscribeModelViewToolStore(() => { calls += 1; });
  try {
    for (const { tool } of MODEL_VIEW_TOOLS) {
      requestModelViewTool(tool);
      assert.equal(currentModelViewTool(), tool);
    }
    assert.equal(calls, MODEL_VIEW_TOOLS.length);
    clearModelViewTool();
    assert.equal(currentModelViewTool(), null, 'clearing returns to every section');
    clearModelViewTool();
    assert.equal(calls, MODEL_VIEW_TOOLS.length + 1, 'clearing an already-clear store is a no-op');
    resetModelViewToolStore();
    assert.equal(currentModelViewTool(), null);
    assert.equal(modelViewToolSnapshot().revision, 0);
  } finally {
    unsubscribe();
    resetModelViewToolStore();
  }
});

test('the Model Views ribbon rows, shell actions and tray panel are wired', () => {
  const drawing = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.drawing');
  assert.ok(drawing, 'the Drawing tab exists');
  const panel = drawing.panels.find(entry => entry.id === 'mechanical.drawing.views');
  assert.ok(panel, 'the Drawing Views panel exists');
  for (const [tool, rowId, token, value] of ROW_ACTIONS) {
    const item = panel.items.find(entry => entry.id === rowId);
    assert.ok(item, `${rowId} exists`);
    assert.equal(item.action, value, rowId);
    assert.equal(item.command, undefined, `${rowId} opens the panel, not a value-less command`);
    assert.equal(SHELL_ACTIONS[token], token, token);
    assert.equal(typeof PANEL_ACTIONS[token], 'function', token);
    resetDomainStore();
    resetModelViewToolStore();
    PANEL_ACTIONS[token]();
    assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.model_views', token);
    assert.equal(domainStoreSnapshot().trayHidden, false, token);
    assert.equal(currentModelViewTool(), tool, token);
  }
  resetDomainStore();
  resetModelViewToolStore();

  const tray = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.model_views');
  assert.ok(tray, 'the Model Views tray panel exists');
  assert.equal(tray.kind, 'drawingModelViews');
  assert.equal(tray.titleKey, 'drawing.panel.model_views');
});

test('the Help Center carries one action row per model view with its real hint', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const tEn = (key: string) => en[key] ?? key;
  const tZh = (key: string) => zh[key] ?? key;
  for (let index = 0; index < ROW_ACTIONS.length; index += 1) {
    const [, rowId, token, value] = ROW_ACTIONS[index];
    const [id, labelKey, icon] = ROWS[index];
    const entry = mechanicalHelpEntryFor('action', value);
    assert.ok(entry, `${token} is a Help action row`);
    assert.equal(entry.id, rowId);
    assert.equal(entry.category, 'mechanical.tab.drawing');
    assert.equal(entry.labelKey, labelKey, id);
    assert.equal(entry.icon, icon, id);
    assert.equal(entry.hintKey, `${labelKey}.hint`, id);
    assert.equal(mechanicalHelpHintText(tEn, entry), en[`${labelKey}.hint`], id);
    assert.equal(mechanicalHelpHintText(tZh, entry), zh[`${labelKey}.hint`], id);
  }
});

test('the Model Views panel owns the typed lines and submits through the one command funnel', async () => {
  const source = await readModule('domains/drawing/ModelViewPanel.tsx');
  for (const builder of [
    'modelViewBaseCommand(',
    'modelViewProjCommand(',
    'modelViewDetailCommand(',
    'modelViewSectionCommand(',
    'MODEL_VIEW_UPDATE_COMMAND',
  ]) {
    assert.ok(source.includes(builder), `the panel builds with ${builder}`);
  }
  assert.ok(source.includes("invoke('cad_command'"), 'the panel submits through the shared funnel');
  assert.ok(source.includes("drawing.model_views.invalid"), 'invalid input is refused locally with catalog copy');
  assert.ok(source.includes("activeTool === null || activeTool === tool"), 'a tool filter hides the other sections');
  for (const key of [
    'draw.kind.viewbase',
    'draw.kind.viewbase.hint',
    'draw.kind.viewproj',
    'draw.kind.viewproj.hint',
    'draw.kind.viewupdate',
    'draw.kind.viewupdate.hint',
    'draw.kind.viewdetail',
    'draw.kind.viewdetail.hint',
    'draw.kind.viewsection',
    'draw.kind.viewsection.hint',
  ]) {
    assert.ok(source.includes(`'${key}'`), `the panel shows ${key}`);
  }
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("case 'drawingModelViews': return <DrawingModelViewsBody />;"));
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'drawingModelViews'"));
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'drawingModelViews'"));
});
