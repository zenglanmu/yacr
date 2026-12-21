// Contract tests for the external-references surface: the `RESOURCES`
// selector, the `cad_status.references` projection and the strict payload
// validation. No screenshot and no invented host action.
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
import { readCatalog, readModule } from './helpers.ts';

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
  const rust = await readFile(
    new URL('../../../crates/cad-app/src/app_extended_attrs5.rs', import.meta.url),
    'utf8',
  );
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

test('Unload builds the exact quoted -XREF UNLOAD host command', () => {
  assert.equal(unloadXrefCommand('plan-base'), '-XREF UNLOAD "plan-base"');
  assert.equal(unloadXrefCommand('Base Plan'), '-XREF UNLOAD "Base Plan"');
  assert.equal(unloadXrefCommand(''), null);
  assert.equal(unloadXrefCommand('bad"name'), null);
  assert.equal(unloadXrefCommand('bad\nname'), null);
});

test('-XREF admits DETACH with quote-aware names and preserves the typed name spelling', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('DETACH "plan-base"'), true);
  assert.equal(spec.parse('detach "Base Plan" "Other"'), true);
  assert.equal(spec.parse('D "plan-base"'), true, 'the host accepts the D abbreviation');
  assert.equal(spec.parse('DETACH "Base Plan" DETACH'), true, 'names are data, not keywords');
  assert.equal(spec.parse('DETACH'), false, 'DETACH needs at least one name');
  assert.equal(spec.parse('DETACH ""'), false, 'empty names are refused');
  assert.equal(spec.parse('DETACH " "'), false, 'whitespace-only names are refused by the host');
  assert.equal(spec.parse('DETACH "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('ATTACH "plan-base"'), false, 'ATTACH needs both a name and a path');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref DETACH "Base Plan" ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), '-XREF DETACH "Base Plan"',
    'the selector is upper-cased but the reference name keeps its typed case');
  const lowercaseKeyword = '-XREF detach "Base Plan"';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    '-XREF detach "Base Plan"',
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
});

test('-XREF admits UNLOAD and U with quote-aware names and preserves the typed tail', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('UNLOAD "plan-base"'), true);
  assert.equal(spec.parse('unload "Base Plan" "Other"'), true);
  assert.equal(spec.parse('U "plan-base"'), true, 'the host accepts the U abbreviation');
  assert.equal(spec.parse('UNLOAD "Base Plan" UNLOAD'), true, 'names are data, not keywords');
  assert.equal(spec.parse('unload "plan-base"'), true, 'the keyword is case-insensitive');
  assert.equal(spec.parse('UNLOAD'), false, 'UNLOAD needs at least one name');
  assert.equal(spec.parse('U'), false, 'the abbreviation still needs a name');
  assert.equal(spec.parse('UNLOAD ""'), false, 'empty names are refused');
  assert.equal(spec.parse('UNLOAD " "'), false, 'whitespace-only names are refused by the host');
  assert.equal(spec.parse('UNLOAD "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('UNLOAD "bad\nname"'), false, 'control characters are refused');
  assert.equal(spec.parse('UPLOAD "plan-base"'), false, 'other options stay outside this grammar');
  assert.equal(spec.parse('DETACH "plan-base"'), true, 'DETACH stays admitted');
  assert.equal(spec.parse('D "plan-base"'), true, 'the D abbreviation stays admitted');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref UNLOAD "Base Plan" ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), '-XREF UNLOAD "Base Plan"',
    'the selector is upper-cased but the reference name keeps its typed case');
  const lowercaseKeyword = '-XREF unload "Base Plan"';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    '-XREF unload "Base Plan"',
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
  const abbreviation = '-xref u "base plan"';
  assert.equal(
    commandTextForHost(splitCommandText(abbreviation), abbreviation),
    '-XREF u "base plan"',
    'the U abbreviation and the name spelling are kept in the tail',
  );
});

