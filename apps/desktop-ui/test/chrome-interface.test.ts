// Contract tests for the 2026-11-12 interface wave: the chrome-local commands
// that answer typed words before `cad_command` and never reach the router.
//
// Fourteen visibility/window words in the first wave (`RIBBON`…`WSSETTINGS`) and
// three more in the amendment (`QCCLOSE`, `UPDATETHUMBSNOW`, `TOOLBAR`/
// `-TOOLBAR`). The two floats `TOOLPALETTES`/`PERFANALYZER`, their close words
// and the `TPNAVIGATE` tab word are the same kind of chrome-local selector. The
// suite pins the selector table, the resolution kinds, the catalog/ribbon/i18n
// surface, the visibility value (a set, never a toggle), the Quick View
// projection, the calculator arithmetic/memory, and the in-memory workspace
// store. No React DOM is rendered: the stores and models are pure.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CHROME_COMMAND_NAMES,
  CHROME_COMMANDS,
  dashToolbarVisibility,
  toolPalettesTab,
} from '../src/commands/chrome-commands.ts';
import { localSelectorFor, toolPalettesTabRefusalKey } from '../src/commands/local-selectors.ts';
import {
  admitCommandText,
  isLocalChromeCommand,
  isSupportedCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import {
  DEFAULT_CHROME_VISIBILITY,
  HIDDEN_CHROME_VISIBILITY,
  paletteChrome,
  withFileTabs,
  withPalettes,
  withRibbon,
} from '../src/chrome/visibility.ts';
import { quickViewDrawings, quickViewLayouts } from '../src/chrome/quick-view.ts';
import {
  INITIAL_CALC_STATE,
  appendCalcToken,
  backspaceCalc,
  calcCopyText,
  clearCalc,
  evaluateCalc,
  evaluateExpression,
  formatCalcNumber,
  memoryAddCalc,
  memoryClearCalc,
  memoryRecallCalc,
  setCalcExpression,
  toggleSignCalc,
} from '../src/chrome/quick-calc.ts';
import {
  DRAFTING_WORKSPACE_ID,
  WORKSPACE_PANEL_MAX_WIDTH,
  deleteWorkspace,
  renameWorkspace,
  requestApplyWorkspace,
  resetWorkspaces,
  saveWorkspace,
  workspaceName,
  workspacePreset,
  workspaceSnapshot,
} from '../src/chrome/workspaces.ts';
import {
  chromeSurfaceSnapshot,
  closePerformanceAnalyzer,
  closeQuickCalc,
  closeQuickView,
  closeToolPalettes,
  openPerformanceAnalyzer,
  openQuickCalc,
  openQuickView,
  openToolPalettes,
  openWorkspaceSelector,
  openWorkspaceSettings,
  refreshQuickView,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { CATALOG_SLUG, EXACT_WORD_WAVE, WAVE, iconNames, slug, visibility } from "./selector-table.ts";

test('workspaces save, rename, delete and apply in memory only', () => {
  resetWorkspaces();
  const initial = workspaceSnapshot();
  assert.equal(initial.currentId, DRAFTING_WORKSPACE_ID);
  assert.equal(initial.presets.length, 1);
  const builtin = workspacePreset(DRAFTING_WORKSPACE_ID);
  assert.equal(builtin.builtin, true);
  assert.equal(workspaceName(builtin, key => key), 'workspace.drafting_annotation');

  const saved = saveWorkspace('  Plot   Sheet  ', { ...visibility, ribbon: false }, 999);
  assert.equal(saved.ok, true);
  const preset = workspacePreset(saved.id);
  assert.equal(preset.name, 'Plot Sheet', 'internal whitespace collapses');
  assert.equal(preset.panelWidth, WORKSPACE_PANEL_MAX_WIDTH, 'the width is clamped to the palette ceiling');
  assert.equal(WORKSPACE_PANEL_MAX_WIDTH, 720, 'the preset range now matches the runtime resize ceiling');
  assert.equal(workspaceSnapshot().currentId, saved.id, 'saving makes it current');
  assert.equal(workspaceSnapshot().applyRevision, 0, 'saving does not repaint the running chrome');

  assert.deepEqual(saveWorkspace('plot sheet', visibility, 300), { ok: false, reason: 'duplicate' });
  assert.deepEqual(saveWorkspace('   ', visibility, 300), { ok: false, reason: 'empty' });
  assert.deepEqual(renameWorkspace(DRAFTING_WORKSPACE_ID, 'Nope'), { ok: false, reason: 'builtin' });
  assert.deepEqual(renameWorkspace(saved.id, 'Plot Sheet'), { ok: true });
  assert.equal(workspacePreset(saved.id).name, 'Plot Sheet');
  assert.deepEqual(renameWorkspace('workspace-404', 'X'), { ok: false, reason: 'unknown' });

  assert.equal(requestApplyWorkspace(DRAFTING_WORKSPACE_ID), true);
  assert.equal(workspaceSnapshot().applyRevision, 1);
  assert.equal(workspaceSnapshot().currentId, DRAFTING_WORKSPACE_ID);
  assert.equal(requestApplyWorkspace('workspace-404'), false);

  assert.equal(deleteWorkspace(DRAFTING_WORKSPACE_ID), false, 'the built-in cannot be deleted');
  assert.equal(deleteWorkspace(saved.id), true);
  assert.equal(workspacePreset(saved.id), null);
  assert.equal(workspaceSnapshot().presets.length, 1);
  resetWorkspaces();
});
