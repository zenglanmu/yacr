// Hatch Pattern Palette contract: the four library tabs, the real patterns they
// list, the selection the host reports, the write plan OK sends, the dialog and
// its chrome-local open state, and the Pattern panel's live entry row.
//
// The palette may only list patterns the host really implements: the rows are
// derived from the one control spec the tool-options strip already uses, so a row
// is always a pattern the strip can pick and the host can resolve. A tab this
// build implements nothing for (ISO, Other Predefined, Custom) lists **no** row
// and carries its own sentence — the suite pins both directions, so neither an
// invented pattern nor a silently empty tab can appear.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { setCommandCatalog } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { toolParameterViews } from '../src/tools/tool-parameters.ts';
import { TOOL_PARAMETER_SPECS } from '../src/tools/tool-parameter-specs.ts';
import {
  HATCH_CREATION_PANELS,
  HATCH_PALETTE_PATTERNS,
  HATCH_PALETTE_TABS,
  HATCH_PATTERN_PALETTE_ACTION,
  HATCH_PATTERN_PALETTE_ITEM,
  hatchPatternPaletteState,
  hatchPatternPaletteWrites,
} from '../src/ribbon/contextual-hatch-create.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const REFERENCE_PRODUCT = /AutoCAD|2024/i;

// The host's own HATCH parameter projections (the defaults the reference app
// opens with: type 0 solid, pattern index 1 = the first implemented entry).
const HATCH_PARAMS = Object.freeze({
  hatchPatternType: 0,
  hatchPattern: 1,
  hatchGradientKind: 0,
  hatchGradientAngle: 0,
  hatchGradientColorA: 1,
  hatchGradientColorB: 5,
  hatchSpacing: 1,
  hatchAngle: 0,
  hatchDouble: false,
  hatchStyle: 0,
});

function hatchTool(params = {}) {
  return { key: 'draw.hatch', points: 0, ready: false, params: { ...HATCH_PARAMS, ...params } };
}

const activeStatus = (params = {}) => ({ tool: hatchTool(params) });

test('the library keeps the four reference tabs, in reference order', () => {
  assert.deepEqual(HATCH_PALETTE_TABS.map(tab => tab.id), ['ansi', 'iso', 'other_predefined', 'custom']);
  assert.deepEqual(HATCH_PALETTE_TABS.map(tab => tab.labelKey), [
    'ribbon.hatch.palette.tab.ansi',
    'ribbon.hatch.palette.tab.iso',
    'ribbon.hatch.palette.tab.other_predefined',
    'ribbon.hatch.palette.tab.custom',
  ]);
  for (const tab of HATCH_PALETTE_TABS) {
    assert.ok(tab.emptyKey.length > 0, `${tab.id} explains its empty state`);
    assert.equal(typeof zh[tab.emptyKey], 'string', `zh-CN ${tab.emptyKey}`);
    assert.equal(typeof en[tab.emptyKey], 'string', `en ${tab.emptyKey}`);
  }
});

test('the listed patterns are exactly the codes the host accepts, named by the strip', () => {
  const spec = TOOL_PARAMETER_SPECS.hatchPattern;
  assert.equal(spec.kind, 'number');
  // One source of truth: the closed 1-based index set the host accepts.
  assert.deepEqual(HATCH_PALETTE_PATTERNS.map(entry => entry.index), [...spec.choices]);
  for (const entry of HATCH_PALETTE_PATTERNS) {
    assert.equal(entry.nameKey, spec.choiceLabelKeys[entry.index],
      `index ${entry.index} is named by the same catalog key the strip uses`);
    assert.equal(typeof zh[entry.nameKey], 'string', `zh-CN ${entry.nameKey}`);
    assert.equal(typeof en[entry.nameKey], 'string', `en ${entry.nameKey}`);
    // Every implemented code is an ANSI-family row in this build; an unclassified
    // code would fall to `other_predefined` rather than disappear.
    assert.equal(entry.tab, 'ansi', `index ${entry.index} lives on the ANSI tab`);
  }
  // The other three tabs exist and are honestly empty: no fabricated row.
  for (const id of ['iso', 'other_predefined', 'custom']) {
    const tab = hatchPatternPaletteState(hatchTool()).tabs.find(entry => entry.id === id);
    assert.deepEqual(tab.patterns, [], `${id} lists nothing`);
    assert.equal(typeof zh[tab.emptyKey], 'string', `zh-CN ${tab.emptyKey}`);
    assert.equal(typeof en[tab.emptyKey], 'string', `en ${tab.emptyKey}`);
  }
});

