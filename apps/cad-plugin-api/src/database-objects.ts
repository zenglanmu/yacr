// The DatabaseServices object descriptions: identity brands, the decoded object
// shapes and the named symbol tables.
//
// Everything here is a **description**: the plain readonly data the host returns
// from `transaction.getObject`. This module never constructs or fabricates one.
//
// # Identity (never fabricate a handle)
//
// `ObjectId` and `Handle` are branded strings: opaque to a plugin, and mixing
// them up is a type error rather than a silent wrong lookup. `DBObject.handle` is
// the imported `source_handle` **provenance only** and is `null` for entities
// created through this API (ADR 0030 D1) — the decode accepts a missing/null
// handle and never synthesizes one.
//
// Layers and blocks are **keyed by name**. `cad-db` layers are `{ id, name,
// visible }` with no handle, and linetype is a symbolic/named concept; inventing
// a `Handle` for either would create a second identity system next to the
// database's own. So `Entity.layer` is a layer *name*, `Entity.linetype` is a
// `LinetypeRef` (byLayer / byBlock / named), and the symbol tables identify
// records by name with no handle at all.

import { invalidArgument } from './errors.ts';
import type { Color, EntityColor } from './colors.ts';
import type { Point3d } from './geometry.ts';

/** An opaque database object id (branded, so a plain string is not accepted). */
export type ObjectId = string & { readonly __objectId: unique symbol };

/** An opaque persistent handle (branded, distinct from `ObjectId`). */
export type Handle = string & { readonly __handle: unique symbol };

/** How a transaction opens an object. */
export type OpenMode = 'read' | 'write' | 'notify';

/**
 * How an entity resolves its linetype.
 *
 * Symbolic, like colour: a linetype is a named dash pattern, not a database
 * object with a handle. `named` carries the pattern name the host resolved.
 */
export type LinetypeRef =
  | { readonly method: 'byLayer' }
  | { readonly method: 'byBlock' }
  | { readonly method: 'named'; readonly name: string };

/** Strip and validate a non-empty identifier; shared with the proxy's descriptor. */
export function requireIdentifier(value: unknown, field: string): string {
  if (typeof value !== 'string') throw invalidArgument(field);
  const trimmed = value.trim();
  if (trimmed.length === 0) throw invalidArgument(field);
  return trimmed;
}

/**
 * The runtime shape of the `ObjectId` brand: a validated, non-empty identifier.
 *
 * A declared type guard is how this module narrows without an `as` assertion —
 * the brand is a compile-time distinction over exactly this runtime contract.
 */
function isObjectId(value: string): value is ObjectId {
  return value.length > 0;
}

/** The runtime shape of the `Handle` brand (same contract, distinct type). */
function isHandle(value: string): value is Handle {
  return value.length > 0;
}

/** Brand a non-empty id string; nothing else is accepted. */
export function objectId(value: unknown): ObjectId {
  const text = requireIdentifier(value, 'objectId');
  if (!isObjectId(text)) throw invalidArgument('objectId');
  return text;
}

/** Brand a non-empty handle string; nothing else is accepted. */
export function handle(value: unknown): Handle {
  const text = requireIdentifier(value, 'handle');
  if (!isHandle(text)) throw invalidArgument('handle');
  return text;
}

/** The fields every database object shares. */
export interface DBObjectBase {
  readonly objectId: ObjectId;
  /**
   * The imported `source_handle`, or `null` when the object was created through
   * this API (or the host never had a handle for it). Never synthesized.
   */
  readonly handle: Handle | null;
  /** The host's type tag; concrete shapes narrow it to a literal. */
  readonly typeName: string;
}

/** A graphical object with the shared display attributes. */
export interface Entity extends DBObjectBase {
  /** The owning layer's **name** (not a handle; see the identity note above). */
  readonly layer: string;
  readonly color: EntityColor;
  readonly linetype: LinetypeRef;
}

/** An entity with a measurable length. */
export interface Curve extends Entity {
  readonly length: number;
}

/** A line segment. */
export interface Line extends Curve {
  readonly typeName: 'Line';
  readonly startPoint: Point3d;
  readonly endPoint: Point3d;
}

/** A full circle. */
export interface Circle extends Curve {
  readonly typeName: 'Circle';
  readonly center: Point3d;
  readonly radius: number;
}

/** A circular arc; angles are radians, counter-clockwise from +X. */
export interface Arc extends Curve {
  readonly typeName: 'Arc';
  readonly center: Point3d;
  readonly radius: number;
  readonly startAngle: number;
  readonly endAngle: number;
}

/**
 * A lightweight polyline.
 *
 * The shape follows the host's `SemanticGeometry::Polyline`: the vertices (in
 * order), whether it is closed, and its constant `width` (0 when it has none).
 * There is no vertex count separate from `points.length` — the list is the count.
 */
export interface Polyline extends Curve {
  readonly typeName: 'Polyline';
  readonly points: readonly Point3d[];
  readonly closed: boolean;
  /** The constant width, `0` when the polyline has none. */
  readonly width: number;
}

/** A single-line text object. */
export interface DBText extends Entity {
  readonly typeName: 'DBText';
  readonly textString: string;
  readonly position: Point3d;
  readonly height: number;
  readonly rotation: number;
}

/** A multiline text object. */
export interface MText extends Entity {
  readonly typeName: 'MText';
  readonly contents: string;
  readonly location: Point3d;
  readonly height: number;
}

/** The entity shapes this build can decode, keyed by the host's `typeName` tag. */
export interface EntityTypeMap {
  readonly Line: Line;
  readonly Circle: Circle;
  readonly Arc: Arc;
  readonly Polyline: Polyline;
  readonly DBText: DBText;
  readonly MText: MText;
}

/** One decodable entity tag (`'Line' | 'Circle' | ...`). */
export type EntityTypeName = keyof EntityTypeMap;

/** Any database object `transaction.getObject` can return in this build. */
export type DBObject = EntityTypeMap[EntityTypeName];

/**
 * A named record in a symbol table.
 *
 * Layers and blocks are keyed by name in `cad-db` terms and carry no handle, so
 * this base has none to inherit (see the identity note above).
 */
export interface SymbolTableRecord {
  readonly name: string;
}

/** A block definition, identified by name. */
export interface BlockTableRecord extends SymbolTableRecord {
  readonly isLayout: boolean;
  readonly origin: Point3d;
}

/** A layer definition, identified by name. */
export interface LayerTableRecord extends SymbolTableRecord {
  /**
   * The layer's resolved colour. `aci` is `null` for a true-colour layer — the
   * host reports no palette index there, and this type keeps it that way.
   */
  readonly color: Color;
  readonly visible: boolean;
  readonly locked: boolean;
  readonly frozen: boolean;
  /** The linetype **name** (a symbolic concept, not an object reference). */
  readonly linetype: string;
}

/** A symbol table keyed by record name. */
export interface SymbolTable<RecordType extends SymbolTableRecord = SymbolTableRecord> {
  readonly name: string;
  readonly records: readonly RecordType[];
  /** Every record name, in table order. */
  names(): readonly string[];
  /** One record by name, or `null` when the table has none — never a default record. */
  record(name: string): RecordType | null;
}

/** The block table. */
export interface BlockTable extends SymbolTable<BlockTableRecord> {
  readonly records: readonly BlockTableRecord[];
}

/** The layer table. */
export interface LayerTable extends SymbolTable<LayerTableRecord> {
  readonly records: readonly LayerTableRecord[];
}

/** The symbol tables reachable from one database. */
export interface SymbolTables {
  readonly blockTable: BlockTable;
  readonly layerTable: LayerTable;
}
