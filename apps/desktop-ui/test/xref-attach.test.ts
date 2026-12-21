// Contract tests for the real XREF Attach action: availability, field
// validation, path-stem name default, the exact `-XREF ATTACH "<name>"
// "<path>" ...` line, the `-XREF` ATTACH/A grammar, host-only success and
// refusal reporting, both panels' wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  attachExistingNames, attachInputRefusals, attachNameRefusalKey, attachPathRefusalKey,
  attachXrefCommand, firstAttachInputRefusal, isAttachFiniteNumber, pathStemDefault,
  xrefAttachRefusalKey, xrefAttachTransition,
} from '../src/references/xref-attach.ts';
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

const attachInput = (overrides = {}) => ({
  name: 'plan-base',
  path: 'C:\\projects\\base.dwg',
  overlay: false,
  scale: '1',
  rotation: '0',
  insertX: '0',
  insertY: '0',
  ...overrides,
});

test('Attach needs an open drawing and no busy command; every field is validated locally', () => {
  assert.equal(xrefAttachRefusalKey({ documentOpen: true }), null);
  assert.equal(xrefAttachRefusalKey({ documentOpen: true, busy: false }), null);
  assert.equal(xrefAttachRefusalKey({ documentOpen: true, busy: true }),
    'references.attach.refusal.busy');
  assert.equal(xrefAttachRefusalKey({ documentOpen: false }),
    'references.attach.refusal.no_document');
  assert.equal(xrefAttachRefusalKey({ documentOpen: false, busy: true }),
    'references.attach.refusal.no_document', 'the no-document reason comes first');

  assert.equal(attachNameRefusalKey(''), 'references.attach.refusal.name_required');
  assert.equal(attachNameRefusalKey('   '), 'references.attach.refusal.name_required');
  assert.equal(attachNameRefusalKey('bad\nname'), 'references.attach.refusal.name_control');
  assert.equal(attachNameRefusalKey('bad\u0000name'), 'references.attach.refusal.name_control');
  assert.equal(attachNameRefusalKey('bad"name'), 'references.attach.refusal.name_unquotable');
  assert.equal(attachNameRefusalKey('Base Plan'), null);
  assert.equal(attachNameRefusalKey('  Base Plan  '), null, 'outer whitespace is trimmed');

  assert.equal(attachPathRefusalKey(''), 'references.attach.refusal.path_required');
  assert.equal(attachPathRefusalKey('   '), 'references.attach.refusal.path_required');
  assert.equal(attachPathRefusalKey('refs/\tbase.dwg'), 'references.attach.refusal.path_control');
  assert.equal(attachPathRefusalKey('refs/\u007fbase.dwg'), 'references.attach.refusal.path_control');
  assert.equal(attachPathRefusalKey('refs/"base.dwg'), 'references.attach.refusal.path_unquotable');
  assert.equal(attachPathRefusalKey('refs/New Plan/Base.DWG'), null);

  for (const good of ['1', '2', '0.5', '-90', '+30', '.5', '5.', '1e3', '-0']) {
    assert.equal(isAttachFiniteNumber(good), true, `${good} is a finite number`);
  }
  for (const bad of [
    '', ' ', 'NaN', 'nan', 'Infinity', 'inf', '-inf', '0x10', '1,5', '1 2', 'abc', '--1', '1e',
    '1e999',
  ]) {
    assert.equal(isAttachFiniteNumber(bad), false, `${bad} is not a finite number`);
  }
  assert.equal(attachInputRefusals(attachInput()).name, null);
  assert.equal(firstAttachInputRefusal(attachInput()), null);
  assert.equal(firstAttachInputRefusal(attachInput({ name: '', path: '' })),
    'references.attach.refusal.name_required', 'the first invalid field in order wins');
  assert.equal(firstAttachInputRefusal(attachInput({ path: '  ' })),
    'references.attach.refusal.path_required');
  assert.equal(firstAttachInputRefusal(attachInput({ scale: 'NaN' })),
    'references.attach.refusal.scale_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ rotation: 'Infinity' })),
    'references.attach.refusal.rotation_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertX: 'x' })),
    'references.attach.refusal.insert_x_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertY: 'x' })),
    'references.attach.refusal.insert_y_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ scale: '-2' })), null,
    'the range (positive scale) is the host refusal, not a local one');
  assert.equal(firstAttachInputRefusal(attachInput({ rotation: '2000000' })), null,
    'the rotation bound is the host refusal, not a local one');
});

