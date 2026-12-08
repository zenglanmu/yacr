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

test('hostInfo() calls cad_api_status once and merges the status snapshot', async () => {
  const { invoke, commands } = countingInvoke(payload);
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('dom-canvas', 'wasm') });
  const info = await bridge.hostInfo();
  assert.deepEqual(commands, ['cad_api_status']);
  assert.equal(info.apiVersion, 1);
  assert.equal(info.carrier, 'dom-canvas');
  assert.equal(info.documentOwner, 'wasm');
  assert.equal(info.operations.length, 22);
});

test('hostInfo() reports unknown/none before any status is observed', async () => {
  const { invoke } = countingInvoke(payload);
  const info = await createCadHostBridge({ invoke, status: () => null }).hostInfo();
  assert.equal(info.carrier, 'unknown');
  assert.equal(info.documentOwner, 'none');
});

test('a host refusal propagates verbatim', async () => {
  const refusal = new Error('unsupported-runtime: cad_api_status');
  const invoke = async () => {
    throw refusal;
  };
  await assert.rejects(
    createCadHostBridge({ invoke, status: () => null }).hostInfo(),
    (error) => {
      assert.ok(error instanceof Error);
      assert.equal(error.message, refusal.message);
      assert.equal(error, refusal);
      return true;
    },
  );
});

test('a malformed host answer is refused with the cad_api_status prefix', async () => {
  const { invoke } = countingInvoke({ apiVersion: 9, namespaces: ['Nope'], operations: [] });
  await assert.rejects(
    createCadHostBridge({ invoke, status: () => null }).hostInfo(),
    (error) => {
      assert.ok(error instanceof Error);
      assert.ok(error.message.startsWith('cad_api_status: '), error.message);
      return true;
    },
  );
});

test('this build implements every served operation (reads, live session, prompts)', () => {
  assert.deepEqual(IMPLEMENTED_OPERATIONS, [
    'ApplicationServices.documentManager.mdiActiveDocument',
    'ApplicationServices.documentManager.documents',
    'DatabaseServices.database.symbolTables',
    'DatabaseServices.database.revision',
    'DatabaseServices.database.getObjectId',
    'DatabaseServices.transaction.getObject',
    'DatabaseServices.transaction.commit',
    'DatabaseServices.database.sql',
    'EditorInput.editor.getPoint',
    'EditorInput.editor.getEntity',
    'EditorInput.editor.getSelection',
    'EditorInput.editor.getString',
    'EditorInput.editor.getDouble',
    'EditorInput.editor.getInteger',
    'EditorInput.editor.getKeyword',
    'EditorInput.editor.selectAll',
    'EditorInput.editor.currentSelection',
    'EditorInput.editor.setSelection',
    'EditorInput.editor.camera',
    'EditorInput.editor.setCamera',
    'EditorInput.editor.capture',
  ]);
});

test('every supported descriptor row has an adapter implementation', async () => {
  // The one rule that keeps the descriptor honest: a row may only be
  // `supported` if this adapter can actually serve it. It has seventeen rows to
  // check today and goes red the moment another row flips without a `case` (or a
  // mutating implementation) in `bridge.ts` - which is exactly when it must be
  // caught.
  const contract = JSON.parse(await readFile(CONTRACT_URL, 'utf8'));
  const supportedRows = contract.operations.filter((row) => row.status === 'supported');
  for (const row of supportedRows) {
    assert.ok(
      IMPLEMENTED_OPERATIONS.includes(`${row.namespace}.${row.operation}`),
      `${row.namespace}.${row.operation} is advertised as supported but has no adapter implementation`,
    );
  }
});

test('the served read forwards to cad_api_call and returns the host value', async () => {
  const documentValue = {
    document: {
      id: '42',
      name: 'Drawing1',
      isReadOnly: false,
      database: { id: '7', version: '15' },
    },
  };
  const { invoke, commands, args } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: documentValue },
  );
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('native-below', 'native') });
  const result = await bridge.request({
    namespace: 'ApplicationServices',
    operation: 'documentManager.mdiActiveDocument',
    parameters: {},
  });
  assert.deepEqual(result, documentValue);
  assert.deepEqual(commands, ['cad_api_call']);
  assert.deepEqual(args, [
    {
      namespace: 'ApplicationServices',
      operation: 'documentManager.mdiActiveDocument',
      parameters: {},
    },
  ]);
});

