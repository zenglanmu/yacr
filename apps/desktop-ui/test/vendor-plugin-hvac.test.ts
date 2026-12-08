// Contract tests for the HVAC TCH classes ported from MiniCAD `TchHvac.h`.
//
// `TCH_DBHVACDUCT`, `TCH_DBHFITTING` and `TCH_HVACDIMENSION` keep their
// geometry in the Tianzheng xdata map, so these fixtures exercise the shared
// T20 base + map reader as well as the fitting classifiers/builders. Plain
// (non-cipher) base 6…8, R2004 inline strings and T30 cipher refusal are pinned.

import assert from 'node:assert/strict';
import test from 'node:test';

import { decode, extractSemantics } from '../../../plugins/tch/src/index.ts';
import { encodeSemanticsFrame, SEMANTICS_REQUEST_MAGIC } from '../../../plugins/tch/src/semantics.ts';
import type { SemanticsFrameRow, SemanticsRow } from '../../../plugins/tch/src/semantics.ts';
import { BitWriter, buildRecordsFrame, makeRecord } from './vendor-plugin-fixtures.ts';

const DATAMAP_BEGIN = 'TDBXDATAMAP_BLOCK_BEGIN_';
const DATAMAP_END = 'TDBXDATAMAP_BLOCK_END_';

// ---------------------------------------------------------------------------
// Writers
// ---------------------------------------------------------------------------

interface XDataEntry {
  key: string;
  type: 3 | 5 | 8 | 0x4005;
  number?: number;
  text?: string;
  point?: readonly [number, number, number];
}

function writeText(writer: BitWriter, value: string): void {
  writer.bitShort(value.length);
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    writer.byte(code & 0xff);
    writer.byte((code >>> 8) & 0xff);
  }
}

interface BaseBagItem {
  name: string;
  type: number;
  value?: string;
}

/** R2004 `ReadVariableText`: BitShort length + code-page bytes (ASCII here). */
function writeInlineText(writer: BitWriter, value: string): void {
  writer.bitShort(value.length);
  for (let index = 0; index < value.length; index += 1) writer.byte(value.charCodeAt(index) & 0xff);
}

function writeEntries(
  writer: BitWriter,
  text: BitWriter | null,
  entries: readonly XDataEntry[],
): void {
  const write = (value: string): void => {
    if (text) writeText(text, value);
    else writeInlineText(writer, value);
  };
  write(DATAMAP_BEGIN);
  for (const entry of entries) {
    write(entry.key);
    writer.bitLong(entry.type);
    if (entry.type === 3) writer.bitLong(entry.number ?? 0);
    else if (entry.type === 5) writer.bitDouble(entry.number ?? 0);
    else if (entry.type === 8) write(entry.text ?? '');
    else for (const value of entry.point ?? [0, 0, 0]) writer.bitDouble(value);
  }
  write(DATAMAP_END);
}

function writeMap(writer: BitWriter, text: BitWriter, entries: readonly XDataEntry[]): void {
  writeEntries(writer, text, entries);
}

/**
 * T20 plain base 6…8. `text` is the separate stream; `inline` writes the same
 * strings into `main` for R2004 records.
 */
function writeBase(
  writer: BitWriter,
  text: BitWriter | null,
  version = 6,
  bag: readonly BaseBagItem[] = [],
  entries: readonly XDataEntry[] = [],
): void {
  writer.byte(version);
  writer.bitDouble(100); // scale
  writer.bitDouble(0); // angle
  writer.byte(0); // flags: no base handles
  writer.bitLong(bag.length);
  for (const item of bag) {
    if (text) writeText(text, item.name);
    else writeInlineText(writer, item.name);
    writer.bitLong(item.type);
    if (item.type === 0x65) {
      if (text) writeText(text, item.value ?? '');
      else writeInlineText(writer, item.value ?? '');
    } else if (item.type === 0) {
      writer.pushBit(0);
    } else {
      throw new Error(`unsupported synthetic base bag type ${item.type}`);
    }
  }
  writeEntries(writer, text, entries);
  if (version === 8) {
    if (text) writer.bitShort(0); // inline GUID lives in main even on R2007+
    else writeInlineText(writer, '');
  }
}

