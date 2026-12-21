// Contract tests for the real XREF Change Path action: row eligibility, local
// new-path validation, the exact `-XREF PATH "<name>" "<newpath>"` line, the
// `-XREF` PATH/P grammar, host-only success and refusal reporting, both panels'
// wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  changePathInputRefusalKey, changePathXrefCommand, findReferenceRow, normalizeChangePath,
  xrefChangePathRefusalKey, xrefChangePathTransition,
} from '../src/references/xref-change-path.ts';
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

test('Change Path is offered for a direct named row in any host status; nested, unquotable, busy and no-document rows are disabled', () => {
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
      reference({ name: 'bad\nname' }),
    ],
  }));
  assert.equal(rows.length, 10);
  for (const row of rows.slice(0, 7)) {
    assert.equal(xrefChangePathRefusalKey(row, { documentOpen: true }), null,
      `${row.name} (${row.status}) is offered to the host; the host judges the row state`);
  }
  assert.equal(xrefChangePathRefusalKey(rows[0], { documentOpen: false }),
    'references.change_path.refusal.no_document');
  assert.equal(xrefChangePathRefusalKey(rows[0], { documentOpen: true, busy: true }),
    'references.change_path.refusal.busy');
  assert.equal(xrefChangePathRefusalKey(rows[7], { documentOpen: true }),
    'references.change_path.refusal.nested', 'nested references change path through their parent');
  assert.equal(xrefChangePathRefusalKey(rows[8], { documentOpen: true }),
    'references.change_path.refusal.invalid_name');
  assert.equal(xrefChangePathRefusalKey(rows[9], { documentOpen: true }),
    'references.change_path.refusal.invalid_name');
  assert.equal(findReferenceRow(status({ references: [reference()] }), 'plan-base')?.name, 'plan-base');
  assert.equal(findReferenceRow(status({ references: [] }), 'plan-base'), null);
});

test('the new path is validated locally and the command quotes both tokens while keeping case and spaces', () => {
  assert.equal(changePathInputRefusalKey(''), 'references.change_path.refusal.empty_path');
  assert.equal(changePathInputRefusalKey('   '), 'references.change_path.refusal.empty_path');
  assert.equal(changePathInputRefusalKey('refs/\tnew.dwg'),
    'references.change_path.refusal.control_path');
  assert.equal(changePathInputRefusalKey('refs/\u0000new.dwg'),
    'references.change_path.refusal.control_path');
  assert.equal(changePathInputRefusalKey('refs/\u007fnew.dwg'),
    'references.change_path.refusal.control_path');
  assert.equal(changePathInputRefusalKey('refs/"new.dwg'),
    'references.change_path.refusal.unquotable_path');
  assert.equal(changePathInputRefusalKey('refs/New Plan.DWG'), null);

  assert.equal(normalizeChangePath('  refs/New Plan.DWG  '), 'refs/New Plan.DWG');
  assert.equal(normalizeChangePath('   '), null);

  assert.equal(changePathXrefCommand('plan-base', 'refs/new.dwg'),
    '-XREF PATH "plan-base" "refs/new.dwg"');
  assert.equal(changePathXrefCommand('Base Plan', 'refs/New Plan/Base.DWG'),
    '-XREF PATH "Base Plan" "refs/New Plan/Base.DWG"',
    'name and path keep their letter case and inner spaces');
  assert.equal(changePathXrefCommand('plan-base', '  refs/New Plan/Base.DWG  '),
    '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"',
    'outer whitespace is trimmed like the host token parser; inner spaces stay');
  assert.equal(changePathXrefCommand('plan-base', ''), null);
  assert.equal(changePathXrefCommand('plan-base', '   '), null);
  assert.equal(changePathXrefCommand('plan-base', 'refs/\nnew.dwg'), null);
  assert.equal(changePathXrefCommand('plan-base', 'refs/\u0007new.dwg'), null);
  assert.equal(changePathXrefCommand('plan-base', 'refs/\u007fnew.dwg'), null);
  assert.equal(changePathXrefCommand('plan-base', 'refs/"new.dwg'), null);
  assert.equal(changePathXrefCommand('bad"name', 'refs/new.dwg'), null);
  assert.equal(changePathXrefCommand('bad\nname', 'refs/new.dwg'), null);
});

