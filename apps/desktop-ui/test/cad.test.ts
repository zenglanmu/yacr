import test from 'node:test';
import assert from 'node:assert/strict';
import { commandEnabled, handleCommandKey, queueCadCommand } from '../src/cad/cad-command.ts';
import { importProgressView, parseCadStatus, requestImportCancel } from '../src/cad/cad-status.ts';
import { parseCadNavigation } from '../src/cad/navigation.ts';
import { setCommandCatalog } from '../src/commands/commands.ts';
import { readAppSource, readComponentsSource, readModule } from './helpers.ts';

// The admission vocabulary the host reports; without it every command would be
// explicitly unsupported, so load a representative set once.
setCommandCatalog(['OPEN', 'NEW', 'SAVE', 'PLOT', 'FIT', 'LINE', 'MOVE', 'CONFIRM', 'CANCEL', 'UNDO']);

const empty = { documentLabel: null, entityCount: null, loading: false, importProgress: null, error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false, backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0, cursorWorld: null, selection: { count: 0, empty: true, rows: [], mixedKeys: [] } };
const loaded = { ...empty, documentLabel: 'fixture.dwg', entityCount: 3, canSave: true, canPlot: true, canFit: true, backend: 'Vulkan', adapter: 'hardware', camera: { center: [10, 20], scale: 2 }, importCount: 1, frameCount: 10 };
const importing = { ...empty, loading: true, canOpen: false, canNew: false, importProgress: { phase: 'entities', entitiesDone: 40, entitiesTotal: 200, bytes: 4096, cancellable: true } };
const settle = () => new Promise(resolve => setImmediate(resolve));