function writeClassMap(
  writer: BitWriter,
  text: BitWriter | null,
  entries: readonly XDataEntry[],
): void {
  writeEntries(writer, text, entries);
}

interface BodyOptions {
  version?: number;
  dwgVersion?: number;
  inline?: boolean;
  baseBag?: readonly BaseBagItem[];
  baseEntries?: readonly XDataEntry[];
}

function ductRecord(
  handle: bigint,
  start: readonly [number, number, number],
  end: readonly [number, number, number],
  width: number,
  options: BodyOptions = {},
): ReturnType<typeof makeRecord> {
  const main = new BitWriter();
  const text = options.inline ? null : new BitWriter();
  writeBase(main, text, options.version ?? 6, options.baseBag, options.baseEntries);
  main.bitShort(0); // interfaces version
  main.bitShort(1); // duct version
  writeClassMap(main, text, [
    { key: 'Start', type: 0x4005, point: start },
    { key: 'End', type: 0x4005, point: end },
    { key: 'R2', type: 5, number: width },
  ]);
  main.bitLong(0); // edges
  main.bitLong(0); // links
  main.bitShort(1); // class version
  return makeRecord('TCH_DBHVACDUCT', handle, main, {
    text: text ?? undefined,
    dwgVersion: options.dwgVersion ?? 1027,
  });
}

function fittingRecord(
  handle: bigint,
  entries: readonly XDataEntry[],
  options: BodyOptions = {},
): ReturnType<typeof makeRecord> {
  const main = new BitWriter();
  const text = options.inline ? null : new BitWriter();
  writeBase(main, text, options.version ?? 6, options.baseBag, options.baseEntries);
  main.bitShort(0);
  main.bitShort(1);
  writeClassMap(main, text, entries);
  main.bitLong(0);
  main.bitLong(0);
  main.bitShort(1);
  return makeRecord('TCH_DBHFITTING', handle, main, {
    text: text ?? undefined,
    dwgVersion: options.dwgVersion ?? 1027,
  });
}

function dimensionRecord(
  handle: bigint,
  entries: readonly XDataEntry[],
  options: BodyOptions = {},
): ReturnType<typeof makeRecord> {
  const main = new BitWriter();
  const text = options.inline ? null : new BitWriter();
  writeBase(main, text, options.version ?? 6, options.baseBag, options.baseEntries);
  main.bitShort(1); // dimension version
  writeClassMap(main, text, entries);
  return makeRecord('TCH_HVACDIMENSION', handle, main, {
    text: text ?? undefined,
    dwgVersion: options.dwgVersion ?? 1027,
  });
}

// ---------------------------------------------------------------------------
// Result / semantics parsers
// ---------------------------------------------------------------------------

interface ParsedPrimitive {
  kind: number;
  points?: { x: number; y: number; z: number }[];
  radius?: number;
  origin?: { x: number; y: number; z: number };
  height?: number;
  rotation?: number;
  attachment?: number;
  text?: string;
}

interface ParsedResult {
  status: number;
  applied: number;
  diagnostics: string[];
  entities: { handle: bigint; primitives: ParsedPrimitive[] }[];
}

