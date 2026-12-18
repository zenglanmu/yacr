// Contract tests for the HVAC equipment classes:
// `TCH_DBHEQUIPMENT` (T20 map → symbol blocks), and the R2004 inline-string
// layouts of `TCH_EQUIPMENT` / `TCH_PIPEVALVE` (pipe node + block reference).
//
// The real AC1018 HVAC sample stores every string inline (`text_bits = 0`) and
// keeps the equipment symbol slots in the shared T20 map, so these fixtures
// pin those two shapes plus the `no_display` bucket for the pipe-only variant.

import assert from 'node:assert/strict';
import test from 'node:test';

import { decode, extractSemantics } from '../../../plugins/tch/src/index.ts';
import { encodeSemanticsFrame, SEMANTICS_REQUEST_MAGIC } from '../../../plugins/tch/src/semantics/index.ts';
import type { SemanticsFrameRow, SemanticsRow } from '../../../plugins/tch/src/semantics/index.ts';
import { BitWriter, buildRecordsFrame, makeRecord } from '../../../plugins/tch/test/vendor-plugin-fixtures.ts';

const DATAMAP_BEGIN = 'TDBXDATAMAP_BLOCK_BEGIN_';
const DATAMAP_END = 'TDBXDATAMAP_BLOCK_END_';

function writeInlineText(writer: BitWriter, value: string): void {
  writer.bitShort(value.length);
  for (let index = 0; index < value.length; index += 1) writer.byte(value.charCodeAt(index) & 0xff);
}

function writeHandle(writer: BitWriter, value: bigint): void {
  const bytes: number[] = [];
  for (let temp = value; temp > 0n; temp >>= 8n) bytes.unshift(Number(temp & 0xffn));
  writer.byte(bytes.length);
  for (const byte of bytes) writer.byte(byte);
}

function writeBase(writer: BitWriter): void {
  writer.byte(6);
  writer.bitDouble(100);
  writer.bitDouble(0);
  writer.byte(0);
  writer.bitLong(0);
}

type EntryType = 3 | 5 | 8 | 0x13 | 0x15 | 0x4005;

interface Entry {
  key: string;
  type: EntryType;
  number?: number;
  text?: string;
  point?: readonly [number, number, number];
}

function writeInlineMap(writer: BitWriter, entries: readonly Entry[]): void {
  writeInlineText(writer, DATAMAP_BEGIN);
  for (const entry of entries) {
    writeInlineText(writer, entry.key);
    writer.bitLong(entry.type);
    if (entry.type === 3) writer.bitLong(entry.number ?? 0);
    else if (entry.type === 5) writer.bitDouble(entry.number ?? 0);
    else if (entry.type === 8) writeInlineText(writer, entry.text ?? '');
    else if (entry.type === 0x4005) {
      for (const value of entry.point ?? [0, 0, 0]) writer.bitDouble(value);
    }
  }
  writeInlineText(writer, DATAMAP_END);
}

interface ParsedPrimitive {
  kind: number;
  block?: bigint;
  origin?: { x: number; y: number; z: number };
  scale?: { x: number; y: number; z: number };
  rotation?: number;
}

interface ParsedResult {
  applied: number;
  primitives: ParsedPrimitive[];
  diagnostics: string[];
}

function parseResult(frame: ArrayBuffer): ParsedResult {
  const result = decode(frame);
  const view = new DataView(result);
  const decoder = new TextDecoder();
  const diagnostics: string[] = [];
  let offset = 24;
  offset += 4; // status
  const applied = view.getUint32(offset, true);
  offset += 4;
  const diagnosticCount = view.getUint32(offset, true);
  offset += 4;
  for (let index = 0; index < diagnosticCount; index += 1) {
    const length = view.getUint16(offset, true);
    offset += 2;
    diagnostics.push(decoder.decode(new Uint8Array(result, offset, length)));
    offset += length;
  }
  const entityCount = view.getUint32(offset, true);
  offset += 4;
  const primitives: ParsedPrimitive[] = [];
  for (let index = 0; index < entityCount; index += 1) {
    offset += 8;
    const count = view.getUint32(offset, true);
    offset += 4;
    for (let primitive = 0; primitive < count; primitive += 1) {
      const kind = view.getUint8(offset);
      offset += 1;
      if (kind === 0 || kind === 1) {
        const points = view.getUint32(offset, true);
        offset += 4 + points * 24;
      } else if (kind === 2) {
        offset += 48;
      } else if (kind === 3) {
        offset += 32;
      } else if (kind === 4) {
        const length = view.getUint16(offset + 49, true);
        offset += 51 + length;
      } else if (kind === 5) {
        primitives.push({
          kind,
          block: view.getBigUint64(offset, true),
          origin: {
            x: view.getFloat64(offset + 8, true),
            y: view.getFloat64(offset + 16, true),
            z: view.getFloat64(offset + 24, true),
          },
          scale: {
            x: view.getFloat64(offset + 32, true),
            y: view.getFloat64(offset + 40, true),
            z: view.getFloat64(offset + 48, true),
          },
          rotation: view.getFloat64(offset + 56, true),
        });
        offset += 64;
      } else {
        throw new Error(`unknown primitive kind ${kind}`);
      }
    }
  }
  return { applied, primitives, diagnostics };
}

