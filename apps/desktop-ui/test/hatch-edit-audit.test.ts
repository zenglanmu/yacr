// Hatch Edit dialog, its two tab pages and the Hatch Pattern Palette hardening
// audit.
//
// The suite reads the dialogs, the shared model, the palette model and both
// stylesheets as text and exercises the pure model builders. It pins the real
// `HATCHEDIT <option>` lines and the two action commands, the palette pick on
// the one tool-parameter channel, distinct empty / no-document / loading /
// error / busy states, input validation (including the plain-decimal limit),
// long-name ellipsis + title, button title/aria/disabled wiring, Tab/Escape/
// focus/backdrop and busy-close guards, nested tab/panel and radio semantics,
// catalog-key closure with no new keys or CJK/product copy, the absence of
// extra I/O or status writes, and the scoped CSS with >=22px touch targets and
// narrow-window scrolling.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  HATCH_EDIT_ACTIONS,
  HATCH_EDIT_ASSOCIATION,
  HATCH_EDIT_FIELDS,
  HATCH_EDIT_FILL_SWITCH,
  HATCH_EDIT_PATTERN_ONLY_KEY,
  HATCH_EDIT_PENDING,
  HATCH_EDIT_UNAVAILABLE_KEY,
  decimal,
  hatchEditAssociationState,
  hatchEditCanRecreate,
  hatchEditCanSeparate,
  hatchEditDraftFrom,
  hatchEditFieldKey,
  hatchEditFieldState,
  hatchEditOriginAvailable,
  hatchEditPendingReasonKey,
  hatchEditPlan,
  hatchEditStatusOf,
  isHatchEditDialogCommand,
} from '../src/cad/hatch-edit.ts';
import {
  HATCH_PALETTE_PATTERNS,
  HATCH_PALETTE_TABS,
  hatchPatternPaletteState,
  hatchPatternPaletteWrites,
} from '../src/ribbon/contextual-hatch-create.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/HatchEditDialog.tsx',
  pages: 'components/HatchEditTabPages.tsx',
  palette: 'components/HatchPatternPaletteDialog.tsx',
  editModel: 'cad/hatch-edit.ts',
  fillModel: 'cad/fill-pattern.ts',
  paletteModel: 'ribbon/contextual-hatch-create.ts',
  editCss: 'components/hatch-edit-dialog.css',
  paletteCss: 'components/hatch-pattern-palette.css',
};

const SOURCES = [
  COMPONENTS.dialog,
  COMPONENTS.pages,
  COMPONENTS.palette,
  COMPONENTS.editModel,
  COMPONENTS.fillModel,
  COMPONENTS.paletteModel,
];

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function buttonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<Button', textIndex);
  const end = source.indexOf('</Button>', textIndex);
  return source.slice(start, end);
}

const PATTERN_EDIT = Object.freeze({
  entityId: '42',
  layer: 'WALLS',
  fill: 'pattern',
  patternType: 'PREDEFINED',
  pattern: 'ANSI31',
  scale: 2.5,
  angle: 45,
  style: 'NORMAL',
  color: { mode: 'explicit', rgb: [255, 0, 0], aci: 1 },
  transparency: { mode: 'explicit', percent: 25 },
  gradient: null,
  patternOrigin: [1.5, -2],
  loopCount: 2,
  associative: true,
});

const SOLID_EDIT = Object.freeze({
  ...PATTERN_EDIT,
  fill: 'solid',
  pattern: null,
  patternOrigin: null,
  loopCount: 1,
  associative: false,
});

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

function planFor(base, patch) {
  return hatchEditPlan(base, { ...hatchEditDraftFrom(base), ...patch });
}

