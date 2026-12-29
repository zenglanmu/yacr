// Split out of `xref-attach.test.ts` (piece 3) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  ATTACH_DEFAULT_PATH_TYPE, applyAttachScaleValue, applyAttachUniformScale,
  attachPathInfo,
  attachExistingNames, attachInputRefusals, attachNameRefusalKey, attachPathRefusalKey,
  attachXrefCommand, firstAttachInputRefusal, isAttachFiniteNumber, pathStemDefault,
  parseXrefPathType, statusRefPathType, xrefAttachRefusalKey, xrefAttachTransition,
  XREF_PATH_TYPES,
} from '../src/references/xref-attach.ts';
import { readCatalog, readModule } from './helpers.ts';

import { attachInput, base, reference, status } from "./needs-open.ts";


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

test('both panels wire the Attach dialog and every action list is live', async () => {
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
  assert.ok(hook.includes('applyAttachScaleValue'), 'per-axis edits go through the scale rule');
  assert.ok(hook.includes('applyAttachUniformScale'), 'Uniform Scale links Y/Z to X');
  assert.ok(hook.includes('setUniformScale'), 'the dialog can toggle Uniform Scale');
  assert.ok(hook.includes('setPathType'), 'the dialog can change Path type');
  assert.ok(hook.includes('pathType: statusRefPathType(latest.current.status)'),
    'the dialog default follows the host REFPATHTYPE preference');
  assert.ok(hook.includes('statusRefPathType'), 'the default preference is read strictly');
  assert.ok(hook.includes('setScaleX'), 'the dialog can edit scale X');
  assert.ok(hook.includes('setScaleY'), 'the dialog can edit scale Y');
  assert.ok(hook.includes('setScaleZ'), 'the dialog can edit scale Z');
  assert.ok(hook.includes('setInsertZ'), 'the dialog can edit insertion Z');
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(hook.includes("setState(previous => previous.phase === 'submitting' ? IDLE : previous)"),
    'success closes the dialog and resets the form');
  assert.ok(pure.includes('requireFreshStatus: true'), 'success needs a fresh host snapshot');
  assert.ok(pure.includes('requireAccepted: true'), 'success needs this command accepted');
  assert.ok(pure.includes("row.status === 'loaded'"), 'success needs a loaded row');
  assert.ok(pure.includes('PATHTYPE'), 'the pure helper sends the path type');
  assert.ok(pure.includes('attachPathInfo'), 'Found in / Saved path derive from the typed path');
  assert.ok(pure.includes('statusRefPathType'), 'REFPATHTYPE defaults are read from the status');
  assert.ok(pure.includes('existingNames'), 'success needs a genuinely new row');
  assert.ok(pure.includes('SCALE sx sy sz'), 'the pure helper knows the per-axis spelling');
  assert.ok(pure.includes('INSERT ${insertX} ${insertY} ${insertZ}'), 'the pure helper emits Z');

  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes('aria-invalid'));
  assert.ok(dialog.includes("t('references.attach.title')"));
  assert.ok(dialog.includes("t('references.attach.name_label')"));
  assert.ok(dialog.includes("t('references.attach.name_hint')"));
  assert.ok(dialog.includes("t('references.attach.path_hint')"));
  assert.ok(dialog.includes("t('references.attach.browse_label')"));
  assert.ok(dialog.includes("t('references.attach.browse_title')"));
  assert.ok(dialog.includes("t('references.attach.browse_unavailable')"));
  assert.ok(dialog.includes("import { invoke } from '../host/invoke.ts';"),
    'the dialog uses the one transport seam for the file picker');
  assert.ok(dialog.includes('canPickFile(shell)'), 'the carrier gate is the reported surface mode');
  assert.ok(dialog.includes('pickFile(invoke, {'), 'Browse calls the shared helper');
  assert.ok(dialog.includes("title: t('references.attach.browse_title')"));
  assert.ok(dialog.includes("extensions: ['dwg', 'dxf']"));
  assert.ok(dialog.includes('onPathChange(picked)'), 'a chosen path fills the path field');
  assert.ok(dialog.includes('disabled={submitting || browsing || !canPick}'),
    'Browse is disabled while submitting/browsing and on a carrier without a picker');
  assert.ok(dialog.includes('{browseError !== null ?'),
    'a picker refusal is shown locally, not treated as a cancel');
  assert.ok(dialog.includes('<p className="xref-detach__error" role="alert">{browseError}</p>'));
  assert.ok(dialog.includes("t('references.attach.preview_group')"));
  assert.ok(dialog.includes('attachPreviewDisplay(infoState, { path, pathType })'));
  assert.ok(dialog.includes('<svg'));
  assert.ok(dialog.includes('preserveAspectRatio="xMidYMid meet"'));
  assert.ok(dialog.includes('role="img"'));
  assert.ok(dialog.includes('t(previewDisplay.messageKey)'));
  assert.ok(dialog.includes('t(previewDisplay.truncatedKey)'));
  assert.equal(dialog.includes("t('references.attach.preview_reason')"), false);
  assert.equal(dialog.includes('<img'), false);
  assert.ok(dialog.includes("t('references.attach.type_label')"));
  assert.ok(dialog.includes("t('references.attach.type_attachment')"));
  assert.ok(dialog.includes("t('references.attach.type_overlay')"));
  assert.ok(dialog.includes("t('references.attach.locate_geographic')"));
  assert.ok(dialog.includes("t('references.attach.geographic_reason')"));
  assert.ok(dialog.includes("t('references.attach.scale_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_x_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_y_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_z_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_uniform_label')"));
  assert.ok(dialog.includes("t('references.attach.specify_onscreen')"));
  assert.ok(dialog.includes("t('references.attach.onscreen_reason')"));
  assert.ok(dialog.includes("t('references.attach.insert_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_x_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_y_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_z_label')"));
  assert.ok(dialog.includes("t('references.attach.path_type_group')"));
  assert.ok(dialog.includes("t('references.attach.path_type_full')"));
  assert.ok(dialog.includes("t('references.attach.path_type_relative')"));
  assert.ok(dialog.includes("t('references.attach.path_type_none')"));
  assert.ok(dialog.includes("t('references.attach.path_type_hint')"));
  assert.ok(dialog.includes('value={pathType}'), 'Path type is a controlled select');
  assert.ok(dialog.includes('onPathTypeChange'), 'the select writes back to the controller');
  assert.ok(dialog.includes('parseXrefPathType'), 'the select only accepts the three tokens');
  assert.ok(dialog.includes('disabled={submitting}'),
    'Path type is live (disabled only while submitting)');
  assert.ok(dialog.includes('attachPathInfo'), 'Found in / Saved path derive from the input');
  assert.ok(dialog.includes('pathInfo.foundIn ?? noneValue'));
  assert.ok(dialog.includes('pathInfo.savedPath ?? noneValue'));
  assert.ok(dialog.includes("t('references.attach.none_value')"));
  assert.ok(dialog.includes("t('references.attach.rotation_label')"));
  assert.ok(dialog.includes("t('references.attach.angle_label')"));
  assert.ok(dialog.includes("t('references.attach.block_unit_group')"));
  assert.ok(dialog.includes("t('references.attach.unit_label')"));
  assert.ok(dialog.includes("t('references.attach.factor_label')"));
  assert.ok(dialog.includes("t('references.attach.unit_loading')"));
  assert.ok(dialog.includes("t('references.attach.unit_unavailable')"));
  assert.equal(dialog.includes("t('references.attach.block_unit_reason')"), false,
    'the retired source-units-unavailable placeholder copy is gone');
  assert.equal(dialog.includes("t('references.attach.path_label')"), false,
    'official dialog shape has no independent Path label');
  assert.ok(dialog.includes("t('references.attach.found_in_label')"));
  assert.ok(dialog.includes("t('references.attach.saved_path_label')"));
  assert.equal(dialog.includes("t('references.attach.details_reason')"), false,
    'Found in / Saved path are static text, not disabled inputs');
  assert.equal(dialog.includes("t('references.attach.command_label')"), false,
    'the command preview is no longer rendered');
  assert.equal(dialog.includes('xref-detach__command'), false,
    'Hide Details only toggles the path text');
  assert.ok(dialog.includes("t('references.attach.hide_details')"));
  assert.ok(dialog.includes("t('references.attach.show_details')"));
  assert.ok(dialog.includes("t('references.attach.help_label')"));
  assert.ok(dialog.includes("t('references.attach.help_reason')"));
  assert.ok(dialog.includes('value={name}'));
  assert.ok(dialog.includes('value={path}'));
  assert.ok(dialog.includes('value={scaleX}'));
  assert.ok(dialog.includes('value={scaleY}'));
  assert.ok(dialog.includes('value={scaleZ}'));
  assert.ok(dialog.includes('value={rotation}'));
  assert.ok(dialog.includes('value={insertX}'));
  assert.ok(dialog.includes('value={insertY}'));
  assert.ok(dialog.includes('value={insertZ}'));
  assert.ok(dialog.includes('onNameChange(event.target.value)'));
  assert.ok(dialog.includes('onPathChange(event.target.value)'));
  assert.ok(dialog.includes('onOverlayChange(false)'));
  assert.ok(dialog.includes('onOverlayChange(true)'));
  assert.ok(dialog.includes('onScaleXChange(event.target.value)'));
  assert.ok(dialog.includes('onScaleYChange(event.target.value)'));
  assert.ok(dialog.includes('onScaleZChange(event.target.value)'));
  assert.ok(dialog.includes('onUniformScaleChange(event.target.checked)'));
  assert.ok(dialog.includes('onRotationChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertXChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertYChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertZChange(event.target.value)'));
  assert.equal(dialog.split('disabled={submitting || uniformScale}').length - 1, 2,
    'Y and Z are disabled while Uniform Scale is checked');
  assert.ok(dialog.includes('checked={uniformScale}'));
  assert.ok(dialog.includes('defaultChecked={false} disabled'),
    'the unmodelled official controls are disabled placeholders');
  assert.ok(dialog.includes('aria-expanded={detailsOpen}'), 'Hide Details is a real toggle');
  assert.ok(dialog.includes("? t('references.attach.hide_details')"));
  assert.ok(dialog.includes(": t('references.attach.show_details')"));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.ok(dialog.includes('onClick={() => { void browse(); }}'),
    'Browse is a real button');
  assert.equal(dialog.includes("t('references.attach.browse_reason')"), false,
    'the retired disabled-browse reason is gone');
  assert.equal(dialog.includes('type="file"'), false,
    'no browser file input pretends to pick a local path');
  assert.equal(dialog.includes("t('references.attach.confirm')"), false,
    'the retired confirm paragraph is no longer rendered');
  assert.equal(dialog.includes("t('references.attach.scale_hint')"), false,
    'the retired uniform-only scale hint is no longer rendered');
  assert.ok(panel.includes('attach.requestAttach'));
  assert.ok(classic.includes('attach.requestAttach'));
  assert.equal(panel.includes('REFERENCE_ACTIONS.map'), false,
    'Attach is not rendered from the action table');

  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), []);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), []);
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'attach')?.refusalKey, null,
    'Attach is a live action');
  assert.equal(refs.includes('references.refusal.attach'), false,
    'the retired attach refusal key is not referenced');
  assert.equal(refs.includes('references.refusal.bind'), false,
    'the retired bind refusal key is not referenced');
  assert.equal(refs.includes('classicxref.bind_unsupported'), false,
    'the retired classic bind code is not referenced');
});