function yaneRows(frame: ArrayBuffer): SemanticsFrameRow[] {
  const semantics = extractSemantics(frame);
  const view = new DataView(semantics);
  const count = view.getUint32(24, true);
  const decoder = new TextDecoder();
  let offset = 28;
  const rows: SemanticsFrameRow[] = [];
  for (let index = 0; index < count; index += 1) {
    const key = view.getBigUint64(offset, true);
    const sourceHandle = view.getBigUint64(offset + 8, true);
    const length = view.getUint32(offset + 16, true);
    offset += 20;
    const row = JSON.parse(decoder.decode(new Uint8Array(semantics, offset, length))) as SemanticsRow;
    offset += length;
    rows.push({ key, sourceHandle, row });
  }
  return rows;
}

function yans(rows: readonly SemanticsFrameRow[], token = 61n, generation = 62n): ArrayBuffer {
  const frame = encodeSemanticsFrame(token, generation, rows);
  new DataView(frame).setUint32(0, SEMANTICS_REQUEST_MAGIC, true);
  return frame;
}

function dbhWriter(options: {
  origin: readonly [number, number, number];
  direction: readonly [number, number, number];
  normal?: readonly [number, number, number];
  ids: Array<[string, bigint]>;
}): { main: BitWriter; handles: BitWriter } {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Normal', type: 0x4005, point: options.normal ?? [0, 0, 1] },
    { key: 'Pt0', type: 0x4005, point: options.origin },
    ...options.ids.map(([key]) => ({ key, type: 0x13 as const })),
    { key: 'Thisid', type: 0x15 },
    { key: 'Vt5', type: 0x4005, point: options.direction },
    { key: 'Vt6', type: 0x4005, point: options.normal ?? [0, 0, 1] },
  ]);
  main.bitShort(1);
  main.bitShort(2);
  main.bitShort(1);
  const handles = new BitWriter();
  for (const [, value] of options.ids) writeHandle(handles, value);
  writeHandle(handles, 0xbc20n);
  return { main, handles };
}

test('AC1018 TCH_DBHEQUIPMENT decodes unique Id3/Id4/Id5 symbol blocks', () => {
  const { main, handles } = dbhWriter({
    origin: [3128792.69, 2301115.33, 3885],
    direction: [0, 1, 0],
    ids: [['Id3', 0xad88n], ['Id4', 0xad88n], ['Id5', 0xae4dn]],
  });
  const record = makeRecord('TCH_DBHEQUIPMENT', 0xbc20n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const parsed = parseResult(buildRecordsFrame(71n, 72n, [record]));
  assert.equal(parsed.applied, 2);
  assert.equal(parsed.primitives.length, 2);
  assert.deepEqual(parsed.primitives.map(primitive => primitive.block), [0xad88n, 0xae4dn]);
  assert.deepEqual(parsed.primitives[0].origin, { x: 3128792.69, y: 2301115.33, z: 3885 });
  assert.deepEqual(parsed.primitives[0].scale, { x: 1, y: 1, z: 1 });
  assert.equal(parsed.primitives[0].rotation, Math.PI / 2);
  assert.ok(parsed.diagnostics.some(line => line.includes('TCH_DBHEQUIPMENT=1')));
});

test('AC1018 TCH_DBHEQUIPMENT with only Id0 is valid but has no display', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Id0', type: 0x13 },
    { key: 'Normal', type: 0x4005, point: [0, 0, 1] },
    { key: 'Pt0', type: 0x4005, point: [10, 20, 0] },
    { key: 'Thisid', type: 0x15 },
    { key: 'Vt5', type: 0x4005, point: [1, 0, 0] },
  ]);
  main.bitShort(1);
  main.bitShort(2);
  main.bitShort(1);
  const handles = new BitWriter();
  writeHandle(handles, 0xd6a5n); // layer, not a block
  writeHandle(handles, 0x2f00n);
  const record = makeRecord('TCH_DBHEQUIPMENT', 0x2f00n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const parsed = parseResult(buildRecordsFrame(73n, 74n, [record]));
  assert.equal(parsed.applied, 0);
  assert.equal(parsed.primitives.length, 0);
  assert.ok(parsed.diagnostics.some(line => line === 'vendor.tch.no_display: TCH_DBHEQUIPMENT=1'));
  assert.ok(parsed.diagnostics.some(line => line.startsWith('vendor.tch.dbhequipment_pipe_only: 1')));
});