test('-XREF admits PATH and P with exactly a name and a new path; other forms stay unchanged', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg"'), true);
  assert.equal(spec.parse('path "Base Plan" "refs/New Plan/Base.DWG"'), true);
  assert.equal(spec.parse('P "plan-base" plan.dwg'), true, 'the host accepts the P abbreviation');
  assert.equal(spec.parse('p "base plan" "Refs/New.DWG"'), true, 'the keyword is case-insensitive');
  assert.equal(spec.parse('PATH "plan-base"'), false, 'PATH needs both a name and a new path');
  assert.equal(spec.parse('P "plan-base"'), false, 'the abbreviation still needs a new path');
  assert.equal(spec.parse('PATH'), false);
  assert.equal(spec.parse('P'), false);
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" extra'), false,
    'extra tokens after the name/path pair are refused');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" PATH'), false);
  assert.equal(spec.parse('PATH "" "refs/new.dwg"'), false, 'empty names are refused');
  assert.equal(spec.parse('PATH " " "refs/new.dwg"'), false, 'whitespace-only names are refused');
  assert.equal(spec.parse('PATH "plan-base" ""'), false, 'empty new paths are refused');
  assert.equal(spec.parse('PATH "plan-base" " "'), false, 'whitespace-only new paths are refused');
  assert.equal(spec.parse('PATH "plan-base" "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('PATH "plan-base" "refs/\nnew.dwg"'), false, 'control characters are refused');
  assert.equal(spec.parse('PATHX "plan-base" "refs/new.dwg"'), false,
    'other options stay outside this grammar');
  assert.equal(spec.parse('DETACH "plan-base"'), true, 'DETACH stays admitted');
  assert.equal(spec.parse('D "plan-base"'), true, 'the D abbreviation stays admitted');
  assert.equal(spec.parse('UNLOAD "plan-base"'), true, 'UNLOAD stays admitted');
  assert.equal(spec.parse('U "plan-base"'), true, 'the U abbreviation stays admitted');
  assert.equal(spec.parse('RELOAD "plan-base"'), true, 'RELOAD stays admitted');
  assert.equal(spec.parse('R "plan-base"'), true, 'the R abbreviation stays admitted');
  assert.equal(spec.parse('ATTACH "plan-base"'), false,
    'ATTACH still needs both a name and a path (covered in the attach suite)');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref PATH "Base Plan" "refs/New Plan/Base.DWG" ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed),
    '-XREF PATH "Base Plan" "refs/New Plan/Base.DWG"',
    'the selector is upper-cased but the name and path keep their typed case and spaces');
  const lowercaseKeyword = '-XREF path "base plan" "Refs/New.DWG"';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    '-XREF path "base plan" "Refs/New.DWG"',
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
  const abbreviation = '-xref p "base plan" "Refs/New.DWG"';
  assert.equal(
    commandTextForHost(splitCommandText(abbreviation), abbreviation),
    '-XREF p "base plan" "Refs/New.DWG"',
    'the P abbreviation and the name/path spelling are kept in the tail',
  );
});

