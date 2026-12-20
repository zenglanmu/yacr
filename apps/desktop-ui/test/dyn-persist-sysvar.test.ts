// The seven dynamic-input preference tokens (`DYNPIVIS`, `DYNPICOORDS`,
// `DYNPIFORMAT`, `DYNDIGRIP`, `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS`):
// strict status parsing, the default/range readers, the live consumers of
// `DYNPIVIS` and `DYNPICOORDS`, the pointer-format readout and the bilingual
// sysvar metadata/copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  dynFieldRows,
  dynPointerFormat,
  dynPointerInputVisible,
  dynFieldProjection,
  dynamicInputVisibility,
  statusDynPiCoords,
  statusDynPiFormat,
  statusDynPiVis,
} from '../src/cad/dynamic-input.ts';
import { toolInputFor } from '../src/commands/tool-input.ts';
import { unitsFormat } from '../src/cad/units-format.ts';
import { systemVariableMetadata, systemVariableSetCommand } from '../src/cad/system-variables.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const DYN_FIELDS = [
  ['dynPiVis', 2],
  ['dynPiCoords', 1],
  ['dynPiFormat', 1],
  ['dynDigrip', 31],
  ['dynDiVis', 2],
  ['dynTooltips', 1],
  ['dynInfoTips', 1],
] as const;

test('the seven dynamic-input status fields parse strictly and stay optional', () => {
  // An older host omits all seven: the payload still parses, and the readers
  // return the documented defaults (1, 0, 0) rather than guessing.
  const absent = parseCadStatus({ ...baseStatus });
  assert.equal(absent.dynPiVis, undefined);
  assert.equal(statusDynPiVis(absent), 1);
  assert.equal(statusDynPiCoords(absent), 0);
  assert.equal(statusDynPiFormat(absent), 0);

  for (const [field, max] of DYN_FIELDS) {
    for (let value = 0; value <= max; value += 1) {
      const parsed = parseCadStatus({ ...baseStatus, [field]: value });
      assert.equal(parsed[field], value, `${field}=${value}`);
    }
    for (const bad of [-1, max + 1, 1.5, '1', null, true]) {
      assert.throws(
        () => parseCadStatus({ ...baseStatus, [field]: bad }),
        /CAD_STATUS_INVALID/,
        `${field}=${String(bad)}`,
      );
    }
  }

  // The readers tolerate a raw unvalidated value and fall back to the default.
  assert.equal(statusDynPiVis({ dynPiVis: 2 }), 2);
  assert.equal(statusDynPiVis({ dynPiVis: 0 }), 0);
  assert.equal(statusDynPiVis({ dynPiVis: 9 }), 1);
  assert.equal(statusDynPiCoords({ dynPiCoords: 1 }), 1);
  assert.equal(statusDynPiCoords({ dynPiCoords: 2 }), 0);
  assert.equal(statusDynPiFormat({ dynPiFormat: 1 }), 1);
  assert.equal(statusDynPiFormat({ dynPiFormat: 7 }), 0);
});

test('DYNPIVIS 0/1/2 gates pointer input: typing-only, auto at a prompt, always', () => {
  // DYNMODE 3 (pointer + dimensional) and the documented DYNPIVIS default 1.
  assert.equal(dynPointerInputVisible({ dynMode: 3 }, { activeTool: true, typing: false }), true);
  assert.equal(dynPointerInputVisible({ dynMode: 3 }, { activeTool: false, typing: false }), false);
  // 0: only while typing at an active point prompt.
  const typingOnly = { dynMode: 3, dynPiVis: 0 };
  assert.equal(dynPointerInputVisible(typingOnly, { activeTool: true, typing: false }), false);
  assert.equal(dynPointerInputVisible(typingOnly, { activeTool: true, typing: true }), true);
  assert.equal(dynPointerInputVisible(typingOnly, { activeTool: false, typing: true }), false);
  // 2: always, even with no active prompt.
  const always = { dynMode: 3, dynPiVis: 2 };
  assert.equal(dynPointerInputVisible(always, { activeTool: false, typing: false }), true);
  assert.equal(dynPointerInputVisible(always, { activeTool: true, typing: false }), true);
  // The pointer half of DYNMODE still wins: mode 2 (dimensional only) and mode
  // 0 (off) never show pointer input regardless of DYNPIVIS.
  for (const dynMode of [0, 2]) {
    assert.equal(
      dynPointerInputVisible({ dynMode, dynPiVis: 2 }, { activeTool: true, typing: true }),
      false,
      `DYNMODE ${dynMode}`,
    );
  }
  // `dynamicInputVisibility`'s pointer half is still the DYNMODE answer.
  assert.equal(dynamicInputVisibility({ dynMode: 3 }).coordinates, true);
  assert.equal(dynamicInputVisibility({ dynMode: 2 }).coordinates, false);
});

