// Selection cycling: the `SELECTIONCYCLING` status block, the documented Ctrl+W
// toggle mapping and the two UI surfaces that read them.
//
// The block is additive: an older host (or a host with no session) omits it, and
// every reader then renders nothing / disables rather than guessing `0`. When it
// is present, every field is validated strictly — a wrong value, a mismatched
// `enabled` flag or an index outside the stack is a contract violation.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAX_SELECTION_CYCLE_CANDIDATES,
  SELECTION_CYCLING_MAX,
  SELECTION_CYCLING_MIN,
  selectionCyclingAllowCommand,
  selectionCyclingEnabled,
  selectionCyclingToggleCommand,
  statusSelectionCycling,
} from '../src/cad/cad-status-shape.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const base = {
  documentLabel: 'fixture.dwg', entityCount: 3, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, canSave: true, canPlot: true, canFit: true,
  gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false,
  iblEnabled: false, backend: 'vulkan', adapter: null, camera: null,
  importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const block = (value, candidates = 0, index = null) => ({
  ...base,
  selectionCycling: { value, enabled: value > 0, candidates, index },
});

test('the block is tolerated when absent and validated strictly when present', () => {
  for (const status of [null, undefined, {}, { selectionCycling: undefined }]) {
    assert.equal(statusSelectionCycling(status), null);
  }
  // The meaningful values, including the remembered-off negatives, are read back
  // verbatim.
  for (const value of [SELECTION_CYCLING_MIN, -1, 0, 1, SELECTION_CYCLING_MAX]) {
    const status = { selectionCycling: { value, enabled: value > 0, candidates: 0, index: null } };
    assert.equal(statusSelectionCycling(status)?.value, value);
    assert.equal(selectionCyclingEnabled(value), value > 0);
  }
  // Malformed blocks are refused as a whole (no guessed off state).
  for (const bad of [
    { value: 3, enabled: true, candidates: 0, index: null },
    { value: -3, enabled: false, candidates: 0, index: null },
    { value: 1.5, enabled: true, candidates: 0, index: null },
    { value: '1', enabled: true, candidates: 0, index: null },
    // The derived flag must match `value > 0`, never disagree with it.
    { value: 0, enabled: true, candidates: 0, index: null },
    { value: 1, enabled: false, candidates: 0, index: null },
    { value: 1, enabled: true, candidates: -1, index: null },
    { value: 1, enabled: true, candidates: MAX_SELECTION_CYCLE_CANDIDATES + 1, index: null },
    { value: 1, enabled: true, candidates: 2, index: 2 },
    { value: 1, enabled: true, candidates: 2, index: -1 },
    { value: 1, enabled: true, candidates: 2, index: 1.5 },
  ]) {
    assert.equal(statusSelectionCycling({ selectionCycling: bad }), null, JSON.stringify(bad));
  }
});

test('parseCadStatus accepts the real block and refuses a malformed one', () => {
  const parsed = parseCadStatus(block(1, 3, 1));
  assert.deepEqual(parsed.selectionCycling, { value: 1, enabled: true, candidates: 3, index: 1 });
  // Absent is valid (older host): the payload still parses, the block stays
  // undefined rather than becoming a fabricated off state.
  assert.equal(parseCadStatus(base).selectionCycling, undefined);
  for (const bad of [
    { value: 5, enabled: true, candidates: 0, index: null },
    { value: 1, enabled: false, candidates: 0, index: null },
    { value: 1, enabled: true, candidates: 2, index: 2 },
    { value: 1, enabled: true, candidates: -1, index: null },
    null,
    'on',
  ]) {
    assert.throws(() => parseCadStatus({ ...base, selectionCycling: bad }), /CAD_STATUS_INVALID/);
  }
});

test('Ctrl+W and the status-bar chip share one documented SETVAR mapping', () => {
  // Official: 1 -> -1 -> 1, 2 -> -2 -> 2 (a negative value turns cycling off but
  // stores the setting); 0 has no stored level, so it enables the badge.
  const toggle = value => selectionCyclingToggleCommand(block(value));
  assert.equal(toggle(1), 'SETVAR SELECTIONCYCLING -1');
  assert.equal(toggle(2), 'SETVAR SELECTIONCYCLING -2');
  assert.equal(toggle(-1), 'SETVAR SELECTIONCYCLING 1');
  assert.equal(toggle(-2), 'SETVAR SELECTIONCYCLING 2');
  assert.equal(toggle(0), 'SETVAR SELECTIONCYCLING 1');
  // A host that does not report the block declines: the key keeps the webview's
  // meaning instead of writing a guessed value.
  assert.equal(selectionCyclingToggleCommand(base), null);
  assert.equal(selectionCyclingToggleCommand(null), null);
});