function readResult(buffer: ArrayBuffer): ParsedResult {
  const view = new DataView(buffer);
  const result: ParsedResult = {
    status: view.getUint32(24, true),
    applied: view.getUint32(28, true),
    diagnostics: [],
    entities: [],
  };
  let offset = 36;
  const diagnosticCount = view.getUint32(32, true);
  const decoder = new TextDecoder();
  for (let index = 0; index < diagnosticCount; index += 1) {
    const length = view.getUint16(offset, true);
    offset += 2;
    result.diagnostics.push(decoder.decode(new Uint8Array(buffer, offset, length)));
    offset += length;
  }
  const entityCount = view.getUint32(offset, true);
  offset += 4;
  for (let index = 0; index < entityCount; index += 1) {
    const handle = view.getBigUint64(offset, true);
    offset += 8;
    const count = view.getUint32(offset, true);
    offset += 4;
    const primitives: ParsedPrimitive[] = [];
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
        const values = [0, 1, 2, 3, 4, 5].map(index => view.getFloat64(offset + index * 8, true));
        offset += 48;
        primitives.push({ kind, radius: values[3], points: [{ x: values[0], y: values[1], z: values[2] }] });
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
        const rotation = view.getFloat64(offset + 32, true);
        const length = view.getUint16(offset + 49, true);
        const value = new TextDecoder().decode(new Uint8Array(buffer, offset + 51, length));
        primitives.push({ kind, origin, height, rotation, attachment: view.getUint8(offset + 48), text: value });
        offset += 51 + length;
      } else {
        offset += 64;
        primitives.push({ kind });
      }
    }
    result.entities.push({ handle, primitives });
  }
  return result;
}

function yans(token: bigint, generation: bigint, rows: readonly SemanticsFrameRow[]): ArrayBuffer {
  const frame = encodeSemanticsFrame(token, generation, rows);
  new DataView(frame).setUint32(0, SEMANTICS_REQUEST_MAGIC, true);
  return frame;
}

function parseSemantics(frame: ArrayBuffer): SemanticsRow[] {
  const view = new DataView(frame);
  const count = view.getUint32(24, true);
  const decoder = new TextDecoder();
  let offset = 28;
  const rows: SemanticsRow[] = [];
  for (let index = 0; index < count; index += 1) {
    const length = view.getUint32(offset + 16, true);
    offset += 20;
    rows.push(JSON.parse(decoder.decode(new Uint8Array(frame, offset, length))) as SemanticsRow);
    offset += length;
  }
  return rows;
}

function decodeOne(record: ReturnType<typeof makeRecord>): ParsedResult {
  return readResult(decode(buildRecordsFrame(7n, 9n, [record])));
}

// ---------------------------------------------------------------------------
// Duct
// ---------------------------------------------------------------------------

test('TCH_DBHVACDUCT decodes the rectangle and centreline', () => {
  const result = decodeOne(ductRecord(0x100n, [0, 0, 0], [1000, 0, 0], 200));
  assert.equal(result.status, 0);
  assert.equal(result.applied, 2);
  assert.equal(result.entities.length, 1);
  const [rectangle, centre] = result.entities[0].primitives;
  assert.equal(rectangle.kind, 0);
  assert.deepEqual(rectangle.points, [
    { x: 0, y: 100, z: 0 },
    { x: 1000, y: 100, z: 0 },
    { x: 1000, y: -100, z: 0 },
    { x: 0, y: -100, z: 0 },
    { x: 0, y: 100, z: 0 },
  ]);
  assert.deepEqual(centre.points, [
    { x: 0, y: 0, z: 0 },
    { x: 1000, y: 0, z: 0 },
  ]);
  assert.ok(result.diagnostics.some(line => line.startsWith('vendor.tch.decoded:') && line.includes('TCH_DBHVACDUCT=1')));
});

test('TCH_DBHVACDUCT accepts base 7 and base 8 headers', () => {
  for (const version of [7, 8]) {
    const result = decodeOne(ductRecord(0x101n, [0, 0, 0], [500, 0, 0], 100, { version }));
    assert.equal(result.applied, 2, `base ${version}`);
    assert.equal(result.entities.length, 1, `base ${version}`);
  }
});

test('TCH_DBHVACDUCT reads R2004 inline strings', () => {
  const result = decodeOne(ductRecord(0x102n, [10, 20, 0], [510, 20, 0], 100, {
    dwgVersion: 1018,
    inline: true,
  }));
  assert.equal(result.applied, 2);
  assert.deepEqual(result.entities[0].primitives[1].points, [
    { x: 10, y: 20, z: 0 },
    { x: 510, y: 20, z: 0 },
  ]);
});

