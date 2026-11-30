// Capability gating: the shipped table refuses every host operation by name, and
// refuses it *before* the bridge is asked.
//
// The spy counter is the point of this suite. A refusal that still sends a
// request would be a real bug (the host would have to reject what the client
// already knew it could not do), and it would look identical from the plugin side.
//
// Three refusal families are asserted separately because they mean different
// things: `pending` (reserved, not served yet), `unsupported` (never on this
// carrier) and `descriptor_missing` (the host does not know the operation at all).

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { API_OPERATIONS, createCadApi, TransactionManager } from '../src/index.ts';
import { createDocument } from '../src/application-services.ts';
import { createDatabase } from '../src/database-services.ts';
import { createWire } from '../src/internal/capability.ts';
import { expectRejectCode, hostInfo, spyBridge, withStatus } from './capability-helpers.ts';

test('the one pending row refuses by name and sends nothing on either lane', async () => {
  const spy = spyBridge(API_OPERATIONS);
  const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
  const document = createDocument(wire, {
    id: 'doc-1',
    name: 'drawing.dwg',
    isReadOnly: false,
    database: { id: 'db-1', version: '3' },
  });

  await expectRejectCode(
    () => document.lockDocument(),
    'api.pending: ApplicationServices.document.lock',
  );
  assert.equal(spy.calls.length, 0, `no request may escape on a refusal: ${JSON.stringify(spy.calls)}`);
  assert.equal(spy.mutations.length, 0);
});

test('opening, staging and aborting a transaction are client-local', async () => {
  // The host serves no `transaction.start`/`addNewlyCreated`/`abort` row: those
  // are this client's own bookkeeping, so they send nothing on either lane.
  const spy = spyBridge(API_OPERATIONS);
  const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
  const manager = new TransactionManager(wire, 'doc-1');
  const transaction = manager.startTransaction({ expectedRevision: 1 });

  transaction.addNewlyCreatedDBObject(
    { typeName: 'Line', layer: 'A', space: 'model', parameters: {} },
    true,
  );
  await transaction.abort();
  assert.equal(transaction.closed, true);
  assert.equal(spy.calls.length, 0);
  assert.equal(spy.mutations.length, 0, 'abort is local: nothing is submitted');
});

test('an operation the host does not name is descriptor_missing, not pending', async () => {
  const operations = API_OPERATIONS.filter((row) => row.namespace !== 'DatabaseServices');
  const spy = spyBridge(operations);
  const wire = createWire(hostInfo(operations), spy.bridge);
  await expectRejectCode(
    () => wire.call('DatabaseServices', 'database.getObjectId', {}),
    'api.descriptor_missing: DatabaseServices.database.getObjectId',
  );
  // Geometry has no rows at all: the helpers are package features, so asking the
  // host for a Geometry operation is a contract mismatch.
  await expectRejectCode(
    () => wire.call('Geometry', 'geometry.point3d', {}),
    'api.descriptor_missing: Geometry.geometry.point3d',
  );
  assert.equal(spy.calls.length, 0);
});

test('only an explicit unsupported row produces unsupported-runtime', async () => {
  const operations = withStatus(API_OPERATIONS, 'editor.selectAll', 'unsupported');
  const spy = spyBridge(operations);
  const api = await createCadApi(spy.bridge);
  await expectRejectCode(
    () => api.editor.selectAll(),
    'unsupported-runtime: cad_api.EditorInput.editor.selectAll',
  );
  assert.equal(spy.calls.length, 0);
});

test('the served active-document read calls the bridge and decodes the document', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({
    document: {
      id: '42',
      name: 'Drawing1',
      isReadOnly: false,
      database: { id: '7', version: '15' },
    },
  }));
  const api = await createCadApi(spy.bridge);
  const document = await api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected the served read to resolve a document');
  assert.equal(document.name, 'Drawing1');
  assert.equal(document.isReadOnly, false);
  assert.equal(document.database.id, '7');
  assert.equal(document.database.version, '15');
  assert.deepEqual(spy.calls, [
    {
      namespace: 'ApplicationServices',
      operation: 'documentManager.mdiActiveDocument',
      parameters: {},
    },
  ]);
});

test('a document manager with no open document answers null, not a failure', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({ document: null }));
  const api = await createCadApi(spy.bridge);
  assert.equal(await api.application.documentManager.mdiActiveDocument(), null);
  assert.equal(spy.calls.length, 1);
});