function equipmentWriter(): { main: BitWriter; handles: BitWriter } {
  const main = new BitWriter();
  writeBase(main);
  main.byte(1); // pipe node version
  main.byte(1);
  main.byte(1); // one node
  main.byte(2); // node version 2
  main.byte(0);
  main.byte(0);
  main.byte(0);
  main.byte(0);
  writeInlineText(main, ''); // node system name
  for (const value of [0, 0, 0]) main.bitDouble(value); // connection point
  for (const value of [0, 1, 0]) main.bitDouble(value); // direction
  writeInlineText(main, ''); // node version 2 trailing string
  writeInlineText(main, ''); // node list tail
  main.byte(3); // class version
  writeInlineText(main, ''); // class name
  for (const value of [100, 200, 0]) main.bitDouble(value); // insert point
  for (const value of [100, 200, 0]) main.bitDouble(value);
  for (const value of [0, 1, 0]) main.bitDouble(value); // direction
  main.bitDouble(1); // scale
  main.pushBit(0);
  main.byte(1); // mirror
  main.bitDouble(0);
  main.bitDouble(0.5);
  for (let index = 0; index < 4; index += 1) main.bitDouble(0);
  main.pushBit(1);
  const handles = new BitWriter();
  writeHandle(handles, 0xf1f4n); // connected TCH_PIPE
  writeHandle(handles, 0xd742n); // symbol block
  writeHandle(handles, 0n);
  return { main, handles };
}

test('AC1018 TCH_EQUIPMENT reads the inline name and skips the pipe handle', () => {
  const { main, handles } = equipmentWriter();
  const record = makeRecord('TCH_EQUIPMENT', 0xf2a2n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const parsed = parseResult(buildRecordsFrame(75n, 76n, [record]));
  assert.equal(parsed.applied, 1);
  assert.deepEqual(parsed.primitives[0].block, 0xd742n);
  assert.deepEqual(parsed.primitives[0].origin, { x: 100, y: 200, z: 0 });
  assert.deepEqual(parsed.primitives[0].scale, { x: 1, y: -1, z: 1 });
  assert.equal(parsed.primitives[0].rotation, Math.PI / 2);
});

function valveWriter(): { main: BitWriter; handles: BitWriter } {
  const main = new BitWriter();
  writeBase(main);
  main.byte(1); // node version
  main.byte(31);
  for (const value of [100, 200, 0]) main.bitDouble(value);
  for (const value of [0, 1, 0]) main.bitDouble(value);
  main.byte(2); // class version
  writeInlineText(main, ''); // class name
  main.bitDouble(1); // scale
  main.bitDouble(-1);
  main.pushBit(1);
  main.byte(0); // quadrant
  main.bitDouble(1); // scaleY
  for (let index = 0; index < 3; index += 1) main.bitDouble(0);
  main.pushBit(0);
  const handles = new BitWriter();
  writeHandle(handles, 0xf7e7n); // connected TCH_PIPE
  writeHandle(handles, 0xf7a4n); // symbol block
  writeHandle(handles, 0n);
  return { main, handles };
}

test('AC1018 TCH_PIPEVALVE reads the inline name before its scale fields', () => {
  const { main, handles } = valveWriter();
  const record = makeRecord('TCH_PIPEVALVE', 0xf7c1n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const parsed = parseResult(buildRecordsFrame(77n, 78n, [record]));
  assert.equal(parsed.applied, 1);
  assert.deepEqual(parsed.primitives[0].block, 0xf7a4n);
  assert.deepEqual(parsed.primitives[0].origin, { x: 100, y: 200, z: 0 });
  assert.deepEqual(parsed.primitives[0].scale, { x: 1, y: 1, z: 1 });
  assert.equal(parsed.primitives[0].rotation, Math.PI / 2);
});

test('AC1018 TCH_DBHEQUIPMENT rotates a vertical-plane grille along its wall', () => {
  const { main, handles } = dbhWriter({
    origin: [10, 20, 30],
    direction: [0, 0, 1],
    normal: [0, 1, 0],
    ids: [['Id3', 0x1a48dn], ['Id4', 0x1a48dn], ['Id5', 0x1a49an]],
  });
  const record = makeRecord('TCH_DBHEQUIPMENT', 0x1a4a1n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const parsed = parseResult(buildRecordsFrame(81n, 82n, [record]));
  assert.equal(parsed.applied, 2);
  assert.equal(parsed.primitives[0].rotation, Math.PI);
  assert.ok(parsed.diagnostics.some(line => line.startsWith('vendor.tch.dbhequipment_vertical_plane: 1')));
});

test('HVAC equipment semantics round-trips through YANS', () => {
  const { main, handles } = dbhWriter({
    origin: [1, 2, 3],
    direction: [1, 0, 0],
    ids: [['Id3', 0xad88n], ['Id4', 0xad88n], ['Id5', 0xae4dn]],
  });
  const record = makeRecord('TCH_DBHEQUIPMENT', 0xbc20n, main, {
    dwgVersion: 1018,
    handle: handles,
  });
  const rows = yaneRows(buildRecordsFrame(79n, 80n, [record]));
  assert.equal(rows.length, 1);
  assert.equal(rows[0].row.status, 'ok');
  assert.deepEqual(rows[0].row.params.blocks, ['AD88', 'AE4D']);
  assert.equal(rows[0].row.refs.filter(ref => ref.kind === 'block').length, 2);
  const parsed = parseResult(yans(rows));
  assert.equal(parsed.applied, 2);
  assert.deepEqual(parsed.primitives.map(primitive => primitive.block), [0xad88n, 0xae4dn]);
  assert.equal(parsed.primitives[0].rotation, 0);
});
