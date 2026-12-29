// Split out of `references.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  EXTERNALREFERENCESCLOSE_COMMAND, EXTERNALREFERENCES_COMMAND,
  isExternalReferencesCloseCommand, isResourcesCommand, isXrefPanelCommand,
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  REFERENCE_KIND_KEYS, REFERENCE_STATUS_KEYS, referenceHintKey,
  referenceReasonCode, referenceRows, referenceTone, RESOURCES_COMMAND, XREF_COMMAND,
} from '../src/references/references.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  detachXrefCommand, findReferenceRow, quoteXrefName, xrefDetachRefusalKey, xrefDetachTransition,
} from '../src/references/xref-detach.ts';
import {
  unloadXrefCommand, xrefUnloadRefusalKey, xrefUnloadTransition,
} from '../src/references/xref-unload.ts';
import { readCatalog, readModule, readSplitSource } from './helpers.ts';


const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const reference = (overrides = {}) => ({
  name: 'plan-base',
  path: 'C:\\projects\\base.dwg',
  resolvedPath: 'C:\\projects\\base.dwg',
  status: 'loaded',
  reason: null,
  overlay: false,
  depth: 0,
  ...overrides,
});

const status = overrides => ({ ...base, ...overrides });

test('an older host with no references block renders the empty state', () => {
  assert.deepEqual(referenceRows(status()), []);
  assert.deepEqual(referenceRows(null), []);
  const older = status();
  assert.equal(parseCadStatus(older), older);
});

test('a loaded reference exposes the real resolved path and no warning hint', () => {
  const rows = referenceRows(status({ references: [reference()] }));
  assert.equal(rows.length, 1);
  assert.equal(rows[0].name, 'plan-base');
  assert.equal(rows[0].path, 'C:\\projects\\base.dwg');
  assert.equal(rows[0].resolvedPath, 'C:\\projects\\base.dwg');
  assert.equal(rows[0].status, 'loaded');
  assert.equal(rows[0].statusKey, 'references.status.loaded');
  assert.equal(rows[0].tone, 'ok');
  assert.equal(rows[0].hintKey, null);
  assert.equal(rows[0].overlay, false);
  assert.equal(rows[0].kind, 'attached');
  assert.equal(rows[0].kindKey, 'references.kind.attached');
  assert.equal(rows[0].depth, 0);
  assert.equal(rows[0].size, null, 'the frozen wire carries no size; absent stays absent');
});

test('attachment kind and an optional host size come only from real wire fields', () => {
  const rows = referenceRows(status({
    references: [reference({ overlay: true, size: 4096 })],
  }));
  assert.equal(rows[0].kind, 'overlay');
  assert.equal(rows[0].kindKey, 'references.kind.overlay');
  assert.equal(rows[0].size, 4096);
  const absent = referenceRows(status({ references: [reference({ size: null })] }));
  assert.equal(absent[0].size, null);
});

test('a missing reference keeps the saved path and says it was not found', () => {
  const rows = referenceRows(status({
    references: [reference({
      status: 'missing', resolvedPath: null, reason: 'reference.missing: file not found', depth: 2,
    })],
  }));
  assert.equal(rows[0].path, 'C:\\projects\\base.dwg');
  assert.equal(rows[0].resolvedPath, null);
  assert.equal(rows[0].statusKey, 'references.status.missing');
  assert.equal(rows[0].tone, 'error');
  assert.equal(rows[0].hintKey, 'references.hint.missing');
  assert.equal(rows[0].reasonCode, 'reference.missing', 'only the stable code is shown');
});

test('a browser-unavailable reference explains the carrier limit, not a fake retry', () => {
  const rows = referenceRows(status({
    references: [reference({ status: 'browser-unavailable', resolvedPath: null, overlay: true })],
  }));
  assert.equal(rows[0].statusKey, 'references.status.browser_unavailable');
  assert.equal(rows[0].tone, 'error');
  assert.equal(rows[0].hintKey, 'references.hint.browser_unavailable');
  assert.equal(rows[0].overlay, true);
});