test('a malformed document answer is refused field by field', async () => {
  const cases: readonly (readonly [unknown, string])[] = [
    [{}, 'api.invalid_argument: bridge.answer.document'],
    [{ document: 7 }, 'api.invalid_argument: bridge.answer.document'],
    [
      { document: { name: 'x', isReadOnly: false, database: { id: '7', version: '1' } } },
      'api.invalid_argument: bridge.answer.document.id',
    ],
    [
      { document: { id: '42', isReadOnly: false, database: { id: '7', version: '1' } } },
      'api.invalid_argument: bridge.answer.document.name',
    ],
    [
      { document: { id: '42', name: 'x', isReadOnly: 'no', database: { id: '7', version: '1' } } },
      'api.invalid_argument: bridge.answer.document.isReadOnly',
    ],
    [
      { document: { id: '42', name: 'x', isReadOnly: false } },
      'api.invalid_argument: bridge.answer.document.database',
    ],
    [
      { document: { id: '42', name: 'x', isReadOnly: false, database: { version: '1' } } },
      'api.invalid_argument: bridge.answer.document.database.id',
    ],
    [
      { document: { id: '42', name: 'x', isReadOnly: false, database: { id: '7' } } },
      'api.invalid_argument: bridge.answer.document.database.version',
    ],
  ];
  for (const [answer, code] of cases) {
    const api = await createCadApi(spyBridge(API_OPERATIONS, () => answer).bridge);
    await expectRejectCode(() => api.application.documentManager.mdiActiveDocument(), code);
  }
});

test('a cad_waiting refusal reaches the caller unchanged', async () => {
  const spy = spyBridge(API_OPERATIONS, () => {
    throw { code: 'cad_waiting', message: 'cad_waiting' };
  });
  const api = await createCadApi(spy.bridge);
  await expectRejectCode(
    () => api.application.documentManager.mdiActiveDocument(),
    'cad_waiting',
  );
});

test('the served document list calls the bridge and decodes every descriptor', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({
    documents: [
      { id: '42', name: 'Drawing1', isReadOnly: false, database: { id: '7', version: '15' } },
    ],
  }));
  const api = await createCadApi(spy.bridge);
  const documents = await api.application.documentManager.documents();
  assert.equal(documents.length, 1);
  const document = documents[0];
  assert.equal(document.name, 'Drawing1');
  assert.equal(document.isReadOnly, false);
  assert.equal(document.database.id, '7');
  assert.equal(document.database.version, '15');
  assert.deepEqual(spy.calls, [
    {
      namespace: 'ApplicationServices',
      operation: 'documentManager.documents',
      parameters: {},
    },
  ]);
});

test('an empty document list is the real "no document open" answer', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({ documents: [] }));
  const api = await createCadApi(spy.bridge);
  assert.deepEqual(await api.application.documentManager.documents(), []);
  assert.equal(spy.calls.length, 1);
});

test('a malformed document list is refused field by field', async () => {
  const cases: readonly (readonly [unknown, string])[] = [
    [{}, 'api.invalid_argument: bridge.answer.documents'],
    [{ documents: null }, 'api.invalid_argument: bridge.answer.documents'],
    [{ documents: 5 }, 'api.invalid_argument: bridge.answer.documents'],
    [{ documents: [7] }, 'api.invalid_argument: bridge.answer.documents'],
    [
      { documents: [{ name: 'x', isReadOnly: false, database: { id: '7', version: '1' } }] },
      'api.invalid_argument: bridge.answer.documents.id',
    ],
    [
      { documents: [{ id: '1', name: 'x', isReadOnly: false }] },
      'api.invalid_argument: bridge.answer.documents.database',
    ],
    [
      { documents: [{ id: '1', name: 'x', isReadOnly: false, database: { id: '7' } }] },
      'api.invalid_argument: bridge.answer.documents.database.version',
    ],
  ];
  for (const [answer, code] of cases) {
    const api = await createCadApi(spyBridge(API_OPERATIONS, () => answer).bridge);
    await expectRejectCode(() => api.application.documentManager.documents(), code);
  }
});

test('the served revision read sends the database id and returns a number', async () => {
  const spy = spyBridge(API_OPERATIONS, (request) => {
    assert.equal(request.operation, 'database.revision');
    return { revision: 12 };
  });
  const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
  const database = createDatabase(wire, { id: '7', version: '15' });
  assert.equal(await database.revision(), 12);
  assert.deepEqual(spy.calls, [
    {
      namespace: 'DatabaseServices',
      operation: 'database.revision',
      parameters: { database: '7' },
    },
  ]);
});

test('a malformed revision answer is refused, never coerced', async () => {
  const answers: readonly unknown[] = [
    {},
    { revision: '12' },
    { revision: -1 },
    { revision: 1.5 },
    { revision: Number.POSITIVE_INFINITY },
    { revision: Number.NaN },
    { revision: null },
  ];
  for (const answer of answers) {
    const spy = spyBridge(API_OPERATIONS, () => answer);
    const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
    const database = createDatabase(wire, { id: '7', version: '15' });
    await expectRejectCode(
      () => database.revision(),
      'api.invalid_argument: bridge.answer.revision',
    );
  }
});