test('the reference name defaults to the path stem, keeping case and inner spaces', () => {
  assert.equal(pathStemDefault(''), '');
  assert.equal(pathStemDefault('   '), '');
  assert.equal(pathStemDefault('refs/Site Plan.DWG'), 'Site Plan');
  assert.equal(pathStemDefault('C:\\projects\\Base.v2.dxf'), 'Base.v2',
    'only the final extension is removed');
  assert.equal(pathStemDefault('/a/b/noext'), 'noext');
  assert.equal(pathStemDefault('refs/trailing/'), '');
  assert.equal(pathStemDefault('.hidden'), '.hidden');
});

test('Attach builds the exact quoted -XREF ATTACH host command and forwards non-default options', () => {
  assert.equal(attachXrefCommand(attachInput({ name: 'Base Plan', path: 'refs/New Plan/Base.DWG' })),
    '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG"',
    'name and path keep their letter case and inner spaces; defaults are omitted');
  assert.equal(attachXrefCommand(attachInput({
    name: '  Base Plan  ', path: '  refs/New Plan/Base.DWG  ',
  })), '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG"',
  'outer whitespace is trimmed like the host token parser; inner spaces stay');
  assert.equal(attachXrefCommand(attachInput({ overlay: true })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" OVERLAY');
  assert.equal(attachXrefCommand(attachInput({
    overlay: true, scale: '2', rotation: '45', insertX: '1.5', insertY: '-2',
  })), '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" OVERLAY SCALE 2 ROTATE 45 INSERT 1.5 -2');
  assert.equal(attachXrefCommand(attachInput({ scale: '1.0', rotation: '0.0', insertX: '0.0' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg"',
    'numeric spellings equal to the host defaults are omitted');
  assert.equal(attachXrefCommand(attachInput({ rotation: '-90' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" ROTATE -90');
  assert.equal(attachXrefCommand(attachInput({ insertX: '0', insertY: '2' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" INSERT 0 2');
  assert.equal(attachXrefCommand(attachInput({ name: '' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: '' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: 'refs/"base.dwg' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: 'refs/\nbase.dwg' })), null);
  assert.equal(attachXrefCommand(attachInput({ name: 'bad"name' })), null);
  assert.equal(attachXrefCommand(attachInput({ name: 'bad\nname' })), null);
  assert.equal(attachXrefCommand(attachInput({ scale: 'NaN' })), null);
  assert.equal(attachXrefCommand(attachInput({ rotation: 'Infinity' })), null);
  assert.equal(attachXrefCommand(attachInput({ insertY: '1,5' })), null);
});

test('-XREF admits ATTACH and A with optional type/scale/rotation/insert; malformed forms stay refused', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf"'), true);
  assert.equal(spec.parse('A "plan-base" "refs/base.dxf"'), true, 'the host accepts the A abbreviation');
  assert.equal(spec.parse('attach "Base Plan" "refs/New Plan/Base.DWG"'), true,
    'the keyword is case-insensitive and the quoted tokens keep their spelling');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ATTACH'), true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY'), true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY SCALE 2 ROTATE 45 INSERT 1 2'),
    true);
  assert.equal(spec.parse('a "plan-base" "refs/base.dxf" overlay scale .5 rotate -90 insert -1 +2'),
    true, 'abbreviation, lowercase keywords and finite decimal spellings are admitted');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 SCALE 2 OVERLAY ROTATE 45'),
    true, 'the options may appear in any order');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 1e3'), true);
  assert.equal(spec.parse('ATTACH'), false, 'ATTACH needs a name and a path');
  assert.equal(spec.parse('A'), false, 'the abbreviation still needs a name and a path');
  assert.equal(spec.parse('ATTACH "plan-base"'), false);
  assert.equal(spec.parse('A "plan-base"'), false);
  assert.equal(spec.parse('ATTACH "" "refs/base.dxf"'), false, 'empty names are refused');
  assert.equal(spec.parse('ATTACH " " "refs/base.dxf"'), false, 'whitespace-only names are refused');
  assert.equal(spec.parse('ATTACH "plan-base" ""'), false, 'empty paths are refused');
  assert.equal(spec.parse('ATTACH "plan-base" " "'), false, 'whitespace-only paths are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/\nbase.dxf"'), false,
    'control characters are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE'), false,
    'a missing scale value is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE'), false,
    'a missing rotation value is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1'), false,
    'INSERT needs both coordinates');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 3'), false,
    'extra tokens after the insertion pair are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 SCALE 3'), false,
    'duplicate SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE 1 ROTATE 2'), false,
    'duplicate ROTATE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 INSERT 3 4'), false,
    'duplicate INSERT is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ATTACH OVERLAY'), false,
    'the reference type appears at most once');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY ATTACH'), false);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" BOGUS'), false,
    'unknown options are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE NaN'), false,
    'non-finite SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE Infinity'), false);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE inf'), false,
    'non-finite ROTATE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 NaN'), false,
    'non-finite INSERT is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 0x10'), false,
    'hexadecimal spellings are refused');
  assert.equal(spec.parse('ATTACHX "plan-base" "refs/base.dxf"'), false,
    'other options stay outside this grammar');
  assert.equal(spec.parse('DETACH "plan-base"'), true, 'DETACH stays admitted');
  assert.equal(spec.parse('D "plan-base"'), true, 'the D abbreviation stays admitted');
  assert.equal(spec.parse('UNLOAD "plan-base"'), true, 'UNLOAD stays admitted');
  assert.equal(spec.parse('U "plan-base"'), true, 'the U abbreviation stays admitted');
  assert.equal(spec.parse('RELOAD "plan-base"'), true, 'RELOAD stays admitted');
  assert.equal(spec.parse('R "plan-base"'), true, 'the R abbreviation stays admitted');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg"'), true, 'PATH stays admitted');
  assert.equal(spec.parse('P "plan-base" "refs/new.dwg"'), true, 'the P abbreviation stays admitted');
  assert.equal(spec.parse('PATH "plan-base"'), false, 'PATH still needs both a name and a new path');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref ATTACH "Base Plan" "refs/New Plan/Base.DWG" OVERLAY SCALE 2 ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed),
    '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG" OVERLAY SCALE 2',
    'the selector is upper-cased but the name and path keep their typed case and spaces');
  const lowercaseKeyword = '-XREF attach "base plan" "Refs/New.DWG" overlay scale 2 rotate 45 insert 1 2';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    lowercaseKeyword,
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
  const abbreviation = '-xref a "base plan" "Refs/New.DWG"';
  assert.equal(
    commandTextForHost(splitCommandText(abbreviation), abbreviation),
    '-XREF a "base plan" "Refs/New.DWG"',
    'the A abbreviation and the name/path spelling are kept in the tail',
  );
});

