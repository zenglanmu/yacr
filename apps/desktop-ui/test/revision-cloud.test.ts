// REVCLOUD user-facing surface (AutoCAD 2026, selection-based Object mode v1).
//
// The bare command takes `CommandPayload::None`: the one preselected closed
// straight-segment polyline is the whole input, and every edge becomes one
// outward arc bulge. There is **no** interactive rectangular/polygonal draw
// capture behind the button, no object picking and no prompt. The typed line
// also accepts coordinate construction forms (`RECT`/`POLY`/`FREEHAND` with
// points, optional `CLOSE` and an optional `ARC <n>`); those build from the
// typed points and need no selection.
//
// What this suite pins: the catalogue row, both draw-panel buttons, the
// one-object selection requirement and its hint key, admission from the loaded
// host vocabulary plus a selection, the coordinate forms that bypass only the
// count gate, and both i18n keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  admitCommandText,
  commandById,
  isSupportedCommand,
  normalizeCommandText,
  selectionRequirement,
  selectionRequirementApplies,
  selectionRequirementMet,
  setCommandCatalog,
  unavailableReasonKey,
} from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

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

const ID = 'REVCLOUD';
const LABEL_KEY = 'draw.kind.revcloud';
const HINT_KEY = 'draw.kind.revcloud.hint';

function drawPanel(tabId) {
  const tab = RIBBON_TABS.find(candidate => candidate.id === tabId);
  assert.ok(tab, `the ${tabId} tab must exist`);
  const panel = tab.panels.find(candidate => candidate.id === 'draw');
  assert.ok(panel, `the ${tabId} tab must keep its draw panel`);
  return panel;
}

test('REVCLOUD is catalogued as its own draw selector', () => {
  const entry = COMMAND_CATALOG.find(command => command.id === ID);
  assert.ok(entry, 'REVCLOUD must be in the command catalog');
  assert.deepEqual(
    { ...entry },
    { id: ID, labelKey: LABEL_KEY, icon: 'polyline', group: 'draw' },
  );
  // A canonical name of its own, admitted by the loaded host vocabulary.
  assert.equal(normalizeCommandText('  revcloud '), ID);
  assert.equal(commandById(ID.toLowerCase()).id, ID);
  assert.equal(isSupportedCommand(ID.toLowerCase()), true);
});

test('both draw panels carry the small REVCLOUD router button', () => {
  for (const tabId of ['home']) {
  const panel = drawPanel(tabId);
  const item = panel.items.find(candidate => candidate.id === ID);
  assert.ok(item, `${tabId}/draw must carry REVCLOUD`);
  assert.equal(item.command, ID);
  assert.equal(item.labelKey, LABEL_KEY);
  assert.equal(item.icon, 'polyline');
  // A small router button, not a draw capture: no payload, no popover, no action.
  assert.equal(item.large, undefined, 'not a primary affordance');
  assert.equal(item.variants, undefined, 'no options sub-prompt');
  assert.equal(item.action, undefined, 'a router command, not a shell action');
  assert.equal(item.standardView, undefined, 'it carries no payload');
  // Exactly one dispatch token, the model's own union contract.
  assert.deepEqual(
    [item.command, item.standardView, item.action].filter(token => token !== undefined),
    [ID],
  );
  }
  // It appears once on each draw panel (Home and Draw); there is no second
  // capture to confuse it with.
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels).flatMap(section => section.items)
    .filter(candidate => candidate.id === ID);
  assert.equal(carriers.length, 2, 'one carrier per draw panel');
  const variantCarriers = RIBBON_TABS.flatMap(tab => tab.panels)
    .flatMap(section => section.items)
    .flatMap(entry => entry.variants ?? [])
    .filter(variant => variant.command === ID);
  assert.deepEqual(variantCarriers, [], 'no hidden variant carrier');
});

test('REVCLOUD needs one selected object and words it in its own hint', () => {
  assert.deepEqual({ ...SELECTION_REQUIREMENTS[ID] }, { count: 1, reasonKey: HINT_KEY });
  assert.deepEqual({ ...selectionRequirement(ID.toLowerCase()) }, {
    count: 1,
    reasonKey: HINT_KEY,
  });
  assert.equal(selectionRequirementMet(ID, DOC), false, 'nothing selected');
  assert.equal(selectionRequirementMet(ID, selected(0)), false);
  assert.equal(selectionRequirementMet(ID, selected(1)), true);
  assert.equal(selectionRequirementMet(ID, selected(2)), true, 'the upper bound is the host\'s');
  assert.equal(selectionRequirementMet(ID, NO_DOCUMENT), false, 'no drawing, no selection block');

  // One object is admitted; none is refused before IPC with this hint — the same
  // key the disabled ribbon button shows.
  assert.equal(admitCommandText(ID, { status: selected(1) }).kind, 'admitted');
  const refused = admitCommandText(ID, { status: selected(0) });
  assert.equal(refused.kind, 'unavailable');
  assert.equal(refused.reasonKey, HINT_KEY);
  assert.equal(unavailableReasonKey(ID, { status: selected(0) }), HINT_KEY);
  // No drawing: "no drawing is open", never "select more objects".
  assert.equal(unavailableReasonKey(ID, { status: NO_DOCUMENT }), 'plot.no_document');
  // The empty host vocabulary is the one honest disable.
  setCommandCatalog([]);
  assert.equal(isSupportedCommand(ID), false);
  assert.equal(admitCommandText(ID, { status: selected(1) }).kind, 'unsupported');
  setCommandCatalog(HOST_NAMES);
});

