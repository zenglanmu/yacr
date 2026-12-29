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
import { base, reference, status } from "./older-host.ts";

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