test('Change Path succeeds only from an accepted answer and refreshed host rows; failures keep the old path and host words', () => {
  const oldPath = 'C:\\projects\\base.dwg';
  const oldResolved = 'C:\\projects\\base.dwg';
  const withRow = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = {
    status: withRow, statusError: '', commandResult: null,
    expectedPath: 'refs/New Plan/Base.DWG',
  };
  const accepted = { kind: 'accepted', command: '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"' };
  const refreshed = status({
    documentLabel: 'plan.dwg',
    references: [reference({
      path: 'refs/New Plan/Base.DWG',
      resolvedPath: 'D:\\work\\refs\\New Plan\\Base.DWG',
      status: 'loaded',
      reason: null,
    })],
  });

  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: refreshed,
      commandResult: null,
    }),
    { kind: 'wait' },
    'a fresh snapshot without this command\'s accepted answer is not path-change success',
  );
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: withRow,
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'an accepted answer against the pre-submit rows is not success',
  );
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference()] }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a fresh snapshot whose row still has the old raw path is still waiting',
  );
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: status({
        documentLabel: 'plan.dwg',
        references: [reference({ path: 'refs/other.dwg' })],
      }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a different raw path is not the expected new path',
  );
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: refreshed,
      commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'accepted plus a fresh snapshot with the new raw path and loaded status is success',
  );
  const refreshedRows = referenceRows(refreshed);
  assert.equal(refreshedRows.length, 1, 'Change Path keeps the reference row');
  assert.equal(refreshedRows[0].name, 'plan-base');
  assert.equal(refreshedRows[0].path, 'refs/New Plan/Base.DWG',
    'the panel renders the host refreshed raw path');
  assert.equal(refreshedRows[0].resolvedPath, 'D:\\work\\refs\\New Plan\\Base.DWG',
    'the panel renders the host refreshed resolved path');
  assert.equal(refreshedRows[0].status, 'loaded');
  assert.equal(refreshedRows[0].tone, 'ok');
  assert.equal(refreshedRows[0].reasonCode, null, 'the host cleared the stale reason');

  const hostError = 'xref.path_missing: external reference plan-base could not be found at '
    + '\'D:\\gone\\new.dwg\'; the drawing is unchanged';
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: withRow,
      commandResult: { kind: 'failed', command: '-XREF PATH "plan-base" "D:\\\\gone\\\\new.dwg"', error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  const failedRows = referenceRows(withRow);
  assert.equal(failedRows.length, 1);
  assert.equal(failedRows[0].path, oldPath, 'failure keeps the old raw path');
  assert.equal(failedRows[0].resolvedPath, oldResolved, 'failure keeps the old resolved path');
  assert.equal(failedRows[0].status, 'loaded', 'failure keeps the old status');
  assert.equal(failedRows[0].reasonCode, null, 'the chrome does not invent a failure reason on the row');

  const errorStatus = status({
    documentLabel: 'plan.dwg', references: [reference()], error: hostError,
  });
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: errorStatus,
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'a new host status error is reported with the host words',
  );
  assert.equal(referenceRows(errorStatus)[0].path, oldPath,
    'the failed status still carries the host old row');
  assert.equal(referenceRows(errorStatus)[0].resolvedPath, oldResolved);

  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: withRow,
      commandResult: {
        kind: 'unsupported', command: '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"',
        reasonKey: 'command.unsupported',
      },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local', key: 'command.unsupported',
        params: { command: '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"' },
      },
    },
  );
  assert.deepEqual(
    xrefChangePathTransition({
      targetName: 'plan-base',
      expectedPath: baseline.expectedPath,
      baseline,
      status: withRow,
      commandResult: {
        kind: 'blocked', command: '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"',
        messageKey: 'plugin.veto',
      },
    }),
    {
      kind: 'failed',
      failure: {
        kind: 'local', key: 'plugin.veto',
        params: { command: '-XREF PATH "plan-base" "refs/New Plan/Base.DWG"' },
      },
    },
  );
});