test('Attach succeeds only from an accepted answer, a fresh snapshot and a new loaded row; failures keep inputs and host words', () => {
  const existing = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = {
    status: existing, statusError: '', commandResult: null,
    existingNames: attachExistingNames(existing),
  };
  assert.deepEqual(baseline.existingNames, ['plan-base']);
  const command = '-XREF ATTACH "site-plan" "refs/Site Plan.dxf"';
  const accepted = { kind: 'accepted', command };
  const siteRow = reference({
    name: 'site-plan', path: 'refs/Site Plan.dxf',
    resolvedPath: 'D:\\work\\refs\\Site Plan.dxf', status: 'loaded', reason: null,
  });
  const fresh = status({ documentLabel: 'plan.dwg', references: [reference(), siteRow] });

  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: fresh, commandResult: null,
    }),
    { kind: 'wait' },
    'a fresh snapshot without this command\'s accepted answer is not attach success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing, commandResult: accepted,
    }),
    { kind: 'wait' },
    'an accepted answer against the pre-submit snapshot is not success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference()] }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a refreshed list without the new row is still waiting',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({
        documentLabel: 'plan.dwg',
        references: [reference(), reference({
          name: 'site-plan', path: 'refs/Site Plan.dxf', resolvedPath: null, status: 'missing',
        })],
      }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a row that is not loaded is not attach success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({
        documentLabel: 'plan.dwg',
        references: [reference(), reference({
          name: 'Site-Plan', path: 'refs/Site Plan.dxf', status: 'loaded',
        })],
      }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'the new row must match the expected name exactly',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: fresh, commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'accepted plus a fresh snapshot with a new loaded row is success',
  );
  const refreshedRows = referenceRows(fresh);
  assert.ok(refreshedRows.some(row => row.name === 'site-plan' && row.status === 'loaded'),
    'the panel renders the refreshed host rows including the new reference');
  assert.ok(refreshedRows.some(row => row.name === 'plan-base'), 'existing rows stay');

  const preexisting = status({
    documentLabel: 'plan.dwg',
    references: [reference({ name: 'site-plan', path: 'refs/Site Plan.dxf' })],
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan',
      baseline: {
        status: existing, statusError: '', commandResult: null,
        existingNames: attachExistingNames(preexisting),
      },
      status: preexisting,
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a row with that name already in the baseline is not a NEW row',
  );

  const hostError = 'xref.attach_name_collision: this drawing already has an external reference '
    + "named 'site-plan'; detach it first or choose another name";
  const failedStatus = status({
    documentLabel: 'plan.dwg', references: [reference()], error: hostError,
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: failedStatus, commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  assert.equal(referenceRows(failedStatus).some(row => row.name === 'site-plan'), false,
    'failure invents no row locally');
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'failed', command, error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'unsupported', command, reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'command.unsupported', params: { command } },
    },
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'blocked', command, messageKey: 'plugin.veto' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'plugin.veto', params: { command } },
    },
  );
});