test('TCH_DBHVACDUCT refuses T30 cipher bodies without guessing', () => {
  const record = ductRecord(0x103n, [0, 0, 0], [100, 0, 0], 50);
  record.main[0] = 9; // cipher base version
  const result = decodeOne(record);
  assert.equal(result.entities.length, 0);
  assert.ok(result.diagnostics.some(line => line.startsWith('vendor.tch.hvac_cipher_unsupported:')));
});

test('TCH_DBHVACDUCT consumes a non-empty base bag and base map', () => {
  const result = decodeOne(ductRecord(0x104n, [0, 0, 0], [100, 0, 0], 50, {
    baseBag: [{ name: 'BagName', type: 0x65, value: 'BagValue' }, { name: 'BagFlag', type: 0 }],
    baseEntries: [
      { key: 'BaseNumber', type: 5, number: 42 },
      { key: 'BaseText', type: 8, text: 'ignored' },
    ],
  }));
  assert.equal(result.applied, 2);
  assert.deepEqual(result.entities[0].primitives[1].points, [
    { x: 0, y: 0, z: 0 },
    { x: 100, y: 0, z: 0 },
  ]);
});

test('TCH_DBHVACDUCT semantics round-trip rebuilds the same primitives', () => {
  const frame = buildRecordsFrame(11n, 12n, [ductRecord(0x110n, [0, 0, 0], [1000, 0, 0], 200)]);
  const rows = parseSemantics(extractSemantics(frame));
  assert.equal(rows.length, 1);
  assert.equal(rows[0].status, 'ok');
  assert.equal(rows[0].class, 'TCH_DBHVACDUCT');
  assert.equal(rows[0].params.width, 200);

  const source = readResult(decode(frame));
  const rebuilt = readResult(decode(yans(11n, 12n, [{ key: 0x110n, sourceHandle: 0x110n, row: rows[0] }])));
  assert.deepEqual(rebuilt.entities[0].primitives, source.entities[0].primitives);
});

// ---------------------------------------------------------------------------
// Fittings
// ---------------------------------------------------------------------------

const ELBOW: readonly XDataEntry[] = [
  { key: 'Pt0', type: 0x4005, point: [-1000, 0, 0] },
  { key: 'Pt1', type: 0x4005, point: [0, 0, 0] },
  { key: 'Pt2', type: 0x4005, point: [0, 1000, 0] },
  { key: 'R5', type: 5, number: 400 },
  { key: 'R21', type: 5, number: 1 },
  { key: 'R0', type: 5, number: 0 },
];

const SEGMENTED_ELBOW: readonly XDataEntry[] = [
  ...ELBOW,
  { key: 'I4', type: 3, number: 4 },
  { key: 'I5', type: 3, number: 3 },
];

const TEE: readonly XDataEntry[] = [
  { key: 'Pt0', type: 0x4005, point: [0, 0, 0] },
  { key: 'Pt2', type: 0x4005, point: [1000, 0, 0] },
  { key: 'Pt3', type: 0x4005, point: [500, 1000, 0] },
  { key: 'R5', type: 5, number: 400 },
  { key: 'R7', type: 5, number: 400 },
  { key: 'R9', type: 5, number: 300 },
  { key: 'R0', type: 5, number: 0 },
  { key: 'I4', type: 3, number: 1 },
];

const CROSS: readonly XDataEntry[] = [
  { key: 'Pt0', type: 0x4005, point: [0, 0, 0] },
  { key: 'Pt2', type: 0x4005, point: [1000, 0, 0] },
  { key: 'Pt4', type: 0x4005, point: [500, 900, 0] },
  { key: 'Pt5', type: 0x4005, point: [500, -900, 0] },
  { key: 'R5', type: 5, number: 400 },
  { key: 'R7', type: 5, number: 400 },
  { key: 'R11', type: 5, number: 300 },
  { key: 'R13', type: 5, number: 300 },
  { key: 'R0', type: 5, number: 0 },
];

