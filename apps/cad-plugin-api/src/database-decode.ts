// The DatabaseServices decoders: one host answer field at a time, never a cast
// and never a fabricated value.
//
// Every decoder is a `bridge.answer.*` refusal by field when the host's shape is
// wrong, and the identity decoder keeps a missing/null `handle` as `null` rather
// than minting one (ADR 0030 D1).

import { invalidArgument } from './errors.ts';
import { isRecord, requireAnswerObject } from './internal/capability.ts';
import type { Color, EntityColor } from './colors.ts';
import type { Point3d } from './geometry.ts';
import { point3d } from './geometry.ts';
import type {
  Arc,
  BlockTableRecord,
  BlockTable,
  Circle,
  DBText,
  DBObject,
  Handle,
  LayerTable,
  LayerTableRecord,
  Line,
  LinetypeRef,
  MText,
  ObjectId,
  Polyline,
  SymbolTable,
  SymbolTableRecord,
} from './database-objects.ts';
import { handle, objectId } from './database-objects.ts';

/** The one symbol-table snapshot `symbolTables` and `clayer` share. */
export interface SymbolTableSnapshot {
  readonly blockTable: BlockTable;
  readonly layerTable: LayerTable;
  readonly clayer: string;
}

export function requireString(record: Readonly<Record<string, unknown>>, field: string): string {
  const value = record[field];
  if (typeof value !== 'string') throw invalidArgument(`bridge.answer.${field}`);
  return value;
}

/** A non-empty name (layer, block, linetype); blank is a malformed answer. */
function requireName(record: Readonly<Record<string, unknown>>, field: string): string {
  const value = requireString(record, field);
  if (value.trim().length === 0) throw invalidArgument(`bridge.answer.${field}`);
  return value;
}

function requireNumber(record: Readonly<Record<string, unknown>>, field: string): number {
  const value = record[field];
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    throw invalidArgument(`bridge.answer.${field}`);
  }
  return value;
}

function requireBoolean(record: Readonly<Record<string, unknown>>, field: string): boolean {
  const value = record[field];
  if (typeof value !== 'boolean') throw invalidArgument(`bridge.answer.${field}`);
  return value;
}

export function requireRecord(
  record: Readonly<Record<string, unknown>>,
  field: string,
): Readonly<Record<string, unknown>> {
  const value = record[field];
  if (!isRecord(value)) throw invalidArgument(`bridge.answer.${field}`);
  return value;
}

function requireRecords(
  record: Readonly<Record<string, unknown>>,
  field: string,
): readonly Readonly<Record<string, unknown>>[] {
  const value = record[field];
  if (!Array.isArray(value)) throw invalidArgument(`bridge.answer.${field}`);
  return value.map((row) => requireAnswerObject(row, `bridge.answer.${field}`));
}

function requireComponent(value: unknown, field: string): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw invalidArgument(field);
  return value;
}

/**
 * Decode a 3D point.
 *
 * The wire uses a three-number array (`[x, y, z]` — the symbol-table `origin`
 * form) or an explicit `{ x, y, z }` record; both are unambiguous, and the entity
 * read has not fixed its own encoding yet, so both are accepted. A two-element
 * array, a fourth element, or a non-finite component is refused by field.
 */
function decodePointValue(value: unknown, field: string): Point3d {
  if (Array.isArray(value)) {
    if (value.length !== 3) throw invalidArgument(`bridge.answer.${field}`);
    return point3d(
      requireComponent(value[0], `bridge.answer.${field}[0]`),
      requireComponent(value[1], `bridge.answer.${field}[1]`),
      requireComponent(value[2], `bridge.answer.${field}[2]`),
    );
  }
  if (!isRecord(value)) throw invalidArgument(`bridge.answer.${field}`);
  return point3d(
    requireComponent(value['x'], `bridge.answer.${field}.x`),
    requireComponent(value['y'], `bridge.answer.${field}.y`),
    requireComponent(value['z'], `bridge.answer.${field}.z`),
  );
}

function requirePoint(record: Readonly<Record<string, unknown>>, field: string): Point3d {
  return decodePointValue(record[field], field);
}

