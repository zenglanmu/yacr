// Contract tests for the real XREF Reload action: row eligibility, the exact
// `-XREF RELOAD "<name>"` line, the `-XREF` RELOAD/R grammar, host-only success
// and refusal reporting, both panels' wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  findReferenceRow, reloadXrefCommand, xrefReloadRefusalKey, xrefReloadTransition,
} from '../src/references/xref-reload.ts';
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

test('Reload is offered for a direct named row in any host status with an open drawing and no busy command', () => {
  const rows = referenceRows(status({
    documentLabel: 'plan.dwg',
    references: [
      reference(),
      reference({ name: 'unloaded-a', status: 'unloaded', resolvedPath: null }),
      reference({
        name: 'missing-a', status: 'missing', resolvedPath: null,
        reason: 'reference.missing: file not found',
      }),
      reference({ name: 'refused-a', status: 'refused-path', resolvedPath: null }),
      reference({ name: 'browser-a', status: 'browser-unavailable', resolvedPath: null }),
      reference({ name: 'unsupported-a', status: 'unsupported', resolvedPath: null }),
      reference({ name: 'overlay-site', overlay: true }),
      reference({ name: 'nested-detail', depth: 1 }),
      reference({ name: 'bad"name' }),
    ],
  }));
  assert.equal(rows.length, 9);
  for (const row of rows.slice(0, 6)) {
    assert.equal(xrefReloadRefusalKey(row, { documentOpen: true }), null,
      `${row.name} (${row.status}) is offered to the host; the status has no bearing on Reload`);
  }
  assert.equal(xrefReloadRefusalKey(rows[6], { documentOpen: true }), null,
    'an overlay is a direct reference and can be reloaded');
  assert.equal(xrefReloadRefusalKey(rows[0], { documentOpen: false }),
    'references.reload.refusal.no_document');
  assert.equal(xrefReloadRefusalKey(rows[0], { documentOpen: true, busy: true }),
    'references.reload.refusal.busy');
  assert.equal(xrefReloadRefusalKey(rows[7], { documentOpen: true }),
    'references.reload.refusal.nested', 'nested references are reloaded via their parent');
  assert.equal(xrefReloadRefusalKey(rows[8], { documentOpen: true }),
    'references.reload.refusal.invalid_name');
  assert.equal(findReferenceRow(status({ references: [reference()] }), 'plan-base')?.name, 'plan-base');
  assert.equal(findReferenceRow(status({ references: [] }), 'plan-base'), null);
});

test('Reload builds the exact quoted -XREF RELOAD host command', () => {
  assert.equal(reloadXrefCommand('plan-base'), '-XREF RELOAD "plan-base"');
  assert.equal(reloadXrefCommand('Base Plan'), '-XREF RELOAD "Base Plan"');
  assert.equal(reloadXrefCommand(''), null);
  assert.equal(reloadXrefCommand('bad"name'), null);
  assert.equal(reloadXrefCommand('bad\nname'), null);
});

test('-XREF admits RELOAD and R with quote-aware names and preserves the typed tail', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('RELOAD "plan-base"'), true);
  assert.equal(spec.parse('reload "Base Plan" "Other"'), true);
  assert.equal(spec.parse('R "plan-base"'), true, 'the host accepts the R abbreviation');
  assert.equal(spec.parse('reload "Base Plan" reload'), true, 'names are data, not keywords');
  assert.equal(spec.parse('R "plan-base" RELOAD "other"'), true, 'the option word admits more names');
  assert.equal(spec.parse('RELOAD'), false, 'RELOAD needs at least one name');
  assert.equal(spec.parse('R'), false, 'the abbreviation still needs a name');
  assert.equal(spec.parse('RELOAD ""'), false, 'empty names are refused');
  assert.equal(spec.parse('RELOAD " "'), false, 'whitespace-only names are refused by the host');
  assert.equal(spec.parse('RELOAD "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('RELOAD "bad\nname"'), false, 'control characters are refused');
  assert.equal(spec.parse('RELOADX "plan-base"'), false, 'other options stay outside this grammar');
  assert.equal(spec.parse('PATH "plan-base" plan.dwg'), true,
    'PATH is admitted by the shared -XREF grammar (covered in the change-path suite)');
  assert.equal(spec.parse('PATH "plan-base"'), false,
    'PATH still needs both a name and a new path');
  assert.equal(spec.parse('DETACH "plan-base"'), true, 'DETACH stays admitted');
  assert.equal(spec.parse('D "plan-base"'), true, 'the D abbreviation stays admitted');
  assert.equal(spec.parse('UNLOAD "plan-base"'), true, 'UNLOAD stays admitted');
  assert.equal(spec.parse('U "plan-base"'), true, 'the U abbreviation stays admitted');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref RELOAD "Base Plan" ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), '-XREF RELOAD "Base Plan"',
    'the selector is upper-cased but the reference name keeps its typed case');
  const lowercaseKeyword = '-XREF reload "Base Plan"';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    '-XREF reload "Base Plan"',
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
  const abbreviation = '-xref r "base plan"';
  assert.equal(
    commandTextForHost(splitCommandText(abbreviation), abbreviation),
    '-XREF r "base plan"',
    'the R abbreviation and the name spelling are kept in the tail',
  );
});