test('the served document list forwards to cad_api_call unchanged', async () => {
  const listValue = {
    documents: [
      { id: '42', name: 'Drawing1', isReadOnly: false, database: { id: '7', version: '15' } },
    ],
  };
  const { invoke, args } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: listValue },
  );
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('native-below', 'native') });
  const result = await bridge.request({
    namespace: 'ApplicationServices',
    operation: 'documentManager.documents',
    parameters: {},
  });
  assert.deepEqual(result, listValue);
  assert.deepEqual(args, [
    {
      namespace: 'ApplicationServices',
      operation: 'documentManager.documents',
      parameters: {},
    },
  ]);
});

test('the served revision forwards with its database parameter', async () => {
  const { invoke, args } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: { revision: 12 } },
  );
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('native-below', 'native') });
  const result = await bridge.request({
    namespace: 'DatabaseServices',
    operation: 'database.revision',
    parameters: { database: '7' },
  });
  assert.deepEqual(result, { revision: 12 });
  assert.deepEqual(args, [
    {
      namespace: 'DatabaseServices',
      operation: 'database.revision',
      parameters: { database: '7' },
    },
  ]);
});

test('the served symbol tables forward with their database parameter', async () => {
  const tablesValue = {
    blockTable: {
      name: 'blocks',
      records: [{ name: 'WALL', isLayout: false, origin: [0, 0, 0] }],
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
      ],
    },
    clayer: '0',
  };
  const { invoke, args } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: tablesValue },
  );
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('native-below', 'native') });
  const result = await bridge.request({
    namespace: 'DatabaseServices',
    operation: 'database.symbolTables',
    parameters: { database: '7' },
  });
  assert.deepEqual(result, tablesValue);
  assert.deepEqual(args, [
    {
      namespace: 'DatabaseServices',
      operation: 'database.symbolTables',
      parameters: { database: '7' },
    },
  ]);
});

test('mutate submits one correlated request and polls until its outcome appears', async () => {
  let submitted = null;
  let polls = 0;
  const { invoke, commands } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_submit') {
      submitted = request;
      return { accepted: true };
    }
    if (command === 'cad_api_poll') {
      polls += 1;
      // Two empty polls (nothing completed yet), then our outcome.
      if (polls < 3) return { results: [] };
      return {
        results: [
          { requestId: submitted.requestId, ok: true, value: { revision: 3, created: ['9'] } },
        ],
      };
    }
    return { ok: false, error: `unsupported-runtime: cad_api.${command}` };
  });
  const bridge = createCadHostBridge({
    invoke,
    status: () => statusWith('native-below', 'native'),
    pollDelayMs: 0,
    maxPolls: 10,
  });

  const value = await bridge.mutate({
    namespace: 'DatabaseServices',
    operation: 'transaction.commit',
    parameters: { document: 'doc-1' },
  });

  assert.deepEqual(value, { revision: 3, created: ['9'] });
  assert.equal(polls, 3, 'empty polls are retried, not answered');
  assert.deepEqual(commands, ['cad_api_submit', 'cad_api_poll', 'cad_api_poll', 'cad_api_poll']);
  assert.equal(typeof submitted.requestId, 'string');
  assert.match(submitted.requestId, /^[A-Za-z0-9._-]{1,64}$/);
  assert.equal(submitted.namespace, 'DatabaseServices');
  assert.equal(submitted.operation, 'transaction.commit');
  assert.deepEqual(submitted.parameters, { document: 'doc-1' });
});

test('a mutation outcome refusal keeps the host code', async () => {
  let submitted = null;
  const { invoke } = countingInvoke((command, request) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_submit') {
      submitted = request;
      return { accepted: true };
    }
    return {
      results: [{ requestId: submitted.requestId, ok: false, error: 'api.revision-conflict' }],
    };
  });
  const bridge = createCadHostBridge({
    invoke,
    status: () => null,
    pollDelayMs: 0,
    maxPolls: 2,
  });
  await assert.rejects(
    bridge.mutate({
      namespace: 'DatabaseServices',
      operation: 'transaction.commit',
      parameters: {},
    }),
    (error) => {
      assert.equal(codeOf(error), 'api.revision-conflict');
      assert.equal(error.message, 'api.revision-conflict');
      return true;
    },
  );
});