test('empty, no-document, loading, error, busy and empty-tab states stay distinct', async () => {
  assert.equal(hatchEditStatusOf(null), null);
  assert.equal(hatchEditStatusOf({}), null);
  const parsed = hatchEditStatusOf({ hatchEdit: PATTERN_EDIT });
  assert.ok(parsed);
  assert.equal(parsed.entityId, '42');
  assert.deepEqual(parsed.patternOrigin, [1.5, -2]);
  assert.equal(parsed.associative, true);
  assert.equal(parsed.color.aci, 1);
  assert.equal(hatchEditStatusOf({ hatchEdit: { ...PATTERN_EDIT, patternOrigin: undefined } }).patternOrigin, null);
  assert.deepEqual(
    hatchEditStatusOf({ hatchEdit: { ...PATTERN_EDIT, gradient: { name: 'LINEAR', twoColor: false } } }).gradient,
    { name: 'LINEAR', twoColor: false },
  );
  for (const bad of [
    { ...PATTERN_EDIT, entityId: '' },
    { ...PATTERN_EDIT, fill: 'dots' },
    { ...PATTERN_EDIT, patternType: 'OTHER' },
    { ...PATTERN_EDIT, style: 'SIDEWAYS' },
    { ...PATTERN_EDIT, color: { mode: 'explicit', rgb: [1, 2], aci: 1 } },
    { ...PATTERN_EDIT, color: { mode: 'explicit', rgb: [1, 2, 3], aci: 256 } },
    { ...PATTERN_EDIT, transparency: { mode: 'explicit', percent: 101 } },
    { ...PATTERN_EDIT, patternOrigin: [1] },
    { ...PATTERN_EDIT, loopCount: -1 },
    { ...PATTERN_EDIT, associative: 'yes' },
    { ...PATTERN_EDIT, gradient: { name: 5, twoColor: false } },
  ]) {
    assert.equal(hatchEditStatusOf({ hatchEdit: bad }), null);
  }

  const dialog = await readModule(COMPONENTS.dialog);
  assert.ok(dialog.includes('const dialogLoading = Boolean(shell.status?.loading);'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !dialogLoading;'));
  assert.ok(dialog.includes("t(dialogLoading ? 'field.loading' : 'hatch_edit.no_document')"));
  assert.ok(dialog.includes("t('hatch_edit.no_selection')"));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes("t('layers.states.busy')"));
  assert.ok(dialog.includes('{busy ? ('));
  assert.ok(dialog.includes('setError(null)'));
  assert.ok(dialog.includes('setNotice(null)'));
  assert.ok(dialog.includes('t(problems[0].key)'));
  assert.ok(dialog.includes("t('hatch_edit.error.failed'"));
  assert.ok(dialog.includes("t('hatch_edit.error.partial'"));
  assert.ok(dialog.includes('t(next.problems[0].key)'));
  assert.ok(dialog.includes("t('hatch_edit.applied', { count: 1 })"));
  assert.equal(hatchEditPendingReasonKey('boundarySet'), HATCH_EDIT_UNAVAILABLE_KEY);
  assert.equal(hatchEditPendingReasonKey('not-a-row'), null);
  assert.equal(HATCH_EDIT_PATTERN_ONLY_KEY, 'hatch_edit.pattern_only');

  const palette = await readModule(COMPONENTS.palette);
  assert.ok(palette.includes("t('ribbon.hatch.palette.no_capture')"));
  assert.ok(palette.includes('role="status"'));
  assert.ok(palette.includes('data-tab-empty={active.id}'));
  assert.ok(palette.includes('t(active.emptyKey)'));
  assert.ok(palette.includes("t('ribbon.hatch.palette.current_none')"));
  assert.ok(palette.includes('t(state.currentNameKey)'));
});

test('real fields seed from the host status and assemble exact HATCHEDIT option lines', () => {
  assert.deepEqual(
    HATCH_EDIT_FIELDS.map(field => [field.id, field.option, field.patternOnly]),
    [
      ['patternType', 'PATTERNTYPE', false],
      ['pattern', 'PATTERN', true],
      ['angle', 'ANGLE', true],
      ['scale', 'SCALE', true],
      ['origin', 'ORIGIN', true],
      ['color', 'COLOR', false],
      ['transparency', 'TRANSPARENCY', false],
      ['layer', 'LAYER', false],
      ['style', 'STYLE', false],
      ['drawOrder', 'DRAWORDER', false],
    ],
  );
  for (const field of HATCH_EDIT_FIELDS) {
    assert.equal(hatchEditFieldKey(field.id), field.labelKey);
    assert.equal(typeof en[field.labelKey], 'string', `en ${field.labelKey}`);
    assert.equal(typeof zh[field.labelKey], 'string', `zh ${field.labelKey}`);
  }
  assert.equal(hatchEditFieldKey('unknown'), '');
  assert.equal(hatchEditFieldState(PATTERN_EDIT, 'angle'), 'live');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'angle'), 'patternOnly');
  assert.equal(hatchEditFieldState(SOLID_EDIT, 'color'), 'live');
  assert.equal(hatchEditFieldState(null, 'color'), 'missing');
  assert.equal(hatchEditFieldState(PATTERN_EDIT, 'unknown'), 'missing');

  const draft = hatchEditDraftFrom(PATTERN_EDIT);
  assert.deepEqual(draft, {
    patternType: 'PREDEFINED',
    pattern: 'ANSI31',
    angle: '45',
    scale: '2.5',
    style: 'NORMAL',
    color: { kind: 'aci', aci: 1 },
    transparency: { kind: 'percent', percent: 25 },
    layer: 'WALLS',
    fill: 'keep',
    originMode: 'specified',
    originX: '1.5',
    originY: '-2',
    drawOrder: 'keep',
  });
  // Stored forms the command cannot express stay `keep` and write nothing.
  assert.deepEqual(
    hatchEditDraftFrom({
      ...PATTERN_EDIT,
      color: { mode: 'byblock', rgb: null, aci: null },
      transparency: { mode: 'byblock', percent: null },
    }).color,
    { kind: 'keep' },
  );
  assert.deepEqual(
    hatchEditDraftFrom({
      ...PATTERN_EDIT,
      color: { mode: 'explicit', rgb: [10, 20, 30], aci: null },
      transparency: { mode: 'explicit', percent: 95 },
    }).color,
    { kind: 'keep' },
  );
  assert.deepEqual(
    hatchEditDraftFrom({ ...PATTERN_EDIT, transparency: { mode: 'explicit', percent: 95 } }).transparency,
    { kind: 'keep' },
  );
  const oldHost = hatchEditDraftFrom({ ...PATTERN_EDIT, patternOrigin: null });
  assert.equal(oldHost.originMode, 'current');
  assert.equal(oldHost.originX, '');
  assert.equal(oldHost.originY, '');
  assert.equal(hatchEditOriginAvailable(PATTERN_EDIT), true);
  assert.equal(hatchEditOriginAvailable({ ...PATTERN_EDIT, patternOrigin: null }), false);
  assert.equal(hatchEditOriginAvailable(SOLID_EDIT), false);
  assert.equal(hatchEditCanRecreate(PATTERN_EDIT), true);
  assert.equal(hatchEditCanRecreate({ ...PATTERN_EDIT, loopCount: 0 }), false);
  assert.equal(hatchEditCanSeparate(PATTERN_EDIT), true);
  assert.equal(hatchEditCanSeparate({ ...PATTERN_EDIT, loopCount: 1 }), false);
  assert.equal(hatchEditAssociationState(PATTERN_EDIT), 'associated');
  assert.equal(hatchEditAssociationState({ ...PATTERN_EDIT, associative: false }), 'unassociated');
  assert.equal(hatchEditAssociationState(null), 'missing');
  assert.equal(isHatchEditDialogCommand(' hatchedit '), true);
  assert.equal(isHatchEditDialogCommand('HATCHEDIT PATTERN ANSI31'), false);

  // Full pattern draft: one option per line in host order.
  const full = planFor(PATTERN_EDIT, {
    pattern: 'ANSI37',
    patternType: 'CUSTOM',
    angle: '30',
    scale: '4',
    originMode: 'specified',
    originX: '3',
    originY: '-4',
    style: 'OUTER',
    color: { kind: 'aci', aci: 30 },
    transparency: { kind: 'percent', percent: 40 },
    drawOrder: 'behind',
    layer: 'NEWLAYER',
  });
  assert.deepEqual(full.problems, []);
  assert.deepEqual(full.lines, [
    'HATCHEDIT PATTERN ANSI37',
    'HATCHEDIT PATTERNTYPE CUSTOM',
    'HATCHEDIT ANGLE 30',
    'HATCHEDIT SCALE 4',
    'HATCHEDIT ORIGIN 3 -4',
    'HATCHEDIT STYLE OUTER',
    'HATCHEDIT COLOR 30',
    'HATCHEDIT TRANSPARENCY 40',
    'HATCHEDIT DRAWORDER BEHIND',
    'HATCHEDIT LAYER NEWLAYER',
  ]);
  for (const line of full.lines) {
    assert.ok(line.startsWith('HATCHEDIT '), line);
    assert.equal(
      ARGUMENT_COMMANDS.HATCHEDIT.parse(line.slice('HATCHEDIT '.length)),
      true,
      `local grammar admits ${line}`,
    );
  }

  // Switching away from a pattern skips the pattern-only lines entirely.
  const solid = planFor(PATTERN_EDIT, {
    fill: 'solid',
    pattern: 'ANSI37',
    angle: '10',
    scale: '9',
    originMode: 'specified',
    originX: '5',
    originY: '5',
    style: 'OUTER',
  });
  assert.deepEqual(solid.problems, []);
  assert.deepEqual(solid.lines, ['HATCHEDIT SOLID', 'HATCHEDIT STYLE OUTER']);
  // Pattern-only invalid text is not validated when the target fill is not a pattern.
  assert.deepEqual(planFor(PATTERN_EDIT, { fill: 'solid', pattern: '', scale: '0' }).lines, ['HATCHEDIT SOLID']);
  // Solid -> gradient is one GRADIENT line.
  assert.deepEqual(planFor(SOLID_EDIT, { fill: 'gradient' }).lines, ['HATCHEDIT GRADIENT']);
  // PATTERNTYPE is not pattern-only: the host accepts it on a solid fill.
  assert.deepEqual(planFor(SOLID_EDIT, { patternType: 'CUSTOM' }).lines, ['HATCHEDIT PATTERNTYPE CUSTOM']);
  // Origin: current writes 0 0 only when the stored origin is displaced.
  assert.deepEqual(planFor(PATTERN_EDIT, { originMode: 'current' }).lines, ['HATCHEDIT ORIGIN 0 0']);
  assert.deepEqual(
    planFor({ ...PATTERN_EDIT, patternOrigin: [0, 0] }, { originMode: 'current' }).lines,
    [],
  );
  // ByLayer colour / transparency each write their one keyword line.
  assert.deepEqual(
    planFor(PATTERN_EDIT, { color: { kind: 'bylayer' }, transparency: { kind: 'bylayer' } }).lines,
    ['HATCHEDIT COLOR BYLAYER', 'HATCHEDIT TRANSPARENCY BYLAYER'],
  );
  // Old host without the additive origin row never writes ORIGIN.
  assert.deepEqual(
    planFor({ ...PATTERN_EDIT, patternOrigin: null }, {
      originMode: 'specified',
      originX: '9',
      originY: '9',
    }).lines,
    [],
  );
  // No-op, equivalent spellings and case-insensitive names produce no line.
  assert.deepEqual(planFor(PATTERN_EDIT, {}), { lines: [], problems: [] });
  assert.deepEqual(planFor(PATTERN_EDIT, {
    pattern: 'ansi31',
    angle: '45.000',
    scale: '2.500',
    layer: 'walls',
    originX: '1.5',
    originY: '-2',
  }).lines, []);
  // Keep drafts for stored forms the command cannot express write nothing.
  assert.deepEqual(
    planFor(PATTERN_EDIT, { color: { kind: 'keep' }, transparency: { kind: 'keep' } }).lines,
    [],
  );
  assert.equal(HATCH_EDIT_ACTIONS.recreateBoundary, 'HATCHEDIT RECREATEBOUNDARY');
  assert.equal(HATCH_EDIT_ACTIONS.separate, 'HATCHEDIT SEPARATE');
  assert.equal(HATCH_EDIT_ASSOCIATION.associate, 'HATCHEDIT ASSOCIATE');
  assert.equal(HATCH_EDIT_ASSOCIATION.disassociate, 'HATCHEDIT DISASSOCIATE');
  assert.equal(HATCH_EDIT_FILL_SWITCH.solid, 'HATCHEDIT SOLID');
  assert.equal(HATCH_EDIT_FILL_SWITCH.gradient, 'HATCHEDIT GRADIENT');
});

