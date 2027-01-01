// Hatch Creation contextual tab contract.
//
// While a HATCH capture runs the ribbon band swaps for a Hatch Creation tab.
// The model is pure data: six documented panels in order, the boundary-set
// sub-section inside Boundaries, real command rows that travel through the one
// shared funnel, disabled documented rows carrying the shared short status, and
// the tab's property rows named as the existing `hatch*` tool parameters instead
// of fake buttons.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  HATCH_CREATION_CONTROLS,
  HATCH_CREATION_PANELS,
  HATCH_CREATION_TAB,
  HATCH_CREATION_TAB_ID,
  HATCH_CREATION_TOOL_KEYS,
  HATCH_GAP_TOLERANCE_ACTION,
  HATCH_PATTERN_PALETTE_ACTION,
  contextualHatchCreationTab,
  hatchCreationActive,
} from '../src/ribbon/contextual-hatch-create.ts';
import { panelItems } from '../src/ribbon/ribbon-model.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { TOOL_PARAMETERS } from '../src/tools/tool-parameter-owners.ts';
import { TOOL_PARAMETER_SPECS } from '../src/tools/tool-parameter-specs.ts';
import { HATCH_OPTION_TOOL_KEYS, toolOptionsActive } from '../src/tools/tool-options.ts';
import {
  HATCHPICK_CAPTURED_POINTS_KEY,
  TOOL_READY_PROMPTS,
  TOOL_STEP_PROMPTS,
  hatchPickCapturedPoints,
  toolStepPromptKey,
} from '../src/cad/cad.ts';
import { formatMessage } from '../src/i18n.ts';
import {
  HATCH_PICK_OPTION_COMMANDS,
  HATCH_PICK_OPTION_SELECTORS,
  HATCH_PICK_OPTION_SUMMARY_KEY,
  HATCH_PICK_OPTION_WHOLE_DRAWING_KEY,
  hatchPickOptionCommand,
  hatchPickOptionSummary,
  hatchPickOptionSummaryText,
} from '../src/tools/hatch-pick-options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** The documented panel order (the boundary set inside Boundaries). */
const PANEL_ORDER = [
  'contextual_hatch_create_boundaries',
  'contextual_hatch_create_pattern',
  'contextual_hatch_create_properties',
  'contextual_hatch_create_origin',
  'contextual_hatch_create_options',
  'contextual_hatch_create_close',
];

function allItems() {
  return HATCH_CREATION_PANELS.flatMap(panel => panelItems(panel));
}

test('the Hatch Creation tab keeps the six documented panels in order', () => {
  assert.equal(HATCH_CREATION_TAB.id, HATCH_CREATION_TAB_ID);
  assert.equal(HATCH_CREATION_TAB.contextual, true);
  assert.equal(HATCH_CREATION_TAB.labelKey, 'ribbon.contextual.hatch_create');
  assert.equal(RIBBON_TABS.some(tab => tab.id === HATCH_CREATION_TAB_ID), false);
  assert.deepEqual(HATCH_CREATION_PANELS.map(panel => panel.id), PANEL_ORDER);
  assert.deepEqual(HATCH_CREATION_PANELS.map(panel => panel.titleKey), [
    'ribbon.panel.hatch_boundaries',
    'ribbon.panel.hatch_pattern',
    'properties.panel',
    'ribbon.panel.hatch_origin',
    'ribbon.panel.hatch_options',
    'ribbon.panel.hatch_close',
  ]);
  // The boundary set is a sub-section of Boundaries, not a seventh panel.
  assert.equal(HATCH_CREATION_PANELS.some(panel => panel.id === 'contextual_hatch_create_boundary_set'), false);
  const boundaries = HATCH_CREATION_PANELS[0];
  assert.deepEqual(boundaries.items.map(item => item.id), [
    'HATCHPICKPOINTS',
    'HATCHSELECTOBJECTS',
    'HATCHREMOVEBOUNDARIES',
    'HATCHGENERATEBOUNDARY',
    'HATCHDISPLAYBOUNDARY',
    'HATCHRETAINBOUNDARIES',
  ]);
  assert.deepEqual((boundaries.subgroups ?? []).map(group => group.id), [
    'contextual_hatch_create_boundary_set',
    'contextual_hatch_create_boundaries_extra',
  ]);
  const boundarySet = boundaries.subgroups?.[0];
  assert.equal(en[boundarySet.titleKey], 'Specify Boundary Set');
  assert.deepEqual(boundarySet.items.map(item => item.id), [
    'HATCHBOUNDARYSETVIEWPORT',
    'HATCHBOUNDARYSETNEW',
  ]);
  assert.equal(en[boundarySet.items[0].labelKey], 'Use Current Viewport');
  assert.equal(en[boundarySet.items[1].labelKey], 'Specify Boundary Set');
  const boundaryExtra = boundaries.subgroups?.[1];
  assert.equal(en[boundaryExtra.titleKey], 'Additional');
  assert.deepEqual(boundaryExtra.items.map(item => item.id), ['HATCHADDBOUNDARIES']);
  // The documented English labels, in the documented order.
  assert.deepEqual(boundaries.items.map(item => en[item.labelKey]), [
    'Pick Points',
    'Select',
    'Remove',
    'Recreate',
    'Display Boundary Objects',
    'Retain Boundary Objects',
  ]);
  // The tab is the same frozen model the panels are read from.
  assert.equal(HATCH_CREATION_TAB.panels, HATCH_CREATION_PANELS);
  for (const panel of HATCH_CREATION_PANELS) {
    assert.ok(panelItems(panel).length > 0, `${panel.id} keeps at least one row`);
    assert.equal(Boolean(panel.pending), false, `${panel.id} is not a whole-panel placeholder`);
  }
});