test('coordinate construction forms are admitted with no selection', () => {
  // The typed points are the whole input for RECT/POLY/FREEHAND, so the
  // one-object gate must not apply even though the bare selector still needs it.
  for (const line of [
    'REVCLOUD RECT 0,0 10,10',
    'REVCLOUD RECTANGULAR 0,0 10,10 ARC 2.5',
    'REVCLOUD POLY 0,0 10,0 10,10 CLOSE',
    'REVCLOUD POLYGONAL 0,0 10,0 10,10 CLOSE ARC 1',
    'REVCLOUD FREEHAND 0,0 10,0 10,10',
    'REVCLOUD FREEHAND 0,0 10,0 10,10 CLOSE ARC 1.5',
  ]) {
    const admission = admitCommandText(line, { status: selected(0) });
    assert.equal(admission.kind, 'admitted', `${line}: ${JSON.stringify(admission)}`);
    assert.equal(admission.command, line);
    assert.equal(selectionRequirementApplies(ID, line.slice(ID.length + 1)), false, line);
    // Relaxing the count never invents a drawing: the document gate stays.
    const noDocument = admitCommandText(line, { status: NO_DOCUMENT });
    assert.equal(noDocument.kind, 'unavailable', line);
    assert.equal(noDocument.reasonKey, 'plot.no_document', line);
  }

  // Bare/OBJECT/ARC/MODIFY still read the selection and keep the gate.
  for (const line of ['REVCLOUD', 'REVCLOUD OBJECT', 'REVCLOUD ARC 1', 'REVCLOUD MODIFY']) {
    const admission = admitCommandText(line, { status: selected(0) });
    assert.equal(admission.kind, 'unavailable', line);
    assert.equal(admission.reasonKey, HINT_KEY, line);
  }
  assert.equal(selectionRequirementApplies(ID, null), true, 'bare REVCLOUD');
  assert.equal(selectionRequirementApplies(ID, 'OBJECT'), true);
  assert.equal(selectionRequirementApplies(ID, 'ARC 1'), true);
  assert.equal(selectionRequirementApplies(ID, 'MODIFY'), true);
  assert.equal(selectionRequirementApplies('MATCHPROP', '0,0'), true, 'other rows untouched');
});

test('malformed coordinate forms are refused before IPC', () => {
  for (const line of [
    'REVCLOUD RECT 0,0',
    'REVCLOUD RECT 0,0 nope',
    'REVCLOUD RECT 0,0 10,10 20,20',
    'REVCLOUD RECT 0,0 10,10 ARC 0',
    'REVCLOUD RECT 0,0 10,10 ARC',
    'REVCLOUD POLY 0,0',
    'REVCLOUD POLY 0,0 10,10 ARC 1 CLOSE',
    'REVCLOUD FREEHAND 0,0 10,10 BOGUS',
    'REVCLOUD STYLE WEIRD',
  ]) {
    const admission = admitCommandText(line, { status: selected(1) });
    assert.equal(admission.kind, 'unsupported', `${line}: ${JSON.stringify(admission)}`);
    assert.equal(admission.reasonKey, 'command.unsupported', line);
  }
});

test('both catalogs carry the label and the typed-construction hint', () => {
  for (const key of [LABEL_KEY, HINT_KEY]) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  assert.equal(en[LABEL_KEY], 'Revision Cloud');
  assert.equal(zh[LABEL_KEY], '修订云线');
  // The typed forms build from coordinates; bare/OBJECT/MODIFY still take the
  // single selected path. The hint names both the construction modes and the
  // Object-mode kinds, and it names Calligraphy as the one unmodelled style.
  assert.match(en[HINT_KEY], /REVCLOUD RECT/i);
  assert.match(en[HINT_KEY], /POLY/i);
  assert.match(en[HINT_KEY], /FREEHAND/i);
  assert.match(en[HINT_KEY], /CLOSE/i);
  assert.match(en[HINT_KEY], /ARC <chord>/i);
  assert.match(en[HINT_KEY], /build from coordinates/i);
  assert.match(en[HINT_KEY], /bare\/OBJECT\/MODIFY use the single selected path/i);
  assert.match(en[HINT_KEY], /open or closed polylines/i);
  assert.match(en[HINT_KEY], /circles/i);
  assert.match(en[HINT_KEY], /ellipses/i);
  assert.match(en[HINT_KEY], /splines/i);
  assert.match(en[HINT_KEY], /Calligraphy is not supported/i);
  assert.match(zh[HINT_KEY], /REVCLOUD RECT/);
  assert.match(zh[HINT_KEY], /POLY/);
  assert.match(zh[HINT_KEY], /FREEHAND/);
  assert.match(zh[HINT_KEY], /CLOSE/);
  assert.match(zh[HINT_KEY], /ARC <弦长>/);
  assert.match(zh[HINT_KEY], /按坐标构造/);
  assert.match(zh[HINT_KEY], /裸命令\/OBJECT\/MODIFY 仍用唯一选中路径/);
  assert.match(zh[HINT_KEY], /开放\/闭合多段线/);
  assert.match(zh[HINT_KEY], /圆/);
  assert.match(zh[HINT_KEY], /椭圆/);
  assert.match(zh[HINT_KEY], /样条/);
  assert.match(zh[HINT_KEY], /Calligraphy 暂不支持/);
});
