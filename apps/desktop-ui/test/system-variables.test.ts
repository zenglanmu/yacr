// System Variables dialog model + bare SYSVDLG selector + modelled status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { systemVariablesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { isSysvdlgArgument } from '../src/commands/argument-command-predicates.ts';
import {
  filterSystemVariables,
  isSystemVariableMonitorDialogCommand,
  isSystemVariablesDialogCommand,
  systemVariableRows,
  systemVariableSetCommand,
  systemVariableValueErrorKey,
  systemVariableWatchCommand,
  watchedSystemVariableRows,
} from '../src/cad/system-variables.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const live = { name: 'PDMODE', value: '3', kind: 'integer', absent: null, watched: true };
const absent = {
  name: 'CVPORT', value: null, kind: null,
  absent: 'setvar.not_stored: CVPORT is modelled but model space has no viewport', watched: false,
};
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare SYSVDLG opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG'), true);
  assert.equal(isSystemVariablesDialogCommand(' sysvdlg '), true);
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG PDMODE'), false);
  assert.equal(isSystemVariablesDialogCommand('SYSVDLG PDMODE 3'), false);
  assert.deepEqual(localSelectorFor('SYSVDLG', 'desktop'), { kind: 'systemVariables' });
  assert.deepEqual(localSelectorFor(' sysvdlg ', 'mobile'), { kind: 'systemVariables' });
  assert.equal(localSelectorFor('SYSVDLG PDMODE 3', 'desktop'), null);
  assert.equal(localSelectorFor('SYSVARMONITOR LIST', 'desktop'), null);
});

test('bare SYSVARMONITOR opens the monitor surface over watched rows', () => {
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR'), true);
  assert.equal(isSystemVariableMonitorDialogCommand(' sysvarmonitor '), true);
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR ADD PDMODE'), false);
  assert.equal(isSystemVariableMonitorDialogCommand('SYSVARMONITOR LIST'), false);
  assert.deepEqual(localSelectorFor('SYSVARMONITOR', 'desktop'), { kind: 'systemVariableMonitor' });
  assert.deepEqual(localSelectorFor(' sysvarmonitor ', 'mobile'), { kind: 'systemVariableMonitor' });
  assert.equal(localSelectorFor('SYSVARMONITOR ADD PDMODE', 'desktop'), null);
  assert.deepEqual(watchedSystemVariableRows([live, absent]), [live]);
});

test('the local SYSVDLG grammar admits reads, edits and case-preserving files', () => {
  for (const ok of [
    'PDMODE', 'PDMODE 3', 'SNAPUNIT 25', 'SAVE MixedCase.json',
    'RESTORE "/tmp/My File.json"', 'INSBASE 1,2,3',
  ]) {
    assert.equal(isSysvdlgArgument(ok), true, ok);
  }
  for (const bad of ['', 'SAVE', 'RESTORE', 'SAVE a b', 'RESTORE ""']) {
    assert.equal(isSysvdlgArgument(bad), false, bad);
  }
  const doc = { documentLabel: 'plan.dwg', loading: false };
  for (const line of ['SYSVDLG PDMODE', 'SYSVDLG PDMODE 3', 'SYSVDLG SAVE MixedCase.json']) {
    assert.equal(admitCommandText(line, { status: doc }).kind, 'admitted', line);
  }
  const save = 'SYSVDLG SAVE MixedCase.json';
  assert.equal(commandTextForHost(splitCommandText(save), save), save, 'file path keeps case');
  assert.equal(systemVariableValueErrorKey(''), 'system_variables.error.value_required');
  assert.equal(systemVariableValueErrorKey('3\n0'), 'system_variables.error.value_invalid');
  assert.equal(systemVariableValueErrorKey(' 3 '), null);
  assert.equal(systemVariableSetCommand('pdmode', '3'), 'SYSVDLG PDMODE 3');
  assert.equal(systemVariableSetCommand('PDMODE', ''), null);
  assert.equal(systemVariableWatchCommand('pdmode', false), 'SYSVARMONITOR ADD PDMODE');
  assert.equal(systemVariableWatchCommand('PDMODE', true), 'SYSVARMONITOR REMOVE PDMODE');
  assert.equal(systemVariableWatchCommand('', false), null);
  assert.deepEqual(filterSystemVariables([live, absent], 'viewport'), [absent]);
  assert.deepEqual(filterSystemVariables([live, absent], 'INTEGER'), [live]);
  assert.deepEqual(filterSystemVariables([live, absent], ''), [live, absent]);
  assert.deepEqual(systemVariableRows({ systemVariables: [live, absent] }), [live, absent]);
  assert.deepEqual(systemVariableRows(null), []);
});

test('systemVariables status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, systemVariables: [live, absent] });
  assert.equal(systemVariablesOf(status).length, 2);
  assert.equal(systemVariablesOf(status)[0].watched, true);
  assert.equal(systemVariablesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...live, name: '' },
    { ...live, value: null },
    { ...live, kind: null },
    { ...live, absent: 'reason' },
    { ...absent, value: '3', kind: 'integer' },
    { ...live, watched: 'yes' },
    { ...live, value: null, kind: 'integer' },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, systemVariables: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the System Variables dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/SystemVariablesDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('systemVariableRows(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './system-variables.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly systemVariables: boolean'));
  assert.ok(surfaces.includes('export function openSystemVariablesDialog()'));
  assert.ok(surfaces.includes('export function closeSystemVariablesDialog()'));
  assert.ok(surfaces.includes('readonly systemVariableMonitor: boolean'));
  assert.ok(surfaces.includes('export function openSystemVariableMonitor()'));
  assert.ok(surfaces.includes('export function closeSystemVariableMonitor()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.systemVariables ? <SystemVariablesDialog onClose={closeSystemVariablesDialog} /> : null}'));
  assert.ok(chrome.includes('{state.systemVariableMonitor ? <SystemVariablesDialog monitor onClose={closeSystemVariableMonitor} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openSystemVariablesDialog,'));
  assert.ok(app.includes('openSystemVariableMonitor,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'systemVariables': openSystemVariablesDialog(); break;"));
  assert.ok(selectors.includes("case 'systemVariableMonitor': openSystemVariableMonitor(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['system_variables.title', 'system_variables.hint',
      'system_variables.no_document', 'system_variables.variables', 'system_variables.filter',
      'system_variables.filter_placeholder', 'system_variables.empty', 'system_variables.no_match',
      'system_variables.not_stored', 'system_variables.watched',
      'system_variables.selected_section', 'system_variables.kind', 'system_variables.value',
      'system_variables.absent_detail', 'system_variables.edit_section',
      'system_variables.value_label', 'system_variables.apply', 'system_variables.reset',
      'system_variables.watch', 'system_variables.unwatch', 'system_variables.monitor_note',
      'system_variables.error.value_required', 'system_variables.error.value_invalid',
      'system_variables.error.failed', 'system_variables.watched_only',
      'system_variable_monitor.title', 'system_variable_monitor.hint',
      'system_variable_monitor.no_watched', 'draw.kind.sysvdlg', 'draw.kind.sysvdlg.hint',
      'draw.kind.sysvarmonitor', 'draw.kind.sysvarmonitor.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.sysvdlg.hint'], /System Variables dialog/i);
  assert.match(en['draw.kind.sysvdlg.hint'], /never \.svf/i);
  assert.match(en['draw.kind.sysvdlg.hint'], /NOT IMPLEMENTED/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /System Variable Monitor surface/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /never persisted/i);
});