test('every closed state has a catalog badge key and a tone', () => {
  const states = [
    'loaded', 'missing', 'browser-unavailable', 'refused-path', 'unloaded', 'cycle',
    'depth-exceeded', 'skipped-overlay', 'unsupported',
  ];
  assert.deepEqual(Object.keys(REFERENCE_STATUS_KEYS).sort(), [...states].sort());
  for (const state of states) assert.match(REFERENCE_STATUS_KEYS[state], /^references\.status\./);
  assert.equal(referenceTone('loaded'), 'ok');
  assert.equal(referenceTone('cycle'), 'error');
  assert.equal(referenceTone('unloaded'), 'muted');
  assert.equal(referenceTone('unsupported'), 'muted');
  assert.equal(referenceHintKey('missing'), 'references.hint.missing');
  assert.equal(referenceHintKey('browser-unavailable'), 'references.hint.browser_unavailable');
  assert.equal(referenceHintKey('loaded'), null);
});

test('RESOURCES is one local selector, case-insensitive, and never a forwarded command', () => {
  assert.equal(RESOURCES_COMMAND, 'RESOURCES');
  assert.equal(isResourcesCommand('resources'), true);
  assert.equal(isResourcesCommand('  Resources '), true);
  assert.equal(isResourcesCommand('RESOURCES 2'), false);
  assert.equal(isResourcesCommand(''), false);
});

test('XREF and EXTERNALREFERENCES open the References panel; EXTERNALREFERENCESCLOSE closes it', async () => {
  assert.equal(XREF_COMMAND, 'XREF');
  assert.equal(EXTERNALREFERENCES_COMMAND, 'EXTERNALREFERENCES');
  assert.equal(EXTERNALREFERENCESCLOSE_COMMAND, 'EXTERNALREFERENCESCLOSE');
  assert.equal(isXrefPanelCommand('xref'), true);
  assert.equal(isXrefPanelCommand('  ExternalReferences '), true);
  assert.equal(isXrefPanelCommand('-XREF'), false, 'the dashed report stays on the router');
  assert.equal(isXrefPanelCommand('XREF 1'), false);
  assert.equal(isExternalReferencesCloseCommand('externalreferencesclose'), true);
  assert.equal(isExternalReferencesCloseCommand('EXTERNALREFERENCES'), false);

  assert.deepEqual(localSelectorFor('XREF', 'desktop'), { kind: 'resources' });
  assert.deepEqual(localSelectorFor('EXTERNALREFERENCES', 'mobile'), { kind: 'resources' });
  assert.deepEqual(localSelectorFor('EXTERNALREFERENCESCLOSE', 'desktop'), { kind: 'resourcesClose' });
  assert.equal(localSelectorFor('-XREF', 'desktop'), null, '-XREF never opens the panel');

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'resources': openResources(); break;"));
  assert.ok(selectors.includes("case 'resourcesClose': closeResources(); break;"));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('closeResources: () => setReferencesOpen(false)'));
  const gating = await readModule('commands/gating-local-chrome.ts');
  for (const id of ['XREF', 'EXTERNALREFERENCES', 'EXTERNALREFERENCESCLOSE']) {
    assert.ok(gating.includes(`'${id}'`), `${id} is chrome-local`);
  }
});

test('the References panel and the classic panel share the one referenceRows projection', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  assert.ok(panel.includes('const rows = referenceRows(shell.status);'));
  assert.ok(classic.includes('const rows = referenceRows(shell.status);'));
});