test('every creation row is either live with one token or a labelled pending row', () => {
  const items = allItems();
  const ids = items.map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const item of items) {
    const tokens = [item.command, item.standardView, item.viewPreset, item.action]
      .filter(token => token !== undefined);
    assert.ok(tokens.length <= 1, `${item.id} carries at most one dispatch token`);
    if (item.pendingKey === undefined) {
      assert.equal(tokens.length, 1, `${item.id} is live and needs a dispatch token`);
    } else {
      assert.equal(tokens.length, 0, `${item.id} is pending and must carry no token`);
    }
  }
  // The live command rows of this build's creation tab.
  assert.deepEqual(
    items.filter(item => item.command !== undefined).map(item => item.command).sort(),
    [
      'CANCEL', 'HATCHADDBOUNDARIES', 'HATCHBOUNDARYSET', 'HATCHGENERATEBOUNDARY',
      'HATCHPOINT', 'HATCHREMOVEBOUNDARIES', 'HATCHTOBACK',
    ],
  );
  // Every unmodelled reference row is present, disabled and explained.
  const pending = new Set(items.filter(item => item.pendingKey !== undefined).map(item => item.id));
  for (const id of [
    'HATCHSELECTOBJECTS', 'HATCHDISPLAYBOUNDARY', 'HATCHRETAINBOUNDARIES',
    'HATCHBOUNDARYSETVIEWPORT', 'HATCHCUSTOMPATTERN',
    'HATCHCREATIONHATCHCOLOR', 'HATCHCREATIONBACKGROUND', 'HATCHCREATIONTRANSPARENCY',
    'HATCHCREATIONPATTERNSCALE',
    'HATCHCREATIONLAYER', 'HATCHCREATIONPAPERSPACE', 'HATCHCREATIONISOPENWIDTH',
    'HATCHCREATIONSETORIGIN', 'HATCHCREATIONORIGINBOTTOMLEFT', 'HATCHCREATIONORIGINBOTTOMRIGHT',
    'HATCHCREATIONORIGINTOPLEFT', 'HATCHCREATIONORIGINTOPRIGHT', 'HATCHCREATIONORIGINCENTER',
    'HATCHCREATIONUSECURRENTORIGIN',
    'HATCHCREATIONSTOREORIGIN', 'HATCHCREATIONASSOCIATIVE', 'HATCHCREATIONANNOTATIVE',
    'HATCHCREATIONSEPARATE', 'HATCHCREATIONMATCHPROP',
  ]) {
    assert.ok(pending.has(id), `missing pending creation row ${id}`);
  }
  // Every unmodelled row carries the shared short status, never a long sentence.
  for (const item of items.filter(entry => entry.pendingKey !== undefined)) {
    assert.equal(item.pendingKey, 'ribbon.pending.unavailable', item.id);
  }
  // The Pattern panel's palette row is **live**: it opens the pattern library
  // dialog on the chrome-local action token (no router command, no payload), and
  // the dialog writes the pick on the one tool-parameter channel.
  const palette = items.find(item => item.id === 'HATCHPATTERNPALETTE');
  assert.ok(palette, 'the Pattern panel keeps its palette row');
  assert.equal(palette.action, HATCH_PATTERN_PALETTE_ACTION);
  assert.equal(palette.pendingKey, undefined, 'a live row states no refusal');
  assert.equal(palette.command, undefined, 'the palette has no router command');
  // The Options panel's Gap Tolerance row is live too: it opens the
  // chrome-local HPGAPTOL dialog (the field writes SETVAR on the one funnel),
  // never a router command and never a fabricated value.
  const gap = items.find(item => item.id === 'HATCHCREATIONGAP');
  assert.ok(gap, 'the Options panel keeps its Gap Tolerance row');
  assert.equal(gap.action, HATCH_GAP_TOLERANCE_ACTION);
  assert.equal(gap.pendingKey, undefined, 'a live row states no refusal');
  assert.equal(gap.command, undefined, 'the gap dialog has no router command');
  assert.equal(gap.labelKey, 'ribbon.hatch.create.gap_tolerance');
  assert.equal(typeof zh[gap.hintKey], 'string');
  assert.equal(typeof en[gap.hintKey], 'string');
});

