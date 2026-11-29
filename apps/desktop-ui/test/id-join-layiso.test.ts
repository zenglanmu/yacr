// ID / JOIN / LAYISO / LAYUNISO / LAYOFF / LAYON user-facing surface (2026-10-26).
//
// Four additions, each with the same contract as its AutoCAD neighbour:
//
//   * `ID` is the **fifth measurement kind**: one point pick, echoed as X/Y/Z in
//     the command window (`command.log.point`). It sits in the Measure panel with
//     Distance/Angle/Area, the way AutoCAD's Measure group keeps the coordinate
//     readout beside the distance tool.
//   * `JOIN` is a **modify** command that welds the current selection into one
//     polyline, so it is a selection precondition of at least two objects and it
//     lives in the Modify panel (AutoCAD's own slot, last in the panel).
//   * `LAYISO`/`LAYUNISO` are **router** layer commands (not chrome-local
//     selectors like `LAYER`): isolate needs something selected, unisolate needs
//     nothing, and both need a drawing open.
//   * `LAYOFF`/`LAYON` (2026-10-26) close that layer run with the same contract:
//     `LAYOFF` turns off every layer the selection sits on (one object minimum,
//     the current layer excepted), `LAYON` turns every layer back on (no
//     selection). Both are router commands, and both are dropped with the layers
//     palette on a carrier that never renders it.
//
// Nothing here may imply an unimplemented option: ID has no options sub-prompt,
// JOIN has no settings prompt and the layer commands have no settings dialog, so
// none of them carries a variant popover. Every user-visible string comes from the
// shared catalogs; the item ids, the dispatched selectors and the catalog entries
// are asserted together so a ribbon button and a catalogue row cannot drift apart.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  admitCommandText,
  isSupportedCommand,
  setCommandCatalog,
  toolLabelKey,
  unavailableReasonKey,
} from '../src/commands/commands.ts';
import {
  ARGUMENT_COMMANDS,
  CAPABILITY_GATES,
  DOCUMENT_SCOPED_COMMANDS,
  GESTURE_ONLY_COMMANDS,
  LOCAL_CHROME_COMMANDS,
  SELECTION_REQUIREMENTS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  PALETTE_COMMANDS,
  RIBBON_TABS,
  offeredItems,
  offeredPanels,
  ribbonCommandIds,
} from '../src/ribbon/ribbon-model.ts';
import {
  PRESELECT_PROMPTS,
  TOOL_READY_PROMPTS,
  TOOL_STEP_PROMPTS,
  toolStepPromptKey,
} from '../src/cad/cad.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router vocabulary that carries the new selectors. Admission — not a local
// flag — is what enables the buttons.
const HOST_NAMES = ['ID', 'JOIN', 'LAYISO', 'LAYUNISO', 'LAYOFF', 'LAYON'];
setCommandCatalog(HOST_NAMES);

const DOC = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
};
const NO_DOCUMENT = { ...DOC, documentLabel: null, entityCount: null };
const selected = count => ({ ...DOC, selection: { count } });

function panel(tabId, panelId) {
  const tab = RIBBON_TABS.find(candidate => candidate.id === tabId);
  assert.ok(tab, `${tabId} tab must exist`);
  const found = tab.panels.find(entry => entry.id === panelId);
  assert.ok(found, `${tabId} must keep its ${panelId} panel`);
  return found;
}

function iconNames(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
}

test('ID is the fifth Measure button, a router command, and a catalogue row', async () => {
  const measure = panel('home', 'utilities');
  // Appended after the four shipped kinds, so no existing button moved, and it
  // keeps their conventions: a large entry with no variant popover.
  assert.deepEqual(measure.items.map(item => item.id), ['DIST', 'PLINE', 'ANGLE', 'AREA', 'ID', 'MEASUREGEOM', 'STATUS']);
  const id = measure.items.find(item => item.id === 'ID');
  assert.equal(id.command, 'ID');
  assert.equal(id.labelKey, 'measure.kind.id');
  assert.equal(id.icon, 'point');
  assert.equal(id.large, true, 'the Measure panel has no small-entry row');
  assert.equal(id.variants, undefined, 'ID has no options sub-prompt');
  assert.equal(id.action, undefined, 'ID must dispatch through the router');
  assert.equal(id.standardView, undefined, 'ID carries no payload');

  // The catalogue mirrors it, and the measure group stays contiguous.
  const entry = COMMAND_CATALOG.find(command => command.id === 'ID');
  assert.deepEqual({ ...entry }, { id: 'ID', labelKey: 'measure.kind.id', icon: 'point', group: 'measure' });
  const order = COMMAND_CATALOG.map(command => command.id);
  assert.ok(order.indexOf('ID') > order.indexOf('AREA'));
  assert.ok(order.indexOf('ID') < order.indexOf('DIMLINEAR'), 'ID stays in the measurement run');
  assert.ok(new Set(ribbonCommandIds()).has('ID'));

  // Router admission is the single gate — never a chrome-local selector.
  assert.equal(LOCAL_CHROME_COMMANDS.includes('ID'), false);
  assert.equal(CAPABILITY_GATES.ID, undefined);
  assert.equal(GESTURE_ONLY_COMMANDS.includes('ID'), false);
  assert.equal(ARGUMENT_COMMANDS.ID, undefined, 'ID takes no typed argument');
  assert.equal(isSupportedCommand('id'), true);
  assert.equal(admitCommandText('ID', { status: DOC }).kind, 'admitted');
  assert.equal(admitCommandText('ID', { status: null }).kind, 'unavailable');
  setCommandCatalog([]);
  assert.equal(admitCommandText('ID', { status: DOC }).kind, 'unsupported');
  setCommandCatalog(HOST_NAMES);

  // The glyph exists: an unknown name would silently render the dot fallback.
  assert.ok(iconNames(await readModule('icons.tsx')).has(id.icon));
});

