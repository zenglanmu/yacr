// Drawing-symbols panel contracts: the six typed write lines (five paper
// symbols plus the weld symbol over the selected weld bead), the tray row, the
// Drawing ribbon entry and the copy boundaries.
//
// The builders are the only thing the panel adds; the commands already exist on
// the host. These cases pin the exact spelling the host grammar accepts and the
// `null` (report-before-IPC) set for unusable inputs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  BALLOON_SHAPES,
  WELD_SYMBOL_KINDS,
  balloonCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
  weldSymbolCommand,
} from '../src/domains/drawing/symbols.ts';
import { LOADED } from "./balloon-line.ts";

test('the Symbols panel exposes all six typed writers, stays paper-only and shows host refusals', async () => {
  const source = await readModule('domains/drawing/SymbolsPanel.tsx');
  for (const builder of [
    'balloonCommand(',
    'datumFeatureCommand(',
    'geomTolCommand(',
    'surfaceFinishCommand(',
    'holeCalloutCommand(',
    'weldSymbolCommand(',
  ]) {
    assert.ok(source.includes(builder), `the panel dispatches ${builder}`);
  }
  for (const key of [
    'drawing.symbols.item',
    'drawing.symbols.letter',
    'drawing.symbols.text',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.balloon',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.balloon.shape',
    'drawing.balloon.shape.circle',
    'drawing.balloon.shape.square',
    'drawing.balloon.shape.triangle',
    'drawing.balloon.shape.hexagon',
    'drawing.balloon.shape.diamond',
    'drawing.balloon.shape.flag',
    'drawing.balloon.shape.pentagon',
    'drawing.balloon.shape.flag_triangle',
    'drawing.balloon.shape.circular_split_line',
    'drawing.balloon.shape.box',
    'drawing.balloon.shape.square_split_line',
    'drawing.balloon.shape.none',
    'drawing.balloon.shape.underline',
    'drawing.balloon.shape.square_circle_inspection',
    'drawing.symbols.datum',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.surface',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.hole',
    'drawing.symbols.weld_title',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld',
    'drawing.symbols.weld_invalid',
  ]) {
    assert.ok(source.includes(`t('${key}')`) || source.includes(`'${key}'`), `the panel renders ${key}`);
  }
  assert.match(source, /activeSpaceOf\(shell\.status\)\.kind === 'paper'/);
  assert.match(source, /disabled=\{!canInsert\}/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.equal(
    (source.match(/invoke\('cad_command'/g) ?? []).length,
    1,
    'the weld section reuses the single cad_command funnel',
  );
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /drawing\.symbols\.invalid/);
  assert.ok(source.includes("WELD_SYMBOL_KINDS.map("), 'the kind options are driven by the six-kind list');
  assert.ok(source.includes('<select'), 'the kind is a real select over the six kinds');
  assert.match(source, /const \[weldKind, setWeldKind\] = useState<string>\(WELD_SYMBOL_KINDS\[0\]\)/);
  assert.match(source, /const \[weldLength, setWeldLength\] = useState\('40'\)/);
  assert.match(source, /const \[weldAngle, setWeldAngle\] = useState\('45'\)/);
  assert.match(source, /const \[weldLeaderX, setWeldLeaderX\] = useState\(''\);/);
  assert.match(source, /const \[weldLeaderY, setWeldLeaderY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{weldLeaderX\}/);
  assert.match(source, /type="number" step="any" value=\{weldLeaderY\}/);
  assert.match(source, /const \[balloonLeaderX, setBalloonLeaderX\] = useState\(''\);/);
  assert.match(source, /const \[balloonLeaderY, setBalloonLeaderY\] = useState\(''\);/);
  assert.match(source, /const \[balloonShape, setBalloonShape\] = useState<BalloonShape>\('CIRCLE'\);/);
  assert.match(source, /const \[balloonSize, setBalloonSize\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{balloonLeaderX\}/);
  assert.match(source, /type="number" step="any" value=\{balloonLeaderY\}/);
  assert.match(source, /type="text"\s+value=\{balloonSize\}/);
  assert.match(source, /value=\{balloonShape\}/);
  assert.match(source, /BALLOON_SHAPE_OPTIONS\.map\(option =>/);
  assert.match(
    source,
    /balloonCommand\(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape, balloonSize\)/,
    'the balloon section forwards both optional leader targets, the outline shape and the optional size',
  );
  assert.match(source, /const \[datumGuideX, setDatumGuideX\] = useState\(''\);/);
  assert.match(source, /const \[datumGuideY, setDatumGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{datumGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{datumGuideY\}/);
  assert.match(
    source,
    /datumFeatureCommand\(letter, x, y, datumGuideX, datumGuideY\)/,
    'the datum section forwards both optional leader targets',
  );
  assert.match(source, /const \[geoTolGuideX, setGeoTolGuideX\] = useState\(''\);/);
  assert.match(source, /const \[geoTolGuideY, setGeoTolGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{geoTolGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{geoTolGuideY\}/);
  assert.match(
    source,
    /geomTolCommand\(x, y, text, geoTolGuideX, geoTolGuideY\)/,
    'the tolerance section forwards both optional leader targets',
  );
  assert.match(source, /const \[surfaceGuideX, setSurfaceGuideX\] = useState\(''\);/);
  assert.match(source, /const \[surfaceGuideY, setSurfaceGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{surfaceGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{surfaceGuideY\}/);
  assert.match(
    source,
    /surfaceFinishCommand\(x, y, finishText, surfaceGuideX, surfaceGuideY\)/,
    'the surface-finish section forwards both optional leader targets',
  );
  assert.match(source, /const \[holeGuideX, setHoleGuideX\] = useState\(''\);/);
  assert.match(source, /const \[holeGuideY, setHoleGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{holeGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{holeGuideY\}/);
  assert.match(
    source,
    /holeCalloutCommand\(x, y, holeText, holeGuideX, holeGuideY\)/,
    'the hole-callout section forwards both optional leader targets',
  );
  assert.match(
    source,
    /weldSymbolCommand\(weldKind, weldLength, weldAngle, weldLeaderX, weldLeaderY\),\s*'drawing\.symbols\.weld_invalid'/,
    'the weld section reports its own invalid key instead of the paper-coordinate one',
  );
  assert.doesNotMatch(source, /localStorage/);
  assert.doesNotMatch(source, /@tauri-apps/);
});

test('the drawing symbols tray panel is a live drawingSymbols body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.symbols');
  assert.ok(panel, 'the symbols panel is in the mechanical tray');
  assert.equal(panel.kind, 'drawingSymbols');
  assert.equal(panel.titleKey, 'drawing.panel.symbols');
  assert.equal(panel.pendingKey, undefined);
});

test('the Drawing annotate row opens the Symbols panel through the shell action', () => {
  const item = MECHANICAL_RIBBON_TABS
    .flatMap(tab => tab.panels)
    .flatMap(entry => [...entry.items])
    .find(entry => entry.id === 'mechanical.drawing_symbols');
  assert.ok(item, 'the Drawing Symbols row exists');
  assert.equal(
    MECHANICAL_RIBBON_TABS
      .flatMap(tab => tab.panels)
      .flatMap(entry => [...entry.items])
      .filter(entry => entry.id === 'mechanical.drawing_symbols').length,
    1,
    'the weld section adds no ribbon row',
  );
  assert.equal(item.action, SHELL_ACTIONS.drawingSymbols);
  assert.equal(item.labelKey, 'drawing.panel.symbols');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(typeof PANEL_ACTIONS.drawingSymbols, 'function');
  resetDomainStore();
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the symbols copy is bilingual and describes the real static underline and leader', async () => {
  const keys = [
    'drawing.symbols.hint',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.surface',
    'drawing.symbols.hole',
    'drawing.symbols.invalid',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.weld_title',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld',
    'drawing.symbols.weld_invalid',
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], /AutoCAD|2024|SolidWorks|SketchUp|Revit/i, `${locale} ${key} names a product`);
    }
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['drawing.symbols.hint'], /SURFACEFINISH adds an 8 mm underline/);
  assert.match(en['drawing.symbols.hint'], /HOLECALLOUT adds one short 12 x 8 mm leader/);
  assert.doesNotMatch(en['drawing.symbols.hint'], /no leader/i);
  assert.match(en['drawing.symbols.hint'], /Weld symbols offer six kinds \(FILLET\/SQUARE\/V\/BEVEL\/U\/J\)/);
  assert.match(en['drawing.symbols.hint'], /optional paper leader target X\/Y/);
  assert.doesNotMatch(en['drawing.symbols.hint'], /have no symbol library/);
  assert.match(zh['drawing.symbols.hint'], /SURFACEFINISH 带 8 mm 下划线/);
  assert.match(zh['drawing.symbols.hint'], /HOLECALLOUT 带一条 12 x 8 mm 短引线/);
  assert.doesNotMatch(zh['drawing.symbols.hint'], /没有引线/);
  assert.match(zh['drawing.symbols.hint'], /焊缝符号提供六种类型（FILLET\/SQUARE\/V\/BEVEL\/U\/J）/);
  assert.match(zh['drawing.symbols.hint'], /可选的 paper 引线目标 X\/Y/);
  assert.doesNotMatch(zh['drawing.symbols.hint'], /也没有符号库/);
  assert.match(en['drawing.symbols.weld_hint'], /single currently selected weld bead/);
  assert.match(en['drawing.symbols.weld_hint'], /no paper coordinates/);
  assert.match(en['drawing.symbols.weld_hint'], /optional leader target X\/Y adds a leader line and V arrowhead/);
  assert.match(zh['drawing.symbols.weld_hint'], /当前选中的一条焊缝/);
  assert.match(zh['drawing.symbols.weld_hint'], /不需要 paper 坐标/);
  assert.match(zh['drawing.symbols.weld_hint'], /可选填引线目标 X\/Y/);
});

test('both catalogs carry the same drawing.symbols key set including the weld keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('drawing.symbols.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('drawing.symbols.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the drawing.symbols keys stay paired');
  assert.deepEqual(zhKeys, [
    'drawing.symbols.balloon',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.symbols.datum',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.hint',
    'drawing.symbols.hole',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.invalid',
    'drawing.symbols.item',
    'drawing.symbols.letter',
    'drawing.symbols.no_sheet',
    'drawing.symbols.surface',
    'drawing.symbols.surface_text',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.text',
    'drawing.symbols.weld',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_invalid',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_title',
  ]);
});

test('the balloon shape copy is bilingual and the options come from the shared shape list', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const expected: Record<string, [string, string]> = {
    'drawing.balloon.shape': ['形状', 'Shape'],
    'drawing.balloon.shape.circle': ['圆形', 'Circle'],
    'drawing.balloon.shape.square': ['方形', 'Square'],
    'drawing.balloon.shape.triangle': ['三角形', 'Triangle'],
    'drawing.balloon.shape.hexagon': ['六边形', 'Hexagon'],
    'drawing.balloon.shape.diamond': ['菱形', 'Diamond'],
    'drawing.balloon.shape.flag': ['旗形', 'Flag'],
    'drawing.balloon.shape.pentagon': ['五边形', 'Pentagon'],
    'drawing.balloon.shape.flag_triangle': ['三角旗形', 'Flag - Triangle'],
    'drawing.balloon.shape.circular_split_line': ['圆形分线', 'Circular Split Line'],
    'drawing.balloon.shape.box': ['方框', 'Box'],
    'drawing.balloon.shape.square_split_line': ['方形分线', 'Square Split Line'],
    'drawing.balloon.shape.none': ['无', 'None'],
    'drawing.balloon.shape.underline': ['下划线', 'Underline'],
    'drawing.balloon.shape.square_circle_inspection': ['方形圆检验', 'Square Circle Inspection'],
  };
  for (const [key, [zhValue, enValue]] of Object.entries(expected)) {
    assert.equal(zh[key], zhValue, `zh ${key}`);
    assert.equal(en[key], enValue, `en ${key}`);
  }
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('drawing.balloon.shape')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('drawing.balloon.shape')).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.equal(zhKeys.length, 15);
  assert.deepEqual(
    [...BALLOON_SHAPES],
    ['CIRCLE', 'SQUARE', 'TRIANGLE', 'HEXAGON', 'DIAMOND', 'FLAG', 'PENTAGON', 'FLAG_TRIANGLE', 'CIRCULAR_SPLIT_LINE', 'BOX', 'SQUARE_SPLIT_LINE', 'NONE', 'UNDERLINE', 'SQUARE_CIRCLE_INSPECTION'],
    'the shared shape list carries all fourteen styles in SHAPE token order',
  );
});

test('the weld symbols panel and builder stay within the 1000-line budget', async () => {
  for (const path of ['domains/drawing/SymbolsPanel.tsx', 'domains/drawing/symbols.ts']) {
    const source = await readModule(path);
    const lines = source.endsWith('\n')
      ? source.slice(0, -1).split('\n').length
      : source.split('\n').length;
    assert.ok(lines <= 1000, `${path} has ${lines} lines`);
  }
});