test('the palette state reads the host selection, never a local default', () => {
  const solid = hatchPatternPaletteState(hatchTool());
  assert.equal(solid.writable, true, 'a running hatch capture can take a pick');
  assert.equal(solid.currentIndex, 1);
  assert.equal(solid.currentTab, 'ansi');
  assert.equal(solid.currentNameKey, 'status.tool_parameter.hatch_pattern.ansi31');
  assert.equal(solid.patternType, 0);
  assert.equal(solid.patternActive, false, 'a solid fill ignores the pattern index');

  const predefined = hatchPatternPaletteState(hatchTool({ hatchPatternType: 2, hatchPattern: 3 }));
  assert.equal(predefined.currentIndex, 3);
  assert.equal(predefined.currentNameKey, 'status.tool_parameter.hatch_pattern.ansi37');
  assert.equal(predefined.patternActive, true);
  // The ANSI tab lists all three implemented rows with the strip's selection.
  assert.deepEqual(
    predefined.tabs.find(tab => tab.id === 'ansi').patterns.map(entry => entry.index),
    [1, 2, 3],
  );

  // HATCHPOINT is the same capture and the same tab, so it takes a pick too.
  assert.equal(hatchPatternPaletteState({ key: 'draw.hatchpoint', params: {} }).writable, true);
  // No tool / another tool: readable but not writable, and no invented selection.
  const idle = hatchPatternPaletteState(null);
  assert.equal(idle.writable, false);
  assert.equal(idle.currentIndex, null);
  assert.equal(idle.currentTab, null);
  assert.equal(idle.currentNameKey, null);
  assert.equal(idle.patternType, null);
  assert.equal(idle.patternActive, false);
  assert.equal(hatchPatternPaletteState({ key: 'draw.line', params: {} }).writable, false);
  // Values the host would not project read as absent, never as a default code.
  for (const params of [{ hatchPattern: 0 }, { hatchPattern: 4 }, { hatchPattern: 1.5 },
    { hatchPattern: '1' }, { hatchPattern: null }]) {
    assert.equal(hatchPatternPaletteState(hatchTool(params)).currentIndex, null,
      `hatchPattern ${JSON.stringify(params.hatchPattern)} is not a projected code`);
  }
  for (const type of [4, -1, 2.5, '2', null]) {
    const state = hatchPatternPaletteState(hatchTool({ hatchPatternType: type }));
    assert.equal(state.patternType, null, `hatchPatternType ${JSON.stringify(type)} is not projected`);
    assert.equal(state.patternActive, false);
  }
});

test('the palette selection agrees with the tool-options strip it writes through', () => {
  for (const params of [{}, { hatchPatternType: 2, hatchPattern: 2 },
    { hatchPatternType: 3, hatchPattern: 3 }, { hatchPattern: 1, hatchPattern: 3 }]) {
    const status = activeStatus(params);
    const view = toolParameterViews(status, () => true).find(entry => entry.key === 'hatchPattern');
    const state = hatchPatternPaletteState(status.tool);
    assert.ok(view, 'the strip projects the hatch pattern row');
    assert.equal(state.currentIndex, view.value, 'one projected value, two surfaces');
    assert.equal(state.patternActive, view.inactive === false, 'one scope rule, two surfaces');
  }
});

test('OK writes the pick on the one tool-parameter channel, in scope order', () => {
  // Under the predefined fill the index alone is the pick.
  assert.deepEqual(hatchPatternPaletteWrites(2, 2), [{ parameter: 'hatchPattern', number: 2 }]);
  // Under solid / user-defined / gradient the fill kind is switched first, so the
  // pick is effective instead of a write the host would ignore.
  for (const type of [0, 1, 3]) {
    assert.deepEqual(hatchPatternPaletteWrites(3, type), [
      { parameter: 'hatchPatternType', number: 2 },
      { parameter: 'hatchPattern', number: 3 },
    ]);
  }
  // A type the host does not project leaves the plan at the index alone.
  assert.deepEqual(hatchPatternPaletteWrites(1, null), [{ parameter: 'hatchPattern', number: 1 }]);
  // A code outside the implemented table writes nothing at all.
  for (const index of [0, 4, 5, -1, 1.5]) {
    assert.deepEqual(hatchPatternPaletteWrites(index, 2), []);
  }
  // The scope code comes from the spec's own `activeWhen`, not a hard-coded 2.
  assert.deepEqual(TOOL_PARAMETER_SPECS.hatchPattern.activeWhen.values, [2]);
});

