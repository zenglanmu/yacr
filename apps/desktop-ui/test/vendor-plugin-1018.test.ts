// AC1018 (R2004) contract tests.
//
// R2004 records keep every string inline in the main stream (`text_bits = 0`).
// The plugin must read the field bag and the shared map from `main`, then the
// class's own strings at their field positions. HVAC/equipment records store
// the class map in that shared slot and keep only a short tail.

import assert from 'node:assert/strict';
import test from 'node:test';

import { decode, extractSemantics } from '../../../plugins/tch/src/index.ts';
import { encodeSemanticsFrame, SEMANTICS_REQUEST_MAGIC } from '../../../plugins/tch/src/semantics.ts';
import type { SemanticsFrameRow, SemanticsRow } from '../../../plugins/tch/src/semantics.ts';
import {
  BitWriter, buildRecordsFrame, columnWriter, makeRecord, openingWriter, wallWriter,
} from './vendor-plugin-fixtures.ts';

const DATAMAP_BEGIN = 'TDBXDATAMAP_BLOCK_BEGIN_';
const DATAMAP_END = 'TDBXDATAMAP_BLOCK_END_';

function writeInlineText(writer: BitWriter, value: string): void {
  writer.bitShort(value.length);
  for (let index = 0; index < value.length; index += 1) writer.byte(value.charCodeAt(index) & 0xff);
}

function writeBase(writer: BitWriter): void {
  writer.byte(6);
  writer.bitDouble(100);
  writer.bitDouble(0);
  writer.byte(0);
  writer.bitLong(0);
}

interface Entry {
  key: string;
  type: 3 | 5 | 8 | 0x4005;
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
    else for (const value of entry.point ?? [0, 0, 0]) writer.bitDouble(value);
  }
  writeInlineText(writer, DATAMAP_END);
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

function yans(rows: readonly SemanticsFrameRow[], token = 52n, generation = 53n): ArrayBuffer {
  const frame = encodeSemanticsFrame(token, generation, rows);
  new DataView(frame).setUint32(0, SEMANTICS_REQUEST_MAGIC, true);
  return frame;
}

interface ParsedPrimitive {
  kind: number;
  points?: { x: number; y: number; z: number }[];
  text?: string;
  height?: number;
  origin?: { x: number; y: number; z: number };
}

function decodeTextPrimitives(frame: ArrayBuffer): { primitives: ParsedPrimitive[]; diagnostics: string[] } {
  const result = decode(frame);
  const view = new DataView(result);
  const diagnostics: string[] = [];
  let offset = 36;
  const diagnosticCount = view.getUint32(32, true);
  const decoder = new TextDecoder();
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
        offset += 4;
        const list: ParsedPrimitive['points'] = [];
        for (let point = 0; point < points; point += 1) {
          list.push({
            x: view.getFloat64(offset, true),
            y: view.getFloat64(offset + 8, true),
            z: view.getFloat64(offset + 16, true),
          });
          offset += 24;
        }
        primitives.push({ kind, points: list });
      } else if (kind === 2) {
        offset += 48;
        primitives.push({ kind });
      } else if (kind === 3) {
        offset += 32;
        primitives.push({ kind });
      } else if (kind === 4) {
        const origin = {
          x: view.getFloat64(offset, true),
          y: view.getFloat64(offset + 8, true),
          z: view.getFloat64(offset + 16, true),
        };
        const height = view.getFloat64(offset + 24, true);
        const length = view.getUint16(offset + 49, true);
        primitives.push({
          kind,
          origin,
          height,
          text: decoder.decode(new Uint8Array(result, offset + 51, length)),
        });
        offset += 51 + length;
      } else {
        offset += 64;
        primitives.push({ kind });
      }
    }
  }
  return { primitives, diagnostics };
}

