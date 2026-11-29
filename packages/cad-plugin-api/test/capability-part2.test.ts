// Capability gating, part 2: the served symbol-table/revision/selection reads,
// the descriptor and host-snapshot refusals, the supported write paths, and the
// package-local helper surfaces.
//
// Same spy contract as part 1: a refusal must send nothing, and a served read
// must appear on exactly the lane it claims.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { API_OPERATIONS, createCadApi, parsePluginManifest } from '../src/index.ts';
import type { CadApiRequest, CadHostBridge } from '../src/index.ts';
import { createDocument } from '../src/application-services.ts';
import { createDatabase } from '../src/database-services.ts';
import { createWire } from '../src/internal/capability.ts';
import {
  expectRejectCode,
  hostInfo,
  spyBridge,
  supported,
  withStatus,
} from './capability-helpers.ts';

interface MutableBlockTable {
  name: string;
  records: { name: string; isLayout: unknown; origin: unknown }[];
}

interface MutableLayerTable {
  name: string;
  records: {
    name: string;
    color: { aci: unknown; rgb: unknown } | null;
    visible?: unknown;
    locked: boolean;
    frozen: boolean;
    linetype: string;
  }[];
}

interface MutableSymbolTables {
  blockTable: MutableBlockTable;
  layerTable: MutableLayerTable;
  clayer: unknown;
}

/** The host's real `database.symbolTables` shape: tuple origin, nullable `aci`. */
function symbolTablesPayload(): MutableSymbolTables {
  return {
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
    clayer: '0',
  };
}

test('the served symbol-table read decodes blocks, layers and the active layer', async () => {
  const spy = spyBridge(API_OPERATIONS, () => symbolTablesPayload());
  const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
  const database = createDatabase(wire, { id: '7', version: '15' });

  const tables = await database.symbolTables;
  assert.deepEqual(tables.blockTable.names(), ['WALL']);
  assert.deepEqual(tables.blockTable.record('WALL')?.origin, { x: 0, y: 0, z: 0 });
  assert.equal(tables.blockTable.record('WALL')?.isLayout, false);
  assert.deepEqual(tables.layerTable.names(), ['0', 'TRUE_COLOR']);

  const indexed = tables.layerTable.record('0');
  assert.equal(indexed?.color.aci, 7);
  assert.equal(indexed?.color.rgb, '#ffffff');
  assert.equal(indexed?.visible, true);
  assert.equal(indexed?.linetype, 'Continuous');

  // A true-colour layer has no palette index; the host says `null` and so does the
  // client — an invented ACI would be indistinguishable from a real one.
  const trueColor = tables.layerTable.record('TRUE_COLOR');
  assert.equal(trueColor?.color.aci, null);
  assert.equal(trueColor?.color.rgb, '#123abc');

  assert.equal(await database.clayer, '0');
  assert.deepEqual(spy.calls, [
    {
      namespace: 'DatabaseServices',
      operation: 'database.symbolTables',
      parameters: { database: '7' },
    },
  ]);
  assert.equal(spy.calls.length, 1, 'clayer and symbolTables share one cached read');
});

test('an empty clayer is the host\'s honest "no active layer"', async () => {
  const payload = symbolTablesPayload();
  payload.clayer = '';
  const spy = spyBridge(API_OPERATIONS, () => payload);
  const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
  const database = createDatabase(wire, { id: '7', version: '15' });
  assert.equal(await database.clayer, '');
});

