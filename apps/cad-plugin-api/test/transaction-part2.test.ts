// Transaction semantics, part 2: decode-by-`typeName` for getObject, the exact
// commit envelope, the client-local start/staging/abort contract, realistic
// polyline decoding, and the `getObjectId` handle lookup.
//
// Same fake bridge as part 1: every request the suites assert on is one that
// actually crossed the wire.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { handle, objectId } from '../src/index.ts';
import { createDatabase } from '../src/database-services.ts';
import { createWire } from '../src/internal/capability.ts';
import {
  DOCUMENT,
  expectRejectCode,
  fakeBridge,
  hostInfo,
  lineAnswer,
  managerFor,
  parametersOf,
  polylineAnswer,
} from './transaction-helpers.ts';

test('getObject decodes by the host typeName tag and refuses an unknown one', async () => {
  const fake = fakeBridge(lineAnswer);
  const manager = managerFor(fake);
  const transaction = manager.startTransaction({ expectedRevision: 1 });
  const object = await transaction.getObject(objectId('2A'), 'read');
  assert.equal(object.typeName, 'Line');
  assert.equal(object.objectId, '2A');
  assert.equal(fake.calls.length, 0, 'a live-session read never uses the read lane');
  const parameters = parametersOf(fake.mutations[0]);
  assert.equal(parameters['document'], DOCUMENT);
  assert.equal(parameters['transactionId'], 'tx-1');
  assert.equal(parameters['objectId'], '2A');
  assert.equal(parameters['mode'], 'read');

  const answers: readonly unknown[] = [
    { object: { objectId: '1F' } },
    { object: { typeName: 'Nope', objectId: '1F' } },
    { object: {} },
  ];
  for (const answer of answers) {
    const unknown = managerFor(fakeBridge(() => answer));
    const next = unknown.startTransaction({ expectedRevision: 1 });
    await expectRejectCode(
      () => next.getObject(objectId('1F'), 'write'),
      'api.invalid_argument: bridge.answer.typeName',
    );
  }
});

test('getObject refuses a missing object and a malformed mode', async () => {
  const manager = managerFor(fakeBridge(() => ({ object: null })));
  const transaction = manager.startTransaction({ expectedRevision: 1 });
  await expectRejectCode(
    () => transaction.getObject(objectId('2A'), 'read'),
    'api.invalid_argument: bridge.answer.object',
  );
  await expectRejectCode(
    () => transaction.getObject(objectId('2A'), 'bogus' as never),
    'api.invalid_argument: mode',
  );
});

test('the outermost commit submits one exact envelope and decodes created', async () => {
  const fake = fakeBridge(() => ({ revision: 16, created: ['9', '10'] }));
  const manager = managerFor(fake);
  const transaction = manager.startTransaction({ expectedRevision: 15 });
  transaction.addNewlyCreatedDBObject(
    { typeName: 'Circle', layer: '0', space: 'model', parameters: { radius: 5 } },
    true,
  );

  const result = await transaction.commit();
  assert.deepEqual(result, { applied: true, revision: 16, created: ['9', '10'] });
  assert.equal(fake.calls.length, 0, 'a commit is never a read');
  assert.deepEqual(fake.mutations, [
    {
      namespace: 'DatabaseServices',
      operation: 'transaction.commit',
      parameters: {
        document: DOCUMENT,
        transactionId: 'tx-1',
        expectedRevision: 15,
        edits: [
          {
            kind: 'insert',
            typeName: 'Circle',
            layer: '0',
            space: 'model',
            parameters: { radius: 5 },
          },
        ],
      },
    },
  ]);
});

test('start, staging and abort are client-local and need no capability row', async () => {
  const fake = fakeBridge();
  const manager = managerFor(fake, []);
  const transaction = manager.startTransaction({ expectedRevision: 1 });
  transaction.addNewlyCreatedDBObject(
    { typeName: 'Line', layer: 'A', space: 'model', parameters: {} },
    true,
  );
  await transaction.abort();
  assert.equal(transaction.closed, true);
  assert.equal(manager.depth, 0);
  assert.equal(fake.calls.length, 0);
  assert.equal(fake.mutations.length, 0);

  // Only the commit needs the host; with no row at all that is the descriptor
  // mismatch, and the refusal leaves the transaction open.
  const pending = managerFor(fake, []).startTransaction({ expectedRevision: 1 });
  await expectRejectCode(
    () => pending.commit(),
    'api.descriptor_missing: DatabaseServices.transaction.commit',
  );
  assert.equal(pending.closed, false);
  assert.equal(fake.mutations.length, 0);
});