test('the ID tool chip names its one pick and never claims a dimension', () => {
  // The host keys the tool `measure.id`, which the chip resolves to the catalogue.
  assert.equal(toolLabelKey('measure.id'), 'tool.measure.id');
  // A single-point capture that commits itself: exactly one named step.
  assert.deepEqual(TOOL_STEP_PROMPTS['measure.id'], ['tool.prompt.point']);
  assert.equal(toolStepPromptKey({ key: 'measure.id', points: 0, ready: false }), 'tool.prompt.point');
  // Once the pick is counted the capture is complete. The shared dimension ready
  // copy ("Dimension defined") would be false, so the override is the generic
  // "Enter to confirm" sentence and never the dimension one.
  assert.equal(toolStepPromptKey({ key: 'measure.id', points: 1, ready: true }), 'tool.prompt.confirm');
  assert.notEqual(TOOL_READY_PROMPTS['measure.id'], 'tool.prompt.dim.ready');
  // Not a pre-selection tool: the boundary it reports is the pick itself.
  assert.equal(PRESELECT_PROMPTS['measure.id'], undefined);
  // No prompt the tool shows names a dimension, an open-ended capture or a finish
  // verb it does not have.
  const prompts = [TOOL_STEP_PROMPTS['measure.id'][0], TOOL_READY_PROMPTS['measure.id']];
  for (const key of prompts) {
    assert.equal(typeof key, 'string');
    assert.equal(/dimension/i.test(en[key]), false, `${key} must not name a dimension`);
  }
});

test('JOIN sits at the end of the shipped Modify run and is a router command', async () => {
  for (const tabId of ['home']) {
    const modify = panel(tabId, 'modify');
    // AutoCAD's Modify panel ends with Join; appending keeps every shipped button
    // where it was.
    // The 2026-11-07 modify additions (REVERSE/OOPS/OVERKILL/BREAKATPOINT) are
    // appended after the JOIN → SELECTSIMILAR tail, so those two keep their
    // relative order and no shipped button moves.
    const ids = modify.items.map(item => item.id);
    const joinIndex = ids.indexOf('JOIN');
    assert.ok(joinIndex >= 0, `${tabId}: JOIN is present`);
    assert.equal(ids[joinIndex + 1], 'SELECTSIMILAR', `${tabId}: SELECTSIMILAR follows JOIN`);
    assert.deepEqual(
      ids.slice(joinIndex + 2),
      ['REVERSE', 'PEDIT', 'OOPS', 'OVERKILL', 'BREAKATPOINT', 'HATCHTOBACK', 'TEXTTOFRONT',
        'SSX', 'SELECTCOUNT', 'HIDEOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS',
        'TREX', 'EXTRIM', 'MPEDIT', 'DRAWORDER', 'CHAMFEREDGE', 'HATCHEDIT'],
      `${tabId}: only the documented 2026-11-07 additions follow SELECTSIMILAR`,
    );
    const join = modify.items[joinIndex];
    assert.equal(join.id, 'JOIN', tabId);
    assert.equal(join.command, 'JOIN');
    assert.equal(join.labelKey, 'draw.kind.join');
    assert.equal(join.icon, 'polyline');
    assert.equal(join.large, undefined, `${tabId}: JOIN is not a primary edit`);
    assert.equal(join.variants, undefined, 'JOIN has no settings prompt');
    assert.equal(join.action, undefined, 'JOIN must dispatch through the router');
    assert.equal(join.standardView, undefined, 'JOIN carries no payload');
  }
  const entry = COMMAND_CATALOG.find(command => command.id === 'JOIN');
  assert.deepEqual({ ...entry }, { id: 'JOIN', labelKey: 'draw.kind.join', icon: 'polyline', group: 'modify' });
  const order = COMMAND_CATALOG.map(command => command.id);
  assert.ok(order.indexOf('JOIN') > order.indexOf('MATCHPROP'), 'JOIN closes the modify run');
  assert.ok(order.indexOf('JOIN') < order.indexOf('DIST'), 'and does not leak into the measure run');
  assert.ok(new Set(ribbonCommandIds()).has('JOIN'));
  assert.ok(iconNames(await readModule('icons.tsx')).has(entry.icon));
  // No other panel dispatches it.
  for (const tab of RIBBON_TABS) {
    for (const each of tab.panels) {
      if (each.id === 'modify') continue;
      assert.equal(each.items.some(item => item.command === 'JOIN'), false, `${tab.id}/${each.id}`);
    }
  }
});