test('attach, detach, reload, unload, bind and change path are all live actions', async () => {
  assert.deepEqual(REFERENCE_ACTIONS.map(action => action.id), [
    'attach', 'detach', 'reload', 'unload', 'bind', 'change_path',
  ]);
  const detach = REFERENCE_ACTIONS.find(action => action.id === 'detach');
  assert.ok(detach, 'detach is declared');
  assert.equal(detach.refusalKey, null, 'detach has no disabled refusal');
  const reload = REFERENCE_ACTIONS.find(action => action.id === 'reload');
  assert.ok(reload, 'reload is declared');
  assert.equal(reload.refusalKey, null, 'reload has no disabled refusal');
  const unload = REFERENCE_ACTIONS.find(action => action.id === 'unload');
  assert.ok(unload, 'unload is declared');
  assert.equal(unload.refusalKey, null, 'unload has no disabled refusal');
  const changePath = REFERENCE_ACTIONS.find(action => action.id === 'change_path');
  assert.ok(changePath, 'change path is declared');
  assert.equal(changePath.refusalKey, null, 'change path has no disabled refusal');
  const attach = REFERENCE_ACTIONS.find(action => action.id === 'attach');
  assert.ok(attach, 'attach is declared');
  assert.equal(attach.refusalKey, null, 'attach is a live action through its dialog');
  const bind = REFERENCE_ACTIONS.find(action => action.id === 'bind');
  assert.ok(bind, 'bind is declared');
  assert.equal(bind.refusalKey, null, 'bind is a live action through its dialog');
  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), [],
    'no References footer action stays disabled');
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), [],
    'no classic footer action stays disabled');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const catalog of [en, zh]) {
    assert.equal(typeof catalog['references.actions.note'], 'string');
    for (const key of [
      'references.label.kind', 'references.label.status', 'references.label.size',
      'references.kind.attached', 'references.kind.overlay',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
    }
  }
  assert.match(en['references.actions.note'], /Detach/i);
  assert.match(en['references.actions.note'], /Reload/i);
  assert.match(en['references.actions.note'], /Unload/i);
  assert.match(en['references.actions.note'], /-XREF BIND "<name>"/);
  assert.match(en['references.actions.note'], /SCALE sx sy sz/);
  assert.match(en['references.actions.note'], /INSERT x y \[z\]/);
  assert.match(en['references.actions.note'], /-XREF DETACH/);
  assert.match(en['references.actions.note'], /-XREF RELOAD/);
  assert.match(en['references.actions.note'], /-XREF UNLOAD/);
  assert.match(zh['references.actions.note'], /拆离/);
  assert.match(zh['references.actions.note'], /重载/);
  assert.match(zh['references.actions.note'], /卸载/);
  assert.match(zh['references.actions.note'], /绑定/);
  assert.match(zh['references.actions.note'], /-XREF BIND "<name>"/);
  assert.match(zh['references.actions.note'], /SCALE sx sy sz/);
  assert.match(zh['references.actions.note'], /INSERT x y \[z\]/);
  assert.match(zh['references.actions.note'], /-XREF RELOAD/);
  assert.match(zh['references.actions.note'], /-XREF UNLOAD/);
  for (const locale of ['en', 'zh-CN']) {
    const catalog = locale === 'en' ? en : zh;
    assert.equal(catalog['references.refusal.change_path'], undefined,
      `${locale} no longer claims change path is unavailable`);
    assert.equal(catalog['classicxref.refusal.change_path'], undefined,
      `${locale} no longer claims classic change path is unavailable`);
    assert.equal(catalog['classicxref.action.change_path'], undefined,
      `${locale} no longer keeps the classic-only change-path label`);
    assert.equal(catalog['references.refusal.detach'], undefined,
      `${locale} no longer claims detach is unavailable`);
    assert.equal(catalog['classicxref.refusal.detach'], undefined,
      `${locale} no longer claims classic detach is unavailable`);
    assert.equal(catalog['references.refusal.unload'], undefined,
      `${locale} no longer claims unload is unavailable`);
    assert.equal(catalog['classicxref.refusal.unload'], undefined,
      `${locale} no longer claims classic unload is unavailable`);
    assert.equal(catalog['classicxref.action.unload'], undefined,
      `${locale} no longer keeps the classic-only unload label`);
    assert.equal(catalog['references.refusal.reload'], undefined,
      `${locale} no longer claims reload is unavailable`);
    assert.equal(catalog['classicxref.refusal.reload'], undefined,
      `${locale} no longer claims classic reload is unavailable`);
    assert.equal(catalog['classicxref.action.reload'], undefined,
      `${locale} no longer keeps the classic-only reload label`);
    assert.equal(catalog['references.refusal.attach'], undefined,
      `${locale} no longer claims attach is unavailable`);
    assert.equal(catalog['classicxref.refusal.attach'], undefined,
      `${locale} no longer claims classic attach is unavailable`);
    assert.equal(catalog['classicxref.action.attach'], undefined,
      `${locale} no longer keeps the classic-only attach label`);
    assert.equal(typeof catalog['references.action.attach'], 'string');
    assert.equal(catalog['references.refusal.bind'], undefined,
      `${locale} no longer keeps the retired bind refusal key`);
    assert.equal(catalog['classicxref.refusal.bind'], undefined,
      `${locale} no longer keeps the retired classic bind refusal key`);
    assert.equal(catalog['classicxref.action.bind'], undefined,
      `${locale} no longer keeps the classic-only bind label`);
    assert.doesNotMatch(catalog['references.actions.note'], /autocad|2024/i);
    assert.doesNotMatch(catalog['classicxref.refusal.note'], /autocad|2024/i);
  }
  for (const modulePath of [
    'references/references.ts', 'components/ReferencesPanel.tsx', 'components/ClassicXrefPanel.tsx',
  ]) {
    const text = await readModule(modulePath);
    assert.equal(text.includes('unload_unsupported'), false,
      `${modulePath} no longer references the removed classicxref.unload_unsupported code`);
    assert.equal(text.includes('reload_unsupported'), false,
      `${modulePath} no longer references the removed classicxref.reload_unsupported code`);
    assert.equal(text.includes('change_path_unsupported'), false,
      `${modulePath} no longer references the removed classicxref.change_path_unsupported code`);
    assert.equal(text.includes('attach_unsupported'), false,
      `${modulePath} no longer references the removed classicxref.attach_unsupported code`);
    assert.equal(text.includes('references.refusal.attach'), false,
      `${modulePath} no longer references the removed references.refusal.attach key`);
    assert.equal(text.includes('references.refusal.bind'), false,
      `${modulePath} no longer references the removed references.refusal.bind key`);
    assert.equal(text.includes('classicxref.refusal.bind'), false,
      `${modulePath} no longer references the removed classicxref.refusal.bind key`);
    assert.equal(text.includes('classicxref.bind_unsupported'), false,
      `${modulePath} no longer references the removed classicxref.bind_unsupported code`);
    assert.equal(text.includes('no write API'), false,
      `${modulePath} no longer says the panel has no write API`);
  }
  assert.equal(
    CLASSIC_XREF_DISABLED_ACTIONS.some(action => action.code === 'classicxref.unload_unsupported'),
    false,
    'the host no longer emits classicxref.unload_unsupported',
  );
  assert.equal(
    CLASSIC_XREF_DISABLED_ACTIONS.some(action => action.code === 'classicxref.reload_unsupported'),
    false,
    'the host no longer emits classicxref.reload_unsupported',
  );
  assert.equal(
    CLASSIC_XREF_DISABLED_ACTIONS.some(action => action.code === 'classicxref.change_path_unsupported'),
    false,
    'the host no longer emits classicxref.change_path_unsupported',
  );
  assert.deepEqual(Object.keys(REFERENCE_KIND_KEYS).sort(), ['attached', 'overlay']);
});

