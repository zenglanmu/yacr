// Round 304: the Stacked Balloons UI entry for the round-303 `BALLOONSTACK`
// command. The pure builder mirrors the host grammar's canonical token order;
// the Symbols panel adds a seventh tool section; the Drawing and Markup tabs
// gain one shell-action row each that opens the existing Symbols panel filtered
// to that section. No command id, IPC funnel, schema or backend changes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  BALLOON_SHAPES,
  BALLOON_STACK_DIRECTIONS,
  BALLOON_STACK_MAX_ITEMS,
  balloonCommand,
  balloonStackCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
  weldSymbolCommand,
} from '../src/domains/drawing/symbols.ts';
import {
  DRAWING_SYMBOL_TOOLS,
  clearDrawingSymbolTool,
  currentDrawingSymbolTool,
  drawingSymbolToolSnapshot,
  requestDrawingSymbolTool,
  resetDrawingSymbolToolStore,
  subscribeDrawingSymbolToolStore,
} from '../src/domains/drawing/symbol-tool.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { mechanicalHelpEntryFor, MECHANICAL_HELP_ENTRIES } from '../src/domains/mechanical/mechanical-help.ts';

const PANEL_PATH = 'domains/drawing/SymbolsPanel.tsx';
const SYMBOLS_PATH = 'domains/drawing/symbols.ts';
const STORE_PATH = 'domains/drawing/symbol-tool.ts';

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function panelById(tabId: string, panelId: string) {
  const tab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === tabId);
  assert.ok(tab, `the ${tabId} tab exists`);
  const panel = tab.panels.find(entry => entry.id === panelId);
  assert.ok(panel, `the ${panelId} panel exists`);
  return panel;
}

test('the ordered symbol tool list puts balloon_stack right after balloon', () => {
  assert.deepEqual(
    DRAWING_SYMBOL_TOOLS.map(entry => entry.tool),
    ['balloon', 'balloon_stack', 'datum_feature', 'geom_tol', 'surface_finish', 'hole_callout', 'weld_symbol'],
  );
  assert.deepEqual(
    DRAWING_SYMBOL_TOOLS.map(entry => entry.labelKey),
    [
      'draw.kind.balloon',
      'draw.kind.balloonstack',
      'draw.kind.datumfeature',
      'draw.kind.geomtol',
      'draw.kind.surfacefinish',
      'draw.kind.holecallout',
      'drawing.item.weld_symbol',
    ],
  );
  assert.deepEqual([...BALLOON_STACK_DIRECTIONS], ['UP', 'DOWN', 'LEFT', 'RIGHT'], 'the four stack directions in host order');
  assert.equal(BALLOON_STACK_MAX_ITEMS, 64, 'the host item cap is mirrored');
});

test('the symbol tool store carries the new balloon_stack section', () => {
  resetDrawingSymbolToolStore();
  assert.equal(currentDrawingSymbolTool(), null, 'all seven sections show when no filter is set');
  let calls = 0;
  const unsubscribe = subscribeDrawingSymbolToolStore(() => { calls += 1; });
  try {
    requestDrawingSymbolTool('balloon_stack');
    assert.equal(currentDrawingSymbolTool(), 'balloon_stack');
    assert.equal(drawingSymbolToolSnapshot().tool, 'balloon_stack');
    assert.equal(calls, 1);
    clearDrawingSymbolTool();
    assert.equal(currentDrawingSymbolTool(), null);
    assert.equal(calls, 2);
    requestDrawingSymbolTool('balloon');
    requestDrawingSymbolTool('balloon_stack');
    assert.equal(drawingSymbolToolSnapshot().revision, 4);
  } finally {
    unsubscribe();
    resetDrawingSymbolToolStore();
  }
  assert.equal(currentDrawingSymbolTool(), null);
  assert.equal(drawingSymbolToolSnapshot().revision, 0);
});