test('every live creation command is a name the router advertises', () => {
    const hostNames = new Set(HOST_NAMES);
    const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
    const sessionOptions = new Set(HATCH_PICK_OPTION_SELECTORS);
    for (const item of allItems()) {
      if (typeof item.command !== 'string') continue;
      assert.ok(hostNames.has(item.command), `${item.command} must be in the host vocabulary`);
      if (sessionOptions.has(item.command)) {
        // Session-only option selectors: advertised by the host vocabulary,
        // deliberately absent from the display catalogue (like CANCEL), and
        // carried whole on `cad_command` (no typed argument grammar).
        assert.equal(catalog.has(item.command), false, `${item.command} is not a catalog command`);
        assert.equal(ARGUMENT_COMMANDS[item.command], undefined);
        continue;
      }
      if (item.command === 'CANCEL') {
      // CANCEL is the router's "cancel the started tool" selector: it is in the
      // vocabulary but deliberately absent from the display catalog, so it is
      // asserted against the vocabulary only.
      assert.equal(catalog.has('CANCEL'), false);
      continue;
    }
    assert.ok(catalog.has(item.command), `${item.command} must be a catalogued command`);
  }
  // The document gate: HATCHTOBACK sweeps every hatch, so it needs a drawing.
  assert.ok(DOCUMENT_SCOPED_COMMANDS.includes('HATCHTOBACK'));
  for (const base of ['HATCHPOINT', 'HATCHGENERATEBOUNDARY', 'HATCHTOBACK', 'CANCEL']) {
    assert.equal(ARGUMENT_COMMANDS[base], undefined, `${base} takes no typed argument`);
  }
  // Recreating a boundary works on the current hatch selection, not on a new fill.
  assert.equal(SELECTION_REQUIREMENTS['HATCHGENERATEBOUNDARY']?.count, 1);
});

test('the tab opens only for the host hatch tool keys it names', () => {
  // `draw.hatchpick` is what bare HATCH starts (the official pick-points capture),
  // so it is the key the tab usually opens on; `draw.hatch` stays for a direct
  // zero-point capture and `draw.hatchpoint` for the one-shot selector.
  assert.deepEqual([...HATCH_CREATION_TOOL_KEYS], ['draw.hatch', 'draw.hatchpick', 'draw.hatchpoint']);
  // One tool-key list for the tab and the tool-options strip it projects.
  assert.deepEqual([...HATCH_CREATION_TOOL_KEYS], [...HATCH_OPTION_TOOL_KEYS]);
  assert.equal(hatchCreationActive({ key: 'draw.hatch' }), true);
  assert.equal(hatchCreationActive({ key: 'draw.hatchpick' }), true);
  assert.equal(hatchCreationActive({ key: 'draw.hatchpoint' }), true);
  assert.equal(hatchCreationActive({ key: 'draw.line' }), false);
  assert.equal(hatchCreationActive({ key: '' }), false);
  assert.equal(hatchCreationActive(null), false);
  assert.equal(hatchCreationActive(undefined), false);
  assert.equal(contextualHatchCreationTab({ key: 'draw.hatch' }), HATCH_CREATION_TAB);
  assert.equal(contextualHatchCreationTab({ key: 'draw.hatchpick' }), HATCH_CREATION_TAB);
  assert.equal(contextualHatchCreationTab({ key: 'draw.line' }), null);
  assert.equal(contextualHatchCreationTab(null), null);
});