test('DYNPICOORDS/DYNPIFORMAT choose the second-point pointer readout', () => {
  assert.equal(dynPointerFormat({}), 'relative-polar');
  assert.equal(dynPointerFormat({ dynPiFormat: 1 }), 'relative-cartesian');
  assert.equal(dynPointerFormat({ dynPiCoords: 1 }), 'absolute');
  // Absolute coordinates win over the polar choice: this build has no absolute
  // polar entry lane.
  assert.equal(dynPointerFormat({ dynPiCoords: 1, dynPiFormat: 0 }), 'absolute');

  const units = unitsFormat(null);
  const relative = { fields: ['x', 'y'], pickOnly: false, hasBase: true };
  const projection = dynFieldProjection({
    dynamicInput: { ...relative, base: [1, 2, 0], delta: { distance: 5, angleDegrees: 90 } },
  });
  const input = {
    projection,
    entry: null,
    delta: { distance: 5, angleDegrees: 90 },
    units,
    ordinateText: '6.0000, 7.0000',
  };
  // Default relative polar: the host's distance/angle delta is the readout.
  const polar = dynFieldRows({ ...input, format: 'relative-polar' });
  assert.deepEqual(polar.map(row => row.kind), ['distance', 'angle']);
  assert.deepEqual(polar.map(row => row.value), ['5.0000', '90.0000\u00B0']);
  assert.deepEqual(polar.map(row => row.source), ['host-delta', 'host-delta']);
  // Relative Cartesian: the honest empty per-axis boxes (existing behavior).
  const cartesian = dynFieldRows({ ...input, format: 'relative-cartesian' });
  assert.deepEqual(cartesian.map(row => row.kind), ['x', 'y']);
  assert.deepEqual(cartesian.map(row => row.value), ['', '']);
  assert.deepEqual(cartesian.map(row => row.relative), [true, true]);
  // Absolute: the host's formatted ordinates, not a relative offset.
  const absolute = dynFieldRows({ ...input, format: 'absolute' });
  assert.deepEqual(absolute.map(row => row.kind), ['x', 'y']);
  assert.deepEqual(absolute.map(row => row.value), ['6.0000', '7.0000']);
  assert.deepEqual(absolute.map(row => row.source), ['host-cursor', 'host-cursor']);
  assert.deepEqual(absolute.map(row => row.relative), [false, false]);

  // The first point has no base: DYNPICOORDS/DYNPIFORMAT do not apply to it.
  const first = dynFieldProjection({
    dynamicInput: { fields: ['x', 'y'], pickOnly: false, hasBase: false, base: null, delta: null },
  });
  for (const format of ['relative-polar', 'relative-cartesian', 'absolute'] as const) {
    const rows = dynFieldRows({
      projection: first, entry: null, delta: null, units, ordinateText: '1.0000, 2.0000', format,
    });
    assert.deepEqual(rows.map(row => row.kind), ['x', 'y'], format);
    assert.deepEqual(rows.map(row => row.value), ['1.0000', '2.0000'], format);
    assert.deepEqual(rows.map(row => row.relative), [false, false], format);
  }
});