test('the XREF command copy describes the real panel and the removed contradiction', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['draw.kind.externalreferences.hint'], /References panel/i);
  assert.match(en['draw.kind.externalreferences.hint'], /RESOURCES/);
  assert.match(en['draw.kind.externalreferences.hint'], /-XREF BIND "<name>"/);
  assert.doesNotMatch(en['draw.kind.externalreferences.hint'], /Bind.*disabled/i);
  assert.doesNotMatch(en['draw.kind.externalreferences.hint'], /no write API/i);
  assert.match(en['draw.kind.externalreferences.hint'], /-XREF RELOAD/);
  assert.match(en['draw.kind.externalreferences.hint'], /-XREF UNLOAD/);
  assert.match(en['draw.kind.externalreferences.hint'], /-XREF PATH/);
  assert.doesNotMatch(en['draw.kind.externalreferences.hint'], /no External References palette/i);
  assert.match(en['draw.kind.externalreferencesclose.hint'], /closes the References panel/i);
  assert.match(zh['draw.kind.externalreferences.hint'], /外部引用面板/);
  assert.match(zh['draw.kind.externalreferences.hint'], /-XREF BIND "<name>"/);
  assert.doesNotMatch(zh['draw.kind.externalreferences.hint'], /绑定.*禁用/);
  assert.doesNotMatch(zh['draw.kind.externalreferences.hint'], /写 API/);
  assert.doesNotMatch(zh['draw.kind.externalreferences.hint'], /本构建没有外部参照选项板/);
  for (const key of [
    'draw.kind.xref.hint', 'draw.kind.dashxref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.externalreferencesclose.hint', 'draw.kind.classicxref.hint',
  ]) {
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of ['draw.kind.xref.hint', 'draw.kind.classicxref.hint']) {
    assert.match(en[key], /-XREF DETACH/);
    assert.match(en[key], /-XREF RELOAD/);
    assert.match(en[key], /-XREF UNLOAD/);
    assert.match(en[key], /-XREF PATH/);
    assert.match(en[key], /-XREF BIND/);
    assert.match(zh[key], /-XREF DETACH/);
    assert.match(zh[key], /-XREF RELOAD/);
    assert.match(zh[key], /-XREF UNLOAD/);
    assert.match(zh[key], /-XREF PATH/);
    assert.match(zh[key], /-XREF BIND/);
  }
  const rust = await readSplitSource(new URL('../../../crates/cad-app/src/app_extended_attrs5.rs', import.meta.url));
  assert.equal(rust.includes('palette' + '_not_implemented'), false,
    'the host no longer emits the contradictory palette diagnostic');
});