test('malformed drafts are refused locally with no partial lines', () => {
  const expectProblem = (base, patch, key) => {
    const plan = planFor(base, patch);
    assert.ok(plan.problems.some(problem => problem.key === key), `${key}: ${JSON.stringify(plan.problems)}`);
    assert.deepEqual(plan.lines, [], `${key}: no partial lines`);
  };

  expectProblem(PATTERN_EDIT, { pattern: '' }, 'hatch_edit.error.pattern_name');
  expectProblem(PATTERN_EDIT, { pattern: 'ANSI 31' }, 'hatch_edit.error.pattern_name');
  expectProblem(PATTERN_EDIT, { pattern: 'ANSI31\t2' }, 'hatch_edit.error.pattern_name');
  assert.deepEqual(planFor({ ...PATTERN_EDIT, pattern: null }, { pattern: '' }).problems, []);

  for (const angle of ['abc', 'Infinity', '-Infinity', '1e309', '1e21']) {
    expectProblem(PATTERN_EDIT, { angle }, 'hatch_edit.error.angle');
  }
  for (const scale of ['0', '-1', 'abc', 'Infinity', '1e-20', '1e21']) {
    expectProblem(PATTERN_EDIT, { scale }, 'hatch_edit.error.scale');
  }
  for (const originX of ['abc', '', 'Infinity', '1e21']) {
    expectProblem(
      PATTERN_EDIT,
      { originMode: 'specified', originX, originY: '0' },
      'hatch_edit.error.origin',
    );
  }
  expectProblem(
    PATTERN_EDIT,
    { originMode: 'specified', originX: '1', originY: 'abc' },
    'hatch_edit.error.origin',
  );
  for (const aci of [0, 256, 1.5, Number.NaN]) {
    expectProblem(PATTERN_EDIT, { color: { kind: 'aci', aci } }, 'hatch_edit.error.color');
  }
  for (const percent of [-1, 91, 1.5, Number.NaN]) {
    expectProblem(PATTERN_EDIT, { transparency: { kind: 'percent', percent } }, 'hatch_edit.error.transparency');
  }
  expectProblem(PATTERN_EDIT, { layer: '   ' }, 'hatch_edit.error.layer');
  // One bad field blocks every otherwise valid line.
  const mixed = planFor(PATTERN_EDIT, { pattern: 'ANSI37', scale: '0', layer: 'OTHER' });
  assert.ok(mixed.problems.length > 0);
  assert.deepEqual(mixed.lines, []);

  // The plain-decimal printer never emits an exponent spelling.
  assert.equal(decimal(1e21, 9), '');
  assert.equal(decimal(-1e21, 12), '');
  assert.equal(decimal(1e-7, 9), '0.0000001');
  assert.equal(decimal(1e-20, 12), '0');
  assert.equal(decimal(12.34, 4), '12.34');
  assert.equal(decimal(-0, 3), '0');
  assert.equal(decimal(Number.NaN, 3), '');
  assert.equal(decimal(Number.POSITIVE_INFINITY, 3), '');
});

