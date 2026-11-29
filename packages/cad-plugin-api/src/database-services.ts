// The DatabaseServices surface, public entry point: the live `Database` proxy
// plus the re-exported object descriptions and decoders.
//
// Two different things live behind this module and the distinction matters:
//
//   * **Descriptions** (`DBObject`, `Entity`, `Line`, ...) are the shapes the
//     host returns from `transaction.getObject`. They are plain readonly data,
//     decoded and validated field by field (`./database-objects.ts` and
//     `./database-decode.ts`); this package never constructs or fabricates them.
//   * **Proxies** (`Database`) are live objects whose every member is
//     `Promise`-returning and goes through the capability gate *before* any
//     bridge call. In this build every one of those rows is `pending`, so the
//     proxy refuses by name — it never answers with a placeholder `Database`, an
//     empty symbol table, or a default layer.

import { invalidArgument } from './errors.ts';
import type { CadApiWire } from './internal/capability.ts';
import { requireAnswerObject } from './internal/capability.ts';
import {
  objectId,
  requireIdentifier,
} from './database-objects.ts';
import type {
  Handle,
  ObjectId,
  SymbolTables,
} from './database-objects.ts';
import { decodeSymbolTables } from './database-decode.ts';
import type { SymbolTableSnapshot } from './database-decode.ts';

export { handle, objectId } from './database-objects.ts';
export type {
  Arc,
  BlockTable,
  BlockTableRecord,
  Circle,
  Curve,
  DBObject,
  DBObjectBase,
  DBText,
  Entity,
  EntityTypeMap,
  EntityTypeName,
  Handle,
  LayerTable,
  LayerTableRecord,
  Line,
  LinetypeRef,
  MText,
  ObjectId,
  OpenMode,
  Polyline,
  SymbolTable,
  SymbolTableRecord,
  SymbolTables,
} from './database-objects.ts';
export { decodeObject } from './database-decode.ts';

/**
 * The live database proxy for one document.
 *
 * `id`/`version` are the host-supplied identity of the database (`id` is a host
 * database id, **not** a DXF handle; `version` is its decimal revision string);
 * every other member crosses the wire and is gated. `symbolTables` and `clayer`
 * share one round-trip (see `createDatabase`), because they are two views of the
 * same symbol-table snapshot.
 */
export interface Database {
  readonly id: string;
  readonly version: string;
  /**
   * The object id whose imported handle matches, or `null` for an unknown handle.
   *
   * A **live-session** read: it goes over the submit lane with
   * `{ database: id, handle }`, because a handle lookup is not part of the
   * reflected snapshot. `null` is a real answer ("no entity carries that handle"),
   * not a failure.
   */
  getObjectId(handle: Handle): Promise<ObjectId | null>;
  /**
   * The database's current revision, read from the host.
   *
   * Gated on `DatabaseServices.database.revision` (served by `cad_api_call` in
   * this build) and sent with `{ database: id }`. This is the value a commit's
   * `expectedRevision` is compared against, so it is read from the host every call
   * — never cached, and never derived from the `version` this proxy was built
   * with (that string is the snapshot the document was opened at).
   */
  revision(): Promise<number>;
  readonly symbolTables: Promise<SymbolTables>;
  /**
   * The current layer's **name**.
   *
   * The host may answer the empty string when its layer projection reports no
   * active layer: that is an honest "there is none", not a missing name, so it is
   * passed through rather than invented or refused.
   */
  readonly clayer: Promise<string>;
}

/** The host-supplied identity of a database (no data is derived from it here). */
export interface DatabaseDescriptor {
  /** The host database id (decimal), not a DXF handle. */
  readonly id: string;
  /** The database revision, as the host's decimal string. */
  readonly version: string;
}

/**
 * Build the `Database` proxy for one document handle.
 *
 * `symbolTables` and `clayer` share a single `database.symbolTables` answer,
 * cached per proxy. The cache holds the host's decode of that answer — never a
 * locally invented table — so a second read cannot quietly disagree with the
 * first, and a refused answer is not cached (the next read asks again).
 */
export function createDatabase(wire: CadApiWire, descriptor: DatabaseDescriptor): Database {
  if (typeof descriptor !== 'object' || descriptor === null) throw invalidArgument('descriptor');
  const databaseId = requireIdentifier(descriptor.id, 'descriptor.id');
  if (typeof descriptor.version !== 'string' || descriptor.version.trim().length === 0) {
    throw invalidArgument('descriptor.version');
  }

  let snapshot: Promise<SymbolTableSnapshot> | undefined;

  const loadSnapshot = (): Promise<SymbolTableSnapshot> => {
    if (snapshot !== undefined) return snapshot;
    const pending = (async (): Promise<SymbolTableSnapshot> => {
      const answer = await wire.call('DatabaseServices', 'database.symbolTables', {
        database: databaseId,
      });
      return decodeSymbolTables(requireAnswerObject(answer, 'bridge.answer'));
    })();
    snapshot = pending.catch((failure: unknown) => {
      snapshot = undefined;
      throw failure;
    });
    return snapshot;
  };

  return {
    id: databaseId,
    version: descriptor.version.trim(),
    async getObjectId(value: Handle): Promise<ObjectId | null> {
      // A live-session lookup, so it is a **submit-lane** read: the host answers
      // from the session, not from the reflected snapshot.
      const answer = await wire.submit('DatabaseServices', 'database.getObjectId', {
        database: databaseId,
        handle: value,
      });
      const record = requireAnswerObject(answer, 'bridge.answer');
      const id = record['objectId'];
      if (id === null) return null;
      if (typeof id !== 'string') throw invalidArgument('bridge.answer.objectId');
      return objectId(id);
    },
    async revision(): Promise<number> {
      const answer = await wire.call('DatabaseServices', 'database.revision', {
        database: databaseId,
      });
      const record = requireAnswerObject(answer, 'bridge.answer');
      const revision = record['revision'];
      if (
        typeof revision !== 'number' ||
        !Number.isFinite(revision) ||
        !Number.isInteger(revision) ||
        revision < 0
      ) {
        throw invalidArgument('bridge.answer.revision');
      }
      return revision;
    },
    get symbolTables(): Promise<SymbolTables> {
      return loadSnapshot().then(({ blockTable, layerTable }) => ({ blockTable, layerTable }));
    },
    get clayer(): Promise<string> {
      return loadSnapshot().then(({ clayer }) => clayer);
    },
  };
}
