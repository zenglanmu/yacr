// Contract tests for the host bridge and the assembled plugin client.
//
// The bridge is the only place the app calls the `cad_api_status` wire command
// and the only place a plugin request could reach the host. Both are asserted
// here with a fake `invoke` that counts calls, because the two ways this seam
// can lie are "asked the host anyway" and "answered without asking" — a call
// count is what distinguishes them.
//
// These tests are `.ts` by filename only: they run under Node's type stripping.

import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { test } from 'node:test';

import { createCadHostBridge, IMPLEMENTED_OPERATIONS } from '../../src/plugin-api/bridge.ts';
import { openPluginApi } from '../../src/plugin-api/session.ts';

const CONTRACT_URL = new URL('../../../../crates/cad-ui-core/api/plugin-api.json', import.meta.url);
const payload = JSON.parse(await readFile(CONTRACT_URL, 'utf8'));

/** A minimal `cad_status` stand-in: only `hostProfile` is read by the adapter. */
function statusWith(surfaceMode, documentOwner) {
  return { hostProfile: { surfaceMode, documentOwner } };
}

/**
 * An `invoke` double that records every command (and its args).
 *
 * `answer` is either one value for every command or a `(command, args) => value`
 * function, which is what the two-command flows below need (`cad_api_status`
 * then `cad_api_call`).
 */
function countingInvoke(answer) {
  const commands = [];
  const args = [];
  const invoke = async (command, payload) => {
    commands.push(command);
    args.push(payload);
    return typeof answer === 'function' ? answer(command, payload) : answer;
  };
  return { invoke, commands, args };
}

/** The stable code of a rejected `CadApiError`. */
function codeOf(error) {
  return error instanceof Error ? error.code : undefined;
}



test('a malformed or contradictory outcome is api.invalid_argument: bridge.answer', async () => {
  const outcomes = [
    null,
    [],
    'ok',
    {},
    { ok: 'yes', value: {} },
    { ok: true },
    { ok: true, error: 'cad_waiting' },
    { ok: false },
    { ok: false, error: '' },
    { ok: false, error: 7 },
    { ok: false, error: 'cad_waiting', value: {} },
  ];
  for (const outcome of outcomes) {
    const { invoke } = countingInvoke(() => outcome);
    const bridge = createCadHostBridge({ invoke, status: () => null });
    await assert.rejects(
      bridge.request({
        namespace: 'ApplicationServices',
        operation: 'documentManager.mdiActiveDocument',
        parameters: {},
      }),
      (error) => {
        assert.equal(codeOf(error), 'api.invalid_argument: bridge.answer');
        return true;
      },
    );
  }
});

test('the served operation is bound to its namespace', async () => {
  const { invoke, commands } = countingInvoke({ ok: true, value: { document: null } });
  const bridge = createCadHostBridge({ invoke, status: () => null });
  await assert.rejects(
    bridge.request({
      namespace: 'DatabaseServices',
      operation: 'documentManager.mdiActiveDocument',
      parameters: {},
    }),
    (error) => {
      assert.equal(
        codeOf(error),
        'api.adapter-missing: DatabaseServices.documentManager.mdiActiveDocument',
      );
      return true;
    },
  );
  assert.deepEqual(commands, [], 'the host is never asked about a foreign namespace');
});

test('a pending row is refused by name and the host is never called', async () => {
  const { invoke, commands } = countingInvoke(payload);
  const bridge = createCadHostBridge({ invoke, status: () => null });
  await assert.rejects(
    bridge.request({
      namespace: 'DatabaseServices',
      operation: 'transaction.commit',
      parameters: {},
    }),
    (error) => {
      assert.equal(codeOf(error), 'api.adapter-missing: DatabaseServices.transaction.commit');
      return true;
    },
  );
  assert.deepEqual(commands, []);
});

test('an operation outside the contract is refused by name, host untouched', async () => {
  const { invoke, commands } = countingInvoke(payload);
  const bridge = createCadHostBridge({ invoke, status: () => null });
  await assert.rejects(
    bridge.request({ namespace: 'Geometry', operation: 'geometry.doesNotExist', parameters: {} }),
    (error) => {
      assert.equal(codeOf(error), 'api.adapter-missing: Geometry.geometry.doesNotExist');
      return true;
    },
  );
  assert.deepEqual(commands, []);
});

test('a malformed request is api.invalid_argument: request, host untouched', async () => {
  const { invoke, commands } = countingInvoke(payload);
  const bridge = createCadHostBridge({ invoke, status: () => null });
  for (const request of [
    null,
    undefined,
    {},
    { namespace: 'Nope', operation: 'geometry.point3d' },
    { namespace: 'Geometry' },
    { namespace: 'Geometry', operation: '' },
  ]) {
    await assert.rejects(bridge.request(request), (error) => {
      assert.equal(codeOf(error), 'api.invalid_argument: request');
      return true;
    });
  }
  assert.deepEqual(commands, []);
});