test('Reload succeeds only from an accepted answer and refreshed host rows; failures keep the row and host words', () => {
  const withLoaded = status({ documentLabel: 'plan.dwg', references: [reference()] });
  assert.equal(parseCadStatus(withLoaded), withLoaded, 'the loaded-row status is a valid host shape');
  const baseline = { status: withLoaded, statusError: '', commandResult: null };
  const accepted = { kind: 'accepted', command: '-XREF RELOAD "plan-base"' };
  const freshLoaded = status({ documentLabel: 'plan.dwg', references: [reference()] });

  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline, status: freshLoaded, commandResult: null,
    }),
    { kind: 'wait' },
    'a fresh snapshot without this command\'s accepted answer is not reload success',
  );
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline, status: withLoaded, commandResult: accepted,
    }),
    { kind: 'wait' },
    'an accepted answer against the pre-submit rows is not success for a loaded -> loaded reload',
  );
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline, status: freshLoaded, commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'accepted plus a fresh snapshot whose row is still present and loaded is success',
  );
  const refreshedRows = referenceRows(freshLoaded);
  assert.equal(refreshedRows.length, 1, 'reload keeps the reference row');
  assert.equal(refreshedRows[0].name, 'plan-base');
  assert.equal(refreshedRows[0].status, 'loaded');
  assert.equal(refreshedRows[0].tone, 'ok');

  const withUnloaded = status({
    documentLabel: 'plan.dwg',
    references: [reference({ status: 'unloaded', resolvedPath: null })],
  });
  const unloadedBaseline = { status: withUnloaded, statusError: '', commandResult: null };
  const afterReload = status({
    documentLabel: 'plan.dwg',
    references: [reference({ resolvedPath: 'D:\\new\\base.dwg', reason: null })],
  });
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline: unloadedBaseline, status: withUnloaded, commandResult: accepted,
    }),
    { kind: 'wait' },
    'an accepted answer before the host row refreshes is still waiting',
  );
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline: unloadedBaseline, status: afterReload, commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'the refreshed row becoming loaded is reload success',
  );
  assert.equal(referenceRows(afterReload)[0].status, 'loaded');
  assert.equal(referenceRows(afterReload)[0].resolvedPath, 'D:\\new\\base.dwg',
    'the panel renders the host refreshed resolved path');
  assert.equal(referenceRows(afterReload)[0].reasonCode, null, 'the host cleared the stale reason');

  const withMissing = status({
    documentLabel: 'plan.dwg',
    references: [reference({
      status: 'missing', resolvedPath: null, reason: 'reference.missing: file not found',
    })],
  });
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base',
      baseline: { status: withMissing, statusError: '', commandResult: null },
      status: afterReload,
      commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'Reload may retry a missing source through the host and reach loaded',
  );

  const hostError = 'xref.reload_missing: external reference plan-base could not be re-read';
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withLoaded,
      commandResult: { kind: 'failed', command: '-XREF RELOAD "plan-base"', error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  assert.equal(
    referenceRows(withLoaded).some(row => row.name === 'plan-base' && row.status === 'loaded'),
    true,
    'failure leaves the host row and its status in place; nothing changes locally',
  );

  const unloadedError = 'xref.reload_unreadable: source file is not a readable drawing';
  const failedUnloaded = status({
    documentLabel: 'plan.dwg',
    references: [reference({ status: 'unloaded', resolvedPath: null })],
    error: unloadedError,
  });
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base',
      baseline: unloadedBaseline,
      status: failedUnloaded,
      commandResult: { kind: 'failed', command: '-XREF RELOAD "plan-base"', error: unloadedError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: unloadedError } },
    'a failed reload of an unloaded row reports the host words',
  );
  assert.equal(referenceRows(failedUnloaded)[0].status, 'unloaded',
    'the failed reload leaves the row unloaded; the whole reload was rolled back');

  const statusError = 'xref.reload_locked: external reference plan-base is locked';
  const errorStatus = status({
    documentLabel: 'plan.dwg', references: [reference()], error: statusError,
  });
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base', baseline, status: errorStatus, commandResult: null,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: statusError } },
    'a new host status error is reported with the host words',
  );

  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withLoaded,
      commandResult: {
        kind: 'unsupported', command: '-XREF RELOAD "plan-base"', reasonKey: 'command.unsupported',
      },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local', key: 'command.unsupported',
        params: { command: '-XREF RELOAD "plan-base"' },
      },
    },
  );
  assert.deepEqual(
    xrefReloadTransition({
      targetName: 'plan-base',
      baseline,
      status: withLoaded,
      commandResult: {
        kind: 'blocked', command: '-XREF RELOAD "plan-base"', messageKey: 'plugin.veto',
      },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local', key: 'plugin.veto',
        params: { command: '-XREF RELOAD "plan-base"' },
      },
    },
  );
});