test('status validates explicit empty document and rejects unknown or malformed JSON', () => {
  assert.equal(parseCadStatus(empty), empty);
  assert.equal(parseCadStatus(loaded), loaded);
  assert.equal(parseCadStatus(importing), importing);
  for (const value of [null, {}, [], 'unknown', { ...empty, entityCount: undefined }, { ...empty, loading: 'false' }, { ...empty, canNew: undefined }, { ...empty, canSave: 'true' }, { ...empty, canPlot: 1 }, { ...empty, gridEnabled: undefined }, { ...empty, gridEnabled: 'true' }, { ...empty, gridEnabled: 1 }, { ...empty, orthoEnabled: undefined }, { ...empty, orthoEnabled: 'true' }, { ...empty, orthoEnabled: 1 }, { ...empty, snapGridEnabled: undefined }, { ...empty, snapGridEnabled: 'true' }, { ...empty, snapGridEnabled: 1 }, { ...empty, snapSpacing: undefined }, { ...empty, snapSpacing: null }, { ...empty, snapSpacing: 0 }, { ...empty, snapSpacing: -5 }, { ...empty, snapSpacing: '10' }, { ...empty, snapSpacing: Number.NaN }, { ...empty, snapSpacing: Number.POSITIVE_INFINITY }, { ...empty, camera: { center: [0], scale: 1 } }, { ...empty, camera: { center: [0, 0], scale: 0 } }, { ...empty, frameCount: -1 }, { ...empty, snapEnabled: 'true' }, { ...empty, snapEnabled: 1 }, { ...empty, hoverPreview: 'true' }, { ...empty, snapKind: 1 }, { ...empty, snapKind: {} }]) {
    assert.throws(() => parseCadStatus(value), /CAD_STATUS_INVALID/);
  }
  // The display-grid switch is required and always present (unlike the optional
  // `snapEnabled`/`hoverPreview`), so a host that omits it is rejected outright
  // rather than rendered as a guessed off chip.
  const gridOff = { ...empty, gridEnabled: false };
  assert.equal(parseCadStatus(gridOff), gridOff);
  // The grid-snap switch and its spacing are required the same way: a real
  // boolean, and a finite spacing strictly greater than zero (the session setter
  // refuses 0/NaN, so a malformed value is a contract violation, never a guessed
  // spacing to render).
  const snapGridOn = { ...empty, snapGridEnabled: true, snapSpacing: 2.5 };
  assert.equal(parseCadStatus(snapGridOn), snapGridOn);
  assert.equal(parseCadStatus(snapGridOn).snapSpacing, 2.5);
  assert.equal(parseCadStatus(empty).snapGridEnabled, false);
  assert.equal(parseCadStatus(empty).snapSpacing, 10);
  // `orthoEnabled` is required the same way (the ORTHO chip is a real toggle, so
  // a guessed default is never acceptable), and a real boolean is carried as-is.
  const orthoOn = { ...empty, orthoEnabled: true };
  assert.equal(parseCadStatus(orthoOn), orthoOn);
  assert.equal(parseCadStatus(empty).orthoEnabled, false);
  // The optional object-snap flag is accepted when it is a real boolean and
  // tolerated when absent (older host).
  const snapOff = { ...empty, snapEnabled: false };
  assert.equal(parseCadStatus(snapOff), snapOff);
  assert.equal(parseCadStatus(empty), empty);
  // The optional current snap kind is accepted as a real string or `null`.
  const snapKind = { ...empty, snapKind: 'endpoint' };
  assert.equal(parseCadStatus(snapKind), snapKind);
  const snapKindNull = { ...empty, snapKind: null };
  assert.equal(parseCadStatus(snapKindNull), snapKindNull);
  // The optional mechanical document context is a string or `null` when
  // present. An unknown token stays tolerated (the Simplified Interface falls
  // back to the part tab set), while a non-string is a contract violation.
  const documentKind = { ...empty, documentKind: 'assembly' };
  assert.equal(parseCadStatus(documentKind), documentKind);
  const unknownDocumentKind = { ...empty, documentKind: 'sheet' };
  assert.equal(parseCadStatus(unknownDocumentKind), unknownDocumentKind);
  const documentKindNull = { ...empty, documentKind: null };
  assert.equal(parseCadStatus(documentKindNull), documentKindNull);
  for (const value of [1, {}, [], true]) {
    assert.throws(
      () => parseCadStatus({ ...empty, documentKind: value }),
      /CAD_STATUS_INVALID/,
      `documentKind ${JSON.stringify(value)}`,
    );
  }
  // The active sheet's standard paper format is a string or `null` when
  // present, and absent on an older host. An unknown token stays tolerated
  // (the panel matches none of its buttons), while a non-string is a contract
  // violation, never a guessed highlight.
  const sheetFormat = { ...empty, sheetFormat: 'A3' };
  assert.equal(parseCadStatus(sheetFormat), sheetFormat);
  const unknownSheetFormat = { ...empty, sheetFormat: 'A9' };
  assert.equal(parseCadStatus(unknownSheetFormat), unknownSheetFormat);
  const sheetFormatNull = { ...empty, sheetFormat: null };
  assert.equal(parseCadStatus(sheetFormatNull), sheetFormatNull);
  for (const value of [1, {}, [], true]) {
    assert.throws(
      () => parseCadStatus({ ...empty, sheetFormat: value }),
      /CAD_STATUS_INVALID/,
      `sheetFormat ${JSON.stringify(value)}`,
    );
  }
  // The cursor's world coordinate is required and strictly shaped: `null` or
  // exactly three finite numbers. A malformed point is rejected outright, never
  // rendered as a drawing coordinate the host did not compute.
  const worldCursor = { ...empty, cursorWorld: [1.5, -2.25, 0] };
  assert.equal(parseCadStatus(worldCursor), worldCursor);
  assert.equal(parseCadStatus(worldCursor).cursorWorld[1], -2.25);
  for (const cursorWorld of [
    undefined,
    '0,0,0',
    {},
    [],
    [0, 0],
    [0, 0, 0, 0],
    [0, 0, '0'],
    [0, 0, Number.NaN],
    [0, 0, Number.POSITIVE_INFINITY],
  ]) {
    assert.throws(
      () => parseCadStatus({ ...empty, cursorWorld }),
      /CAD_STATUS_INVALID/,
      `cursorWorld ${JSON.stringify(cursorWorld)}`,
    );
  }
});