test('both panels wire Change Path, bind stays disabled, and the old change_path refusal is gone', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const refs = await readModule('references/references.ts');
  const hook = await readModule('references/use-xref-change-path.ts');
  const dialog = await readModule('references/XrefChangePathDialog.tsx');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefChangePath'), 'Change Path uses the shared controller');
    assert.ok(text.includes('XrefChangePathDialog'), 'Change Path confirmation is dialog-backed');
    assert.ok(text.includes('xrefChangePathRefusalKey'), 'Change Path row eligibility is explicit');
    assert.ok(text.includes('changePath.requestChangePath(row)'), 'a row asks for Change Path confirmation');
    assert.ok(text.includes('changePath.busy'), 'an in-flight change-path counts as busy for other rows');
    assert.ok(text.includes('changePath.newPath'), 'the dialog receives the typed path');
    assert.ok(text.includes('changePath.confirmChangePath'), 'the dialog submits through the controller');
    assert.ok(text.includes('changePath.closeChangePath'), 'the dialog closes through the controller');
    assert.ok(text.includes('disabled={changePathRefusalKey !== null}'),
      'ineligible rows keep the Change Path action disabled');
    assert.ok(text.includes('currentPath={changePathRow?.path ?? changePath.target.path}'),
      'the dialog shows the current host raw path');
    assert.ok(text.includes('currentResolvedPath={changePathRow?.resolvedPath ?? null}'),
      'the dialog shows the current host resolved path');
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
  }
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('changePathXrefCommand'));
  assert.ok(hook.includes('xrefChangePathTransition'));
  assert.ok(hook.includes('changePathInputRefusalKey'), 'the new path is validated locally');
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(dialog.includes("t('references.change_path.confirm', { name })"));
  assert.ok(dialog.includes("t('references.change_path.success', { name })"));
  assert.ok(dialog.includes("t('references.change_path.current_path_label')"));
  assert.ok(dialog.includes("t('references.change_path.resolved_path_label')"));
  assert.ok(dialog.includes("t('references.change_path.new_path_label')"));
  assert.ok(dialog.includes("t('references.change_path.new_path_hint')"));
  assert.ok(dialog.includes('value={newPath}'));
  assert.ok(dialog.includes('onNewPathChange(event.target.value)'));
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes('aria-invalid={showInputError ? true : undefined}'));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.ok(classic.includes('changePath.closeChangePath'),
    'Escape closes the change-path confirmation before the panel');
  assert.equal(panel.includes('invoke('), false,
    'the panel dispatches only through the shell funnel');

  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), ['bind']);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), ['bind']);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.code), [
    'classicxref.bind_unsupported',
  ]);
  const changePathAction = REFERENCE_ACTIONS.find(action => action.id === 'change_path');
  assert.ok(changePathAction, 'change_path is declared');
  assert.equal(changePathAction.refusalKey, null, 'Change Path is a live action, not a disabled button');
  assert.equal(changePathAction.labelKey, 'references.action.change_path');
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'attach')?.refusalKey,
    null, 'Attach is a live action through its dialog');
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'bind')?.refusalKey,
    'references.refusal.bind',
    'Bind stays disabled in the panel while the host -XREF BIND command is available');

  const removedKey = ['change_path', 'unsupported'].join('_');
  for (const text of [panel, classic, refs, hook, dialog]) {
    assert.equal(text.includes(removedKey), false,
      'the removed classicxref.change_path_unsupported code is not referenced');
    assert.equal(text.includes('references.refusal.change_path'), false,
      'the removed references.refusal.change_path key is not referenced');
    assert.equal(text.includes('classicxref.refusal.change_path'), false,
      'the removed classicxref.refusal.change_path key is not referenced');
    assert.equal(text.includes('classicxref.action.change_path'), false,
      'the removed classicxref.action.change_path label is not referenced');
    assert.equal(text.includes('references.refusal.attach'), false,
      'the removed references.refusal.attach key is not referenced');
    assert.equal(text.includes('classicxref.refusal.attach'), false,
      'the removed classicxref.refusal.attach key is not referenced');
    assert.equal(text.includes('classicxref.attach_unsupported'), false,
      'the removed classicxref.attach_unsupported code is not referenced');
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const catalog of [en, zh]) {
    assert.equal(catalog['references.refusal.change_path'], undefined);
    assert.equal(catalog['classicxref.refusal.change_path'], undefined);
    assert.equal(catalog['classicxref.action.change_path'], undefined);
    assert.equal(catalog['references.refusal.attach'], undefined);
    assert.equal(catalog['classicxref.refusal.attach'], undefined);
    assert.equal(catalog['classicxref.action.attach'], undefined);
    assert.match(catalog['references.refusal.bind'], /-XREF BIND <name>/);
    assert.match(catalog['classicxref.refusal.bind'], /-XREF BIND <name>/);
    assert.equal(typeof catalog['references.action.attach'], 'string');
    assert.equal(typeof catalog['references.action.change_path'], 'string');
    assert.equal(typeof catalog['references.action.change_path_name'], 'string');
  }
});