test('a malformed symbol-table answer is refused field by field', async () => {
  const cases: readonly (readonly [(payload: MutableSymbolTables) => void, string])[] = [
    [
      (payload) => {
        payload.blockTable = undefined as never;
      },
      'api.invalid_argument: bridge.answer.blockTable',
    ],
    [
      (payload) => {
        payload.clayer = undefined;
      },
      'api.invalid_argument: bridge.answer.clayer',
    ],
    [
      (payload) => {
        payload.clayer = 7;
      },
      'api.invalid_argument: bridge.answer.clayer',
    ],
    [
      (payload) => {
        payload.blockTable.records = 'none' as never;
      },
      'api.invalid_argument: bridge.answer.records',
    ],
    [
      (payload) => {
        payload.blockTable.records[0].origin = [0, 0];
      },
      'api.invalid_argument: bridge.answer.origin',
    ],
    [
      (payload) => {
        payload.blockTable.records[0].origin = [0, 'x', 0];
      },
      'api.invalid_argument: bridge.answer.origin[1]',
    ],
    [
      (payload) => {
        payload.layerTable.records[0].color = null;
      },
      'api.invalid_argument: bridge.answer.color',
    ],
    [
      (payload) => {
        const color = payload.layerTable.records[0].color;
        if (color !== null) color.aci = 'seven';
      },
      'api.invalid_argument: bridge.answer.color.aci',
    ],
    [
      (payload) => {
        const color = payload.layerTable.records[0].color;
        if (color !== null) color.aci = 1.5;
      },
      'api.invalid_argument: bridge.answer.color.aci',
    ],
    [
      (payload) => {
        const color = payload.layerTable.records[0].color;
        if (color !== null) color.rgb = 'white';
      },
      'api.invalid_argument: bridge.answer.color.rgb',
    ],
    [
      (payload) => {
        delete payload.layerTable.records[0].visible;
      },
      'api.invalid_argument: bridge.answer.visible',
    ],
  ];
  for (const [mutate, code] of cases) {
    const payload = symbolTablesPayload();
    mutate(payload);
    const spy = spyBridge(API_OPERATIONS, () => payload);
    const wire = createWire(hostInfo(API_OPERATIONS), spy.bridge);
    const database = createDatabase(wire, { id: '7', version: '15' });
    await expectRejectCode(() => database.symbolTables, code);
  }
});

test('the served current selection is a reflected read of the editor', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({ objectIds: ['12', '13'] }));
  const api = await createCadApi(spy.bridge);
  const selection = await api.editor.currentSelection();
  assert.equal(selection.count, 2);
  assert.deepEqual(selection.getObjectIds(), ['12', '13']);
  assert.deepEqual(spy.calls, [
    {
      namespace: 'EditorInput',
      operation: 'editor.currentSelection',
      parameters: {},
    },
  ]);
  assert.equal(spy.mutations.length, 0, 'a selection read is never a mutation');
});

test('nothing selected is a real empty answer, not a refusal', async () => {
  const spy = spyBridge(API_OPERATIONS, () => ({ objectIds: [] }));
  const api = await createCadApi(spy.bridge);
  const selection = await api.editor.currentSelection();
  assert.equal(selection.count, 0);
  assert.deepEqual(selection.getObjectIds(), []);
});

test('a malformed selection answer is refused field by field', async () => {
  const cases: readonly (readonly [unknown, string])[] = [
    [{}, 'api.invalid_argument: bridge.answer.objectIds'],
    [{ objectIds: 'none' }, 'api.invalid_argument: bridge.answer.objectIds'],
    [{ objectIds: null }, 'api.invalid_argument: bridge.answer.objectIds'],
    [{ objectIds: [7] }, 'api.invalid_argument: bridge.answer.objectIds[0]'],
    [{ objectIds: ['12', ''] }, 'api.invalid_argument: bridge.answer.objectIds[1]'],
    [{ objectIds: ['12', null] }, 'api.invalid_argument: bridge.answer.objectIds[1]'],
  ];
  for (const [answer, code] of cases) {
    const api = await createCadApi(spyBridge(API_OPERATIONS, () => answer).bridge);
    await expectRejectCode(() => api.editor.currentSelection(), code);
  }
});

test('a descriptor that serves document operations owes a document owner', async () => {
  const operations = withStatus(API_OPERATIONS, 'database.getObjectId', 'supported');
  const contradiction = spyBridge(operations, undefined, { documentOwner: 'none' });
  const error = await expectRejectCode(
    () => createCadApi(contradiction.bridge),
    'api.descriptor_invalid: documentOwner',
  );
  assert.equal(contradiction.calls.length, 0);
  assert.ok(error.message.length > 0);

  // The same rows with an owner are a legitimate descriptor.
  const owned = spyBridge(supported(API_OPERATIONS), () => ({
    objectId: null,
    revision: 1,
    created: [],
    accepted: true,
  }));
  await createCadApi(owned.bridge);
});

test('a host from another API generation is refused before anything is wired', async () => {
  const outdated = spyBridge(API_OPERATIONS, undefined, { apiVersion: 0 });
  await expectRejectCode(() => createCadApi(outdated.bridge), 'api.host-outdated: 0');
  assert.equal(outdated.calls.length, 0);

  const future = spyBridge(API_OPERATIONS, undefined, { apiVersion: 2 });
  await expectRejectCode(() => createCadApi(future.bridge), 'api.host-outdated: 2');
});