test('the standard-view list is validated inside hostProfile: null or an array of strings', () => {
  // Absent profile: the pre-P1 / desktop `native-below` case is accepted unchanged.
  assert.equal(parseCadStatus(empty), empty);
  // A `null` list is the declared "undeclared" answer and is carried as-is.
  const nullList = { ...empty, hostProfile: { standardViews: null } };
  assert.equal(parseCadStatus(nullList), nullList);
  assert.equal(parseCadStatus(nullList).hostProfile.standardViews, null);
  // A present array is carried as-is, empty included (`[]` is a real answer).
  const emptyList = { ...empty, hostProfile: { standardViews: [] } };
  assert.equal(parseCadStatus(emptyList), emptyList);
  assert.deepEqual(parseCadStatus(emptyList).hostProfile.standardViews, []);
  const someList = { ...empty, hostProfile: { standardViews: ['top', 'isometric'] } };
  assert.equal(parseCadStatus(someList), someList);
  assert.deepEqual(parseCadStatus(someList).hostProfile.standardViews, ['top', 'isometric']);
  // Anything else is a contract violation, never a guessed capability: a truthy
  // string or a one-key object would otherwise read as "some views work".
  for (const standardViews of ['', 'top', {}, 7, true, ['top', 3], ['top', null], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...empty, hostProfile: { standardViews } }),
      /CAD_STATUS_INVALID/,
      `standardViews ${JSON.stringify(standardViews)}`,
    );
  }
});

test('the orbit sensitivity is read leniently: absent or unusable means 100', () => {
  const navigation = {
    navbarVisible: true, viewCubeDisplay: 3, viewCubeIn2d: true, viewCubeIn3d: true,
  };
  // An older host omits the field: the block parses, the field stays absent and
  // every reader applies the documented 100 (`?? 100`).
  const absent = { ...empty, navigation };
  assert.equal(parseCadStatus(absent), absent);
  assert.equal(parseCadStatus(absent).navigation.orbitSensitivityPercent, undefined);
  assert.equal(parseCadNavigation(navigation), navigation, 'a valid block keeps its identity');

  // Legal values pass straight through. The host's own rule is a finite `f64`
  // in `25..=200`, so a fractional percentage from a hand-edited config is a
  // legal status value even though the Options row edits whole numbers.
  const legal = { ...empty, navigation: { ...navigation, orbitSensitivityPercent: 150 } };
  assert.equal(parseCadStatus(legal), legal);
  assert.equal(parseCadStatus(legal).navigation.orbitSensitivityPercent, 150);
  for (const percent of [25, 60.5, 100, 200]) {
    assert.equal(parseCadNavigation({ ...navigation, orbitSensitivityPercent: percent }).orbitSensitivityPercent, percent);
  }

  // Out of range, non-finite or not a number is read as 100 instead of taking
  // the whole status down: it only scales a drag rate.
  for (const percent of [24, 201, 0, -50, Number.NaN, Infinity, '150', null, {}]) {
    const block = { ...navigation, orbitSensitivityPercent: percent };
    assert.equal(
      parseCadNavigation(block).orbitSensitivityPercent,
      100,
      `parseCadNavigation(${String(percent)})`,
    );
    const status = { ...empty, navigation: block };
    assert.equal(
      parseCadStatus(status).navigation.orbitSensitivityPercent,
      100,
      `parseCadStatus(${String(percent)})`,
    );
    // Normalising is a copy, never a mutation of the payload the host sent.
    assert.deepEqual(block.orbitSensitivityPercent, percent);
  }

  // The four switches stay strict: a partial block is still a contract
  // violation, so a missing switch cannot silently take a default.
  for (const block of [
    { ...navigation, navbarVisible: 'yes' },
    { ...navigation, viewCubeDisplay: 4 },
    { ...navigation, viewCubeIn2d: 'true' },
    { navbarVisible: true, viewCubeDisplay: 3 },
  ]) {
    assert.throws(() => parseCadStatus({ ...empty, navigation: block }), /CAD_STATUS_INVALID/);
  }
});