const VERTICAL_OFFSET: readonly XDataEntry[] = [
  { key: 'Pt0', type: 0x4005, point: [0, 0, 0] },
  { key: 'Pt2', type: 0x4005, point: [1000, 0, 500] },
  { key: 'R5', type: 5, number: 400 },
  { key: 'R3', type: 5, number: 400 },
  { key: 'R2', type: 5, number: 500 },
  { key: 'R28', type: 5, number: 1 },
  { key: 'R34', type: 5, number: Math.PI / 4 },
  { key: 'R0', type: 5, number: 0 },
];

function offsetWithLateral(): readonly XDataEntry[] {
  return [
    ...VERTICAL_OFFSET.map(entry =>
      entry.key === 'Pt2' ? { key: 'Pt2', type: 0x4005 as const, point: [1000, 300, 0] as const } : entry),
    { key: 'Vt0', type: 0x4005 as const, point: [1, 0, 0] as const },
  ];
}

const REDUCER: readonly XDataEntry[] = [
  { key: 'Pt0', type: 0x4005, point: [0, 0, 0] },
  { key: 'Pt2', type: 0x4005, point: [1000, 0, 0] },
  { key: 'R5', type: 5, number: 400 },
  { key: 'R7', type: 5, number: 200 },
  { key: 'R28', type: 5, number: 1 },
  { key: 'Vt6', type: 5, number: 1 },
  { key: 'I0', type: 3, number: 0 },
  { key: 'I7', type: 3, number: 1 },
];

test('TCH_DBHFITTING decodes a round elbow with bulged edges', () => {
  const result = decodeOne(fittingRecord(0x200n, ELBOW));
  assert.equal(result.entities.length, 1);
  assert.ok(result.applied > 0);
  const arcs = result.entities[0].primitives.filter(primitive => primitive.kind === 2);
  assert.equal(arcs.length, 3, 'both duct edges and the centreline are arcs');
  const radii = arcs.map(arc => Math.round((arc.radius ?? 0) * 1e6) / 1e6).sort((a, b) => a - b);
  // Both edges share the elbow bulge, so they sit one half-width inside/outside
  // the 1000 mm centreline radius.
  assert.deepEqual(radii, [800, 1000, 1200]);
});

test('TCH_DBHFITTING decodes segmented elbows with divider lines', () => {
  const result = decodeOne(fittingRecord(0x201n, SEGMENTED_ELBOW));
  assert.equal(result.entities.length, 1);
  assert.ok(result.entities[0].primitives.some(primitive => primitive.kind === 2));
});

test('TCH_DBHFITTING decodes straight, curved and opposite tee styles', () => {
  for (const style of [1, 3, 5, 7]) {
    const entries = TEE.map(entry => entry.key === 'I4' ? { ...entry, number: style } : entry);
    const result = decodeOne(fittingRecord(0x210n, entries));
    assert.equal(result.entities.length, 1, `tee style ${style}`);
    assert.ok(result.applied > 0, `tee style ${style}`);
  }
});

test('TCH_DBHFITTING decodes a cross with two branches', () => {
  const result = decodeOne(fittingRecord(0x220n, CROSS));
  assert.equal(result.entities.length, 1);
  assert.ok(result.applied > 0);
});

test('TCH_DBHFITTING decodes vertical and lateral offsets', () => {
  const vertical = decodeOne(fittingRecord(0x230n, VERTICAL_OFFSET));
  assert.equal(vertical.entities.length, 1);
  assert.ok(vertical.applied > 0);
  const lateral = decodeOne(fittingRecord(0x231n, offsetWithLateral()));
  assert.equal(lateral.entities.length, 1);
  assert.ok(lateral.entities[0].primitives.some(primitive => primitive.kind === 2));
  assert.ok(lateral.entities[0].primitives.some(primitive => primitive.kind === 2));
});

