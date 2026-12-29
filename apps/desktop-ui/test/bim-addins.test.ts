// The BIM Add-ins tray panel: its pure merge/label model and the static
// component contract for every load state.
//
// The panel reads the shell's plugin registry snapshot, which is shell-level
// (not document-level) and may answer `supported: false` + diagnostics instead
// of throwing. These tests pin the merge order, the name fallback, the explicit
// unsupported state and the catalog keys the panel uses.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  ADDIN_KINDS,
  addinKindLabelKey,
  addinListPhase,
  addinRows,
  addinStatusLabelKey,
  addinSummary,
} from '../src/domains/bim/addins-model.ts';

function plugin(overrides = {}) {
  return {
    id: 'p1',
    name: 'Plugin One',
    version: '1.2.3',
    abi: 1,
    source: 'user',
    enabled: true,
    sessionActive: true,
    status: 'ok',
    ...overrides,
  };
}

function frame(overrides = {}) {
  return {
    supported: true,
    carrier: 'tauri',
    plugins: [],
    activeDecoder: null,
    sessionActiveDecoder: null,
    restartRequired: false,
    diagnostics: [],
    ...overrides,
  };
}

test('add-in kinds are decoders first, then UI plugins', () => {
  assert.deepEqual(ADDIN_KINDS, ['decoder', 'ui']);
});

test('addinRows merges decoders then uiPlugins, preserving each group order', () => {
  const rows = addinRows(frame({
    plugins: [
      plugin({ id: 'tch', name: 'Tianzheng', version: '0.4.0', source: 'builtin' }),
      plugin({ id: 'alt', name: 'Alternative', status: 'manifest_missing', sessionActive: false }),
    ],
    uiPlugins: [
      plugin({ id: 'ai-agent', name: 'Assistant', version: '2.0.1' }),
      plugin({ id: 'other', name: 'Other UI', enabled: false }),
    ],
  }));
  assert.deepEqual(rows.map(row => row.key), [
    'decoder:tch', 'decoder:alt', 'ui:ai-agent', 'ui:other',
  ]);
  assert.deepEqual(rows.map(row => row.kind), ['decoder', 'decoder', 'ui', 'ui']);
  assert.deepEqual(rows.map(row => row.id), ['tch', 'alt', 'ai-agent', 'other']);
  assert.equal(rows[0].source, 'builtin');
  assert.equal(rows[1].status, 'manifest_missing');
  assert.equal(rows[1].sessionActive, false);
  assert.equal(rows[2].version, '2.0.1');
  assert.equal(rows[3].enabled, false);
});

test('addinRows keeps an explicit installedAt and never invents one', () => {
  const rows = addinRows(frame({
    plugins: [
      plugin({ id: 'a', installedAt: '2026-01-02T03:04:05Z' }),
      plugin({ id: 'b' }),
    ],
  }));
  assert.equal(rows[0].installedAt, '2026-01-02T03:04:05Z');
  assert.equal('installedAt' in rows[1], false);
});

test('addinRows falls back to the id for a blank name and keeps a blank version', () => {
  const rows = addinRows(frame({
    plugins: [
      plugin({ id: 'decoder-id', name: '', version: '' }),
      plugin({ id: 'named', name: 'Named', version: '9.9' }),
    ],
  }));
  assert.equal(rows[0].name, 'decoder-id');
  assert.equal(rows[0].version, '');
  assert.equal(rows[1].name, 'Named');
  assert.equal(rows[1].version, '9.9');
});

test('addinRows treats a missing uiPlugins field as an empty UI list', () => {
  const legacy = frame({ plugins: [plugin({ id: 'only' })] });
  assert.equal('uiPlugins' in legacy, false);
  assert.deepEqual(addinRows(legacy).map(row => row.key), ['decoder:only']);
  assert.deepEqual(addinRows(frame()), []);
});

test('status and kind label keys use the eight add-ins catalog keys', () => {
  assert.equal(addinStatusLabelKey({ status: 'ok' }), 'bim.addins.status.ok');
  for (const status of ['manifest_missing', 'manifest_invalid', 'invalid']) {
    assert.equal(addinStatusLabelKey({ status }), 'bim.addins.status.failed');
  }
  assert.equal(addinKindLabelKey('decoder'), 'bim.addins.kind.decoder');
  assert.equal(addinKindLabelKey('ui'), 'bim.addins.kind.ui');
});