test('a failed Detach keeps the row and shows the host words; success requires refreshed host rows', () => {
  const withRow = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = { status: withRow, statusError: '', commandResult: null };
  const accepted = { kind: 'accepted', command: '-XREF DETACH "plan-base"' };
  const refreshed = status({ documentLabel: 'plan.dwg', references: [] });

  assert.deepEqual(
    xrefDetachTransition({ targetName: 'plan-base', baseline, status: withRow, commandResult: accepted }),
    { kind: 'wait' },
    'an accepted queue entry is not completion while the host still lists the row',
  );
  assert.deepEqual(
    xrefDetachTransition({ targetName: 'plan-base', baseline, status: refreshed, commandResult: accepted }),
    { kind: 'succeeded' },
    'the row disappears only after the host status re-reads references',
  );
  assert.equal(referenceRows(refreshed).length, 0, 'the panel renders the refreshed host rows');

  const hostError = 'xref.detach_locked: reference plan-base is locked';
  const failedStatus = status({
    documentLabel: 'plan.dwg',
    references: [reference()],
    error: hostError,
  });
  assert.deepEqual(
    xrefDetachTransition({
      targetName: 'plan-base',
      baseline,
      status: failedStatus,
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  assert.equal(referenceRows(failedStatus).some(row => row.name === 'plan-base'), true,
    'failure leaves the host row in place; nothing is deleted locally');

  const commandFailure = {
    kind: 'failed',
    command: '-XREF DETACH "plan-base"',
    error: 'unsupported-runtime: xref-detach',
  };
  assert.deepEqual(
    xrefDetachTransition({
      targetName: 'plan-base',
      baseline,
      status: withRow,
      commandResult: commandFailure,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'unsupported-runtime: xref-detach' } },
  );
  assert.deepEqual(
    xrefDetachTransition({
      targetName: 'plan-base',
      baseline,
      status: withRow,
      commandResult: { kind: 'unsupported', command: '-XREF DETACH "plan-base"', reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local',
        key: 'command.unsupported',
        params: { command: '-XREF DETACH "plan-base"' },
      },
    },
  );
});

test('a failed Unload keeps the row and shows the host words; success requires the host row to become unloaded', () => {
  const withRow = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = { status: withRow, statusError: '', commandResult: null };
  const accepted = { kind: 'accepted', command: '-XREF UNLOAD "plan-base"' };
  const unloaded = status({
    documentLabel: 'plan.dwg',
    references: [reference({ status: 'unloaded', resolvedPath: null })],
  });

  assert.deepEqual(
    xrefUnloadTransition({ targetName: 'plan-base', baseline, status: withRow, commandResult: accepted }),
    { kind: 'wait' },
    'an accepted queue entry is not completion while the host row is still loaded',
  );
  assert.deepEqual(
    xrefUnloadTransition({ targetName: 'plan-base', baseline, status: unloaded, commandResult: accepted }),
    { kind: 'succeeded' },
    'the row status becoming unloaded is the unload success signal',
  );
  const refreshedRows = referenceRows(unloaded);
  assert.equal(refreshedRows.length, 1, 'unload keeps the reference row');
  assert.equal(refreshedRows[0].name, 'plan-base');
  assert.equal(refreshedRows[0].status, 'unloaded');
  assert.equal(refreshedRows[0].statusKey, 'references.status.unloaded');
  assert.equal(refreshedRows[0].tone, 'muted');

  const vanished = status({ documentLabel: 'plan.dwg', references: [] });
  assert.deepEqual(
    xrefUnloadTransition({ targetName: 'plan-base', baseline, status: vanished, commandResult: accepted }),
    { kind: 'wait' },
    'a disappearing row is not unload success; the host keeps the row',
  );

  const hostError = 'xref.unload_locked: external reference plan-base is locked';
  const failedStatus = status({
    documentLabel: 'plan.dwg',
    references: [reference()],
    error: hostError,
  });
  assert.deepEqual(
    xrefUnloadTransition({
      targetName: 'plan-base',
      baseline,
      status: failedStatus,
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  assert.equal(referenceRows(failedStatus).some(row => row.name === 'plan-base' && row.status === 'loaded'),
    true, 'failure leaves the host row in place and loaded; nothing is changed locally');

  const alreadyError = 'xref.unload_already: external reference plan-base is already unloaded; nothing was changed';
  assert.deepEqual(
    xrefUnloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withRow,
      commandResult: { kind: 'failed', command: '-XREF UNLOAD "plan-base"', error: alreadyError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: alreadyError } },
    'a host command failure keeps the host words',
  );
  assert.deepEqual(
    xrefUnloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withRow,
      commandResult: { kind: 'unsupported', command: '-XREF UNLOAD "plan-base"', reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local',
        key: 'command.unsupported',
        params: { command: '-XREF UNLOAD "plan-base"' },
      },
    },
  );
  assert.deepEqual(
    xrefUnloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withRow,
      commandResult: { kind: 'blocked', command: '-XREF UNLOAD "plan-base"', messageKey: 'plugin.veto' },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local',
        key: 'plugin.veto',
        params: { command: '-XREF UNLOAD "plan-base"' },
      },
    },
  );
});

test('both panels share the confirmation, the command funnel and the host-row refresh', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const hook = await readModule('references/use-xref-detach.ts');
  const dialog = await readModule('references/XrefDetachDialog.tsx');
  const reloadHook = await readModule('references/use-xref-reload.ts');
  const reloadDialog = await readModule('references/XrefReloadDialog.tsx');
  const unloadHook = await readModule('references/use-xref-unload.ts');
  const unloadDialog = await readModule('references/XrefUnloadDialog.tsx');
  const changePathHook = await readModule('references/use-xref-change-path.ts');
  const changePathDialog = await readModule('references/XrefChangePathDialog.tsx');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefDetach'));
    assert.ok(text.includes('XrefDetachDialog'));
    assert.ok(text.includes('xrefDetachRefusalKey'));
    assert.ok(text.includes('useXrefReload'));
    assert.ok(text.includes('XrefReloadDialog'));
    assert.ok(text.includes('xrefReloadRefusalKey'));
    assert.ok(text.includes('reload.requestReload(row)'));
    assert.ok(text.includes('useXrefUnload'));
    assert.ok(text.includes('XrefUnloadDialog'));
    assert.ok(text.includes('xrefUnloadRefusalKey'));
    assert.ok(text.includes('unload.requestUnload(row)'));
    assert.ok(text.includes('useXrefChangePath'));
    assert.ok(text.includes('XrefChangePathDialog'));
    assert.ok(text.includes('xrefChangePathRefusalKey'));
    assert.ok(text.includes('changePath.requestChangePath(row)'));
    assert.ok(text.includes('useXrefAttach'));
    assert.ok(text.includes('XrefAttachDialog'));
    assert.ok(text.includes('xrefAttachRefusalKey'));
    assert.ok(text.includes('attach.requestAttach'));
    assert.ok(text.includes('attach.busy'));
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
  }
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('detachXrefCommand'));
  assert.ok(hook.includes('xrefDetachTransition'));
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.ok(unloadHook.includes('shell.submitCommand(command)'),
    'the one command funnel sends the unload line');
  assert.ok(unloadHook.includes('unloadXrefCommand'));
  assert.ok(unloadHook.includes('xrefUnloadTransition'));
  assert.equal(unloadHook.includes('setStatus'), false,
    'the chrome never writes its own unload host rows');
  assert.ok(reloadHook.includes('shell.submitCommand(command)'),
    'the one command funnel sends the reload line');
  assert.ok(reloadHook.includes('reloadXrefCommand'));
  assert.ok(reloadHook.includes('xrefReloadTransition'));
  assert.equal(reloadHook.includes('setStatus'), false,
    'the chrome never writes its own reload host rows');
  assert.ok(changePathHook.includes('shell.submitCommand(command)'),
    'the one command funnel sends the change-path line');
  assert.ok(changePathHook.includes('changePathXrefCommand'));
  assert.ok(changePathHook.includes('xrefChangePathTransition'));
  assert.equal(changePathHook.includes('setStatus'), false,
    'the chrome never writes its own change-path host rows');
  assert.ok(dialog.includes("t('references.detach.confirm', { name })"));
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.ok(unloadDialog.includes("t('references.unload.confirm', { name })"));
  assert.ok(unloadDialog.includes('useConfirmDialogFocus'));
  assert.ok(unloadDialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is in the unload dialog');
  assert.ok(reloadDialog.includes("t('references.reload.confirm', { name })"));
  assert.ok(reloadDialog.includes('useConfirmDialogFocus'));
  assert.ok(reloadDialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is in the reload dialog');
  assert.ok(changePathDialog.includes("t('references.change_path.confirm', { name })"));
  assert.ok(changePathDialog.includes('useConfirmDialogFocus'));
  assert.ok(changePathDialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is in the change-path dialog');
  assert.equal(classic.includes('CLASSIC_XREF_DISABLED_ACTIONS.map'), false,
    'the classic panel no longer renders a disabled placeholder list');
  assert.ok(classic.includes('useXrefBind'), 'the classic panel uses the shared Bind controller');
  assert.ok(classic.includes('XrefBindDialog'), 'the classic panel opens the Bind dialog');
  assert.ok(classic.includes('bind.closeBind'), 'Escape closes the Bind confirmation before the panel');
  assert.ok(classic.includes('panelClose'), 'Escape closes the confirmation before the panel');
  assert.equal(classic.includes('classicxref.detach_unsupported'), false,
    'the classic panel no longer claims Detach is unsupported');
  assert.equal(classic.includes('unload_unsupported'), false,
    'the classic panel no longer claims Unload is unsupported');
  assert.equal(classic.includes('reload_unsupported'), false,
    'the classic panel no longer claims Reload is unsupported');
  assert.ok(classic.includes('reload.closeReload'),
    'Escape closes the reload confirmation before the panel');
  assert.equal(classic.includes('change_path_unsupported'), false,
    'the classic panel no longer claims Change Path is unsupported');
  assert.ok(classic.includes('changePath.closeChangePath'),
    'Escape closes the change-path confirmation before the panel');
  assert.ok(classic.includes('attach.closeAttach'),
    'Escape closes the attach dialog before the panel');
});

test('Detach dialog copy explains the cascade and shared layers in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.detach.title', 'references.detach.confirm', 'references.detach.command_label',
    'references.detach.submitting', 'references.detach.submitting_button',
    'references.detach.success', 'references.detach.retry', 'references.detach.confirm_button',
    'references.detach.cancel', 'references.detach.close', 'references.action.detach_name',
    'references.detach.refusal.no_document', 'references.detach.refusal.busy',
    'references.detach.refusal.nested', 'references.detach.refusal.invalid_name',
    'references.detach.refusal.missing_row',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  assert.match(en['references.detach.confirm'], /\{name\}/);
  assert.match(zh['references.detach.confirm'], /\{name\}/);
  assert.match(en['references.detach.confirm'], /instances/i);
  assert.match(en['references.detach.confirm'], /block definition/i);
  assert.match(en['references.detach.confirm'], /layer/i);
  assert.match(en['references.detach.confirm'], /shared/i);
  assert.match(en['references.detach.confirm'], /kept/i);
  assert.match(zh['references.detach.confirm'], /实例/);
  assert.match(zh['references.detach.confirm'], /块定义/);
  assert.match(zh['references.detach.confirm'], /图层/);
  assert.match(zh['references.detach.confirm'], /共享/);
  assert.match(zh['references.detach.confirm'], /保留/);
  assert.match(en['references.detach.success'], /\{name\}/);
  assert.match(zh['references.detach.success'], /\{name\}/);
  assert.match(en['classicxref.subtitle'], /Detach/i);
  assert.match(zh['classicxref.subtitle'], /拆离/);
  assert.match(zh['classicxref.subtitle'], /卸载/);
  assert.match(en['classicxref.subtitle'], /Unload/i);
  assert.match(en['classicxref.subtitle'], /Reload/i);
  assert.match(zh['classicxref.subtitle'], /重载/);
});

test('Unload dialog copy explains the kept row/blocks/layers, hidden instances and undo in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.unload.title', 'references.unload.confirm', 'references.unload.command_label',
    'references.unload.submitting', 'references.unload.submitting_button',
    'references.unload.success', 'references.unload.retry', 'references.unload.confirm_button',
    'references.unload.cancel', 'references.unload.close', 'references.action.unload_name',
    'references.unload.refusal.no_document', 'references.unload.refusal.busy',
    'references.unload.refusal.nested', 'references.unload.refusal.not_loaded',
    'references.unload.refusal.invalid_name', 'references.unload.refusal.missing_row',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  assert.match(en['references.unload.confirm'], /\{name\}/);
  assert.match(zh['references.unload.confirm'], /\{name\}/);
  assert.match(en['references.unload.confirm'], /row/i);
  assert.match(en['references.unload.confirm'], /block definitions?/i);
  assert.match(en['references.unload.confirm'], /layers?/i);
  assert.match(en['references.unload.confirm'], /keeps/i);
  assert.match(en['references.unload.confirm'], /hides/i);
  assert.match(en['references.unload.confirm'], /instances/i);
  assert.match(en['references.unload.confirm'], /undo/i);
  assert.match(en['references.unload.confirm'], /restores/i);
  assert.match(zh['references.unload.confirm'], /保留/);
  assert.match(zh['references.unload.confirm'], /行/);
  assert.match(zh['references.unload.confirm'], /块定义/);
  assert.match(zh['references.unload.confirm'], /图层/);
  assert.match(zh['references.unload.confirm'], /隐藏/);
  assert.match(zh['references.unload.confirm'], /实例/);
  assert.match(zh['references.unload.confirm'], /撤销/);
  assert.match(zh['references.unload.confirm'], /恢复/);
  assert.match(en['references.unload.success'], /\{name\}/);
  assert.match(zh['references.unload.success'], /\{name\}/);
  assert.match(en['references.unload.submitting'], /\{name\}/);
  assert.match(zh['references.unload.submitting'], /\{name\}/);
  assert.match(en['references.action.unload_name'], /\{name\}/);
  assert.match(zh['references.action.unload_name'], /\{name\}/);
  assert.match(en['classicxref.refusal.note'], /-XREF UNLOAD/);
  assert.match(zh['classicxref.refusal.note'], /-XREF UNLOAD/);
  assert.match(en['classicxref.refusal.note'], /-XREF RELOAD/);
  assert.match(zh['classicxref.refusal.note'], /-XREF RELOAD/);
});

test('the browser limitation copy is grounded and mentions the desktop app', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['references.hint.browser_unavailable'], /browser/i);
  assert.match(en['references.hint.browser_unavailable'], /desktop/i);
  assert.match(zh['references.hint.browser_unavailable'], /浏览器/);
  assert.match(zh['references.hint.browser_unavailable'], /桌面/);
  for (const key of Object.values(REFERENCE_STATUS_KEYS)) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
  }
});