test('balloonStackCommand emits the minimal default stack and parses as admitted', () => {
  assert.equal(
    balloonStackCommand({ x: 30, y: 200, items: '1 2 3' }),
    'BALLOONSTACK 30 200 1 2 3',
  );
  assert.equal(
    balloonStackCommand({ x: '30', y: '200', items: '1,2,3' }),
    'BALLOONSTACK 30 200 1 2 3',
    'commas separate item numbers',
  );
  assert.equal(
    balloonStackCommand({ x: 30, y: 200, items: ['1', '2', 3] }),
    'BALLOONSTACK 30 200 1 2 3',
    'an explicit item list is accepted too',
  );
  assert.equal(
    balloonStackCommand({ x: '10.5', y: '-20', items: '1 1' }),
    'BALLOONSTACK 10.5 -20 1 1',
    'duplicate items stay in order',
  );
  for (const command of [
    balloonStackCommand({ x: 30, y: 200, items: '1 2 3' }),
    balloonStackCommand({ x: 30, y: 200, items: '1,2,3' }),
    balloonStackCommand({ x: 10, y: 20, items: '1 2', direction: 'down', spacing: '2.5', shape: 'square', size: 'TIGHT', leaders: '80,220 90,230' }),
  ]) {
    assert.ok(command);
    assert.equal(ARGUMENT_COMMANDS.BALLOONSTACK.parse(command.slice('BALLOONSTACK '.length)), true, command);
  }
  setCommandCatalog(HOST_NAMES);
  try {
    const status = {
      documentLabel: 'fixture.dwg', entityCount: 3, loading: false,
      canOpen: true, canNew: true, canSave: true, canPlot: true, canFit: true,
      selection: { count: 1 },
    };
    const command = balloonStackCommand({ x: 30, y: 200, items: '1 2 3' });
    assert.ok(command);
    const admission = admitCommandText(command, { status, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted');
    assert.equal(admission.reasonKey, null);
    assert.equal(admitCommandText(command, { status, domain: 'cad2d' }).kind, 'unsupported');
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
});

test('balloonStackCommand emits every keyword in canonical host order', () => {
  assert.equal(
    balloonStackCommand({
      x: 30, y: 200, items: '1 2 3', direction: 'DOWN', spacing: '2',
      shape: 'SQUARE', size: 'TIGHT', leaders: '80 220 90 230 100 240',
    }),
    'BALLOONSTACK 30 200 1 2 3 DIRECTION DOWN SPACING 2 SHAPE SQUARE SIZE TIGHT LEADER 80 220 90 230 100 240',
  );
  assert.equal(
    balloonStackCommand({
      x: 30, y: 200, items: '1 2 3', direction: 'left', spacing: 0,
      shape: 'box', size: 12.5, leaders: '80,220 90,230 100,240',
    }),
    'BALLOONSTACK 30 200 1 2 3 DIRECTION LEFT SPACING 0 SHAPE BOX SIZE 12.5 LEADER 80 220 90 230 100 240',
  );
  assert.equal(
    balloonStackCommand({ x: 1, y: 2, items: '7', direction: ' RIGHT ', spacing: '1000', shape: 'flag_triangle', size: '10' }),
    'BALLOONSTACK 1 2 7 DIRECTION RIGHT SPACING 1000 SHAPE FLAG_TRIANGLE SIZE 10',
  );
  assert.equal(BALLOON_SHAPES.length, 14);
  for (const shape of BALLOON_SHAPES) {
    const command = balloonStackCommand({ x: 1, y: 2, items: '1', shape });
    assert.ok(command);
    assert.equal(ARGUMENT_COMMANDS.BALLOONSTACK.parse(command.slice('BALLOONSTACK '.length)), true, shape);
    if (shape === 'CIRCLE') {
      assert.equal(command, 'BALLOONSTACK 1 2 1', 'CIRCLE is the default and omitted');
    } else {
      assert.match(command, new RegExp(` SHAPE ${shape}$`));
    }
  }
  assert.equal(
    balloonStackCommand({ x: 1, y: 2, items: '1', direction: '', spacing: '', shape: '', size: '', leaders: '' }),
    'BALLOONSTACK 1 2 1',
    'blank optional fields omit their keyword',
  );
  assert.equal(
    balloonStackCommand({ x: 1, y: 2, items: '1 2', leaders: ['80', '220', '90', '230'] }),
    'BALLOONSTACK 1 2 1 2 LEADER 80 220 90 230',
    'the leader tail carries exactly two targets per item',
  );
});

test('balloonStackCommand refuses malformed items, coordinates, keywords and leaders', () => {
  for (const items of ['', '   ', '0', '-1', '1.5', 'x', '1 x', '1 0', '1 -2', '01.0'] as const) {
    assert.equal(balloonStackCommand({ x: 30, y: 200, items }), null, `items ${items}`);
  }
  const sixtyFour = Array.from({ length: 64 }, () => '1').join(' ');
  const sixtyFive = Array.from({ length: 65 }, () => '1').join(' ');
  assert.ok(balloonStackCommand({ x: 30, y: 200, items: sixtyFour }));
  assert.equal(balloonStackCommand({ x: 30, y: 200, items: sixtyFive }), null, '65 items are refused');
  for (const [x, y] of [
    [NaN, 200], [30, Infinity], [30, -Infinity], ['x', 200], [30, 'y'], ['', 200], [30, '0x10'],
  ] as const) {
    assert.equal(balloonStackCommand({ x, y, items: '1' }), null, `coords ${String(x)}/${String(y)}`);
  }
  for (const direction of ['SIDEWAYS', 'UP DOWN', 'U', '0'] as const) {
    assert.equal(balloonStackCommand({ x: 1, y: 2, items: '1', direction }), null, `direction ${direction}`);
  }
  for (const spacing of [-1, 1000.1, NaN, Infinity, 'NaN', 'inf', 'x', '0x10'] as const) {
    assert.equal(balloonStackCommand({ x: 1, y: 2, items: '1', spacing }), null, `spacing ${String(spacing)}`);
  }
  for (const shape of ['OCTAGON', 'CIRCLE SQUARE', 'DIAMONDS'] as const) {
    assert.equal(balloonStackCommand({ x: 1, y: 2, items: '1', shape }), null, `shape ${shape}`);
  }
  for (const size of [0, 1000.1, NaN, Infinity, '0', 'NaN', 'inf', 'x', 'TIGHTX'] as const) {
    assert.equal(balloonStackCommand({ x: 1, y: 2, items: '1', size }), null, `size ${String(size)}`);
  }
  for (const [items, leaders] of [
    ['1 2', '1 2'],
    ['1 2', '1 2 3'],
    ['1 2', '1 2 3 4 5'],
    ['1', '1 x'],
    ['1', '1 NaN'],
    ['1', '1 inf'],
  ] as const) {
    assert.equal(balloonStackCommand({ x: 1, y: 2, items, leaders }), null, `leaders ${leaders}`);
  }
});

test('the Symbols panel adds the balloon_stack section through the existing funnel', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(source.includes('balloonStackCommand('), 'the panel builds BALLOONSTACK');
  assert.ok(source.includes("data-symbol-tool=\"balloon_stack\""), 'the seventh section exists');
  assert.ok(
    source.includes("hidden={activeTool !== null && activeTool !== 'balloon_stack'}"),
    'the stack section uses the shared hidden filter',
  );
  for (const key of [
    'drawing.balloon_stack.items',
    'drawing.balloon_stack.direction',
    'drawing.balloon_stack.spacing',
    'drawing.balloon_stack.leader',
    'drawing.balloon_stack.add',
    'drawing.balloon_stack.invalid',
  ]) {
    assert.ok(source.includes(`t('${key}')`), `the panel renders ${key}`);
  }
  for (const key of [
    'drawing.balloon_stack.direction.up',
    'drawing.balloon_stack.direction.down',
    'drawing.balloon_stack.direction.left',
    'drawing.balloon_stack.direction.right',
  ]) {
    assert.ok(source.includes(`'${key}'`), `the direction option names ${key}`);
  }
  assert.ok(source.includes("t('drawing.balloon.shape')"), 'the stack shape reuses the balloon shape label');
  assert.ok(source.includes("t('drawing.symbols.balloon_size')"), 'the stack size reuses the balloon size label');
  assert.ok(source.includes('BALLOON_SHAPE_OPTIONS.map('), 'the stack shape options reuse the shared balloon shapes');
  assert.match(source, /const \[stackItems, setStackItems\] = useState\('1 2 3'\);/);
  assert.match(source, /const \[stackDirection, setStackDirection\] = useState<BalloonStackDirection>\(BALLOON_STACK_DIRECTIONS\[0\]\);/);
  assert.match(source, /const \[stackSpacing, setStackSpacing\] = useState\('2'\);/);
  assert.match(source, /const \[stackShape, setStackShape\] = useState<BalloonShape>\('CIRCLE'\);/);
  assert.match(source, /const \[stackSize, setStackSize\] = useState\(''\);/);
  assert.match(source, /const \[stackLeaders, setStackLeaders\] = useState\(''\);/);
  assert.match(source, /const stackCommand = balloonStackCommand\(\{/);
  assert.match(source, /disabled=\{!canInsert \|\| stackCommand === null\}/, 'invalid input disables submit');
  assert.match(
    source,
    /onClick=\{\(\) => void run\(stackCommand, 'drawing\.balloon_stack\.invalid'\)\}/,
    'submit goes through the existing run funnel and reports its own invalid key',
  );
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1, 'one cad_command funnel');
  assert.equal((source.match(/data-symbol-tool=/g) ?? []).length, 7, 'seven tool sections remain');
  assert.equal((source.match(/<section/g) ?? []).length, 7, 'one section per tool');
  assert.ok(source.includes('refusalText(answer, command)'));
  assert.ok(source.includes('role="alert"'));
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hardcoded Chinese');
  assert.ok(physicalLines(source) <= 1000);
  for (const builder of [
    'balloonCommand(', 'datumFeatureCommand(', 'geomTolCommand(',
    'surfaceFinishCommand(', 'holeCalloutCommand(', 'weldSymbolCommand(',
  ]) {
    assert.ok(source.includes(builder), `the old ${builder} writer stays`);
  }
});

test('Drawing and Markup each insert one stacked-balloon action row after balloon', () => {
  const drawing = panelById('mechanical.drawing', 'mechanical.drawing.annotate');
  assert.equal(drawing.items.length, 19, 'the Drawing Annotation panel has nineteen rows');
  assert.equal(drawing.items.filter(item => typeof item.action === 'string').length, 9, 'nine action rows');
  assert.equal(drawing.items.filter(item => typeof item.command === 'string').length, 10, 'ten command rows unchanged');
  const drawingStack = drawing.items.find(item => item.id === 'mechanical.drawing_balloon_stack');
  assert.ok(drawingStack, 'the Drawing stack row exists');
  assert.equal(drawingStack.action, SHELL_ACTIONS.drawingBalloonStack);
  assert.equal(drawingStack.labelKey, 'draw.kind.balloonstack');
  assert.equal(drawingStack.icon, 'circle');
  assert.equal(drawingStack.command, undefined);
  assert.equal(drawingStack.hintKey, undefined);
  assert.equal(drawingStack.pendingKey, undefined);
  const drawingIds = drawing.items.map(item => item.id);
  assert.equal(drawingIds.indexOf('mechanical.drawing_balloon_stack'), drawingIds.indexOf('mechanical.drawing_balloon') + 1);
  assert.equal(drawingIds.indexOf('mechanical.drawing_datum_feature'), drawingIds.indexOf('mechanical.drawing_balloon_stack') + 1);
  assert.equal(drawingIds.at(-1), 'mechanical.drawing_symbols', 'the general Symbols row stays last');

  const markup = panelById('mechanical.markup', 'mechanical.markup.panel');
  assert.equal(markup.items.length, 15, 'the Markup panel has fifteen rows');
  assert.equal(markup.items.filter(item => typeof item.action === 'string').length, 9, 'nine action rows');
  assert.equal(markup.items.filter(item => typeof item.command === 'string').length, 6, 'six command rows unchanged');
  const markupStack = markup.items.find(item => item.id === 'mechanical.markup.balloon_stack');
  assert.ok(markupStack, 'the Markup stack row exists');
  assert.equal(markupStack.action, SHELL_ACTIONS.drawingBalloonStack);
  assert.equal(markupStack.labelKey, 'draw.kind.balloonstack');
  assert.equal(markupStack.icon, 'circle');
  assert.equal(markupStack.command, undefined);
  assert.equal(markupStack.hintKey, undefined);
  assert.equal(markupStack.pendingKey, undefined);
  const markupIds = markup.items.map(item => item.id);
  assert.equal(markupIds.indexOf('mechanical.markup.balloon_stack'), markupIds.indexOf('mechanical.markup.balloon') + 1);
  assert.equal(markupIds.indexOf('mechanical.markup.datum_feature'), markupIds.indexOf('mechanical.markup.balloon_stack') + 1);

  assert.equal(SHELL_ACTIONS.drawingBalloonStack, 'drawingBalloonStack');
  assert.equal(typeof PANEL_ACTIONS.drawingBalloonStack, 'function');
  resetDomainStore();
  resetDrawingSymbolToolStore();
  PANEL_ACTIONS.drawingBalloonStack();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(currentDrawingSymbolTool(), 'balloon_stack');
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(currentDrawingSymbolTool(), null, 'the general Symbols action still clears the filter');
  resetDomainStore();
  resetDrawingSymbolToolStore();
});

test('Help records the Drawing action first and the new row adds no visible hint', async () => {
  const entry = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingBalloonStack);
  assert.ok(entry && entry.kind === 'action');
  assert.equal(entry.id, 'mechanical.drawing_balloon_stack');
  assert.equal(entry.category, 'mechanical.tab.drawing');
  assert.equal(entry.labelKey, 'draw.kind.balloonstack');
  assert.equal(entry.icon, 'circle');
  assert.equal(entry.hintKey, 'draw.kind.balloonstack.hint');
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 186);
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(row => row.kind === 'action' && row.action === 'drawingBalloonStack').length,
    1,
    'the Drawing first occurrence dedupes the Markup row',
  );
  const markup = panelById('mechanical.markup', 'mechanical.markup.panel');
  assert.equal(
    markup.items.find(item => item.id === 'mechanical.markup.balloon_stack')?.action,
    SHELL_ACTIONS.drawingBalloonStack,
  );
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.equal(en['draw.kind.balloonstack.hint'], undefined, 'no hint key backs the naming candidate');
  assert.equal(zh['draw.kind.balloonstack.hint'], undefined);
});