test('openPluginApi assembles the client from the real contract JSON', async () => {
  const { invoke, commands } = countingInvoke((command) =>
    command === 'cad_api_status'
      ? payload
      : {
          ok: true,
          value: {
            document: {
              id: '42',
              name: 'Drawing1',
              isReadOnly: false,
              database: { id: '7', version: '15' },
            },
          },
        },
  );
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });

  assert.deepEqual(commands, ['cad_api_status'], 'one snapshot call per session');
  assert.equal(session.host.operations.length, 18);
  assert.equal(session.host.carrier, 'native-below');

  // Pure, always-local operations work without touching the host.
  assert.deepEqual(session.api.geometry.point3d(1, 2, 3), { x: 1, y: 2, z: 3 });
  assert.deepEqual(commands, ['cad_api_status'], 'pure calls never reach the wire');

  // The one still-pending row is refused by the package's capability gate.
  const document = await session.api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected a document');
  await assert.rejects(document.lockDocument(), (error) => {
    assert.equal(codeOf(error), 'api.pending: ApplicationServices.document.lock');
    return true;
  });
});

test('the served read assembles a Document end to end', async () => {
  const { invoke, commands } = countingInvoke((command) =>
    command === 'cad_api_status'
      ? payload
      : {
          ok: true,
          value: {
            document: {
              id: '42',
              name: 'Drawing1',
              isReadOnly: true,
              database: { id: '7', version: '15' },
            },
          },
        },
  );
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });

  const document = await session.api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected the served read to resolve a document');
  assert.equal(document.name, 'Drawing1');
  assert.equal(document.isReadOnly, true);
  assert.equal(document.database.id, '7');
  assert.equal(document.database.version, '15');

  // The document's own services still come from the capability-gated client, so a
  // pending row refuses by name even though the document itself is real.
  await assert.rejects(document.lockDocument(), (error) => {
    assert.equal(codeOf(error), 'api.pending: ApplicationServices.document.lock');
    return true;
  });
  assert.deepEqual(commands, ['cad_api_status', 'cad_api_call'], 'one read, no other traffic');
});

test('the served document list assembles documents end to end', async () => {
  const { invoke } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (request.operation === 'documentManager.documents') {
      return {
        ok: true,
        value: {
          documents: [
            {
              id: '42',
              name: 'Drawing1',
              isReadOnly: false,
              database: { id: '7', version: '15' },
            },
          ],
        },
      };
    }
    if (request.operation === 'database.revision') return { ok: true, value: { revision: 15 } };
    return { ok: false, error: `unsupported-runtime: cad_api.${request.operation}` };
  });
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });

  const documents = await session.api.application.documentManager.documents();
  assert.equal(documents.length, 1);
  assert.equal(documents[0].name, 'Drawing1');
  assert.equal(documents[0].database.id, '7');

  // The document's services are the same capability-gated client: the revision
  // read is served, but `document.lock` is still pending and refuses by name
  // without reaching the host.
  assert.equal(await documents[0].database.revision(), 15);
  await assert.rejects(documents[0].lockDocument(), (error) => {
    assert.equal(codeOf(error), 'api.pending: ApplicationServices.document.lock');
    return true;
  });
  assert.equal(await documents[0].database.revision(), 15);
});

test('the served symbol tables assemble end to end', async () => {
  const tablesValue = {
    blockTable: {
      name: 'blocks',
      records: [{ name: 'WALL', isLayout: false, origin: [12, 0, 0] }],
    },
    layerTable: {
      name: 'layers',
      records: [
        {
          name: '0',
          color: { aci: 7, rgb: '#ffffff' },
          visible: true,
          locked: false,
          frozen: false,
          linetype: 'Continuous',
        },
        {
          name: 'TRUE_COLOR',
          color: { aci: null, rgb: '#123abc' },
          visible: true,
          locked: false,
          frozen: false,
          linetype: 'Continuous',
        },
      ],
    },
    clayer: '',
  };
  const { invoke, args } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (request.operation === 'documentManager.mdiActiveDocument') {
      return {
        ok: true,
        value: {
          document: {
            id: '42',
            name: 'Drawing1',
            isReadOnly: false,
            database: { id: '7', version: '15' },
          },
        },
      };
    }
    if (request.operation === 'database.symbolTables') return { ok: true, value: tablesValue };
    return { ok: false, error: `unsupported-runtime: cad_api.${request.operation}` };
  });
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });
  const document = await session.api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected a document');

  const tables = await document.database.symbolTables;
  assert.deepEqual(tables.blockTable.names(), ['WALL']);
  assert.deepEqual(tables.blockTable.record('WALL')?.origin, { x: 12, y: 0, z: 0 });
  assert.deepEqual(tables.layerTable.names(), ['0', 'TRUE_COLOR']);
  assert.equal(tables.layerTable.record('TRUE_COLOR')?.color.aci, null);
  // The active layer name is the host's, including the honest empty string.
  assert.equal(await document.database.clayer, '');
  assert.deepEqual(args.at(-1), {
    namespace: 'DatabaseServices',
    operation: 'database.symbolTables',
    parameters: { database: '7' },
  });
});