test('AC1018 TCH_TEXT reads the value inline before its fields', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineText(main, DATAMAP_BEGIN);
  writeInlineText(main, DATAMAP_END);
  main.byte(2); // class version
  writeInlineText(main, 'R2004 text');
  main.bitDouble(10);
  main.bitDouble(20);
  main.bitDouble(0);
  main.bitDouble(2.5);
  main.bitDouble(0);
  main.byte(5);
  main.byte(0);
  const record = makeRecord('TCH_TEXT', 0x500n, main, { dwgVersion: 1018 });
  const { primitives, diagnostics } = decodeTextPrimitives(buildRecordsFrame(41n, 42n, [record]));
  assert.ok(!diagnostics.some(line => line.includes('unsupported')));
  assert.equal(primitives.length, 1);
  assert.equal(primitives[0].text, 'R2004 text');
  assert.deepEqual(primitives[0].origin, { x: 10, y: 20, z: 0 });
  assert.equal(primitives[0].height, 250);
});

test('AC1018 TCH_COLUMN decodes when no text stream exists', () => {
  const main = columnWriter({
    position: [1, 2, 0],
    vertices: [{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 1, y: 1 }, { x: 0, y: 1 }],
  });
  const record = makeRecord('TCH_COLUMN', 0x501n, main, { dwgVersion: 1018 });
  const { primitives, diagnostics } = decodeTextPrimitives(buildRecordsFrame(43n, 44n, [record]));
  assert.ok(!diagnostics.some(line => line.includes('unsupported')));
  assert.ok(primitives.length >= 1);
});

test('AC1018 wall + opening cuts the wall with an inline label', () => {
  const wallHandle = 0x3e868n;
  const wall = makeRecord('TCH_WALL', wallHandle, wallWriter({
    start: [0, 0, 0],
    end: [10, 0, 0],
    left: 1,
    right: 2,
    height: 3,
    joins: [0, 0, 0, 0],
    openings: 1,
    inlineText: true,
  }), { dwgVersion: 1018 });
  const handles = new BitWriter();
  const openingMain = openingWriter({
    position: [5, 0, 0],
    width: 2,
    wall: wallHandle,
    inlineText: true,
    label: 'M1',
    handles,
  });
  const opening = makeRecord('TCH_OPENING', 0x3e8afn, openingMain, {
    dwgVersion: 1018,
    handle: handles,
  });
  const { primitives, diagnostics } = decodeTextPrimitives(
    buildRecordsFrame(45n, 46n, [wall, opening]),
  );
  assert.ok(!diagnostics.some(line => line.includes('text_stream_unsupported')));
  assert.equal(primitives.length, 1, 'openings are cuts, not entities');
  assert.equal(primitives[0].points?.length, 16);
});

test('AC1018 merged-map HVAC duct decodes without a text stream', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Start', type: 0x4005, point: [0, 0, 0] },
    { key: 'End', type: 0x4005, point: [1000, 0, 0] },
    { key: 'R2', type: 5, number: 200 },
  ]);
  main.bitShort(1); // interfaces
  main.bitShort(2); // pipe/class version
  main.bitLong(0); // cached edges
  main.bitLong(0); // links
  main.bitShort(1); // class version
  const record = makeRecord('TCH_DBHVACDUCT', 0x502n, main, { dwgVersion: 1018 });
  const { primitives, diagnostics } = decodeTextPrimitives(buildRecordsFrame(47n, 48n, [record]));
  assert.ok(!diagnostics.some(line => line.includes('unsupported')));
  assert.equal(primitives.length, 2);
  assert.deepEqual(primitives[0].points?.[0], { x: 0, y: 100, z: 0 });
});

test('AC1018 merged-map HVAC dimension style 1 draws text and leader', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Pt6', type: 0x4005, point: [100, 200, 0] },
    { key: 'Pt7', type: 0x4005, point: [200, 0, 0] },
    { key: 'R24', type: 5, number: 3.5 },
    { key: 'R25', type: 5, number: 0 },
    { key: 'I4', type: 3, number: 1 },
    { key: 'S1', type: 8, text: '800\\U+00D7400|||' },
  ]);
  main.bitShort(2); // class version
  const record = makeRecord('TCH_HVACDIMENSION', 0x503n, main, { dwgVersion: 1018 });
  const { primitives, diagnostics } = decodeTextPrimitives(buildRecordsFrame(49n, 50n, [record]));
  assert.ok(!diagnostics.some(line => line.includes('unsupported')));
  const text = primitives.find(primitive => primitive.kind === 4);
  assert.equal(text?.text, '800×400');
  assert.ok(primitives.some(primitive => primitive.kind === 0 || primitive.kind === 1), 'leader');
});