test('the carrier profile is validated strictly when present and optional as a whole', () => {
  // The frozen wire shape: all four keys, `standardViews` either null or a list.
  const profile = {
    surfaceMode: 'dom-canvas',
    documentOwner: 'wasm',
    palettesAvailable: true,
    standardViews: [],
  };
  const status = { ...empty, hostProfile: profile };
  assert.equal(parseCadStatus(status), status);
  assert.deepEqual(parseCadStatus(status).hostProfile, profile);
  // The native shape is equally valid.
  const nativeStatus = {
    ...empty,
    hostProfile: {
      surfaceMode: 'native-below',
      documentOwner: 'native',
      palettesAvailable: true,
      standardViews: null,
    },
  };
  assert.equal(parseCadStatus(nativeStatus), nativeStatus);

  // Bad enums and bad types are contract violations, never coerced.
  const badProfiles = [
    null,
    [],
    'dom-canvas',
    { surfaceMode: 'DOM-CANVAS' },
    { surfaceMode: null },
    { surfaceMode: 7 },
    { documentOwner: 'web' },
    { documentOwner: null },
    { palettesAvailable: 'true' },
    { palettesAvailable: 1 },
    { standardViews: 'top' },
    { standardViews: [3] },
  ];
  for (const hostProfile of badProfiles) {
    assert.throws(
      () => parseCadStatus({ ...empty, hostProfile }),
      /CAD_STATUS_INVALID/,
      `hostProfile ${JSON.stringify(hostProfile)}`,
    );
  }
});

test('import progress is validated and never rendered from a malformed block', () => {
  const bad = [
    { ...empty, importProgress: {} },
    { ...empty, importProgress: { phase: 'importing', entitiesDone: 0, entitiesTotal: null, bytes: null, cancellable: true } },
    { ...empty, importProgress: { phase: null, entitiesDone: -1, entitiesTotal: null, bytes: null, cancellable: true } },
    { ...empty, importProgress: { phase: null, entitiesDone: 0, entitiesTotal: 1.5, bytes: null, cancellable: true } },
    { ...empty, importProgress: { phase: null, entitiesDone: 0, entitiesTotal: null, bytes: null, cancellable: 'yes' } },
  ];
  for (const value of bad) assert.throws(() => parseCadStatus(value), /CAD_STATUS_INVALID/);
  const indeterminate = { ...empty, loading: true, importProgress: { phase: null, entitiesDone: 0, entitiesTotal: null, bytes: null, cancellable: true } };
  assert.equal(parseCadStatus(indeterminate), indeterminate);
});