test('both catalogs carry the ten stacked-balloon keys with exact bilingual copy', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11572);
  assert.equal(Object.keys(en).length, 11572);
  const expected: Record<string, [string, string]> = {
    'drawing.balloon_stack.items': ['序号（逗号或空格分隔，1–64 个）', 'Item numbers (comma or space separated, 1-64)'],
    'drawing.balloon_stack.direction': ['堆叠方向', 'Stack direction'],
    'drawing.balloon_stack.direction.up': ['向上', 'Up'],
    'drawing.balloon_stack.direction.down': ['向下', 'Down'],
    'drawing.balloon_stack.direction.left': ['向左', 'Left'],
    'drawing.balloon_stack.direction.right': ['向右', 'Right'],
    'drawing.balloon_stack.spacing': ['间距（mm）', 'Spacing (mm)'],
    'drawing.balloon_stack.leader': ['引线目标（X Y 对，可选）', 'Leader targets (X Y pairs, optional)'],
    'drawing.balloon_stack.add': ['添加成组序号', 'Add stacked balloons'],
    'drawing.balloon_stack.invalid': [
      '请检查 1–64 个正整数序号、有限的 paper 坐标、0 到 1000 的间距，以及每项一对引线目标（或留空引线目标）。',
      'Check 1 to 64 positive integer items, finite paper coordinates, spacing 0 to 1000 and one leader target pair per item (or leave leader targets empty).',
    ],
  };
  for (const [key, [zhValue, enValue]] of Object.entries(expected)) {
    assert.equal(zh[key], zhValue, `zh ${key}`);
    assert.equal(en[key], enValue, `en ${key}`);
  }
  assert.equal(en['draw.kind.balloonstack'], 'Stacked Balloons');
  assert.equal(zh['draw.kind.balloonstack'], '成组序号');
  assert.equal(
    Object.keys(en).filter(key => key.startsWith('drawing.balloon_stack.')).length,
    10,
    'exactly ten new keys are added',
  );
});

test('the old six symbol builders keep their exact legacy output', () => {
  assert.equal(balloonCommand(1, 35, 200), 'BALLOON 1 35 200');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'SQUARE', 'TIGHT'), 'BALLOON 1 35 200 SHAPE SQUARE SIZE TIGHT');
  assert.equal(datumFeatureCommand('A', 35, 200), 'DATUMFEATURE A 35 200');
  assert.equal(geomTolCommand(35, 200, '0.05'), 'GEOMTOL 35 200 0.05');
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2'), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H'), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(weldSymbolCommand('FILLET', 40, 45), 'WELDSYMBOL FILLET 40 45');
});

test('the stacked-balloon sources stay small and free of hardcoded Chinese', async () => {
  for (const path of [PANEL_PATH, SYMBOLS_PATH, STORE_PATH]) {
    const source = await readModule(path);
    assert.equal(/[\u4e00-\u9fff]/.test(source), false, `${path} has no hardcoded Chinese`);
    assert.ok(physicalLines(source) <= 1000, `${path} has ${physicalLines(source)} lines`);
  }
  const store = await readModule(STORE_PATH);
  assert.ok(!store.includes("from 'react'"));
  assert.ok(!store.includes('document.'));
  assert.ok(!store.includes('window.'));
});