test('the Pattern panel entry is a live chrome-local action, not a router command', () => {
  const patternPanel = HATCH_CREATION_PANELS.find(panel => panel.id === 'contextual_hatch_create_pattern');
  assert.ok(patternPanel, 'the Pattern panel exists');
  const palette = patternPanel.items.find(item => item.id === 'HATCHPATTERNPALETTE');
  assert.equal(palette, HATCH_PATTERN_PALETTE_ITEM);
  assert.equal(palette.action, HATCH_PATTERN_PALETTE_ACTION);
  assert.equal(palette.command, undefined, 'the palette never rides cad_command');
  assert.equal(palette.pendingKey, undefined, 'a live row states no refusal');
  assert.equal(palette.labelKey, 'ribbon.hatch.create.pattern_palette');
  assert.equal(typeof zh[palette.labelKey], 'string');
  assert.equal(typeof en[palette.labelKey], 'string');
  assert.equal(typeof zh[palette.hintKey], 'string');
  assert.equal(typeof en[palette.hintKey], 'string');
  // The action token is chrome-local: the router knows no such command, so a
  // palette opened from the ribbon can never be mistaken for a document edit.
  assert.equal(HOST_NAMES.includes(HATCH_PATTERN_PALETTE_ACTION), false);
  assert.equal(COMMAND_CATALOG.some(command => command.id === HATCH_PATTERN_PALETTE_ACTION), false);
  // The custom-pattern row beside it stays an honest pending row.
  const custom = patternPanel.items.find(item => item.id === 'HATCHCUSTOMPATTERN');
  assert.equal(typeof custom.pendingKey, 'string');
  assert.equal(custom.action, undefined);
});

test('every palette catalog key exists in both languages and names no reference product', () => {
  const keys = new Set([
    'ribbon.hatch.palette.title',
    'ribbon.hatch.palette.hint',
    'ribbon.hatch.palette.tabs',
    'ribbon.hatch.palette.list',
    'ribbon.hatch.palette.unnamed',
    'ribbon.hatch.palette.index',
    'ribbon.hatch.palette.current',
    'ribbon.hatch.palette.selection',
    'ribbon.hatch.palette.current_none',
    'ribbon.hatch.palette.summary',
    'ribbon.hatch.palette.summary_pattern',
    'ribbon.hatch.palette.summary_type',
    'ribbon.hatch.palette.summary_none',
    'ribbon.hatch.palette.type_active',
    'ribbon.hatch.palette.type_switch',
    'ribbon.hatch.palette.type_unknown',
    'ribbon.hatch.palette.no_capture',
    HATCH_PATTERN_PALETTE_ITEM.hintKey,
  ]);
  for (const tab of HATCH_PALETTE_TABS) {
    keys.add(tab.labelKey);
    keys.add(tab.emptyKey);
  }
  for (const entry of HATCH_PALETTE_PATTERNS) keys.add(entry.nameKey);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    for (const text of [zh[key], en[key]]) {
      assert.equal(REFERENCE_PRODUCT.test(text), false, `${key} must not name the reference product`);
    }
  }
});

test('the dialog and the host render the model, and only the dialog writes', async () => {
  const dialog = await readModule('components/HatchPatternPaletteDialog.tsx');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  // The one write path: the shared tool-parameter channel the strip uses.
  assert.ok(dialog.includes('shell.stepToolParameter(write.parameter, write.number)'),
    'OK writes through shell.stepToolParameter');
  assert.equal(dialog.includes('invoke('), false, 'the dialog never calls an IPC directly');
  // The dialog is a modal portal and it is honest about Help.
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"), 'Help states its pending reason');
  // The chrome-local open state is a plain module store plus one mount point.
  assert.ok(dialog.includes('useSyncExternalStore'));
  assert.ok(dialog.includes('export function openHatchPatternPalette()'));
  assert.ok(dialog.includes('export function HatchPatternPaletteHost()'));
  // Model file: data only, no second write path.
  const model = await readModule('ribbon/contextual-hatch-create.ts');
  assert.equal(model.includes('stepToolParameter('), false);
  assert.equal(model.includes("from 'react'"), false);
  // The dialog reads its rows/state/plan from the model instead of restating them.
  assert.ok(dialog.includes('hatchPatternPaletteState'));
  assert.ok(dialog.includes('hatchPatternPaletteWrites'));
});