test('selection block is validated: empty, single, multi are well-formed and a malformed one is rejected', () => {
  const row = (key, value, extra = {}) => ({ key, value, group: 'entity', mixed: false, editable: false, kind: 'text', options: [], ...extra });
  const single = { count: 1, empty: false, rows: [row('id', '1'), row('length', '5.000000', { group: 'geometry', kind: 'number' })], mixedKeys: [] };
  const multi = {
    count: 3,
    empty: false,
    rows: [row('id', null, { mixed: true }), row('type', null, { mixed: true })],
    mixedKeys: ['id', 'type'],
  };
  for (const selection of [empty.selection, single, multi]) {
    const status = { ...empty, selection };
    assert.equal(parseCadStatus(status), status);
  }
  const bad = [
    { ...empty, selection: null },
    { ...empty, selection: undefined },
    { ...empty, selection: [] },
    { ...empty, selection: 'none' },
    { ...empty, selection: { count: 1, empty: true, rows: [], mixedKeys: [] } },
    { ...empty, selection: { count: 0, empty: false, rows: [], mixedKeys: [] } },
    { ...empty, selection: { count: -1, empty: false, rows: [], mixedKeys: [] } },
    { ...empty, selection: { count: 1.5, empty: false, rows: [], mixedKeys: [] } },
    { ...empty, selection: { count: 1, empty: false, rows: null, mixedKeys: [] } },
    { ...empty, selection: { count: 1, empty: false, rows: [], mixedKeys: null } },
    { ...empty, selection: { count: 1, empty: false, rows: [{ key: '', value: 'x', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }], mixedKeys: [] } },
    { ...empty, selection: { count: 1, empty: false, rows: [{ key: 'id' }], mixedKeys: [] } },
    { ...empty, selection: { count: 1, empty: false, rows: [{ key: 'id', value: 3, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }], mixedKeys: [] } },
    { ...empty, selection: { count: 1, empty: false, rows: ['id'], mixedKeys: [] } },
    // rows without a selection are malformed.
    { ...empty, selection: { count: 0, empty: true, rows: [{ key: 'id', value: '1', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }], mixedKeys: [] } },
    // a multi-selection blindly using untyped rows is rejected.
    { ...empty, selection: { count: 2, empty: false, rows: [{ key: 'id', value: '1' }], mixedKeys: [] } },
    // mixed keys are only meaningful for a real multi-selection.
    { ...empty, selection: { count: 1, empty: false, rows: [], mixedKeys: ['id'] } },
    { ...empty, selection: { count: 2, empty: false, rows: [], mixedKeys: [3] } },
  ];
  for (const value of bad) assert.throws(() => parseCadStatus(value), /CAD_STATUS_INVALID/);
});

test('an unknown row key is tolerated and never coerced to a fabricated state', () => {
  const row = (key, value) => ({ key, value, group: 'future_group', mixed: false, editable: false, kind: 'text', options: [] });
  const status = {
    ...empty,
    selection: { count: 1, empty: false, rows: [row('future_key', 'raw'), row('id', '7')], mixedKeys: [] },
  };
  assert.equal(parseCadStatus(status), status);
});

test('import progress view is determinate only with a real total and never invents 100%', () => {
  const t = (key, params) => (params ? `${key}(${Object.values(params).join('/')})` : key);
  assert.equal(importProgressView(null, t), null);
  const determinate = importProgressView(importing.importProgress, t);
  assert.equal(determinate.determinate, true);
  assert.equal(determinate.ratio, 0.2);
  assert.equal(determinate.count, 'import.progress.count(40/200)');
  assert.equal(determinate.detail, 'import.progress.count(40/200)import.detail.separatorimport.progress.bytes(4096)');
  assert.equal(determinate.phase, 'import.phase.entities');
  assert.equal(determinate.cancellable, true);
  const indeterminate = importProgressView({ phase: null, entitiesDone: 7, entitiesTotal: null, bytes: null, cancellable: true }, t);
  assert.equal(indeterminate.determinate, false);
  assert.equal(indeterminate.ratio, null);
  assert.equal(indeterminate.count, 'import.progress.indeterminate(7)');
  assert.equal(indeterminate.phase, 'import.phase.unknown');
  // A ratio beyond the observed total is clamped, never shown as past 100%.
  assert.equal(importProgressView({ phase: 'entities', entitiesDone: 9, entitiesTotal: 4, bytes: null, cancellable: false }, t).ratio, 1);
});

test('the open pipeline keeps the progress bar live after the import terminal', () => {
  const t = (key, params) => (params ? `${key}(${Object.values(params).join('/')})` : key);
  const vendor = importProgressView(null, t, {
    stage: 'vendor', phase: 'decode', done: 0, total: 9899, unit: 'vendorRecords', cancellable: false,
  });
  assert.equal(vendor.determinate, true);
  assert.equal(vendor.ratio, 0);
  assert.equal(vendor.phase, 'open.stage.vendor · open.phase.decode');
  assert.equal(vendor.count, 'open.progress.vendorRecords(0/9899)');
  assert.equal(vendor.cancellable, false);
  const rebuild = importProgressView(null, t, {
    stage: 'representations', phase: 'rebuild', done: 0, total: null, unit: 'entities', cancellable: false,
  });
  assert.equal(rebuild.determinate, false);
  assert.equal(rebuild.ratio, null);
  assert.equal(rebuild.phase, 'open.stage.representations · open.phase.rebuild');
});

