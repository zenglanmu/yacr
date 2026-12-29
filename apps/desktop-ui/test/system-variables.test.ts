// System Variables dialog model + bare SYSVDLG selector + modelled status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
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
  SYSTEM_VARIABLE_METADATA,
  systemVariableMetadata,
  systemVariableReferenceSavedInKey,
  systemVariableSavedInLabel,
  systemVariableSavedInKey,
  systemVariableRows,
  systemVariableSetCommand,
  systemVariableValueErrorKey,
  systemVariableWatchCommand,
  watchedSystemVariableRows,
} from '../src/cad/system-variables.ts';
import { PERSISTED_DRAWING_VARIABLES, absent, baseStatus, en, live, zh } from "./bare-sysvdlg.ts";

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
  assert.match(en['draw.kind.sysvdlg.hint'], /not supported/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /System Variable Monitor surface/i);
  assert.match(en['draw.kind.sysvarmonitor.hint'], /never persisted/i);
});

test('System Variables copy carries no development wording or reference notes', () => {
  const DEV_EN = /not modelled|not modeled|this build|reference implementation|\bhost\b|registry|session-only|modelled|not active yet|本构建|未建模|参考实现|宿主|注册表/i;
  const DEV_ZH = /本构建|未建模|参考实现|宿主|注册表|会话级|仅会话|建模|尚未生效|待实现/;
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('system_variables.') && !key.startsWith('system_variable_monitor.')) continue;
    if (key.startsWith('system_variables.reference.') || key === 'system_variables.saved_in_with_reference') continue;
    assert.equal(DEV_EN.test(value), false, `${key}: ${value}`);
  }
  for (const [key, value] of Object.entries(zh)) {
    if (!key.startsWith('system_variables.') && !key.startsWith('system_variable_monitor.')) continue;
    if (key.startsWith('system_variables.reference.') || key === 'system_variables.saved_in_with_reference') continue;
    assert.equal(DEV_ZH.test(value), false, `${key}: ${value}`);
  }
  assert.equal(en['system_variables.hint'], 'Browse and edit system variables. Apply sets the value; Watch tracks changes.');
  assert.equal(zh['system_variables.hint'], '浏览并编辑系统变量。应用将设置该值；监视将跟踪其变化。');
  assert.equal(en['system_variables.desc.osmode'].includes('reference implementation'), false);
  assert.equal(zh['system_variables.desc.osmode'].includes('参考实现'), false);
  assert.equal(en['system_variables.desc.zoomwheel'].includes('registry'), false);
  assert.equal(zh['system_variables.desc.zoomwheel'].includes('注册表'), false);
});