test('malformed reference rows are rejected instead of coerced', () => {
  const bad = [
    { references: {} },
    { references: [{ ...reference(), name: 3 }] },
    { references: [{ ...reference(), path: null }] },
    { references: [{ ...reference(), resolvedPath: 7 }] },
    { references: [{ ...reference(), status: 'broken' }] },
    { references: [{ ...reference(), reason: 9 }] },
    { references: [{ ...reference(), overlay: 'true' }] },
    { references: [{ ...reference(), depth: -1 }] },
    { references: [{ ...reference(), depth: 1.5 }] },
    { references: [{ ...reference(), size: 'big' }] },
    { references: [{ ...reference(), size: -1 }] },
    { references: [{ ...reference(), size: 1.5 }] },
  ];
  for (const block of bad) {
    assert.throws(() => parseCadStatus(status(block)), /CAD_STATUS_INVALID/, JSON.stringify(block));
  }
  // Null reason/resolved path are real wire values, not malformed ones.
  const good = status({ references: [reference({ status: 'unloaded', resolvedPath: null, reason: null })] });
  assert.equal(parseCadStatus(good), good);
  const sized = status({ references: [reference({ size: 128 })] });
  assert.equal(parseCadStatus(sized), sized);
  const nullSize = status({ references: [reference({ size: null })] });
  assert.equal(parseCadStatus(nullSize), nullSize);
});