test('cancel is offered only for a live cancellable import and is admission, not completion', async () => {
  assert.deepEqual(await requestImportCancel(() => assert.fail('cancel reached IPC while unavailable'), loaded), { kind: 'unavailable' });
  assert.deepEqual(await requestImportCancel(() => assert.fail('cancel reached IPC while terminal'), { ...importing, importProgress: { ...importing.importProgress, cancellable: false } }), { kind: 'unavailable' });
  const calls = [];
  const accepted = await requestImportCancel(async (...args) => { calls.push(args); return { accepted: true }; }, importing);
  assert.deepEqual(calls, [['cad_command', { command: 'CANCEL' }]]);
  assert.deepEqual(accepted, { kind: 'accepted' });
  for (const invoke of [async () => { throw Error('QUEUE_FULL'); }, async () => ({ accepted: false }), async () => null]) {
    const result = await requestImportCancel(invoke, importing);
    assert.equal(result.kind, 'failed');
    assert.ok(result.error);
  }
});

test('the progress affordance reads only real status fields and offers cancel through the real path', async () => {
  const components = await readComponentsSource();
  const source = await readAppSource();
  // The real status field still feeds the view through the catalog translator; the
  // only tolerance is the TypeScript assertion narrowing the loose context field.
  assert.match(components, /importProgressView\([\s\S]*?shell\.importProgress[\s\S]*?shell\.openProgress[\s\S]*?\)/);
  assert.ok(components.includes('role="progressbar"'));
  assert.ok(components.includes("is-indeterminate"));
  assert.ok(components.includes("shell.cancelImport()"));
  assert.ok(source.includes("invoke('cad_command', { command: 'CANCEL' })"));
  // No fabricated progress: no CSS/JS animation drives the bar to 100% on its own.
  assert.ok(!source.includes('import.progress.complete'));
});

test('command admission is not completion and invokes only the frozen command IPC', async () => {
  const calls = [];
  const result = await queueCadCommand(async (...args) => { calls.push(args); return { accepted: true }; }, ' fit ', loaded, false);
  assert.deepEqual(calls, [['cad_command', { command: 'FIT' }]]);
  assert.deepEqual(result, { kind: 'accepted', command: 'FIT' });
  assert.equal('completed' in result, false);
  assert.equal(loaded.importCount, 1);
  const open = await queueCadCommand(async (name, args) => { assert.equal(name, 'cad_command'); assert.equal(args.command, 'OPEN'); return { accepted: true }; }, 'OPEN', empty, false);
  assert.equal(open.kind, 'accepted');
  // An interactive tool admitted by the loaded host vocabulary now reaches IPC.
  const line = await queueCadCommand(async (name, args) => { assert.equal(name, 'cad_command'); assert.equal(args.command, 'LINE'); return { accepted: true }; }, ' line ', loaded, false);
  assert.deepEqual(line, { kind: 'accepted', command: 'LINE' });
});