test('palette selection reads host state and writes only the real pattern channel', async () => {
  assert.deepEqual(HATCH_PALETTE_TABS.map(tab => tab.id), ['ansi', 'iso', 'other_predefined', 'custom']);
  assert.deepEqual(HATCH_PALETTE_PATTERNS.map(entry => entry.index), [1, 2, 3]);
  for (const tab of HATCH_PALETTE_TABS) {
    assert.equal(typeof en[tab.labelKey], 'string', tab.labelKey);
    assert.equal(typeof zh[tab.labelKey], 'string', tab.labelKey);
    assert.equal(typeof en[tab.emptyKey], 'string', tab.emptyKey);
    assert.equal(typeof zh[tab.emptyKey], 'string', tab.emptyKey);
  }
  const solid = hatchPatternPaletteState(hatchTool());
  assert.equal(solid.writable, true);
  assert.equal(solid.currentIndex, 1);
  assert.equal(solid.currentTab, 'ansi');
  assert.equal(solid.patternType, 0);
  assert.equal(solid.patternActive, false);
  assert.equal(solid.tabs.find(tab => tab.id === 'ansi').patterns.length, 3);
  for (const id of ['iso', 'other_predefined', 'custom']) {
    assert.deepEqual(solid.tabs.find(tab => tab.id === id).patterns, []);
  }
  const predefined = hatchPatternPaletteState(hatchTool({ hatchPatternType: 2, hatchPattern: 3 }));
  assert.equal(predefined.currentIndex, 3);
  assert.equal(predefined.patternActive, true);
  assert.equal(predefined.currentNameKey, 'status.tool_parameter.hatch_pattern.ansi37');
  assert.equal(hatchPatternPaletteState({ key: 'draw.hatchpoint', params: {} }).writable, true);
  assert.equal(hatchPatternPaletteState({ key: 'draw.line', params: {} }).writable, false);
  const idle = hatchPatternPaletteState(null);
  assert.equal(idle.writable, false);
  assert.equal(idle.currentIndex, null);
  assert.equal(idle.currentTab, null);
  assert.equal(idle.patternType, null);
  assert.equal(idle.currentNameKey, null);
  for (const params of [{ hatchPattern: 0 }, { hatchPattern: 4 }, { hatchPattern: 1.5 }, { hatchPattern: '1' }, { hatchPattern: null }]) {
    assert.equal(hatchPatternPaletteState(hatchTool(params)).currentIndex, null);
  }
  for (const type of [4, -1, 2.5, '2', null]) {
    const state = hatchPatternPaletteState(hatchTool({ hatchPatternType: type }));
    assert.equal(state.patternType, null);
    assert.equal(state.patternActive, false);
  }

  assert.deepEqual(hatchPatternPaletteWrites(2, 2), [{ parameter: 'hatchPattern', number: 2 }]);
  for (const type of [0, 1, 3]) {
    assert.deepEqual(hatchPatternPaletteWrites(3, type), [
      { parameter: 'hatchPatternType', number: 2 },
      { parameter: 'hatchPattern', number: 3 },
    ]);
  }
  assert.deepEqual(hatchPatternPaletteWrites(1, null), [{ parameter: 'hatchPattern', number: 1 }]);
  for (const index of [0, 4, 5, -1, 1.5]) {
    assert.deepEqual(hatchPatternPaletteWrites(index, 2), []);
  }

  const palette = await readModule(COMPONENTS.palette);
  assert.ok(palette.includes('hatchPatternPaletteState'));
  assert.ok(palette.includes('hatchPatternPaletteWrites'));
  assert.ok(palette.includes('shell.stepToolParameter(write.parameter, write.number)'));
  assert.ok(palette.includes('const unchanged = picked !== null && picked === state.currentIndex && state.patternActive;'));
  assert.ok(palette.includes('const canApply = state.writable && effective !== null && writes.length > 0 && !unchanged;'));
  assert.equal(palette.includes('submitCommand'), false, 'palette never rides the command funnel');
  assert.equal(palette.includes('invoke('), false, 'no direct IPC in the palette');
  assert.ok(palette.includes('export function openHatchPatternPalette()'));
  assert.ok(palette.includes('export function HatchPatternPaletteHost()'));
  assert.ok(palette.includes('useSyncExternalStore'));
  const paletteModel = await readModule(COMPONENTS.paletteModel);
  assert.equal(paletteModel.includes('stepToolParameter('), false, 'model never writes');
  assert.equal(paletteModel.includes("from 'react'"), false, 'model is data only');
});