test('JOIN needs at least two selected objects, and says so before the host refuses', () => {
  assert.deepEqual({ ...SELECTION_REQUIREMENTS.JOIN }, { count: 2, reasonKey: 'draw.kind.join.hint' });
  assert.equal(admitCommandText('JOIN', { status: selected(2) }).kind, 'admitted');
  for (const count of [0, 1]) {
    assert.deepEqual(admitCommandText('JOIN', { status: selected(count) }), {
      kind: 'unavailable',
      command: 'JOIN',
      reasonKey: 'draw.kind.join.hint',
    });
  }
  // With no drawing open the honest sentence is the missing drawing, not "select
  // more objects" — there is no selection block to count.
  assert.equal(admitCommandText('JOIN', { status: NO_DOCUMENT }).reasonKey, 'plot.no_document');
  // The ribbon's disabled hint resolves through the very same table.
  assert.equal(unavailableReasonKey('JOIN', { status: selected(1) }), 'draw.kind.join.hint');
  assert.equal(unavailableReasonKey('JOIN', { status: NO_DOCUMENT }), 'plot.no_document');
  // It is not document-scoped: the selection requirement already answers that.
  assert.equal(admitCommandText('JOIN', { status: { ...DOC, loading: true } }).reasonKey, 'linux.busy');
});

test('LAYISO and LAYUNISO sit beside LAYER and ride the palette carrier filter', async () => {
  const layers = panel('home', 'layers');
  // LAYOFF/LAYON (2026-10-26) close the same run; they have their own test below.
  assert.deepEqual(layers.items.map(item => item.id), ['LAYER', 'LAYISO', 'LAYUNISO', 'LAYERP', 'LAYOFF', 'LAYON', 'LAYCUR', 'LAYMCUR', 'LAYFRZ', 'LAYTHW', 'LAYLCK', 'LAYULK', 'SETBYLAYER', 'LAYMCH', 'LAYMRG', 'LAYDEL', 'LAYERSTATE', 'LAYWALK']);
  const [layer, isolate, unisolate] = layers.items;
  assert.equal(layer.large, true, 'the palette opener keeps the large slot');
  for (const item of [isolate, unisolate]) {
    assert.equal(item.large, undefined, `${item.id} is not a primary affordance`);
    assert.equal(item.action, undefined, `${item.id} is a router command, never a shell action`);
    assert.equal(item.command, item.id, `${item.id} dispatches its own selector`);
    assert.equal(item.standardView, undefined, `${item.id} carries no payload`);
    assert.equal(item.variants, undefined, `${item.id} has no options sub-prompt`);
  }
  assert.equal(isolate.labelKey, 'layers.isolate');
  assert.equal(unisolate.labelKey, 'layers.unisolate');
  // The glyph pair is the palette's own visibility vocabulary: isolating hides the
  // other layers, unisolating brings them back.
  assert.equal(isolate.icon, 'eyeOff');
  assert.equal(unisolate.icon, 'eye');
  const icons = iconNames(await readModule('icons.tsx'));
  assert.ok(icons.has(isolate.icon) && icons.has(unisolate.icon));

  // Catalogue mirror, in the layer run next to LAYER.
  for (const [id, labelKey, icon] of [
    ['LAYISO', 'layers.isolate', 'eyeOff'],
    ['LAYUNISO', 'layers.unisolate', 'eye'],
  ]) {
    const entry = COMMAND_CATALOG.find(command => command.id === id);
    assert.deepEqual({ ...entry }, { id, labelKey, icon, group: 'annotate' }, id);
    assert.ok(new Set(ribbonCommandIds()).has(id), id);
  }
  const order = COMMAND_CATALOG.map(command => command.id);
  assert.equal(order.indexOf('LAYISO'), order.indexOf('LAYER') + 1);
  assert.equal(order.indexOf('LAYUNISO'), order.indexOf('LAYER') + 2);

  // A carrier that never renders the layers palette has no surface for the
  // isolation state, so the whole panel (toggle + isolate pair + the off/on pair) is
  // dropped — never left behind as live buttons that hide geometry invisibly.
  assert.deepEqual([...PALETTE_COMMANDS], ['LAYER', 'LAYISO', 'LAYUNISO', 'LAYERP', 'LAYOFF', 'LAYON', 'LAYCUR', 'LAYMCUR', 'LAYFRZ', 'LAYTHW', 'LAYLCK', 'LAYULK', 'SETBYLAYER', 'LAYMCH', 'LAYMRG', 'LAYDEL', 'LAYERSTATE', 'LAYWALK', 'FONTS']);
  assert.deepEqual(offeredItems(layers.items, false), []);
  assert.equal(offeredPanels(RIBBON_TABS.find(tab => tab.id === 'home').panels, false)
    .some(each => each.id === 'layers'), false);
  // A carrier with the palettes renders exactly the same array.
  assert.equal(offeredItems(layers.items, true), layers.items);
});