function requireEntityColor(
  record: Readonly<Record<string, unknown>>,
  field: string,
): EntityColor {
  const color = requireRecord(record, field);
  const method = color['method'];
  if (method === 'byLayer' || method === 'byBlock') return { method };
  if (method === 'byAci') {
    const aci = color['aci'];
    if (typeof aci !== 'number' || !Number.isSafeInteger(aci)) {
      throw invalidArgument(`bridge.answer.${field}.aci`);
    }
    return { method, aci };
  }
  if (method === 'byColor') {
    const rgb = color['rgb'];
    if (typeof rgb !== 'string') throw invalidArgument(`bridge.answer.${field}.rgb`);
    return { method, rgb };
  }
  throw invalidArgument(`bridge.answer.${field}.method`);
}

/**
 * Decode a layer's resolved colour: `{ aci, rgb }`.
 *
 * `aci` is a palette index or `null` for a true-colour layer. The host sends
 * `null` there and this decoder keeps it exactly; an absent `aci` means the same
 * thing ("no index") and becomes `null` — an invented index would be
 * indistinguishable from a real one. `rgb` is the host's `#rrggbb`.
 */
function requireLayerColor(
  record: Readonly<Record<string, unknown>>,
  field: string,
): Color {
  const color = requireRecord(record, field);
  const rawAci = color['aci'];
  let aci: number | null = null;
  if (rawAci !== null && rawAci !== undefined) {
    // The host carries `Option<u8>`; 0..256 is the ACI domain, so anything else
    // (or a non-integer) is a broken answer rather than a colour.
    if (
      typeof rawAci !== 'number' ||
      !Number.isSafeInteger(rawAci) ||
      rawAci < 0 ||
      rawAci > 256
    ) {
      throw invalidArgument(`bridge.answer.${field}.aci`);
    }
    aci = rawAci;
  }
  const rgb = color['rgb'];
  if (typeof rgb !== 'string' || !/^#[0-9a-fA-F]{6}$/.test(rgb)) {
    throw invalidArgument(`bridge.answer.${field}.rgb`);
  }
  return { aci, rgb };
}

function requireLinetype(
  record: Readonly<Record<string, unknown>>,
  field: string,
): LinetypeRef {
  const linetype = requireRecord(record, field);
  const method = linetype['method'];
  if (method === 'byLayer' || method === 'byBlock') return { method };
  if (method === 'named') return { method, name: requireName(linetype, 'name') };
  throw invalidArgument(`bridge.answer.${field}.method`);
}

/** Shared identity: a missing or null `handle` stays `null`, it is never minted. */
function decodeIdentity(record: Readonly<Record<string, unknown>>): {
  readonly objectId: ObjectId;
  readonly handle: Handle | null;
} {
  const rawHandle = record['handle'];
  let decodedHandle: Handle | null = null;
  if (rawHandle !== undefined && rawHandle !== null) {
    if (typeof rawHandle !== 'string' || rawHandle.trim().length === 0) {
      throw invalidArgument('bridge.answer.handle');
    }
    decodedHandle = handle(rawHandle);
  }
  return { objectId: objectId(requireString(record, 'objectId')), handle: decodedHandle };
}

function decodeEntityFields(record: Readonly<Record<string, unknown>>): {
  readonly objectId: ObjectId;
  readonly handle: Handle | null;
  readonly layer: string;
  readonly color: EntityColor;
  readonly linetype: LinetypeRef;
} {
  return {
    ...decodeIdentity(record),
    layer: requireName(record, 'layer'),
    color: requireEntityColor(record, 'color'),
    linetype: requireLinetype(record, 'linetype'),
  };
}

function decodeLine(record: Readonly<Record<string, unknown>>): Line {
  return {
    ...decodeEntityFields(record),
    typeName: 'Line',
    startPoint: requirePoint(record, 'startPoint'),
    endPoint: requirePoint(record, 'endPoint'),
    length: requireNumber(record, 'length'),
  };
}

function decodeCircle(record: Readonly<Record<string, unknown>>): Circle {
  return {
    ...decodeEntityFields(record),
    typeName: 'Circle',
    center: requirePoint(record, 'center'),
    radius: requireNumber(record, 'radius'),
    length: requireNumber(record, 'length'),
  };
}

function decodeArc(record: Readonly<Record<string, unknown>>): Arc {
  return {
    ...decodeEntityFields(record),
    typeName: 'Arc',
    center: requirePoint(record, 'center'),
    radius: requireNumber(record, 'radius'),
    startAngle: requireNumber(record, 'startAngle'),
    endAngle: requireNumber(record, 'endAngle'),
    length: requireNumber(record, 'length'),
  };
}