test('DYNPICOORDS 1 makes a bare second coordinate absolute and disables direct distance', () => {
  const line = (points: number) => ({ tool: { key: 'draw.line', points } });
  const block = {
    fields: ['distance', 'angle'], base: [1, 2, 0], delta: { distance: 5, angleDegrees: 0 }, pickOnly: false,
  };
  const relative = { ...line(1), dynamicInput: block, dynPiCoords: 0 };
  const absolute = { ...line(1), dynamicInput: block, dynPiCoords: 1 };

  // With relative coordinates (default) a bare second coordinate is an offset.
  assert.deepEqual(toolInputFor(relative, '2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: true,
  });
  assert.deepEqual(toolInputFor(relative, '25'), { kind: 'value', number: 25 });

  // With absolute coordinates the bare second coordinate is absolute; explicit
  // `@` stays relative and `#` stays absolute.
  assert.deepEqual(toolInputFor(absolute, '2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: false,
  });
  assert.deepEqual(toolInputFor(absolute, '@2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: true,
  });
  assert.deepEqual(toolInputFor(absolute, '#2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: false,
  });
  // The first point was already absolute and is unchanged.
  assert.deepEqual(toolInputFor({ ...absolute, tool: { key: 'draw.line', points: 0 } }, '2,1'), {
    kind: 'point', x: 2, y: 1, z: 0, relative: false,
  });
  // Direct distance is unavailable with absolute pointer coordinates; a bare
  // number is not silently reinterpreted as a coordinate or a distance.
  assert.equal(toolInputFor(absolute, '25'), null);
  // A polar entry keeps its relative-point lane.
  const polar = toolInputFor(absolute, '2<90');
  assert.equal(polar?.kind, 'point');
  assert.equal(polar?.kind === 'point' ? polar.relative : null, true);
});

test('the seven sysvar metadata rows and bilingual descriptions are present', () => {
  for (const [name, initial] of [
    ['DYNPIVIS', '1'], ['DYNPICOORDS', '0'], ['DYNPIFORMAT', '0'], ['DYNDIGRIP', '31'],
    ['DYNDIVIS', '1'], ['DYNTOOLTIPS', '1'], ['DYNINFOTIPS', '1'],
  ] as const) {
    const metadata = systemVariableMetadata(name);
    assert.ok(metadata, name);
    assert.equal(metadata.initial, initial, name);
    assert.equal(metadata.savedIn, 'session', name);
    assert.equal(metadata.referenceSavedIn, 'registry', name);
    assert.equal(typeof zh[metadata.descriptionKey], 'string', name);
    assert.equal(typeof en[metadata.descriptionKey], 'string', name);
    assert.match(zh[metadata.descriptionKey], /[\u3400-\u9fff]/, name);
    assert.ok(!/AutoCAD|2024/i.test(zh[metadata.descriptionKey]), name);
    assert.ok(!/AutoCAD|2024/i.test(en[metadata.descriptionKey]), name);
    const command = systemVariableSetCommand(name, String(initial));
    assert.equal(command, `SYSVDLG ${name} ${initial}`);
  }
});

test('the overlay and the typed lane are the two existing consumers wired to the settings', async () => {
  const dynamic = await readModule('components/DynamicInput.tsx');
  assert.ok(dynamic.includes('dynPointerInputVisible(shell.status'));
  assert.ok(dynamic.includes('format: dynPointerFormat(shell.status)'));
  assert.ok(dynamic.includes('shell.command.trim()'));
  assert.ok(!/AutoCAD|2024/.test(dynamic));
  assert.ok(!/[\u4e00-\u9fff]/.test(dynamic));
  const toolInput = await readModule('commands/tool-input.ts');
  assert.ok(toolInput.includes('statusDynPiCoords(status)'));
  assert.ok(!/[\u4e00-\u9fff]/.test(toolInput));
});