test('the dialog writes only through the one command funnel and real action lines', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const pages = await readModule(COMPONENTS.pages);
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'));
  for (const reference of [
    'HATCH_EDIT_ACTIONS.recreateBoundary',
    'HATCH_EDIT_ACTIONS.separate',
    'HATCH_EDIT_ASSOCIATION.disassociate',
    't(next.problems[0].key)',
    'hatchEditCanRecreate',
    'hatchEditCanSeparate',
  ]) {
    assert.ok(dialog.includes(reference), reference);
  }
  assert.equal(DIRECT_INVOKE.test(stripComments(dialog)), false, 'no direct invoke in the dialog');
  assert.equal(DIRECT_INVOKE.test(stripComments(pages)), false, 'no direct invoke in the pages');
  assert.equal(stripComments(dialog).includes('cad_command'), false);
  assert.equal(stripComments(dialog).includes('sendCadCommand'), false);
  assert.equal(stripComments(pages).includes('submitCommand'), false, 'pages only call update');
  assert.equal(stripComments(pages).includes('runAction'), false, 'pages never submit actions');
  assert.ok(dialog.includes('if (!hasDocument || edit === null || values === null || busy) return;'));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('dialog.options.cancel')"));
  assert.ok(dialog.includes("t('dialog.options.help')"));
  assert.ok(dialog.includes("t('dialog.options.help_pending')"));
  assert.equal(dialog.includes("t('dialog.options.apply')"), false);
  assert.ok(dialog.includes('data-pending'));
});

