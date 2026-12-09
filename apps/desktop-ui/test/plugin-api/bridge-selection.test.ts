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



test('the served current selection assembles end to end', async () => {
  const { invoke, commands } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: { objectIds: ['12', '13', '12'] } },
  );
  const session = await openPluginApi({ invoke, status: () => statusWith('dom-canvas', 'wasm') });

  const selection = await session.api.editor.currentSelection();
  assert.equal(selection.count, 3);
  assert.deepEqual(selection.getObjectIds(), ['12', '13', '12']);
  // The host deduplicates; the client passes the ids through untouched (a repeated
  // id here is the fake's, and the read never rewrites the answer).
  assert.deepEqual(commands, ['cad_api_status', 'cad_api_call']);
});

test('a commit goes through submit + poll and resolves the host outcome', async () => {
  const documentValue = {
    document: {
      id: '42',
      name: 'Drawing1',
      isReadOnly: false,
      database: { id: '7', version: '15' },
    },
  };
  let submitted = null;
  const { invoke, commands } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_call') return { ok: true, value: documentValue };
    if (command === 'cad_api_submit') {
      submitted = request;
      return { accepted: true };
    }
    if (command === 'cad_api_poll') {
      return {
        results: [
          { requestId: submitted.requestId, ok: true, value: { revision: 16, created: ['9'] } },
        ],
      };
    }
    return { ok: false, error: `unsupported-runtime: cad_api.${command}` };
  });
  const session = await openPluginApi({
    invoke,
    status: () => statusWith('native-below', 'native'),
    pollDelayMs: 0,
    maxPolls: 5,
  });

  const document = await session.api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected a document');
  const transaction = document.transactionManager.startTransaction({ expectedRevision: 15 });
  transaction.addNewlyCreatedDBObject(
    { typeName: 'Line', layer: '0', space: 'model', parameters: { start: [0, 0, 0] } },
    true,
  );

  const result = await transaction.commit();
  assert.deepEqual(result, { applied: true, revision: 16, created: ['9'] });
  assert.equal(typeof submitted.requestId, 'string');
  assert.equal(submitted.namespace, 'DatabaseServices');
  assert.equal(submitted.operation, 'transaction.commit');
  assert.deepEqual(submitted.parameters, {
    document: '42',
    transactionId: 'tx-1',
    expectedRevision: 15,
    edits: [
      {
        kind: 'insert',
        typeName: 'Line',
        layer: '0',
        space: 'model',
        parameters: { start: [0, 0, 0] },
      },
    ],
  });
  assert.deepEqual(commands, ['cad_api_status', 'cad_api_call', 'cad_api_submit', 'cad_api_poll']);
});

test('the served revision read returns the host number', async () => {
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
    return { ok: true, value: { revision: 12 } };
  });
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });
  const active = await session.api.application.documentManager.mdiActiveDocument();
  if (active === null) throw new Error('expected a document');
  assert.equal(await active.database.revision(), 12);
  assert.deepEqual(args.at(-1), {
    namespace: 'DatabaseServices',
    operation: 'database.revision',
    parameters: { database: '7' },
  });
});

test('the served read resolves null when no document is open', async () => {
  const { invoke } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: { document: null } },
  );
  const session = await openPluginApi({ invoke, status: () => statusWith('dom-canvas', 'wasm') });
  assert.equal(await session.api.application.documentManager.mdiActiveDocument(), null);
});

test('openPluginApi installs the command hooks when the caller supplies them', async () => {
  const registered = [];
  const removed = [];
  const { invoke } = countingInvoke(payload);
  const session = await openPluginApi({
    invoke,
    status: () => statusWith('native-below', 'native'),
    onCommandRegister: (registration) => {
      registered.push(registration.name);
    },
    onCommandUnregister: (name) => {
      removed.push(name);
    },
  });

  session.api.runtime.registerCommand('HELLO', 'modal', () => undefined);
  assert.deepEqual(registered, ['HELLO']);
  session.api.runtime.unregisterCommand('HELLO');
  assert.deepEqual(removed, ['HELLO']);
});

test('openPluginApi without hooks leaves command registration refused', async () => {
  const { invoke } = countingInvoke(payload);
  const session = await openPluginApi({ invoke, status: () => statusWith('native-below', 'native') });
  assert.throws(
    () => session.api.runtime.registerCommand('HELLO', 'modal', () => undefined),
    (error) => {
      assert.equal(codeOf(error), 'unsupported-runtime: cad_api.Runtime.registerCommand');
      return true;
    },
  );
});

test('the live-session reads run end to end over submit + poll', async () => {
  const lineObject = {
    typeName: 'Line',
    objectId: '12',
    handle: '1A',
    layer: 'WALLS',
    color: { method: 'byLayer' },
    linetype: { method: 'byLayer' },
    startPoint: [0, 0, 0],
    endPoint: [10, 0, 0],
    length: 10,
  };
  const submitted = [];
  const { invoke } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_call') {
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
    if (command === 'cad_api_submit') {
      submitted.push(request);
      return { accepted: true };
    }
    if (command === 'cad_api_poll') {
      const last = submitted.at(-1);
      const value = last.operation === 'database.getObjectId'
        ? { objectId: '12' }
        : { object: lineObject };
      return { results: [{ requestId: last.requestId, ok: true, value }] };
    }
    return { ok: false, error: `unsupported-runtime: cad_api.${command}` };
  });
  const session = await openPluginApi({
    invoke,
    status: () => statusWith('native-below', 'native'),
    pollDelayMs: 0,
    maxPolls: 3,
  });

  const document = await session.api.application.documentManager.mdiActiveDocument();
  if (document === null) throw new Error('expected a document');
  assert.equal(await document.database.getObjectId('1A'), '12');

  const transaction = document.transactionManager.startTransaction({ expectedRevision: 15 });
  const object = await transaction.getObject('12', 'read');
  assert.equal(object.typeName, 'Line');
  assert.equal(object.layer, 'WALLS');

  assert.deepEqual(submitted.map((entry) => entry.operation), [
    'database.getObjectId',
    'transaction.getObject',
  ]);
  assert.deepEqual(submitted[0].parameters, { database: '7', handle: '1A' });
  assert.deepEqual(submitted[1].parameters, {
    document: '42',
    transactionId: 'tx-1',
    objectId: '12',
    mode: 'read',
  });
});

test('the plugin-api modules import no Tauri package and hold no CJK copy', async () => {
  const dir = new URL('../../src/plugin-api/', import.meta.url);
  const entries = await readdir(dir, { withFileTypes: true });
  const names = entries.filter((entry) => entry.isFile() && /\.(ts|tsx)$/.test(entry.name));
  assert.ok(names.length > 0, 'the plugin-api directory must contain shipped modules');
  for (const entry of names) {
    const source = await readFile(new URL(entry.name, dir), 'utf8');
    assert.doesNotMatch(source, /@tauri-apps\/api/, `${entry.name}: no direct Tauri import`);
    assert.doesNotMatch(
      source,
      /[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff]/,
      `${entry.name}: no hardcoded CJK`,
    );
  }
});