test('AC1018 merged-map HVAC semantics round-trip rebuilds the same frame', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Start', type: 0x4005, point: [0, 0, 0] },
    { key: 'End', type: 0x4005, point: [1000, 0, 0] },
    { key: 'R2', type: 5, number: 200 },
  ]);
  main.bitShort(1);
  main.bitShort(2);
  main.bitLong(0);
  main.bitLong(0);
  main.bitShort(1);
  const record = makeRecord('TCH_DBHVACDUCT', 0x505n, main, { dwgVersion: 1018 });
  const frame = buildRecordsFrame(52n, 53n, [record]);
  const rows = yaneRows(frame);
  assert.equal(rows[0].row.status, 'ok');
  assert.deepEqual(new Uint8Array(decode(yans(rows))), new Uint8Array(decode(frame)));
});

test('AC1018 TCH_PIPE draws the run and an inline diameter label', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, []);
  main.byte(0); // prototype version
  main.byte(0);
  main.byte(0);
  main.byte(0);
  for (const value of [0, 0, 0, 1000, 0, 0]) main.bitDouble(value); // start, end
  main.bitDouble(0); // sweep
  writeInlineText(main, ''); // prototype string
  for (let index = 0; index < 5; index += 1) main.byte(0);
  main.bitDouble(3.5); // label height
  for (const value of [500, 0, 0]) main.bitDouble(value); // label point
  main.pushBit(1); // show label
  main.byte(2); // pipe version
  main.bitDouble(0); // riser radius
  main.bitDouble(0);
  main.bitDouble(100); // diameter
  main.bitDouble(0);
  main.bitShort(0);
  writeInlineText(main, 'DN'); // prefix
  main.bitDouble(0); // visible middle
  main.bitDouble(0); // visible length
  main.bitDouble(0);
  writeInlineText(main, ''); // suffix
  const record = makeRecord('TCH_PIPE', 0x506n, main, { dwgVersion: 1018 });
  const frame = buildRecordsFrame(54n, 55n, [record]);
  const { primitives, diagnostics } = decodeTextPrimitives(frame);
  assert.ok(!diagnostics.some(line => line.includes('unsupported')));
  assert.ok(primitives.some(primitive => primitive.kind === 0));
  const label = primitives.find(primitive => primitive.kind === 4);
  assert.equal(label?.text, 'DN100');
  assert.deepEqual(label?.origin, { x: 500, y: 0, z: 0 });
  assert.equal(label?.height, 350);
  const rows = yaneRows(frame);
  assert.equal(rows[0].row.status, 'ok');
  assert.deepEqual(new Uint8Array(decode(yans(rows, 54n, 55n))), new Uint8Array(decode(frame)));
});

test('AC1018 fitting with a riser-degenerate flange is valid but invisible', () => {
  const main = new BitWriter();
  writeBase(main);
  writeInlineMap(main, [
    { key: 'Pt0', type: 0x4005, point: [10, 20, 0] },
    { key: 'Pt2', type: 0x4005, point: [10, 20, 500] },
    { key: 'R2', type: 5, number: 400 },
    { key: 'R22', type: 5, number: 40 },
  ]);
  main.bitShort(1);
  main.bitShort(2);
  main.bitLong(0);
  main.bitLong(0);
  main.bitShort(1);
  const record = makeRecord('TCH_DBHFITTING', 0x504n, main, { dwgVersion: 1018 });
  const { primitives, diagnostics } = decodeTextPrimitives(buildRecordsFrame(51n, 52n, [record]));
  assert.equal(primitives.length, 0);
  assert.ok(diagnostics.some(line => line.includes('no_display')));
});