test('controls expose labels, titles, disabled states and long-name ellipsis', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const pages = await readModule(COMPONENTS.pages);
  const palette = await readModule(COMPONENTS.palette);
  const editCss = await readModule(COMPONENTS.editCss);
  const paletteCss = await readModule(COMPONENTS.paletteCss);

  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="hatch-edit-heading"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('ref={dialogRef}'));
  assert.ok(pages.includes('title={label}'));
  assert.ok(dialog.includes('title={targetText}'));
  assert.ok(pages.includes('title={gradientText}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.field.pattern\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.field.pattern_type\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.field.color\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.field.angle\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.field.scale\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.origin.x\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.origin.y\')}'));
  assert.ok(pages.includes('role="radiogroup"'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.group.origin\')}'));
  assert.ok(pages.includes('aria-label={t(\'hatch_edit.group.gradient\')}'));
  assert.ok(dialog.includes('aria-label={t(\'hatch_edit.field.associative\')}'));
  assert.ok(dialog.includes('aria-label={t(\'ribbon.hatch.edit.draw_order\')}'));
  assert.ok(dialog.includes('aria-label={t(\'hatch_edit.field.layer\')}'));
  assert.ok(dialog.includes('aria-label={t(\'hatch_edit.field.transparency\')}'));
  assert.ok(dialog.includes('aria-label={t(\'hatch_edit.transparency.percent\')}'));
  assert.ok(dialog.includes('aria-label={t(\'ribbon.hatch.create.island_detection\')}'));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  const closeSlice = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndex), dialog.indexOf('/>', closeIndex) + 2);
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));
  const cancelIndex = dialog.lastIndexOf("t('dialog.options.cancel')");
  const cancelSlice = buttonSliceAt(dialog, cancelIndex);
  assert.ok(cancelSlice.includes('disabled={busy}'));
  assert.ok(cancelSlice.includes("title={busy ? t('linux.busy') : undefined}"));
  assert.ok(cancelSlice.includes('onClick={requestClose}'));
  const okIndex = dialog.indexOf("t('dialog.options.ok')");
  const okSlice = buttonSliceAt(dialog, okIndex);
  assert.ok(okSlice.includes('disabled={disabled}'));
  assert.ok(okSlice.includes('title={okTitle}'));
  assert.ok(okSlice.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('disabled={busy || !hasDocument || !recreateAvailable}'));
  assert.ok(dialog.includes('title={recreateTitle}'));
  assert.ok(dialog.includes('disabled={busy || !hasDocument || !separateAvailable}'));
  assert.ok(dialog.includes('title={separateTitle}'));
  assert.ok(dialog.includes('title={associationTitle}'));
  assert.ok(dialog.includes('disabled={busy || !hasDocument || !associationAvailable}'));
  assert.ok(dialog.includes("title={busy ? t('linux.busy') : t('hatch_edit.more_options')}"));
  assert.ok(dialog.includes('pressed={moreOpen}'));
  assert.ok(dialog.includes("title={t('dialog.options.help_pending')}"));
  assert.ok(pages.includes('const disabledTitle = busy'));
  assert.ok(pages.includes('title={disabledTitle}'));
  assert.ok(dialog.includes("title={unavailable}"));
  assert.ok(pages.includes("title={unavailable}"));

  assert.ok(palette.includes('role="dialog"'));
  assert.ok(palette.includes('aria-modal="true"'));
  assert.ok(palette.includes('aria-labelledby="hatch-palette-heading"'));
  assert.ok(palette.includes('tabIndex={-1}'));
  assert.ok(palette.includes('ref={dialogRef}'));
  assert.ok(palette.includes('role="tablist"'));
  assert.ok(palette.includes('role="tab"'));
  assert.ok(palette.includes('aria-selected={selected}'));
  assert.ok(palette.includes('aria-controls="hatch-palette-panel"'));
  assert.ok(palette.includes('role="tabpanel"'));
  assert.ok(palette.includes('id="hatch-palette-panel"'));
  assert.ok(palette.includes('aria-labelledby={`hatch-palette-tab-${active.id}`}'));
  assert.ok(palette.includes('title={t(entry.labelKey)}'));
  assert.ok(palette.includes('<span className="hatch-palette__name" title={name}>{name}</span>'));
  assert.ok(palette.includes('title={currentName}'));
  assert.ok(palette.includes('title={effectiveName ?? undefined}'));
  assert.ok(palette.includes('disabled={!canApply}'));
  assert.ok(palette.includes('title={applyTitle}'));
  assert.ok(palette.includes('disabled={!state.writable}'));
  assert.ok(palette.includes('role="radiogroup"'));
  assert.ok(palette.includes("aria-label={t('ribbon.hatch.palette.list')}"));
  assert.ok(palette.includes("label={t('dialog.options.close')}"));
  assert.ok(palette.includes("title={t('dialog.options.help_pending')}"));

  // Long names/labels ellipsize and carry their full text as a title.
  for (const [css, selector, expected] of [
    [editCss, '.hatch-edit__label', { overflow: 'hidden', 'text-overflow': 'ellipsis', 'white-space': 'nowrap' }],
    [editCss, '.hatch-edit__target-text span', { overflow: 'hidden', 'text-overflow': 'ellipsis', 'white-space': 'nowrap' }],
    [editCss, '.hatch-edit__gradient', { overflow: 'hidden', 'text-overflow': 'ellipsis', 'white-space': 'nowrap' }],
    [paletteCss, '.hatch-palette__name', { 'min-width': '0', overflow: 'hidden', 'text-overflow': 'ellipsis', 'white-space': 'nowrap' }],
    [paletteCss, '.hatch-palette__details dd', { 'white-space': 'nowrap', overflow: 'hidden', 'text-overflow': 'ellipsis' }],
  ]) {
    const rule = declarationsFor(css, selector);
    for (const [property, value] of Object.entries(expected)) {
      assert.equal(rule[property], value, `${selector} ${property}`);
    }
  }
});