test('a malformed host snapshot is refused with the offending field', async () => {
  const notAnObject: CadHostBridge = {
    hostInfo: async () => null as never,
    request: async <Result>(_request: CadApiRequest): Promise<Result> => ({}) as Result,
    mutate: async <Result>(_request: CadApiRequest): Promise<Result> => ({}) as Result,
  };
  await expectRejectCode(() => createCadApi(notAnObject), 'api.invalid_argument: hostInfo');

  const unknownNamespace: CadHostBridge = {
    hostInfo: async () =>
      ({
        apiVersion: 1,
        carrier: 'native-below',
        documentOwner: 'native',
        operations: [{ namespace: 'Nope', operation: 'x.y', status: 'pending', reason: 'r' }],
      }) as never,
    request: async <Result>(_request: CadApiRequest): Promise<Result> => ({}) as Result,
    mutate: async <Result>(_request: CadApiRequest): Promise<Result> => ({}) as Result,
  };
  await expectRejectCode(
    () => createCadApi(unknownNamespace),
    'api.invalid_argument: hostInfo.operations[0].namespace',
  );
});

test('document.lock is a void operation and needs the same ack', async () => {
  const operations = withStatus(API_OPERATIONS, 'document.lock', 'supported');
  const spy = spyBridge(operations, () => ({ accepted: true }));
  const api = await createCadApi(spy.bridge);
  const wire = createWire(hostInfo(operations), spy.bridge);
  const document = createDocument(wire, {
    id: 'doc-1',
    name: 'drawing.dwg',
    isReadOnly: false,
    database: { id: 'db-1', version: '3' },
  });
  await document.lockDocument();
  assert.deepEqual(spy.calls[0].parameters, { document: 'doc-1' });
});

test('a supported operation reaches the bridge and its answer is mapped', async () => {
  const operations = supported(API_OPERATIONS);
  const spy = spyBridge(operations, (request) => {
    assert.equal(request.operation, 'editor.getString');
    return { status: 'Ok', value: 'hello' };
  });
  const api = await createCadApi(spy.bridge);
  const answer = await api.editor.getString({ message: 'name?' });
  assert.deepEqual(answer, { status: 'Ok', value: 'hello' });
  assert.equal(spy.calls.length, 0, 'a prompt is not a read');
  assert.equal(spy.mutations.length, 1);
  assert.deepEqual(spy.mutations[0].parameters, { message: 'name?' });
});

test('a null answer and an unknown prompt status are refused, never coerced', async () => {
  const operations = supported(API_OPERATIONS);
  const nullSpy = spyBridge(operations, () => null);
  const nullApi = await createCadApi(nullSpy.bridge);
  await expectRejectCode(
    () => nullApi.editor.getString(),
    'api.invalid_argument: bridge.answer',
  );

  const oddSpy = spyBridge(operations, () => ({ status: 'Maybe' }));
  const oddApi = await createCadApi(oddSpy.bridge);
  await expectRejectCode(
    () => oddApi.editor.getString(),
    'api.invalid_argument: bridge.answer.status',
  );
});

test('a shaped bridge rejection keeps its stable code', async () => {
  const operations = supported(API_OPERATIONS);
  const spy = spyBridge(operations, () => {
    throw { code: 'unsupported-runtime: cad_api.EditorInput.editor.getString', message: 'no' };
  });
  const api = await createCadApi(spy.bridge);
  await expectRejectCode(
    () => api.editor.getString(),
    'unsupported-runtime: cad_api.EditorInput.editor.getString',
  );
});

test('Geometry, Colors and the manifest parser never touch the bridge', async () => {
  const spy = spyBridge(API_OPERATIONS);
  const api = await createCadApi(spy.bridge);

  assert.deepEqual(api.geometry.point3d(1, 2, 3), { x: 1, y: 2, z: 3 });
  assert.deepEqual(api.geometry.vector3d(0, 0, 1), { x: 0, y: 0, z: 1 });
  assert.equal(api.geometry.matrix3dIdentity().values.length, 16);
  assert.equal(api.colors.aciToRgb(1), '#ff0000');
  assert.equal(api.colors.aciToRgb(300), undefined);
  assert.equal(api.colors.aciToRgb(0), undefined, '0 is ByBlock, not a colour');
  assert.deepEqual(
    parsePluginManifest(
      JSON.stringify({
        manifestVersion: 1,
        id: 'sample-hello',
        name: 'Sample Hello',
        version: '0.1.0',
        apiVersion: 1,
        entry: 'index.js',
      }),
    ).id,
    'sample-hello',
  );

  assert.equal(spy.calls.length, 0);
});