test('both panels wire Reload, keep the other actions disabled, and the old reload refusal keys are gone', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const refs = await readModule('references/references.ts');
  const hook = await readModule('references/use-xref-reload.ts');
  const dialog = await readModule('references/XrefReloadDialog.tsx');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefReload'), 'Reload uses the shared controller');
    assert.ok(text.includes('XrefReloadDialog'), 'Reload confirmation is dialog-backed');
    assert.ok(text.includes('xrefReloadRefusalKey'), 'Reload row eligibility is explicit');
    assert.ok(text.includes('reload.requestReload(row)'), 'a row asks for Reload confirmation');
    assert.ok(text.includes('reload.busy'), 'an in-flight reload counts as busy for other rows');
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
  }
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('reloadXrefCommand'));
  assert.ok(hook.includes('xrefReloadTransition'));
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(dialog.includes("t('references.reload.confirm', { name })"));
  assert.ok(dialog.includes("t('references.reload.success', { name })"));
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.ok(classic.includes('reload.closeReload'),
    'Escape closes the reload confirmation before the panel');
  assert.equal(panel.includes('invoke('), false, 'the panel dispatches only through the shell funnel');
  for (const text of [panel, classic, refs]) {
    assert.equal(text.includes('reload_unsupported'), false,
      'the removed classicxref.reload_unsupported code is gone');
  }
  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), [
    'attach', 'bind',
  ]);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), [
    'attach', 'bind',
  ]);
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'reload')?.refusalKey, null,
    'Reload is a live action, not a disabled footer button');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const catalog of [en, zh]) {
    assert.equal(catalog['references.refusal.reload'], undefined);
    assert.equal(catalog['classicxref.refusal.reload'], undefined);
    assert.equal(catalog['classicxref.action.reload'], undefined);
  }
});

test('Reload dialog copy explains the source re-read, whole-reload rollback, undo and refusals in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.reload_name', 'references.reload.title', 'references.reload.confirm',
    'references.reload.command_label', 'references.reload.submitting',
    'references.reload.submitting_button', 'references.reload.success',
    'references.reload.retry', 'references.reload.confirm_button',
    'references.reload.cancel', 'references.reload.close',
    'references.reload.refusal.no_document', 'references.reload.refusal.busy',
    'references.reload.refusal.nested', 'references.reload.refusal.invalid_name',
    'references.reload.refusal.missing_row',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of [
    'references.reload.confirm', 'references.reload.submitting',
    'references.reload.success', 'references.action.reload_name',
  ]) {
    assert.match(en[key], /\{name\}/, key);
    assert.match(zh[key], /\{name\}/, key);
  }
  assert.match(en['references.reload.confirm'], /source file/i);
  assert.match(en['references.reload.confirm'], /latest saved version/i);
  assert.match(en['references.reload.confirm'], /error/i);
  assert.match(en['references.reload.confirm'], /rolled back/i);
  assert.match(en['references.reload.confirm'], /unchanged/i);
  assert.match(en['references.reload.confirm'], /Undo restores/i);
  assert.match(zh['references.reload.confirm'], /源文件/);
  assert.match(zh['references.reload.confirm'], /最新保存版本/);
  assert.match(zh['references.reload.confirm'], /出错/);
  assert.match(zh['references.reload.confirm'], /回滚/);
  assert.match(zh['references.reload.confirm'], /保持不变/);
  assert.match(zh['references.reload.confirm'], /撤销/);
  assert.match(en['references.actions.note'], /-XREF RELOAD/);
  assert.match(zh['references.actions.note'], /-XREF RELOAD/);
  assert.match(en['classicxref.subtitle'], /-XREF RELOAD/);
  assert.match(zh['classicxref.subtitle'], /-XREF RELOAD/);
  assert.match(en['classicxref.refusal.note'], /-XREF RELOAD/);
  assert.match(zh['classicxref.refusal.note'], /-XREF RELOAD/);
  for (const key of [
    'draw.kind.xref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.classicxref.hint', 'draw.kind.dashxref.hint',
  ]) {
    assert.match(en[key], /-XREF RELOAD/, key);
    assert.match(zh[key], /-XREF RELOAD/, key);
    assert.doesNotMatch(en[key], /Attach, reload, bind/i,
      `${key} no longer calls Reload unavailable`);
    assert.doesNotMatch(zh[key], /附着、重载、绑定/, `${key} no longer calls Reload unavailable`);
  }
});