test('the pick-points capture owns HATCH\'s ten rows under the HATCH command', () => {
  // Bare HATCH starts this capture, so it must project the same fill parameters —
  // one parameter set, three entry points.
  assert.deepEqual(TOOL_PARAMETERS['draw.hatchpick'], {
    command: 'HATCH',
    keys: TOOL_PARAMETERS['draw.hatch'].keys,
  });
  assert.equal(toolOptionsActive({ key: 'draw.hatchpick' }), true);
  // HATCH's prompt tables describe the pick-points capture: one internal-point
  // step, then the ready copy that names Enter/Esc and further picks.
  assert.deepEqual(TOOL_STEP_PROMPTS['draw.hatchpick'], ['tool.prompt.hatchpick.pick_internal']);
  assert.equal(TOOL_READY_PROMPTS['draw.hatchpick'], 'tool.prompt.hatchpick.ready');
  assert.equal(toolStepPromptKey({ key: 'draw.hatchpick', points: 0, ready: false }),
    'tool.prompt.hatchpick.pick_internal');
  assert.equal(toolStepPromptKey({ key: 'draw.hatchpick', points: 1, ready: true }),
    'tool.prompt.hatchpick.ready');
  assert.equal(toolStepPromptKey({ key: 'draw.hatchpick', points: 3, ready: true }),
    'tool.prompt.hatchpick.ready');
  for (const key of [
    'tool.prompt.hatchpick.pick_internal',
    'tool.prompt.hatchpick.ready',
    HATCHPICK_CAPTURED_POINTS_KEY,
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  assert.match(zh['tool.prompt.hatchpick.pick_internal'], /拾取/);
  assert.match(zh['tool.prompt.hatchpick.ready'], /回车/);
  assert.match(zh['tool.prompt.hatchpick.ready'], /Esc/);
  assert.match(en['tool.prompt.hatchpick.ready'], /Enter/);
  assert.match(en['tool.prompt.hatchpick.ready'], /Esc/);
  // The `-HATCH` *Pick internal point* prompt's real option keyword is `Undo`
  // (`Pick internal point or [Select objects/Undo/settings]`), so both prompt
  // sentences name `U` instead of an invented Backspace key.
  assert.match(zh['tool.prompt.hatchpick.pick_internal'], /U /);
  assert.match(zh['tool.prompt.hatchpick.ready'], /U /);
  assert.match(en['tool.prompt.hatchpick.pick_internal'], /U removes/);
  assert.match(en['tool.prompt.hatchpick.ready'], /U to remove/);
  // The captured count is its own parameterised sentence, resolved only for the
  // pick-points capture from the host's real point count.
  assert.match(zh[HATCHPICK_CAPTURED_POINTS_KEY], /\{count\}/);
  assert.match(en[HATCHPICK_CAPTURED_POINTS_KEY], /\{count\}/);
  assert.equal(hatchPickCapturedPoints({ key: 'draw.hatchpick', points: 3, ready: true }), 3);
  assert.equal(hatchPickCapturedPoints({ key: 'draw.hatchpick', points: 0, ready: false }), 0);
  assert.equal(hatchPickCapturedPoints({ key: 'draw.line', points: 3, ready: true }), null);
  assert.equal(hatchPickCapturedPoints(null), null);
});

test('the property rows name real hatch tool parameters, never invented ones', () => {
  const controlIds = HATCH_CREATION_CONTROLS.map(entry => entry.id);
  assert.equal(new Set(controlIds).size, controlIds.length, 'control ids are unique');
  const owned = TOOL_PARAMETERS['draw.hatch'].keys;
  const named = HATCH_CREATION_CONTROLS.map(entry => entry.parameter);
  assert.equal(new Set(named).size, named.length, 'each parameter appears once');
  assert.deepEqual([...named].sort(), [...owned].sort(),
    'the tab names exactly the parameters the hatch tool owns');
  for (const entry of HATCH_CREATION_CONTROLS) {
    const spec = TOOL_PARAMETER_SPECS[entry.parameter];
    assert.ok(spec, `${entry.parameter} has a control spec`);
    assert.equal(spec.kind, entry.write, `${entry.parameter} writes a ${spec.kind}`);
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en ${entry.labelKey}`);
    assert.equal(typeof zh[entry.hintKey], 'string', `zh-CN ${entry.hintKey}`);
    assert.equal(typeof en[entry.hintKey], 'string', `en ${entry.hintKey}`);
    const codes = Object.keys(entry.choiceLabelKeys ?? {}).map(Number);
    if (spec.choices) {
      assert.deepEqual([...codes].sort(), [...spec.choices].sort(),
        `${entry.parameter} names exactly the codes the host accepts`);
    } else {
      assert.deepEqual(codes, [], `${entry.parameter} has no closed set`);
    }
    for (const code of codes) {
      const key = entry.choiceLabelKeys[code];
      assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
      assert.equal(typeof en[key], 'string', `en ${key}`);
    }
    // A property row is not a command: it carries no dispatch token of its own.
    assert.equal(Object.keys(entry).includes('command'), false);
  }
});

test('Boundary Set / Remove / Add are real option selectors consuming the current selection', () => {
  assert.deepEqual(
    [...HATCH_PICK_OPTION_SELECTORS].sort(),
    ['HATCHADDBOUNDARIES', 'HATCHBOUNDARYSET', 'HATCHREMOVEBOUNDARIES'],
  );
  assert.deepEqual(
    Object.keys(HATCH_PICK_OPTION_COMMANDS).sort(),
    ['addBoundaries', 'boundarySet', 'removeBoundaries'],
  );
  assert.equal(hatchPickOptionCommand('boundarySet'), 'HATCHBOUNDARYSET');
  assert.equal(hatchPickOptionCommand('removeBoundaries'), 'HATCHREMOVEBOUNDARIES');
  assert.equal(hatchPickOptionCommand('addBoundaries'), 'HATCHADDBOUNDARIES');
  const live = new Map(
    allItems().filter(item => item.pendingKey === undefined).map(item => [item.id, item]),
  );
  assert.equal(live.get('HATCHBOUNDARYSETNEW')?.command, hatchPickOptionCommand('boundarySet'));
  assert.equal(live.get('HATCHREMOVEBOUNDARIES')?.command, hatchPickOptionCommand('removeBoundaries'));
  assert.equal(live.get('HATCHADDBOUNDARIES')?.command, hatchPickOptionCommand('addBoundaries'));
  for (const id of ['HATCHBOUNDARYSETNEW', 'HATCHREMOVEBOUNDARIES', 'HATCHADDBOUNDARIES']) {
    const item = live.get(id);
    assert.equal(item?.labelKey?.startsWith('ribbon.hatch.create.'), true, `${id} label key`);
    assert.equal(typeof item?.hintKey, 'string', `${id} has a hint`);
    assert.equal(item?.pendingKey, undefined, `${id} is live`);
  }
  const hostNames = new Set(HOST_NAMES);
  for (const selector of HATCH_PICK_OPTION_SELECTORS) {
    assert.ok(hostNames.has(selector), `${selector} is advertised by the host`);
  }
  // Each selector is admitted as one whole command line on the shared funnel
  // (the same `cad_command` path the ribbon row uses).
  setCommandCatalog(HOST_NAMES);
  for (const selector of HATCH_PICK_OPTION_SELECTORS) {
    const admission = admitCommandText(selector, {
      status: { documentLabel: 'demo', loading: false },
      pending: false,
      domain: 'cad2d',
    });
    assert.equal(admission.kind, 'admitted', `${selector}: ${admission.reasonKey}`);
    assert.equal(admission.command, selector);
  }
  // The pending boundary stays honest: Select Objects is unchanged and the
  // current-viewport default boundary set is not modelled.
  const pending = new Map(
    allItems().filter(item => item.pendingKey !== undefined).map(item => [item.id, item]),
  );
  for (const id of [
    'HATCHSELECTOBJECTS', 'HATCHBOUNDARYSETVIEWPORT',
    'HATCHCREATIONASSOCIATIVE', 'HATCHCREATIONSEPARATE', 'HATCHDISPLAYBOUNDARY',
    'HATCHRETAINBOUNDARIES',
  ]) {
    assert.ok(pending.has(id), `${id} stays pending`);
    assert.equal(pending.get(id)?.command, undefined, `${id} carries no command`);
  }
});

test('the creation prompt summary reads the real host hatchPick projection and is bilingual', async () => {
  const tZh = (key, params) => formatMessage(zh[key] ?? key, params);
  const tEn = (key, params) => formatMessage(en[key] ?? key, params);
  const tool = {
    key: 'draw.hatchpick',
    points: 1,
    ready: true,
    hatchPick: { boundarySet: 4, removed: 1, added: 2 },
  };
  assert.deepEqual(hatchPickOptionSummary(tool), { boundarySet: 4, removed: 1, added: 2 });
  assert.deepEqual(
    hatchPickOptionSummary({
      key: 'draw.hatchpick',
      points: 0,
      ready: false,
      hatchPick: { boundarySet: null, removed: 0, added: 0 },
    }),
    { boundarySet: null, removed: 0, added: 0 },
  );
  // No fabricated summary: other tools, an older host without the block and a
  // malformed block all yield null (the prompt simply appends nothing).
  assert.equal(hatchPickOptionSummary({ key: 'draw.line', hatchPick: { boundarySet: 1, removed: 0, added: 0 } }), null);
  assert.equal(hatchPickOptionSummary({ key: 'draw.hatchpick', points: 1, ready: false }), null);
  assert.equal(hatchPickOptionSummary({ key: 'draw.hatchpick', hatchPick: { boundarySet: -1, removed: 0, added: 0 } }), null);
  assert.equal(hatchPickOptionSummary({ key: 'draw.hatchpick', hatchPick: { boundarySet: null, removed: 0.5, added: 0 } }), null);
  assert.equal(hatchPickOptionSummary(null), null);
  const zhText = hatchPickOptionSummaryText(tool, tZh);
  const enText = hatchPickOptionSummaryText(tool, tEn);
  assert.match(zhText, /边界集：4/);
  assert.match(zhText, /已移除：1/);
  assert.match(zhText, /已添加：2/);
  assert.match(enText, /Boundary set: 4/);
  assert.match(enText, /removed: 1/);
  assert.match(enText, /added: 2/);
  const wholeZh = hatchPickOptionSummaryText(
    { key: 'draw.hatchpick', points: 0, ready: false, hatchPick: { boundarySet: null, removed: 0, added: 0 } },
    tZh,
  );
  const wholeEn = hatchPickOptionSummaryText(
    { key: 'draw.hatchpick', points: 0, ready: false, hatchPick: { boundarySet: null, removed: 0, added: 0 } },
    tEn,
  );
  assert.match(wholeZh, /边界集：全图/);
  assert.match(wholeEn, /Boundary set: whole drawing/);
  for (const key of [
    HATCH_PICK_OPTION_SUMMARY_KEY,
    HATCH_PICK_OPTION_WHOLE_DRAWING_KEY,
    'ribbon.hatch.create.add_boundaries',
    'ribbon.hatch.create.remove_boundaries.hint',
    'ribbon.hatch.create.add_boundaries.hint',
    'ribbon.hatch.create.boundary_set_new.hint',
    'ribbon.pending.unavailable',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  // The prompt row wires this summary helper (and only appends when real).
  const hookSource = await readModule('commands/use-command-line.ts');
  assert.ok(hookSource.includes('hatchPickOptionSummaryText(tool, t)'));
  assert.ok(hookSource.includes('${capturedSuffix}${optionSuffix}'));
});

test('every creation catalog key exists in both languages and names no reference product', () => {
  const keys = new Set(['ribbon.contextual.hatch_create']);
  for (const panel of HATCH_CREATION_PANELS) {
    keys.add(panel.titleKey);
    for (const item of panelItems(panel)) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
    for (const group of panel.subgroups ?? []) keys.add(group.titleKey);
    for (const entry of panel.controls) {
      keys.add(entry.labelKey);
      keys.add(entry.hintKey);
      for (const key of Object.values(entry.choiceLabelKeys ?? {})) keys.add(key);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    for (const text of [zh[key], en[key]]) {
      assert.equal(/AutoCAD|2024/.test(text), false, `${key} must not name the reference product`);
      assert.equal(/not model|this build|本构建|未建模|older-host/i.test(text), false,
        `${key} carries no development wording`);
    }
  }
  // A pending row's only visible status is the short shared neutral sentence.
  assert.equal(en['ribbon.pending.unavailable'], 'Unavailable');
  assert.equal(zh['ribbon.pending.unavailable'], '当前不可用');
});

test('the creation model is pure data with no React, IPC or dispatch of its own', async () => {
  const source = await readModule('ribbon/contextual-hatch-create.ts');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(source.includes('invoke('), false);
  assert.equal(source.includes("from 'react'"), false);
  assert.equal(source.includes('stepToolParameter('), false,
    'the model names the parameter, never a second write path');
  assert.ok(source.includes("from './ribbon-model.ts'"));
  // The parameter write channel is still the one tool-parameter IPC.
  const channel = await readModule('tools/tool-parameters.ts');
  assert.ok(channel.includes("'cad_set_tool_parameter'"));
});