test('an unanswered submission times out by request id', async () => {
  const { invoke } = countingInvoke((command) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_submit') return { accepted: true };
    return { results: [] };
  });
  const bridge = createCadHostBridge({
    invoke,
    status: () => null,
    pollDelayMs: 0,
    maxPolls: 3,
  });
  await assert.rejects(
    bridge.mutate({
      namespace: 'DatabaseServices',
      operation: 'transaction.commit',
      parameters: {},
    }),
    (error) => {
      assert.match(codeOf(error), /^api\.timeout: apir-/u);
      return true;
    },
  );
});

test('a malformed submit ack or poll answer is api.invalid_argument: bridge.answer', async () => {
  const answers = [
    [{ accepted: false }, { results: [] }],
    [{ ok: 1 }, { results: [] }],
    [{ accepted: true }, { nope: [] }],
    [{ accepted: true }, { results: 'none' }],
    [{ accepted: true }, { results: [7] }],
  ];
  for (const [ack, poll] of answers) {
    const { invoke } = countingInvoke((command) => {
      if (command === 'cad_api_status') return payload;
      if (command === 'cad_api_submit') return ack;
      return poll;
    });
    const bridge = createCadHostBridge({ invoke, status: () => null, pollDelayMs: 0, maxPolls: 2 });
    await assert.rejects(
      bridge.mutate({
        namespace: 'DatabaseServices',
        operation: 'transaction.commit',
        parameters: {},
      }),
      (error) => {
        assert.equal(codeOf(error), 'api.invalid_argument: bridge.answer');
        return true;
      },
    );
  }
});

test('a poll refusal propagates verbatim', async () => {
  const { invoke } = countingInvoke((command) => {
    if (command === 'cad_api_status') return payload;
    if (command === 'cad_api_submit') return { accepted: true };
    throw new Error('unsupported-runtime: cad_api_poll');
  });
  const bridge = createCadHostBridge({ invoke, status: () => null, pollDelayMs: 0, maxPolls: 2 });
  await assert.rejects(
    bridge.mutate({
      namespace: 'DatabaseServices',
      operation: 'transaction.commit',
      parameters: {},
    }),
    (error) => {
      assert.equal(codeOf(error), 'unsupported-runtime: cad_api_poll');
      return true;
    },
  );
});

test('a mutation this adapter does not implement is refused locally', async () => {
  const { invoke, commands } = countingInvoke(payload);
  const bridge = createCadHostBridge({ invoke, status: () => null });
  await assert.rejects(
    bridge.mutate({
      namespace: 'DatabaseServices',
      operation: 'transaction.start',
      parameters: {},
    }),
    (error) => {
      assert.equal(codeOf(error), 'api.adapter-missing: DatabaseServices.transaction.start');
      return true;
    },
  );
  assert.deepEqual(commands, []);
});

test('the served current selection forwards to cad_api_call', async () => {
  const { invoke, args } = countingInvoke((command) =>
    command === 'cad_api_status' ? payload : { ok: true, value: { objectIds: ['12', '13'] } },
  );
  const bridge = createCadHostBridge({ invoke, status: () => statusWith('native-below', 'native') });
  const result = await bridge.request({
    namespace: 'EditorInput',
    operation: 'editor.currentSelection',
    parameters: {},
  });
  assert.deepEqual(result, { objectIds: ['12', '13'] });
  assert.deepEqual(args, [
    {
      namespace: 'EditorInput',
      operation: 'editor.currentSelection',
      parameters: {},
    },
  ]);
});

test('a host refusal becomes the CadApiError code, verbatim', async () => {
  for (const marker of ['cad_waiting', 'unsupported-runtime: cad_api.ApplicationServices.documentManager.mdiActiveDocument']) {
    const { invoke } = countingInvoke(() => ({ ok: false, error: marker }));
    const bridge = createCadHostBridge({ invoke, status: () => null });
    await assert.rejects(
      bridge.request({
        namespace: 'ApplicationServices',
        operation: 'documentManager.mdiActiveDocument',
        parameters: {},
      }),
      (error) => {
        assert.equal(codeOf(error), marker);
        assert.equal(error.message, marker);
        return true;
      },
    );
  }
});