test('the panel renders the shared rows and wires every live action', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  assert.ok(panel.includes('const rows = referenceRows(shell.status);'));
  assert.ok(panel.includes("t('resources.references.none')"), 'the empty state reuses the existing key');
  assert.ok(panel.includes('t(row.statusKey)'));
  assert.ok(panel.includes('t(row.hintKey)'));
  assert.ok(panel.includes('references__reason'), 'the stable reason code is visible');
  assert.ok(panel.includes('references__badge'));
  assert.ok(panel.includes("t('references.label.kind')"));
  assert.ok(panel.includes("t('references.label.size')"));
  assert.ok(panel.includes('row.size === null'), 'missing size stays absent');
  assert.equal(panel.includes('REFERENCE_DISABLED_ACTIONS.map'), false,
    'no disabled footer placeholder list is rendered');
  assert.equal(panel.includes('REFERENCE_ACTIONS.map'), false,
    'Detach is not a disabled footer button');
  assert.ok(panel.includes('disabled={bindRefusalKey !== null}'),
    'Bind row eligibility disables only the inapplicable rows');
  assert.ok(panel.includes('xrefBindRefusalKey'), 'Bind row eligibility is explicit');
  assert.ok(panel.includes('useXrefBind'), 'Bind uses the shared controller');
  assert.ok(panel.includes('XrefBindDialog'), 'Bind confirmation is dialog-backed');
  assert.ok(panel.includes('bind.requestBind(row)'), 'a row asks for Bind confirmation');
  assert.ok(panel.includes('useXrefDetach'), 'Detach uses the shared controller');
  assert.ok(panel.includes('XrefDetachDialog'), 'confirmation is dialog-backed');
  assert.ok(panel.includes('xrefDetachRefusalKey'), 'row eligibility is explicit');
  assert.ok(panel.includes('detach.requestDetach(row)'), 'a row asks for Detach confirmation');
  assert.ok(panel.includes('useXrefReload'), 'Reload uses the shared controller');
  assert.ok(panel.includes('XrefReloadDialog'), 'Reload confirmation is dialog-backed');
  assert.ok(panel.includes('xrefReloadRefusalKey'), 'Reload row eligibility is explicit');
  assert.ok(panel.includes('reload.requestReload(row)'), 'a row asks for Reload confirmation');
  assert.ok(panel.includes('useXrefUnload'), 'Unload uses the shared controller');
  assert.ok(panel.includes('XrefUnloadDialog'), 'Unload confirmation is dialog-backed');
  assert.ok(panel.includes('xrefUnloadRefusalKey'), 'Unload row eligibility is explicit');
  assert.ok(panel.includes('unload.requestUnload(row)'), 'a row asks for Unload confirmation');
  assert.ok(panel.includes('useXrefChangePath'), 'Change Path uses the shared controller');
  assert.ok(panel.includes('XrefChangePathDialog'), 'Change Path confirmation is dialog-backed');
  assert.ok(panel.includes('xrefChangePathRefusalKey'), 'Change Path row eligibility is explicit');
  assert.ok(panel.includes('changePath.requestChangePath(row)'), 'a row asks for Change Path confirmation');
  assert.ok(panel.includes('useXrefAttach'), 'Attach uses the shared controller');
  assert.ok(panel.includes('XrefAttachDialog'), 'Attach is dialog-backed');
  assert.ok(panel.includes('xrefAttachRefusalKey'), 'Attach availability is explicit');
  assert.ok(panel.includes('attach.requestAttach'), 'the Attach button opens the dialog');
  assert.equal(panel.includes('invoke('), false, 'a disabled action dispatches nothing');
  assert.equal(panel.includes("t('references.action.reload')"), true, 'Reload labels its row button');
  assert.equal(panel.includes('LOCATE'), false, 'no invented locate action');

  const app = await readModule('App.tsx');
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('if (isResourcesCommand(text) || isXrefPanelCommand(text))'),
    'RESOURCES and the XREF panel words are chrome-local selectors');
  assert.ok(app.includes('openResources: () => setReferencesOpen(true)'), 'it opens the panel');
  const drawer = await readModule('components/MobileRibbonDrawer.tsx');
  assert.ok(drawer.includes('shell.setReferencesOpen(true)'), 'the compact layout reaches the same panel');
});

