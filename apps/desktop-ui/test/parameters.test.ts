// Parameters Manager: the pure wire model, the store state machine and the
// chrome wiring (ADR-0043 D9).
//
// No DOM is rendered. The model tests pin the normalisation and the exact
// `-PARAMETERS …` spellings the panel sends; the store tests pin single flight,
// the never-optimistic read-back and the host's own refusal retention; the
// wiring tests pin the ribbon entry, the two chrome-local words, the catalog
// rows and the case-preserving typed tail.
import test from 'node:test';
import assert from 'node:assert/strict';
import { isDashParametersArgument } from '../src/commands/argument-extras-grammar.ts';
import {
  PARAMETERS_CLOSE_COMMAND,
  PARAMETERS_COMMAND,
  configActivationCommand,
  configDescriptionCommand,
  createConfigCommand,
  createParamCommand,
  deleteConfigCommand,
  deleteParamCommand,
  formatParamNumber,
  formatParamValue,
  isKindToken,
  isParametersCloseCommand,
  isParametersCommand,
  paramKindKey,
  paramStatusKey,
  paramTargetToken,
  parseParamListAnswer,
  renameConfigCommand,
  renameParamCommand,
  setParamValueCommand,
} from '../src/params/params.ts';
import { createParamsStore } from '../src/params/params-store.ts';
import {
  closeParamsPanel,
  openParamsPanel,
  paramsPanelSnapshot,
  resetParamsPanel,
  toggleParamsPanel,
} from '../src/params/panel.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import {
  admitCommandText,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { queueCadCommand } from '../src/cad/cad-command.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { answer, fakeInvoke, noWait, wireRow } from "./list-answer.ts";

test('App and Workspace open one chrome-local panel, never a router command', async () => {
  // The shell value consults the action table (it moved out of the entry file).
  const app = await readModule('shell/shell-value.ts');
  // The action table lives in `chrome/panel-actions.ts` (the shell is at the code
  // gate); the shell value consults it instead of one branch per panel.
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /import \{ openBimPanel \} from '\.\.\/bim\/panel\.ts';/);
  assert.match(actions, /import \{ openParamsPanel \} from '\.\.\/params\/panel\.ts';/);
  assert.match(actions, /parameters: openParamsPanel/);
  assert.match(app, /import \{ PANEL_ACTIONS \} from '\.\.\/chrome\/panel-actions\.ts';/);
  assert.match(app, /else if \(PANEL_ACTIONS\[action\]\) PANEL_ACTIONS\[action\]\(\);/);
  assert.doesNotMatch(app, /parameters[^\n]*runCommand/);

  const workspace = await readModule('components/Workspace.tsx');
  assert.match(workspace, /import \{ ParamsPanel \} from '\.\/ParamsPanel\.tsx';/);
  assert.match(workspace, /const paramsOpen = useParamsPanelOpen\(\);/);
  assert.match(workspace, /const showParams = palettesAvailable && paramsOpen;/);
  assert.match(workspace, /windowKey="params"/);
  assert.match(workspace, /showParams && !shell\.mobile/);
  assert.match(workspace, /showParams && shell\.mobile/);
});

test('PARAMETERS opens and PARAMETERSCLOSE closes the same store, idempotently', () => {
  resetParamsPanel();
  assert.deepEqual(localSelectorFor('PARAMETERS', 'desktop'), { kind: 'parameters' });
  assert.deepEqual(localSelectorFor('  parameters ', 'mobile'), { kind: 'parameters' });
  assert.deepEqual(localSelectorFor('PARAMETERSCLOSE', 'desktop'), { kind: 'parametersClose' });
  // A dashed line is the router's command-line form and never a local selector.
  assert.equal(localSelectorFor('-PARAMETERS SET r 2', 'desktop'), null);
  assert.equal(localSelectorFor('PARAMETERS 1', 'desktop'), null);

  assert.equal(paramsPanelSnapshot(), false);
  openParamsPanel();
  openParamsPanel();
  assert.equal(paramsPanelSnapshot(), true, 'a repeat open is a no-op, not a toggle');
  toggleParamsPanel();
  assert.equal(paramsPanelSnapshot(), false);
  closeParamsPanel();
  closeParamsPanel();
  assert.equal(paramsPanelSnapshot(), false, 'a repeat close is a success');
});

test('the three names are catalogued once with their catalog copy', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const rows = {
    PARAMETERS: 'draw.kind.parameters',
    PARAMETERSCLOSE: 'draw.kind.parametersclose',
    '-PARAMETERS': 'draw.kind.dashparameters',
  };
  for (const [id, key] of Object.entries(rows)) {
    const matches = COMMAND_CATALOG.filter(row => row.id === id);
    assert.equal(matches.length, 1, `${id} must be catalogued once`);
    assert.equal(matches[0].labelKey, key);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.equal(typeof catalog[`${key}.hint`], 'string', `${locale} missing ${key}.hint`);
    }
    // The two bare words are chrome-local; the dashed one is a router selector.
    assert.equal(
      LOCAL_CHROME_COMMANDS.includes(id),
      id !== '-PARAMETERS',
      `${id} chrome-local classification`,
    );
  }
});

test('admission preserves a typed parameter name and expression verbatim', async () => {
  const loaded = {
    documentLabel: 'fixture.dwg',
    entityCount: 1,
    loading: false,
    canOpen: true,
    canNew: true,
    canSave: true,
    canPlot: true,
    canFit: true,
  };
  // The bare words need no vocabulary and no document.
  setCommandCatalog([]);
  assert.equal(admitCommandText('PARAMETERS', { status: null }).kind, 'admitted');
  assert.equal(admitCommandText('PARAMETERSCLOSE', { status: null }).kind, 'admitted');
  setCommandCatalog(HOST_NAMES);

  const admitted = admitCommandText('-PARAMETERS SET "My Width" q * 2', { status: loaded });
  assert.equal(admitted.kind, 'admitted');
  assert.equal(admitted.command, '-PARAMETERS SET "My Width" q * 2');

  const { invoke, calls } = fakeInvoke(() => ({ accepted: true }));
  const result = await queueCadCommand(invoke, '-PARAMETERS SET "My Width" q * 2', loaded, false);
  assert.equal(result.kind, 'accepted');
  assert.deepEqual(calls, [['cad_command', { command: '-PARAMETERS SET "My Width" q * 2' }]]);

  // A shape that cannot be a -PARAMETERS line is refused before IPC.
  for (const line of ['-PARAMETERS FROB r', '-PARAMETERS DELETE', '-PARAMETERS NEW r length']) {
    assert.equal(admitCommandText(line, { status: loaded }).kind, 'unsupported', line);
  }
});