test('both panels wire the Attach dialog, keep bind disabled, and the controller resets on success', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const refs = await readModule('references/references.ts');
  const hook = await readModule('references/use-xref-attach.ts');
  const dialog = await readModule('references/XrefAttachDialog.tsx');
  const pure = await readModule('references/xref-attach.ts');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefAttach'), 'Attach uses the shared controller');
    assert.ok(text.includes('XrefAttachDialog'), 'Attach is dialog-backed');
    assert.ok(text.includes('xrefAttachRefusalKey'), 'Attach availability is explicit');
    assert.ok(text.includes('attach.requestAttach'), 'the Attach button opens the dialog');
    assert.ok(text.includes('attach.busy'), 'an in-flight attach counts as busy');
    assert.ok(text.includes('attach.phase !== \'idle\''), 'the dialog opens from the controller phase');
    assert.ok(text.includes('disabled={attachRefusalKey !== null}'),
      'no-document and busy states disable the trigger with a reason');
    assert.ok(text.includes('t(attachRefusalKey)'), 'the disabled reason is shown');
    assert.ok(text.includes('attach.confirmAttach'));
    assert.ok(text.includes('attach.closeAttach'));
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
  }
  assert.ok(classic.includes('attach.closeAttach'),
    'Escape closes the attach dialog before the panel');
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('attachXrefCommand'));
  assert.ok(hook.includes('xrefAttachTransition'));
  assert.ok(hook.includes('firstAttachInputRefusal'), 'fields are validated locally');
  assert.ok(hook.includes('pathStemDefault'), 'the name follows the path stem until edited');
  assert.ok(hook.includes('attachExistingNames'), 'the baseline names are recorded');
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(hook.includes("setState(previous => previous.phase === 'submitting' ? IDLE : previous)"),
    'success closes the dialog and resets the form');
  assert.ok(pure.includes('requireFreshStatus: true'), 'success needs a fresh host snapshot');
  assert.ok(pure.includes('requireAccepted: true'), 'success needs this command accepted');
  assert.ok(pure.includes("row.status === 'loaded'"), 'success needs a loaded row');
  assert.ok(pure.includes('existingNames'), 'success needs a genuinely new row');
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes('aria-invalid'));
  assert.ok(dialog.includes("t('references.attach.title')"));
  assert.ok(dialog.includes("t('references.attach.confirm')"));
  assert.ok(dialog.includes("t('references.attach.name_label')"));
  assert.ok(dialog.includes("t('references.attach.name_hint')"));
  assert.ok(dialog.includes("t('references.attach.path_label')"));
  assert.ok(dialog.includes("t('references.attach.path_hint')"));
  assert.ok(dialog.includes("t('references.attach.type_label')"));
  assert.ok(dialog.includes("t('references.attach.type_attachment')"));
  assert.ok(dialog.includes("t('references.attach.type_overlay')"));
  assert.ok(dialog.includes("t('references.attach.scale_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_hint')"));
  assert.ok(dialog.includes("t('references.attach.rotation_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_x_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_y_label')"));
  assert.ok(dialog.includes("t('references.attach.command_label')"));
  assert.ok(dialog.includes('value={name}'));
  assert.ok(dialog.includes('value={path}'));
  assert.ok(dialog.includes("value={overlay ? 'overlay' : 'attach'}"));
  assert.ok(dialog.includes('value={scale}'));
  assert.ok(dialog.includes('value={rotation}'));
  assert.ok(dialog.includes('value={insertX}'));
  assert.ok(dialog.includes('value={insertY}'));
  assert.ok(dialog.includes('onNameChange(event.target.value)'));
  assert.ok(dialog.includes('onPathChange(event.target.value)'));
  assert.ok(dialog.includes('onOverlayChange(event.target.value === \'overlay\')'));
  assert.ok(dialog.includes('onScaleChange(event.target.value)'));
  assert.ok(dialog.includes('onRotationChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertXChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertYChange(event.target.value)'));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.equal(dialog.includes('invoke('), false, 'the dialog dispatches only through the controller');
  assert.ok(panel.includes('attach.requestAttach'));
  assert.ok(classic.includes('attach.requestAttach'));
  assert.equal(panel.includes('REFERENCE_ACTIONS.map'), false,
    'Attach is not rendered from the disabled action table');

  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), ['bind']);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), ['bind']);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.code), [
    'classicxref.bind_unsupported',
  ]);
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'attach')?.refusalKey, null,
    'Attach is a live action, not a disabled footer button');
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'bind')?.refusalKey,
    'references.refusal.bind',
    'Bind stays disabled in the panel while the host -XREF BIND command is available');
  assert.equal(refs.includes('references.refusal.attach'), false,
    'the retired attach refusal key is not referenced');
  assert.equal(refs.includes('classicxref.attach_unsupported'), false,
    'the retired classic attach code is not referenced');
});