test('TCH_DBHFITTING decodes a reducer with one round end', () => {
  const result = decodeOne(fittingRecord(0x240n, REDUCER));
  assert.equal(result.entities.length, 1);
  assert.ok(result.applied > 0);
});

test('TCH_DBHFITTING semantics round-trip rebuilds the same primitives', () => {
  const frame = buildRecordsFrame(13n, 14n, [fittingRecord(0x250n, TEE)]);
  const rows = parseSemantics(extractSemantics(frame));
  assert.equal(rows[0].status, 'ok');
  assert.equal(rows[0].params.kind, 'tee');
  const source = readResult(decode(frame));
  const rebuilt = readResult(decode(yans(13n, 14n, [{ key: 0x250n, sourceHandle: 0x250n, row: rows[0] }])));
  assert.deepEqual(rebuilt.entities[0].primitives, source.entities[0].primitives);
});

// ---------------------------------------------------------------------------
// Duct dimension
// ---------------------------------------------------------------------------

const DIMENSION_SINGLE: readonly XDataEntry[] = [
  { key: 'Pt6', type: 0x4005, point: [100, 200, 0] },
  { key: 'R24', type: 5, number: 3.5 },
  { key: 'R25', type: 5, number: 0 },
  { key: 'I4', type: 3, number: 0 },
  { key: 'S1', type: 8, text: '800x400' },
];

const DIMENSION_TABLE: readonly XDataEntry[] = [
  { key: 'Pt6', type: 0x4005, point: [100, 200, 0] },
  { key: 'Pt7', type: 0x4005, point: [400, 200, 0] },
  { key: 'R24', type: 5, number: 3.5 },
  { key: 'R25', type: 5, number: 0 },
  { key: 'I4', type: 3, number: 4 },
  { key: 'S1', type: 8, text: '800|400|L=1000|SN' },
];

test('TCH_HVACDIMENSION style 0 writes one upright text', () => {
  const result = decodeOne(dimensionRecord(0x300n, DIMENSION_SINGLE));
  assert.equal(result.entities.length, 1);
  const texts = result.entities[0].primitives.filter(primitive => primitive.kind === 4);
  assert.equal(texts.length, 1);
  assert.equal(texts[0].text, '800x400');
  assert.deepEqual(texts[0].origin, { x: 100, y: 200, z: 0 });
  assert.equal(texts[0].height, 350);
  assert.equal(texts[0].attachment, 5);
});

test('TCH_HVACDIMENSION style 4 draws the leader and a two-by-two table', () => {
  const result = decodeOne(dimensionRecord(0x301n, DIMENSION_TABLE));
  assert.equal(result.entities.length, 1);
  const texts = result.entities[0].primitives.filter(primitive => primitive.kind === 4);
  assert.deepEqual(texts.map(primitive => primitive.text), ['800', '400', 'L=1000', 'SN']);
  const lines = result.entities[0].primitives.filter(primitive => primitive.kind === 0 || primitive.kind === 1);
  assert.ok(lines.length >= 3, 'leader, baseline and table box');
});

test('TCH_HVACDIMENSION semantics round-trip rebuilds the same primitives', () => {
  const frame = buildRecordsFrame(15n, 16n, [dimensionRecord(0x310n, DIMENSION_TABLE)]);
  const rows = parseSemantics(extractSemantics(frame));
  assert.equal(rows[0].status, 'ok');
  assert.deepEqual(rows[0].params.values, ['800', '400', 'L=1000', 'SN']);
  const source = readResult(decode(frame));
  const rebuilt = readResult(decode(yans(15n, 16n, [{ key: 0x310n, sourceHandle: 0x310n, row: rows[0] }])));
  assert.deepEqual(rebuilt.entities[0].primitives, source.entities[0].primitives);
});