function decodePolyline(record: Readonly<Record<string, unknown>>): Polyline {
  const raw = record['points'];
  if (!Array.isArray(raw)) throw invalidArgument('bridge.answer.points');
  // Each element is decoded by position: the old decoder looked up a field named
  // `points[i]` *inside* the point record, so no valid payload could decode.
  const points = raw.map((entry, index) => decodePointValue(entry, `points[${index}]`));
  const width = requireNumber(record, 'width');
  if (width < 0) throw invalidArgument('bridge.answer.width');
  return {
    ...decodeEntityFields(record),
    typeName: 'Polyline',
    points,
    closed: requireBoolean(record, 'closed'),
    width,
    length: requireNumber(record, 'length'),
  };
}

function decodeDBText(record: Readonly<Record<string, unknown>>): DBText {
  return {
    ...decodeEntityFields(record),
    typeName: 'DBText',
    textString: requireString(record, 'textString'),
    position: requirePoint(record, 'position'),
    height: requireNumber(record, 'height'),
    rotation: requireNumber(record, 'rotation'),
  };
}

function decodeMText(record: Readonly<Record<string, unknown>>): MText {
  return {
    ...decodeEntityFields(record),
    typeName: 'MText',
    contents: requireString(record, 'contents'),
    location: requirePoint(record, 'location'),
    height: requireNumber(record, 'height'),
  };
}

/**
 * Decode one host object by its `typeName` tag.
 *
 * There is no caller-chosen type parameter and no cast: the host's tag picks the
 * decoder, and an unknown or missing tag is `api.invalid_argument:
 * bridge.answer.typeName`. A plugin narrows the returned union on `typeName`.
 */
export function decodeObject(record: Readonly<Record<string, unknown>>): DBObject {
  const typeName = record['typeName'];
  if (typeof typeName !== 'string' || typeName.length === 0) {
    throw invalidArgument('bridge.answer.typeName');
  }
  switch (typeName) {
    case 'Line':
      return decodeLine(record);
    case 'Circle':
      return decodeCircle(record);
    case 'Arc':
      return decodeArc(record);
    case 'Polyline':
      return decodePolyline(record);
    case 'DBText':
      return decodeDBText(record);
    case 'MText':
      return decodeMText(record);
    default:
      throw invalidArgument('bridge.answer.typeName');
  }
}

function decodeLayerTableRecord(record: Readonly<Record<string, unknown>>): LayerTableRecord {
  return {
    name: requireName(record, 'name'),
    color: requireLayerColor(record, 'color'),
    visible: requireBoolean(record, 'visible'),
    locked: requireBoolean(record, 'locked'),
    frozen: requireBoolean(record, 'frozen'),
    linetype: requireName(record, 'linetype'),
  };
}

function decodeBlockTableRecord(record: Readonly<Record<string, unknown>>): BlockTableRecord {
  return {
    name: requireName(record, 'name'),
    isLayout: requireBoolean(record, 'isLayout'),
    origin: requirePoint(record, 'origin'),
  };
}

function keyedTable<RecordType extends SymbolTableRecord>(
  name: string,
  records: readonly RecordType[],
): SymbolTable<RecordType> {
  const frozen = Object.freeze([...records]);
  return {
    name,
    records: frozen,
    names: () => frozen.map((row) => row.name),
    // A missing name is `null`, never a default record: a fabricated layer would
    // be indistinguishable from a real one.
    record: (key: string) => frozen.find((row) => row.name === key) ?? null,
  };
}

function decodeSymbolTable<RecordType extends SymbolTableRecord>(
  record: Readonly<Record<string, unknown>>,
  decodeRecord: (row: Readonly<Record<string, unknown>>) => RecordType,
): SymbolTable<RecordType> {
  return keyedTable(requireName(record, 'name'), requireRecords(record, 'records').map(decodeRecord));
}

/** Decode the shared `database.symbolTables` answer (blocks, layers, `clayer`). */
export function decodeSymbolTables(
  record: Readonly<Record<string, unknown>>,
): SymbolTableSnapshot {
  return {
    blockTable: decodeSymbolTable(requireRecord(record, 'blockTable'), decodeBlockTableRecord),
    layerTable: decodeSymbolTable(requireRecord(record, 'layerTable'), decodeLayerTableRecord),
    clayer: requireString(record, 'clayer'),
  };
}