test('getObject decodes a polyline from a realistic payload', async () => {
  const fake = fakeBridge(polylineAnswer);
  const manager = managerFor(fake);
  const transaction = manager.startTransaction({ expectedRevision: 1 });
  const object = await transaction.getObject(objectId('31'), 'read');

  assert.equal(object.typeName, 'Polyline');
  if (object.typeName !== 'Polyline') throw new Error('expected a polyline');
  assert.deepEqual(object.points, [
    { x: 0, y: 0, z: 0 },
    { x: 10, y: 0, z: 0 },
    { x: 10, y: 5, z: 0 },
  ]);
  assert.equal(object.closed, true);
  assert.equal(object.width, 0.5);
  assert.equal(object.length, 20);
  assert.equal(object.handle, '1A', 'an imported handle is provenance, kept as sent');
  assert.deepEqual(object.linetype, { method: 'named', name: 'Continuous' });
});

test('a malformed polyline answer is refused field by field', async () => {
  const base = () => polylineAnswer().object;
  const cases: readonly (readonly [(object: Record<string, unknown>) => void, string])[] = [
    [
      (object) => {
        object['points'] = 'none';
      },
      'api.invalid_argument: bridge.answer.points',
    ],
    [
      (object) => {
        object['points'] = [[0, 0]];
      },
      'api.invalid_argument: bridge.answer.points[0]',
    ],
    [
      (object) => {
        object['points'] = [[0, 0, 0], 'x'];
      },
      'api.invalid_argument: bridge.answer.points[1]',
    ],
    [
      (object) => {
        object['closed'] = 'yes';
      },
      'api.invalid_argument: bridge.answer.closed',
    ],
    [
      (object) => {
        object['width'] = -1;
      },
      'api.invalid_argument: bridge.answer.width',
    ],
    [
      (object) => {
        delete object['width'];
      },
      'api.invalid_argument: bridge.answer.width',
    ],
  ];
  for (const [mutate, code] of cases) {
    const object = base() as Record<string, unknown>;
    mutate(object);
    const manager = managerFor(fakeBridge(() => ({ object })));
    const transaction = manager.startTransaction({ expectedRevision: 1 });
    await expectRejectCode(() => transaction.getObject(objectId('31'), 'read'), code);
  }
});

test('getObjectId reads the live session on the mutating lane', async () => {
  const fake = fakeBridge(() => ({ objectId: '12' }));
  const database = createDatabase(createWire(hostInfo(), fake.bridge), {
    id: '7',
    version: '15',
  });

  assert.equal(await database.getObjectId(handle('1A')), '12');
  assert.equal(fake.calls.length, 0, 'a handle lookup never uses the read lane');
  assert.deepEqual(fake.mutations, [
    {
      namespace: 'DatabaseServices',
      operation: 'database.getObjectId',
      parameters: { database: '7', handle: '1A' },
    },
  ]);
});

test('getObjectId answers null for an unknown handle and refuses a malformed answer', async () => {
  const none = fakeBridge(() => ({ objectId: null }));
  const database = createDatabase(createWire(hostInfo(), none.bridge), {
    id: '7',
    version: '15',
  });
  assert.equal(await database.getObjectId(handle('FF')), null);

  const cases: readonly (readonly [unknown, string])[] = [
    [{}, 'api.invalid_argument: bridge.answer.objectId'],
    [{ objectId: 7 }, 'api.invalid_argument: bridge.answer.objectId'],
  ];
  for (const [answer, code] of cases) {
    const bad = fakeBridge(() => answer);
    const badDatabase = createDatabase(createWire(hostInfo(), bad.bridge), {
      id: '7',
      version: '15',
    });
    await expectRejectCode(() => badDatabase.getObjectId(handle('1A')), code);
  }
});

test('no public member can push an edit', () => {
  const manager = managerFor(fakeBridge());
  const transaction = manager.startTransaction({ expectedRevision: 1 });
  assert.equal('adoptEdits' in transaction, false, 'the savepoint merge is manager-owned');
  assert.equal('edits' in transaction, false, 'the buffer is not an instance field');
});
