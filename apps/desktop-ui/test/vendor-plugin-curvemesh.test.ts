// Contract tests for `TCH_CURVEMESH2` (MiniCAD `TchCurveMesh.h`, plain layout).
//
// The plain body is T20 base + version + BS count + 3BD/BD vertices + closed
// bit + normal. Cipher bodies are refused, and MiniCAD's plausibility scan is
// intentionally not ported.

import assert from 'node:assert/strict';
import test from 'node:test';

import { decode, extractSemantics } from '../../../plugins/tch/src/index.ts';
import { encodeSemanticsFrame, SEMANTICS_REQUEST_MAGIC } from '../../../plugins/tch/src/semantics.ts';
import type { SemanticsRow } from '../../../plugins/tch/src/semantics.ts';
import { BitWriter, buildRecordsFrame, makeRecord } from './vendor-plugin-fixtures.ts';

const DATAMAP_BEGIN = 'TDBXDATAMAP_BLOCK_BEGIN_';
const DATAMAP_END = 'TDBXDATAMAP_BLOCK_END_';

function writeText(writer: BitWriter, value: string): void {
  writer.bitShort(value.length);
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    writer.byte(code & 0xff);
    writer.byte((code >>> 8) & 0xff);
  }
}

interface Vertex {
  point: readonly [number, number, number];
  bulge?: number;
}

function meshRecord(
  handle: bigint,
  vertices: readonly Vertex[],
  closed: boolean,
  version = 1,
): ReturnType<typeof makeRecord> {
  const main = new BitWriter();
  const text = new BitWriter();
  main.byte(6);
  main.bitDouble(100);
  main.bitDouble(0);
  main.byte(0);
  main.bitLong(0);
  writeText(text, DATAMAP_BEGIN);
  writeText(text, DATAMAP_END);
  main.byte(version);
  main.bitShort(vertices.length);
  for (const vertex of vertices) {
    for (const value of vertex.point) main.bitDouble(value);
    main.bitDouble(vertex.bulge ?? 0);
  }
  main.pushBit(closed ? 1 : 0);
  main.bitDouble(0);
  main.bitDouble(0);
  main.bitDouble(1);
  return makeRecord('TCH_CURVEMESH2', handle, main, { text });
}

function decodeEntities(frame: ArrayBuffer): {
  applied: number;
  entities: number;
  kinds: number[];
  pointCounts: number[];
} {
  const result = decode(frame);
  const view = new DataView(result);
  const applied = view.getUint32(28, true);
  let offset = 36;
  const diagnostics = view.getUint32(32, true);
  for (let index = 0; index < diagnostics; index += 1) {
    offset += 2 + view.getUint16(offset, true);
  }
  const count = view.getUint32(offset, true);
  offset += 4;
  const kinds: number[] = [];
  const pointCounts: number[] = [];
  for (let index = 0; index < count; index += 1) {
    offset += 8;
    const primitives = view.getUint32(offset, true);
    offset += 4;
    for (let primitive = 0; primitive < primitives; primitive += 1) {
      const kind = view.getUint8(offset);
      kinds.push(kind);
      offset += 1;
      if (kind === 0 || kind === 1) {
        const points = view.getUint32(offset, true);
        if (kind === 0) pointCounts.push(points);
        offset += 4 + points * 24;
      }
      else if (kind === 2) offset += 48;
      else if (kind === 3) offset += 32;
      else if (kind === 4) offset += 51 + view.getUint16(offset + 49, true);
      else offset += 64;
    }
  }
  return { applied, entities: count, kinds, pointCounts };
}

function semanticsRows(frame: ArrayBuffer): SemanticsRow[] {
  const semantics = extractSemantics(frame);
  const view = new DataView(semantics);
  const count = view.getUint32(24, true);
  const decoder = new TextDecoder();
  let offset = 28;
  const rows: SemanticsRow[] = [];
  for (let index = 0; index < count; index += 1) {
    const length = view.getUint32(offset + 16, true);
    offset += 20;
    rows.push(JSON.parse(decoder.decode(new Uint8Array(semantics, offset, length))) as SemanticsRow);
    offset += length;
  }
  return rows;
}

const SQUARE: readonly Vertex[] = [
  { point: [0, 0, 0] },
  { point: [1000, 0, 0] },
  { point: [1000, 1000, 0], bulge: 0.5 },
  { point: [0, 1000, 0] },
];

test('TCH_CURVEMESH2 draws a closed outline with bulged segments', () => {
  const result = decodeEntities(buildRecordsFrame(31n, 32n, [meshRecord(0x400n, SQUARE, true)]));
  assert.equal(result.entities, 1);
  assert.ok(result.kinds.includes(0));
  assert.ok(result.kinds.includes(2), 'the bulged side is an arc');
});

test('TCH_CURVEMESH2 closes only when the closed bit is set', () => {
  const straight = SQUARE.map(vertex => ({ point: vertex.point }));
  const closed = decodeEntities(buildRecordsFrame(33n, 34n, [meshRecord(0x401n, straight, true)]));
  const open = decodeEntities(buildRecordsFrame(33n, 34n, [meshRecord(0x401n, straight, false)]));
  assert.deepEqual(closed.pointCounts, [5]);
  assert.deepEqual(open.pointCounts, [4]);
});

test('TCH_CURVEMESH2 refuses a cipher base version', () => {
  const record = meshRecord(0x402n, SQUARE, true);
  record.main[0] = 9;
  const result = decodeEntities(buildRecordsFrame(35n, 36n, [record]));
  assert.equal(result.entities, 0);
});

test('TCH_CURVEMESH2 semantics round-trip rebuilds the same frame', () => {
  const frame = buildRecordsFrame(37n, 38n, [meshRecord(0x403n, SQUARE, true)]);
  const rows = semanticsRows(frame);
  assert.equal(rows[0].status, 'ok');
  const request = encodeSemanticsFrame(37n, 38n, [{ key: 0x403n, sourceHandle: 0x403n, row: rows[0] }]);
  new DataView(request).setUint32(0, SEMANTICS_REQUEST_MAGIC, true);
  assert.deepEqual(new Uint8Array(decode(request)), new Uint8Array(decode(frame)));
});