test('addinListPhase separates unsupported from empty and ready', () => {
  assert.equal(addinListPhase(frame()), 'empty');
  const unsupported = frame({
    supported: false,
    carrier: 'unsupported',
    plugins: [],
    diagnostics: ['unsupported-runtime: cad_plugin_status'],
  });
  assert.equal(addinListPhase(unsupported), 'unsupported');
  assert.notEqual(addinListPhase(unsupported), 'empty');
  assert.equal(addinListPhase(frame({
    supported: false,
    plugins: [plugin({ id: 'unexpected' })],
  })), 'unsupported', 'supported=false wins even if a host sent rows');
  assert.equal(addinListPhase(frame({ plugins: [plugin({ id: 'p' })] })), 'ready');
  assert.equal(addinListPhase(frame({ uiPlugins: [plugin({ id: 'u' })] })), 'ready');
});

test('addinSummary counts loaded, unavailable and both groups', () => {
  const summary = addinSummary(frame({
    plugins: [
      plugin({ id: 'a', status: 'ok' }),
      plugin({ id: 'b', status: 'invalid' }),
    ],
    uiPlugins: [
      plugin({ id: 'c', status: 'manifest_invalid' }),
    ],
  }));
  assert.deepEqual(summary, {
    total: 3, loaded: 1, unavailable: 2, decoders: 2, ui: 1,
  });
});

test('the component reads the registry through the shell transport and shows every state', async () => {
  const source = await readFile(
    new URL('../src/domains/bim/BimAddins.tsx', import.meta.url), 'utf8',
  );
  for (const token of [
    'readPluginStatus',
    'invoke',
    'pluginInvoke',
    'addinRows',
    'addinListPhase',
    'addinKindLabelKey',
    'addinStatusLabelKey',
    "'loading'",
    "'error'",
    "'unsupported'",
    "'empty'",
    "'ready'",
    'cancelled',
    'reloadToken',
    'concept-rows',
    'concept-panel__hint',
    'concept-panel__action',
    'bim.addins.hint',
    'bim.addins.empty',
    'bim.addins.unsupported',
    'bim.addins.error',
    'bim.stale_refresh',
    'bim.schedule.waiting',
    'frame.carrier',
    'frame.diagnostics',
    'data-addin-id',
    "row.version === ''",
  ]) assert.ok(source.includes(token), `BimAddins.tsx is missing ${token}`);
  assert.ok(
    source.includes("error instanceof Error ? error.message : String(error)")
    || source.includes('reason'),
    'the error state must carry the host failure message',
  );
  assert.equal(source.includes('Revit'), false, 'no product name in user-visible copy');
  assert.equal(source.includes('TODO'), false);
  assert.equal(source.includes('FIXME'), false);
});

test('the model and component together use exactly the eight new add-ins keys', async () => {
  const model = await readFile(
    new URL('../src/domains/bim/addins-model.ts', import.meta.url), 'utf8',
  );
  const component = await readFile(
    new URL('../src/domains/bim/BimAddins.tsx', import.meta.url), 'utf8',
  );
  const modelKeys = [
    'bim.addins.kind.decoder',
    'bim.addins.kind.ui',
    'bim.addins.status.ok',
    'bim.addins.status.failed',
  ];
  const componentKeys = [
    'bim.addins.hint',
    'bim.addins.empty',
    'bim.addins.unsupported',
    'bim.addins.error',
  ];
  for (const key of modelKeys) assert.ok(model.includes(key), `addins-model.ts is missing ${key}`);
  for (const key of componentKeys) assert.ok(component.includes(key), `BimAddins.tsx is missing ${key}`);
  assert.equal(new Set([...modelKeys, ...componentKeys]).size, 8);
  assert.equal(component.includes('bim.addins.kind.'), false, 'kind keys stay in the model');
  assert.equal(component.includes('bim.addins.status.'), false, 'status keys stay in the model');
});