test('the Change Path dialog copy explains resolve-first, kept-on-failure, undo and local refusals in both languages', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.change_path', 'references.action.change_path_name',
    'references.change_path.title', 'references.change_path.confirm',
    'references.change_path.command_label', 'references.change_path.current_path_label',
    'references.change_path.resolved_path_label', 'references.change_path.resolved_none',
    'references.change_path.new_path_label', 'references.change_path.new_path_hint',
    'references.change_path.submitting', 'references.change_path.submitting_button',
    'references.change_path.success', 'references.change_path.retry',
    'references.change_path.confirm_button', 'references.change_path.cancel',
    'references.change_path.close',
    'references.change_path.refusal.no_document', 'references.change_path.refusal.busy',
    'references.change_path.refusal.nested', 'references.change_path.refusal.invalid_name',
    'references.change_path.refusal.missing_row', 'references.change_path.refusal.empty_path',
    'references.change_path.refusal.control_path', 'references.change_path.refusal.unquotable_path',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of [
    'references.action.change_path_name', 'references.change_path.confirm',
    'references.change_path.submitting', 'references.change_path.success',
  ]) {
    assert.match(en[key], /\{name\}/, key);
    assert.match(zh[key], /\{name\}/, key);
  }
  assert.match(en['references.change_path.confirm'], /resolves/i);
  assert.match(en['references.change_path.confirm'], /new source/i);
  assert.match(en['references.change_path.confirm'], /only after that succeeds/i);
  assert.match(en['references.change_path.confirm'], /update/i);
  assert.match(en['references.change_path.confirm'], /failure/i);
  assert.match(en['references.change_path.confirm'], /old path/i);
  assert.match(en['references.change_path.confirm'], /unchanged/i);
  assert.match(en['references.change_path.confirm'], /Undo restores/i);
  assert.match(zh['references.change_path.confirm'], /解析/);
  assert.match(zh['references.change_path.confirm'], /新源/);
  assert.match(zh['references.change_path.confirm'], /成功/);
  assert.match(zh['references.change_path.confirm'], /更新/);
  assert.match(zh['references.change_path.confirm'], /失败/);
  assert.match(zh['references.change_path.confirm'], /原路径/);
  assert.match(zh['references.change_path.confirm'], /保持不变/);
  assert.match(zh['references.change_path.confirm'], /撤销/);
  assert.match(zh['references.change_path.confirm'], /恢复/);
  assert.match(en['references.change_path.new_path_hint'], /quoted/i);
  assert.match(en['references.change_path.new_path_hint'], /case/i);
  assert.match(en['references.change_path.new_path_hint'], /spaces/i);
  assert.match(zh['references.change_path.new_path_hint'], /引号/);
  assert.match(zh['references.change_path.new_path_hint'], /大小写/);
  assert.match(zh['references.change_path.new_path_hint'], /空格/);
  assert.match(en['references.change_path.refusal.empty_path'], /non-empty/i);
  assert.match(en['references.change_path.refusal.control_path'], /control characters/i);
  assert.match(en['references.change_path.refusal.unquotable_path'], /quote/i);
  assert.match(zh['references.change_path.refusal.empty_path'], /非空/);
  assert.match(zh['references.change_path.refusal.control_path'], /控制字符/);
  assert.match(zh['references.change_path.refusal.unquotable_path'], /双引号/);

  for (const key of [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
  ]) {
    assert.match(en[key], /Change Path/, key);
    assert.match(zh[key], /更改路径/, key);
    assert.match(en[key], /-XREF PATH/, key);
    assert.match(zh[key], /-XREF PATH/, key);
    assert.doesNotMatch(en[key], /not wired/i, key);
    assert.doesNotMatch(zh[key], /尚未接入/, key);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
  for (const key of [
    'draw.kind.xref.hint', 'draw.kind.dashxref.hint',
    'draw.kind.externalreferences.hint', 'draw.kind.classicxref.hint',
  ]) {
    assert.match(en[key], /-XREF PATH/, key);
    assert.match(zh[key], /-XREF PATH/, key);
    assert.doesNotMatch(en[key], /change path is not wired/i, key);
    assert.doesNotMatch(zh[key], /更改路径尚未接入/, key);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
  }
});