test('the Attach dialog copy and the XREF notes are bilingual, grounded and name no product', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.attach', 'references.action.bind', 'references.refusal.bind',
    'classicxref.action.bind', 'classicxref.refusal.bind',
    'references.attach.title', 'references.attach.confirm',
    'references.attach.name_label', 'references.attach.name_hint',
    'references.attach.path_label', 'references.attach.path_hint',
    'references.attach.type_label', 'references.attach.type_attachment',
    'references.attach.type_overlay', 'references.attach.scale_label',
    'references.attach.scale_hint', 'references.attach.rotation_label',
    'references.attach.insert_label', 'references.attach.insert_x_label',
    'references.attach.insert_y_label', 'references.attach.command_label',
    'references.attach.submitting', 'references.attach.submitting_button',
    'references.attach.retry', 'references.attach.confirm_button',
    'references.attach.cancel', 'references.attach.close',
    'references.attach.refusal.no_document', 'references.attach.refusal.busy',
    'references.attach.refusal.name_required', 'references.attach.refusal.name_control',
    'references.attach.refusal.name_unquotable', 'references.attach.refusal.path_required',
    'references.attach.refusal.path_control', 'references.attach.refusal.path_unquotable',
    'references.attach.refusal.scale_invalid', 'references.attach.refusal.rotation_invalid',
    'references.attach.refusal.insert_x_invalid', 'references.attach.refusal.insert_y_invalid',
    'references.attach.refusal.invalid_input',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not modeled|not modelled|in this build|this build|development|host/i, key);
    assert.doesNotMatch(zh[key], /本构建|未建模|开发|宿主/, key);
  }
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    assert.equal(catalog['references.refusal.attach'], undefined,
      `${locale} no longer claims Attach is unavailable`);
    assert.equal(catalog['classicxref.refusal.attach'], undefined,
      `${locale} no longer claims classic Attach is unavailable`);
    assert.equal(catalog['classicxref.action.attach'], undefined,
      `${locale} no longer keeps the classic-only attach label`);
    assert.match(catalog['references.refusal.bind'], /-XREF BIND <name>/);
    assert.match(catalog['classicxref.refusal.bind'], /-XREF BIND <name>/);
  }
  assert.match(en['references.attach.submitting'], /\{name\}/);
  assert.match(zh['references.attach.submitting'], /\{name\}/);
  assert.match(en['references.attach.confirm'], /referenced drawing/i);
  assert.match(en['references.attach.confirm'], /new external reference/i);
  assert.match(en['references.attach.confirm'], /not changed/i);
  assert.match(en['references.attach.confirm'], /undo/i);
  assert.match(en['references.attach.confirm'], /removes the new reference/i);
  assert.match(zh['references.attach.confirm'], /被参照/);
  assert.match(zh['references.attach.confirm'], /外部参照/);
  assert.match(zh['references.attach.confirm'], /不会改变/);
  assert.match(zh['references.attach.confirm'], /撤销/);
  assert.match(zh['references.attach.confirm'], /移除/);
  assert.match(en['references.attach.scale_hint'], /Uniform scale/i);
  assert.match(en['references.attach.scale_hint'], /X, Y and Z/i);
  assert.doesNotMatch(en['references.attach.scale_hint'], /not modeled|in this build/i);
  assert.match(zh['references.attach.scale_hint'], /统一比例/);
  assert.match(zh['references.attach.scale_hint'], /X、Y、Z/);
  assert.doesNotMatch(zh['references.attach.scale_hint'], /本构建|未建模/);
  assert.match(en['references.attach.name_hint'], /case/i);
  assert.match(en['references.attach.name_hint'], /spaces/i);
  assert.match(en['references.attach.name_hint'], /double quote/i);
  assert.match(en['references.attach.name_hint'], /control character/i);
  assert.match(zh['references.attach.name_hint'], /大小写/);
  assert.match(zh['references.attach.name_hint'], /空格/);
  assert.match(zh['references.attach.name_hint'], /双引号/);
  assert.match(zh['references.attach.name_hint'], /控制字符/);
  assert.match(en['references.attach.path_hint'], /must not be empty/i);
  assert.match(en['references.attach.path_hint'], /double quote/i);
  assert.match(en['references.attach.path_hint'], /control character/i);
  assert.match(en['references.attach.path_hint'], /cannot contain/i);
  assert.match(zh['references.attach.path_hint'], /不能为空/);
  assert.match(zh['references.attach.path_hint'], /双引号/);
  assert.match(zh['references.attach.path_hint'], /控制字符/);
  assert.match(zh['references.attach.path_hint'], /不能包含/);
  assert.match(en['references.attach.refusal.name_required'], /blank/i);
  assert.match(zh['references.attach.refusal.name_required'], /空/);
  assert.match(en['references.attach.refusal.name_unquotable'], /double quote/i);
  assert.match(zh['references.attach.refusal.name_unquotable'], /双引号/);
  assert.match(en['references.attach.refusal.path_required'], /blank/i);
  assert.match(zh['references.attach.refusal.path_required'], /空/);
  assert.match(en['references.attach.refusal.path_control'], /control characters/i);
  assert.match(zh['references.attach.refusal.path_control'], /控制字符/);
  assert.match(en['references.attach.refusal.path_unquotable'], /double quote/i);
  assert.match(zh['references.attach.refusal.path_unquotable'], /双引号/);
  for (const key of ['scale_invalid', 'rotation_invalid', 'insert_x_invalid', 'insert_y_invalid']) {
    assert.match(en[`references.attach.refusal.${key}`], /valid number/i, key);
    assert.match(zh[`references.attach.refusal.${key}`], /有效/, key);
  }
  assert.match(en['references.attach.refusal.no_document'], /open a drawing/i);
  assert.match(zh['references.attach.refusal.no_document'], /先打开图纸/);
  assert.match(en['references.attach.refusal.busy'], /current command/i);
  assert.match(zh['references.attach.refusal.busy'], /当前命令/);
  assert.match(en['references.attach.refusal.invalid_input'], /check the attach settings/i);
  assert.match(zh['references.attach.refusal.invalid_input'], /检查附着设置/);

  const noteKeys = [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
    'draw.kind.xref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.classicxref.hint', 'draw.kind.dashxref.hint',
  ];
  for (const key of noteKeys) {
    assert.match(en[key], /-XREF ATTACH/, `${key} names the real attach command`);
    assert.match(zh[key], /-XREF ATTACH/, `${key} zh names the real attach command`);
    assert.match(en[key], /bind/i, `${key} still names bind`);
    assert.match(en[key], /Bind.*disabled/i, `${key} keeps bind disabled in the panel`);
    assert.match(en[key], /-XREF BIND <name>` command is available/i,
      `${key} says the bind command is available`);
    assert.match(en[key], /no write API/i, `${key} says the panel bind has no write API`);
    assert.match(zh[key], /绑定/, `${key} zh still names bind`);
    assert.match(zh[key], /绑定.*禁用/, `${key} zh keeps bind disabled in the panel`);
    assert.match(zh[key], /-XREF BIND <name>` 命令可用/, `${key} zh says the bind command is available`);
    assert.match(zh[key], /写 API/, `${key} zh says the panel bind has no write API`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not wired/i, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(zh[key], /尚未接入/, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(en[key], /not modeled|in this build/i, `${key} has no developer note`);
    assert.doesNotMatch(zh[key], /本构建|未建模/, `${key} has no developer note`);
  }
  for (const key of ['draw.kind.dashxref.hint']) {
    for (const catalog of [en, zh]) {
      assert.match(catalog[key], /ATTACH\|OVERLAY/, `${key} names the overlay option`);
      assert.match(catalog[key], /SCALE s/, `${key} names the single scale option`);
      assert.match(catalog[key], /ROTATE deg/, `${key} names the rotation option`);
      assert.match(catalog[key], /INSERT x y/, `${key} names the insertion point option`);
    }
  }
});