test('Detach is offered only for a top-level named row with an open drawing and no busy command', () => {
  const rows = referenceRows(status({
    documentLabel: 'plan.dwg',
    references: [
      reference(),
      reference({ name: 'nested-detail', depth: 1 }),
      reference({ name: 'overlay-site', overlay: true }),
      reference({ name: 'bad"name' }),
    ],
  }));
  assert.equal(rows.length, 4);
  assert.equal(xrefDetachRefusalKey(rows[0], { documentOpen: true }), null);
  assert.equal(xrefDetachRefusalKey(rows[0], { documentOpen: false }),
    'references.detach.refusal.no_document');
  assert.equal(xrefDetachRefusalKey(rows[0], { documentOpen: true, busy: true }),
    'references.detach.refusal.busy');
  assert.equal(xrefDetachRefusalKey(rows[1], { documentOpen: true }),
    'references.detach.refusal.nested', 'nested references are detached via their parent');
  assert.equal(xrefDetachRefusalKey(rows[2], { documentOpen: true }), null,
    'an overlay is still an attachment and can be detached');
  assert.equal(xrefDetachRefusalKey(rows[3], { documentOpen: true }),
    'references.detach.refusal.invalid_name');
  assert.equal(findReferenceRow(status({ references: [reference()] }), 'plan-base')?.name, 'plan-base');
  assert.equal(findReferenceRow(status({ references: [] }), 'plan-base'), null);
});

test('Unload is offered only for a loaded direct named row with an open drawing and no busy command', () => {
  const rows = referenceRows(status({
    documentLabel: 'plan.dwg',
    references: [
      reference(),
      reference({ name: 'overlay-site', overlay: true }),
      reference({ name: 'nested-detail', depth: 1 }),
      reference({ name: 'already-unloaded', status: 'unloaded', resolvedPath: null }),
      reference({ name: 'not-found', status: 'missing', resolvedPath: null }),
      reference({ name: 'bad"name' }),
    ],
  }));
  assert.equal(rows.length, 6);
  assert.equal(xrefUnloadRefusalKey(rows[0], { documentOpen: true }), null);
  assert.equal(xrefUnloadRefusalKey(rows[0], { documentOpen: false }),
    'references.unload.refusal.no_document');
  assert.equal(xrefUnloadRefusalKey(rows[0], { documentOpen: true, busy: true }),
    'references.unload.refusal.busy');
  assert.equal(xrefUnloadRefusalKey(rows[1], { documentOpen: true }), null,
    'a loaded overlay is a direct reference and can be unloaded');
  assert.equal(xrefUnloadRefusalKey(rows[2], { documentOpen: true }),
    'references.unload.refusal.nested', 'nested references are unloaded via their parent');
  assert.equal(xrefUnloadRefusalKey(rows[3], { documentOpen: true }),
    'references.unload.refusal.not_loaded', 'an already unloaded row stays disabled');
  assert.equal(xrefUnloadRefusalKey(rows[4], { documentOpen: true }),
    'references.unload.refusal.not_loaded', 'a missing row is not loaded content');
  assert.equal(xrefUnloadRefusalKey(rows[5], { documentOpen: true }),
    'references.unload.refusal.invalid_name');
});

test('Detach builds the exact quoted -XREF DETACH host command', () => {
  assert.equal(quoteXrefName('plan-base'), '"plan-base"');
  assert.equal(detachXrefCommand('plan-base'), '-XREF DETACH "plan-base"');
  assert.equal(detachXrefCommand('Base Plan'), '-XREF DETACH "Base Plan"');
  assert.equal(detachXrefCommand(''), null);
  assert.equal(detachXrefCommand('bad"name'), null);
  assert.equal(detachXrefCommand('bad\nname'), null);
});
export { base, reference, status };