test('focus, Tab containment, Escape, backdrop and busy close stay guarded', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const palette = await readModule(COMPONENTS.palette);
  const pages = await readModule(COMPONENTS.pages);

  for (const [name, source] of [['dialog', dialog], ['palette', palette]]) {
    assert.ok(source.includes('const FOCUSABLE = ['), `${name}: focusable list`);
    for (const selector of [
      "'button:not([disabled])'",
      "'[href]'",
      "'input:not([disabled])'",
      "'select:not([disabled])'",
      "'textarea:not([disabled])'",
      "'[tabindex]:not([tabindex=\"-1\"])'",
    ]) {
      assert.ok(source.includes(selector), `${name}: focusable ${selector}`);
    }
    assert.ok(source.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'), name);
    assert.ok(source.includes('trapTabKey(event, dialogRef.current)'), `${name}: traps Tab`);
    assert.ok(source.includes('const inside = active !== null && active !== node && node.contains(active);'), name);
    assert.ok(source.includes('event.shiftKey && (!inside || active === first)'), `${name}: wraps backwards`);
    assert.ok(source.includes('!event.shiftKey && (!inside || active === last)'), `${name}: wraps forwards`);
    assert.ok(source.includes('last.focus({ preventScroll: true });'), name);
    assert.ok(source.includes('first.focus({ preventScroll: true });'), name);
    assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'), `${name}: IME guard`);
    assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"), name);
    assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown, true)"), name);
    assert.ok(source.includes('event.preventDefault();'));
    assert.ok(source.includes('event.stopPropagation();'));
    assert.ok(source.includes('const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;'), name);
    assert.ok(source.includes('document.contains(previous)'), `${name}: restores only a live opener`);
    assert.ok(source.includes('previous.focus({ preventScroll: true })'), `${name}: focus restore`);
    assert.ok(source.includes('role="dialog"'));
    assert.ok(source.includes('aria-modal="true"'));
    assert.ok(source.includes('tabIndex={-1}'));
    assert.ok(source.includes('ref={dialogRef}'));
    assert.ok(source.includes('onKeyDown={event => event.stopPropagation()}'), `${name}: keeps keys inside the modal`);
    assert.equal((source.match(/role="dialog"/g) ?? []).length, 1, `${name}: one modal level`);
  }

  // Hatch Edit: Escape/backdrop/Close/Cancel all share requestClose, which
  // refuses to dismiss while a write is in flight.
  assert.ok(dialog.includes('function requestClose(): void {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  const escapeAt = dialog.indexOf("if (event.key !== 'Escape') return;");
  const preventAt = dialog.indexOf('event.preventDefault();', escapeAt);
  const stopAt = dialog.indexOf('event.stopPropagation();', escapeAt);
  const closeAt = dialog.indexOf('requestClose();', escapeAt);
  assert.ok(escapeAt >= 0 && preventAt > escapeAt && stopAt > preventAt && closeAt > stopAt);
  assert.ok(dialog.includes('}, [busy, onClose]);'));
  assert.ok(dialog.includes('if (target !== null && !target.disabled) target.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('else dialogRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));

  // Palette: Escape/backdrop close the synchronous pick dialog; disabled rows
  // never take initial focus, falling back to the active tab.
  assert.ok(palette.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(palette.includes('if (row instanceof HTMLInputElement && !row.disabled) row.focus({ preventScroll: true });'));
  assert.ok(palette.includes('else tabRefs.current[active.id]?.focus({ preventScroll: true });'));
  assert.ok(palette.includes('}, [onClose]);'));

  // Nested tab/panel and radio-group wiring.
  assert.ok(dialog.includes('id={`hatch-edit-tab-${entry}`}'));
  assert.ok(dialog.includes('aria-controls={`hatch-edit-panel-${entry}`}'));
  assert.ok(dialog.includes('id={`hatch-edit-panel-${tab}`}'));
  assert.ok(dialog.includes('aria-labelledby={`hatch-edit-tab-${tab}`}'));
  assert.ok(pages.includes('role="radiogroup"'));
  assert.ok(pages.includes('name="hatch-edit-origin"'));
  assert.ok(pages.includes('name="hatch-edit-gradient"'));
  assert.ok(palette.includes('name="hatch-palette-pattern"'));
  assert.ok(palette.includes('role="tablist"'));
  assert.ok(palette.includes('role="tabpanel"'));
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const modules = {};
  for (const name of SOURCES) modules[name] = await readModule(name);
  const cssModules = {
    [COMPONENTS.editCss]: await readModule(COMPONENTS.editCss),
    [COMPONENTS.paletteCss]: await readModule(COMPONENTS.paletteCss),
  };

  for (const [name, source] of Object.entries({ ...modules, ...cssModules })) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of Object.entries(modules)) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status command/write`);
  }
  for (const name of [COMPONENTS.dialog, COMPONENTS.pages, COMPONENTS.palette, COMPONENTS.editModel, COMPONENTS.fillModel, COMPONENTS.paletteModel]) {
    assert.equal(DIRECT_INVOKE.test(stripComments(modules[name])), false, `${name}: no direct invoke()`);
  }
  assert.ok(stripComments(modules[COMPONENTS.dialog]).includes('shell.submitCommand(line)'));
  assert.ok(stripComments(modules[COMPONENTS.palette]).includes('shell.stepToolParameter(write.parameter, write.number)'));
  assert.ok(modules[COMPONENTS.paletteModel].includes('hatchPatternPaletteWrites'));
  assert.equal(modules[COMPONENTS.editModel].includes("from 'react'"), false);
  assert.equal(modules[COMPONENTS.fillModel].includes("from 'react'"), false);

  // Every static catalog key referenced by the sources exists in both shipped
  // catalogs with matching placeholders; no new key was introduced.
  const KEY_PREFIXES = ['hatch_edit.', 'ribbon.', 'dialog.', 'field.', 'linux.', 'layers.', 'tool.', 'status.', 'concept.'];
  const keys = new Set([
    'hatch_edit.fill.solid', 'hatch_edit.fill.pattern', 'hatch_edit.fill.gradient',
    ...HATCH_EDIT_PENDING.flatMap(row => [row.labelKey, row.reasonKey]).filter(key => key.startsWith('hatch_edit.')),
    ...HATCH_EDIT_FIELDS.map(field => field.labelKey),
    ...HATCH_PALETTE_TABS.flatMap(tab => [tab.labelKey, tab.emptyKey]),
    ...HATCH_PALETTE_PATTERNS.map(entry => entry.nameKey),
  ]);
  for (const source of Object.values(modules)) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      if (KEY_PREFIXES.some(prefix => match[1].startsWith(prefix))) keys.add(match[1]);
    }
  }
  assert.ok(keys.size > 30);
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  for (const key of [
    'hatch_edit.title', 'hatch_edit.tabs', 'hatch_edit.target', 'hatch_edit.applied',
    'hatch_edit.no_document', 'hatch_edit.no_selection', 'hatch_edit.unavailable',
    'hatch_edit.pattern_only', 'hatch_edit.error.failed', 'hatch_edit.error.partial',
    'ribbon.hatch.palette.title', 'ribbon.hatch.palette.hint', 'ribbon.hatch.palette.no_capture',
    'ribbon.hatch.palette.summary_none', 'dialog.options.close', 'dialog.options.cancel',
    'dialog.options.ok', 'dialog.options.help_pending', 'field.loading', 'linux.busy',
    'layers.states.busy',
  ]) {
    assert.ok(keys.has(key), `sources reference ${key}`);
  }
});

test('stylesheets stay scoped, scroll on narrow windows and keep >=22px touch targets', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const palette = await readModule(COMPONENTS.palette);
  const editCss = await readModule(COMPONENTS.editCss);
  const paletteCss = await readModule(COMPONENTS.paletteCss);
  assert.ok(dialog.includes("import './hatch-edit-dialog.css'"));
  assert.ok(palette.includes("import './hatch-pattern-palette.css'"));
  assert.ok(dialog.includes('className="hatch-edit__backdrop"'));
  assert.ok(palette.includes('className="hatch-palette__backdrop"'));

  for (const [name, css, prefix] of [
    ['edit', editCss, '.hatch-edit'],
    ['palette', paletteCss, '.hatch-palette'],
  ]) {
    const selectors = selectorsOf(css);
    assert.ok(selectors.length > 0, `${name}: rules`);
    for (const selector of selectors) {
      assert.ok(selector.startsWith(prefix), `${name}: scoped selector ${selector}`);
    }
    assert.equal(CJK.test(css), false, `${name}: no CJK`);
    assert.equal(PRODUCT.test(css), false, `${name}: no product names`);
    assert.equal(css.includes('@import'), false, `${name}: no global import`);
  }

  // Edit card: viewport-bounded, body owns vertical scrolling, footer wraps.
  const editBackdrop = declarationsFor(editCss, '.hatch-edit__backdrop');
  assert.equal(editBackdrop.position, 'fixed');
  assert.equal(editBackdrop.inset, '0');
  assert.equal(editBackdrop.padding, '16px');
  const editCard = declarationsFor(editCss, '.hatch-edit');
  assert.equal(editCard.width, 'min(580px, calc(100vw - 32px))');
  assert.equal(editCard['max-height'], 'calc(100dvh - 32px)');
  assert.equal(editCard['min-height'], '0');
  assert.equal(editCard.overflow, 'hidden');
  const editForm = declarationsFor(editCss, '.hatch-edit__form');
  assert.equal(editForm.flex, '1 1 auto');
  assert.equal(editForm['min-width'], '0');
  const editBody = declarationsFor(editCss, '.hatch-edit__body');
  assert.equal(editBody.flex, '1 1 auto');
  assert.equal(editBody['min-width'], '0');
  assert.equal(editBody['min-height'], '0');
  assert.equal(editBody['overflow-y'], 'auto');
  assert.equal(editBody['overscroll-behavior'], 'contain');
  const editFooter = declarationsFor(editCss, '.hatch-edit__footer');
  assert.equal(editFooter['flex-wrap'], 'wrap');
  assert.equal(editFooter['min-width'], '0');
  const editControl = declarationsFor(editCss, '.hatch-edit__control');
  assert.equal(editControl['flex-wrap'], 'wrap');
  assert.equal(editControl['min-width'], '0');
  const editTabs = declarationsFor(editCss, '.hatch-edit__tabs');
  assert.equal(editTabs['overflow-x'], 'auto');
  assert.equal(editTabs['min-width'], '0');
  assert.match(editCss, /@media \(max-width: 1024px\) \{[\s\S]*\.hatch-edit__layout \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(editCss, /@media \(max-width: 420px\) \{[\s\S]*\.hatch-edit__row,[\s\S]*grid-template-columns: minmax\(0, 1fr\);/);

  // Palette card: viewport-bounded, body scrolls, tabs scroll horizontally,
  // footer wraps.
  const paletteBackdrop = declarationsFor(paletteCss, '.hatch-palette__backdrop');
  assert.equal(paletteBackdrop.position, 'fixed');
  assert.equal(paletteBackdrop.inset, '0');
  assert.equal(paletteBackdrop.padding, '16px');
  const paletteCard = declarationsFor(paletteCss, '.hatch-palette');
  assert.equal(paletteCard.width, 'min(560px, calc(100vw - 32px))');
  assert.equal(paletteCard['max-height'], 'calc(100dvh - 32px)');
  assert.equal(paletteCard['min-height'], '0');
  assert.equal(paletteCard.overflow, 'hidden');
  const paletteBody = declarationsFor(paletteCss, '.hatch-palette__body');
  assert.equal(paletteBody.flex, '1 1 auto');
  assert.equal(paletteBody['min-width'], '0');
  assert.equal(paletteBody['min-height'], '0');
  assert.equal(paletteBody['overflow-y'], 'auto');
  assert.equal(paletteBody['overscroll-behavior'], 'contain');
  const paletteTabs = declarationsFor(paletteCss, '.hatch-palette__tabs');
  assert.equal(paletteTabs['overflow-x'], 'auto');
  assert.equal(paletteTabs['min-width'], '0');
  const palettePanel = declarationsFor(paletteCss, '.hatch-palette__panel');
  assert.equal(palettePanel['overflow-y'], 'auto');
  const paletteFooter = declarationsFor(paletteCss, '.hatch-palette__footer');
  assert.equal(paletteFooter['flex-wrap'], 'wrap');
  assert.equal(paletteFooter['min-width'], '0');

  const touch = [
    [editCss, '.hatch-edit .ui-button', 'min-height'],
    [editCss, '.hatch-edit .ui-icon-button', 'min-width'],
    [editCss, '.hatch-edit .ui-icon-button', 'min-height'],
    [editCss, '.hatch-edit__check', 'min-height'],
    [editCss, '.hatch-edit__input', 'min-height'],
    [editCss, '.hatch-edit__select', 'min-height'],
    [editCss, '.hatch-edit__tab', 'min-height'],
    [editCss, '.hatch-edit__swatch-placeholder', 'height'],
    [paletteCss, '.hatch-palette .ui-button', 'min-height'],
    [paletteCss, '.hatch-palette .ui-icon-button', 'min-width'],
    [paletteCss, '.hatch-palette .ui-icon-button', 'min-height'],
    [paletteCss, '.hatch-palette__tab', 'min-height'],
    [paletteCss, '.hatch-palette__row', 'min-height'],
  ];
  for (const [css, selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
