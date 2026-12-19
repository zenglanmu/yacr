// MEASURE (2026-12-19): the drawing command that marks one object at a fixed
// interval, and the distance measurement that moved to its own official name.
//
// What this pins:
//
//   * the catalog row exists and is the *drawing* command (`group: 'modify'`,
//     next to DIVIDE), never a measurement row;
//   * `MEASURE <distance>` is one positive decimal — the local admission and the
//     host grammar agree on the shape, and everything else (`0`, `-1`, `1e3`,
//     `B`, a second token) is refused before IPC with the shared sentence;
//   * a bare `MEASURE` is *not* answered locally: it is the host's
//     `measure.needs_interval` sentence, exactly like `MEASUREGEOM`'s
//     `needs_option`;
//   * the selection precondition is one object, and its reason sentence is the
//     command's own hint (so the disabled row and the host refusal agree);
//   * the copy exists in both catalogs and never claims block placement.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  admitCommandText,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import {
  ARGUMENT_COMMANDS,
  SELECTION_REQUIREMENTS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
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
  selection: { count: 1 },
};

const UNSUPPORTED_KEY = 'command.unsupported';

test('MEASURE is a catalogued drawing command beside DIVIDE', () => {
  const row = COMMAND_CATALOG.find(entry => entry.id === 'MEASURE');
  assert.ok(row, 'MEASURE must be catalogued');
  assert.equal(row.labelKey, 'draw.kind.measure');
  assert.equal(row.group, 'modify', 'MEASURE draws POINT marks; it is not an inquiry');
  assert.equal(row.icon, 'point');
  // The measure group keeps its own official distance name: DIST is untouched.
  const dist = COMMAND_CATALOG.find(entry => entry.id === 'DIST');
  assert.ok(dist, 'DIST stays catalogued');
  assert.equal(dist.group, 'measure');
  // No second catalog row re-labels MEASURE as a measurement.
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === 'MEASURE').length,
    1,
    'one catalog row per id',
  );
});

test('the MEASURE argument is one positive decimal and nothing else', () => {
  const parse = ARGUMENT_COMMANDS.MEASURE.parse;
  for (const accepted of ['5', '0.5', '2.25', '10']) {
    assert.equal(parse(accepted), true, accepted);
  }
  for (const refused of ['0', '0.0', '-1', '+3', '1e3', '5.', '.5', 'B', 'BLOCK', '5 5', 'abc']) {
    assert.equal(parse(refused), false, refused);
  }
});

test('an admitted MEASURE line keeps its typed length and reaches the host', () => {
  assert.deepEqual(admitCommandText('MEASURE 5', { status: DOC }), {
    kind: 'admitted',
    command: 'MEASURE 5',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('measure 0.5', { status: DOC }), {
    kind: 'admitted',
    command: 'MEASURE 0.5',
    reasonKey: null,
  });
  // Outside the grammar the line never reaches IPC.
  for (const line of ['MEASURE 0', 'MEASURE -1', 'MEASURE B', 'MEASURE 1e3']) {
    assert.equal(
      admitCommandText(line, { status: DOC }).reasonKey,
      UNSUPPORTED_KEY,
      line,
    );
  }
  // A bare MEASURE is admitted by name; the host answers `measure.needs_interval`
  // (the same shape MEASUREGEOM uses for its missing option), so the chrome must
  // not pre-empt it with a local refusal.
  assert.equal(admitCommandText('MEASURE', { status: DOC }).kind, 'admitted');
});

test('MEASURE is selection-gated on one object and says how to run it', () => {
  const requirement = SELECTION_REQUIREMENTS.MEASURE;
  assert.ok(requirement, 'MEASURE needs a selected object');
  assert.equal(requirement.count, 1);
  assert.equal(requirement.reasonKey, 'draw.kind.measure.hint');
  // Nothing selected: unavailable with that sentence (never a silent no-op).
  const empty = admitCommandText('MEASURE 5', { status: { ...DOC, selection: { count: 0 } } });
  assert.equal(empty.kind, 'unavailable');
  assert.equal(empty.reasonKey, 'draw.kind.measure.hint');
  // No drawing open: the shared "no document" answer.
  const noDoc = admitCommandText('MEASURE 5', { status: { documentLabel: null, loading: false } });
  assert.equal(noDoc.kind, 'unavailable');
});

test('the MEASURE copy exists in both catalogs and names the real form', () => {
  for (const catalog of [zh, en]) {
    const label = catalog['draw.kind.measure'];
    const hint = catalog['draw.kind.measure.hint'];
    assert.equal(typeof label, 'string', 'draw.kind.measure');
    assert.equal(typeof hint, 'string', 'draw.kind.measure.hint');
    assert.ok(label.length > 0);
    assert.ok(hint.includes('MEASURE 5'), 'the hint shows the typed length form');
    // Block placement is DIVIDE's option here, so the copy must say so instead
    // of implying this command can place blocks.
    assert.ok(hint.includes('DIVIDE'), 'the hint names the supported block path');
    // No brand or release-version copy.
    assert.ok(!/AutoCAD|2024/.test(hint), 'no reference-product branding');
  }
});