test('the Drafting Settings Allow checkbox writes only the documented values', () => {
  // Unchecking writes 0 (the display options off) rather than a negative value.
  assert.equal(selectionCyclingAllowCommand(1, false), 'SETVAR SELECTIONCYCLING 0');
  assert.equal(selectionCyclingAllowCommand(2, false), 'SETVAR SELECTIONCYCLING 0');
  assert.equal(selectionCyclingAllowCommand(0, false), null, 'already off: no write');
  // Checking restores a remembered level and never downgrades it to 1.
  assert.equal(selectionCyclingAllowCommand(-1, true), 'SETVAR SELECTIONCYCLING 1');
  assert.equal(selectionCyclingAllowCommand(-2, true), 'SETVAR SELECTIONCYCLING 2');
  assert.equal(selectionCyclingAllowCommand(0, true), 'SETVAR SELECTIONCYCLING 1');
  assert.equal(selectionCyclingAllowCommand(1, true), null, 'already on: no write');
  assert.equal(selectionCyclingAllowCommand(2, true), null);
});

test('the status bar renders a real SC chip and the real candidate count', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('statusSelectionCycling(shell.status)'));
  assert.ok(source.includes("{selectionCycling ? ("));
  assert.ok(source.includes("label={t('status.toggle.selection_cycling')}"));
  assert.ok(source.includes('on={selectionCycling.enabled}'));
  assert.ok(source.includes("disabled={!shell.canCommand('SETVAR SELECTIONCYCLING 0')}"));
  assert.ok(source.includes('selectionCyclingToggleCommand(shell.status)'));
  // The count/index readout only appears for a real overlap stack, and it is the
  // host's count/index, never a local tally.
  assert.ok(source.includes('selectionCycling.candidates > 1'));
  assert.ok(source.includes('selectionCycling.index === null'));
});

test('the Drafting Settings page has one live Allow control and pending list-box fields', async () => {
  const source = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(source.includes('statusSelectionCycling(status)'));
  assert.ok(source.includes('selectionCyclingAllowCommand(selectionCycling.value, next)'));
  assert.ok(source.includes('checked={scOn}'));
  // The list box, its placement and the title bar remain disabled placeholders.
  assert.ok(source.includes('id="drafting-settings-sc-list-box"'));
  assert.ok(source.includes('id="drafting-settings-sc-title-bar"'));
  assert.ok(source.includes("boundary('drafting_settings.unmodelled.selection_cycling')"));
});

test('the shortcut wiring claims Ctrl+W and Shift+Space through the real session', async () => {
  const shortcuts = await readModule('shell/use-shell-shortcuts.ts');
  assert.ok(shortcuts.includes('selectionCyclingCommand()'));
  assert.ok(shortcuts.includes("event.key === 'w' || event.key === 'W'"));
  assert.ok(shortcuts.includes("event.key === ' ' && event.shiftKey"));
  assert.ok(shortcuts.includes('cycleSelection()'));
  const app = await readAppSource();
  assert.ok(app.includes('selectionCyclingCommand: () => selectionCyclingToggleCommand(status)'));
  assert.ok(app.includes("pushInput({ kind: 'cycle_selection' })"));
  assert.ok(app.includes('pushInput'));
});

test('the selection-cycling catalog keys exist in both locales', () => {
  for (const key of [
    'status.toggle.selection_cycling',
    'status.selection_cycling.on',
    'status.selection_cycling.off',
    'status.selection_cycling.candidates',
    'drafting_settings.sc.status',
    'drafting_settings.sc.pending_behavior',
    'drafting_settings.sc.unavailable',
    'drafting_settings.unmodelled.selection_cycling',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
  }
  // Placeholders must exist in both languages for the count/value copy.
  for (const key of ['status.selection_cycling.candidates', 'drafting_settings.sc.status']) {
    assert.match(en[key], /\{\w+\}/, `en placeholder missing in ${key}`);
    assert.match(zh[key], /\{\w+\}/, `zh placeholder missing in ${key}`);
  }
});