test('unsupported, unavailable, full queue, IPC failure and malformed acceptance do not clear or pretend success', async () => {
  assert.deepEqual(
    await queueCadCommand(() => assert.fail('unknown command reached IPC'), 'NOT_A_COMMAND', loaded, false),
    { kind: 'unsupported', command: 'NOT_A_COMMAND', reasonKey: 'command.unsupported' },
  );
  // `NEW` used to be refused as "host-owned"; its capability is `canNew`, so with
  // a true capability it reaches the frozen IPC like any other router command.
  const calls = [];
  const created = await queueCadCommand(async (...args) => { calls.push(args); return { accepted: true }; }, 'NEW', loaded, false);
  assert.deepEqual(calls, [['cad_command', { command: 'NEW' }]]);
  assert.deepEqual(created, { kind: 'accepted', command: 'NEW' });
  // A false capability refuses before IPC and carries the catalog reason key.
  const refusedCalls = [];
  const save = await queueCadCommand(async (...args) => { refusedCalls.push(args); return { accepted: true }; }, 'SAVE', empty, false);
  assert.deepEqual(refusedCalls, []);
  assert.deepEqual(save, { kind: 'failed', error: 'CAD_COMMAND_UNAVAILABLE', command: 'SAVE', reasonKey: 'plot.no_document' });
  for (const invoke of [async () => { throw Error('QUEUE_FULL'); }, async () => { throw Error('IPC_DISCONNECTED'); }, async () => ({ accepted: false }), async () => null]) {
    const result = await queueCadCommand(invoke, 'OPEN', loaded, false);
    assert.equal(result.kind, 'failed');
    assert.ok(result.error);
  }
});

test('loading, pending, unknown status and missing database capability disable admission', async () => {
  assert.equal(commandEnabled(empty, false, 'OPEN'), true);
  assert.equal(commandEnabled(empty, false, 'FIT'), false);
  assert.equal(commandEnabled({ ...empty, canFit: true }, false, 'FIT'), false);
  assert.equal(commandEnabled(loaded, false, 'FIT'), true);
  for (const status of [null, { ...loaded, loading: true }, { ...loaded, canOpen: false, canFit: false }]) {
    assert.equal(commandEnabled(status, false, 'OPEN'), false);
    assert.equal((await queueCadCommand(() => assert.fail('disabled command reached IPC'), 'OPEN', status, false)).kind, 'failed');
  }
  assert.equal(commandEnabled(loaded, true, 'FIT'), false);
});

test('keyboard submits once on Enter without trapping Tab, Escape or IME composition', () => {
  let submitted = 0;
  let prevented = 0;
  const event = props => ({ preventDefault() { prevented++; }, ...props });
  for (const key of ['Tab', 'Escape', 'ArrowLeft', 'ArrowRight']) handleCommandKey(event({ key }), () => submitted++);
  handleCommandKey(event({ key: 'Enter', isComposing: true }), () => submitted++);
  handleCommandKey(event({ key: 'Enter', repeat: true }), () => submitted++);
  assert.equal(submitted, 0);
  assert.equal(prevented, 0);
  handleCommandKey(event({ key: 'Enter' }), () => submitted++);
  assert.equal(submitted, 1);
  assert.equal(prevented, 1);
});

test('the status stream is push-only: cad-command schedules no timer and reads no status', async () => {
  // The old bounded poll lived here. Its premise is now the opposite: the host
  // pushes typed frames (`cad/cad-events.ts`), and this module only admits
  // commands. A timer or a `cad_status` read reappearing here would bring the
  // poll back under another name.
  const source = await readModule('cad/cad-command.ts');
  assert.equal(source.includes('setTimeout'), false);
  assert.equal(source.includes('setInterval'), false);
  assert.equal(source.includes('cad_status'), false);
});

test('React command copy is narrow and only accepted input is cleared', async () => {
  const source = await readAppSource();
  assert.ok(source.includes("result.kind === 'accepted' && options.fromInput"));
  // The field's placeholder is catalog copy in both modes: the command prompt,
  // or the text step's own prompt (`text-tool.test.mjs` pins that one). The one
  // chooser is the shared controller, so both command bars word it the same way.
  assert.ok(source.includes("return textMode ? TEXT_PROMPT_KEY : 'command.placeholder';"));
  assert.ok(!source.includes("t('command.completed')"));
  assert.ok(!source.includes("t('command.prompt')"));
  assert.ok(!source.includes("t('status.scaffold')"));
  // Focusing the command line suspends the CAD pointer lane; blurring restores it.
  assert.ok(source.includes('shell.suspendPointer(true)'));
  assert.ok(source.includes('shell.suspendPointer(false)'));
});
