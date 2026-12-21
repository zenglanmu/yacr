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
  selectionCyclingBadge,
  selectionCyclingEnabled,
  selectionCyclingList,
  selectionCyclingToggleCommand,
  statusSelectionCycling,
} from '../src/cad/cad-status-shape.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { selectionCycleCandidateLabel } from '../src/cad/selection-cycle-list.ts';
import { createTranslator } from '../src/i18n.ts';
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
    // The host projects an empty stack while the variable is off; a claimed
    // overlap contradicting `value` is refused.
    { value: 0, enabled: false, candidates: 2, index: null },
    { value: -1, enabled: false, candidates: 1, index: null },
    // A cycling step cannot exist for fewer than two candidates.
    { value: 1, enabled: true, candidates: 1, index: 0 },
  ]) {
    assert.equal(statusSelectionCycling({ selectionCycling: bad }), null, JSON.stringify(bad));
  }
  // A single object under the pickbox is a valid, idle stack (no step yet).
  assert.deepEqual(
    statusSelectionCycling({
      selectionCycling: { value: 1, enabled: true, candidates: 1, index: null },
    }),
    { value: 1, enabled: true, candidates: 1, index: null },
  );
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
    { value: 0, enabled: false, candidates: 2, index: null },
    { value: 1, enabled: true, candidates: 1, index: 0 },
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

test('the SC i/n badge reads the host stack and hides when nothing is real', () => {
  // Absent block (an older host, or a host with no session): no badge, never a
  // guessed zero.
  for (const status of [null, undefined, {}, { selectionCycling: undefined }]) {
    assert.equal(selectionCyclingBadge(status), null);
  }
  // A real stack behind an off switch renders nothing. `enabled` is the host's
  // own flag, and the negative values are the documented remembered-off form.
  for (const value of [0, -1, -2]) {
    const status = { selectionCycling: { value, enabled: false, candidates: 3, index: null } };
    assert.equal(selectionCyclingBadge(status), null, `value ${value}`);
  }
  // Fewer than two candidates is not a cycle: 0 (none) and 1 (one object) both
  // render nothing.
  for (const candidates of [0, 1]) {
    const status = { selectionCycling: { value: 1, enabled: true, candidates, index: null } };
    assert.equal(selectionCyclingBadge(status), null, `candidates ${candidates}`);
  }
  // A real multi-candidate stack is the badge: the count and the candidate
  // `Shift+Space` last selected are the host's own, including "no step yet".
  assert.deepEqual(
    selectionCyclingBadge({ selectionCycling: { value: 1, enabled: true, candidates: 3, index: null } }),
    { index: null, count: 3 },
  );
  for (const index of [0, 1, 2]) {
    assert.deepEqual(
      selectionCyclingBadge({ selectionCycling: { value: 2, enabled: true, candidates: 3, index } }),
      { index, count: 3 },
      `index ${index}`,
    );
  }
  // A malformed block is a contract violation, not a badge: the strict reader
  // refuses it as a whole, so the badge cannot render invented numbers.
  for (const bad of [
    { value: 3, enabled: true, candidates: 3, index: null },
    { value: 1, enabled: false, candidates: 3, index: null },
    { value: 0, enabled: true, candidates: 3, index: null },
    { value: 1, enabled: true, candidates: 3, index: 3 },
    { value: 1, enabled: true, candidates: 3, index: -1 },
    { value: 1, enabled: true, candidates: MAX_SELECTION_CYCLE_CANDIDATES + 1, index: null },
  ]) {
    assert.equal(selectionCyclingBadge({ selectionCycling: bad }), null, JSON.stringify(bad));
  }
});

test('the status bar renders the real SC i/n badge, clickable when a channel exists', async () => {
  const source = await readModule('components/StatusBar.tsx');
  assert.ok(source.includes('statusSelectionCycling(shell.status)'));
  assert.ok(source.includes("{selectionCycling ? ("));
  assert.ok(source.includes("label={t('status.toggle.selection_cycling')}"));
  assert.ok(source.includes('on={selectionCycling.enabled}'));
  assert.ok(source.includes("disabled={!shell.canCommand('SETVAR SELECTIONCYCLING 0')}"));
  assert.ok(source.includes('selectionCyclingToggleCommand(shell.status)'));
  // The badge comes only from the real-stack reader (on + more than one
  // candidate), so an off switch or a single object never renders one.
  assert.ok(source.includes('selectionCyclingBadge(shell.status)'));
  assert.ok(source.includes('data-selection-cycle={selectionBadge.index === null'));
  // Clicking the badge and pressing Shift+Space send the same host input; the
  // badge never selects a candidate by injected identity.
  assert.ok(source.includes('const selectionCycleAction = shell.cycleSelection;'));
  assert.ok(source.includes('selectionCycleAction();'));
  assert.ok(source.includes('onClick={cycleSelectionOnce}'));
  assert.ok(source.includes('onMouseDown={event => { event.preventDefault(); }}'));
  assert.ok(source.includes("selectionCycleAction === null\n      ? 'status.selection_cycling.read_only'"));
  // The read-only branch remains a labelled `<output>` with no click handler,
  // and the no-channel badge never pretends a cycle happened.
  const readonlyAt = source.indexOf('data-selection-cycle-readonly="true"');
  const outputStart = source.lastIndexOf('<output', readonlyAt);
  const readonlyOutput = source.slice(outputStart, source.indexOf('</output>', readonlyAt));
  assert.ok(outputStart > 0 && readonlyOutput.includes('data-selection-cycle-readonly="true"'));
  assert.ok(!readonlyOutput.includes('onClick'));
  assert.ok(readonlyOutput.includes('aria-label'));
  // The body shows the host's real count/index and localized meaning; no row
  // names are hardcoded in the status bar (the list component owns those).
  assert.ok(source.includes('{selectionBadgeBody}'));
  assert.ok(source.includes("t('status.selection_cycling.badge'"));
  assert.ok(source.includes("t('status.selection_cycling.badge_idle'"));
  assert.ok(source.includes("t('status.selection_cycling.badge_meaning'"));
  assert.ok(source.includes("t('status.selection_cycling.badge_idle_meaning'"));
});

test('the Drafting Settings page has one live Allow control and disabled list-box placeholders', async () => {
  const source = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-selection-cycling-tab.tsx'),
  ].join('\n');
  assert.ok(source.includes('statusSelectionCycling(status)'));
  assert.ok(source.includes('selectionCyclingAllowCommand(selectionCycling.value, next)'));
  assert.ok(source.includes('checked={scOn}'));
  // The list box, its placement and the title bar remain disabled controls
  // inside the official group box with a short neutral reason.
  assert.ok(source.includes('drafting-settings__group-box'));
  assert.ok(source.includes('id="drafting-settings-sc-list-box"'));
  assert.ok(source.includes('id="drafting-settings-sc-title-bar"'));
  assert.ok(source.includes('data-pending="true"'));
  assert.ok(source.includes('title={reason}'));
  assert.equal(source.includes('boundary('), false);
  assert.equal(source.includes('pending_tag'), false);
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
    'status.selection_cycling.badge',
    'status.selection_cycling.badge_idle',
    'status.selection_cycling.badge_meaning',
    'status.selection_cycling.badge_idle_meaning',
    'drafting_settings.sc.unavailable',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
  }
  // Placeholders must exist in both languages for the count/value copy.
  for (const key of ['status.selection_cycling.candidates']) {
    assert.match(en[key], /\{\w+\}/, `en placeholder missing in ${key}`);
    assert.match(zh[key], /\{\w+\}/, `zh placeholder missing in ${key}`);
  }
});

test('the SC i/n badge copy is bilingual and names no reference product', () => {
  const placeholders = text => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  // Both locales carry the same placeholders, and the badge always has its
  // real count; only the indexed form has an index.
  for (const key of [
    'status.selection_cycling.badge',
    'status.selection_cycling.badge_idle',
    'status.selection_cycling.badge_meaning',
    'status.selection_cycling.badge_idle_meaning',
  ]) {
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `placeholder sets differ in ${key}`);
  }
  assert.deepEqual(placeholders(en['status.selection_cycling.badge']), ['count', 'index']);
  assert.deepEqual(placeholders(en['status.selection_cycling.badge_idle']), ['count']);
  // The translations are real copy, not a shared English fallback.
  assert.notEqual(zh['status.selection_cycling.badge_meaning'], en['status.selection_cycling.badge_meaning']);
  assert.notEqual(zh['status.selection_cycling.badge_idle_meaning'], en['status.selection_cycling.badge_idle_meaning']);
  // The badge's readout is the localized count/index form, never a name.
  assert.equal(en['status.selection_cycling.badge'], '{index}/{count}');
  assert.equal(zh['status.selection_cycling.badge'], '{index}/{count}');
  // No reference-product branding in the user-visible copy.
  for (const catalog of [zh, en]) {
    for (const key of [
      'status.selection_cycling.badge',
      'status.selection_cycling.badge_idle',
      'status.selection_cycling.badge_meaning',
      'status.selection_cycling.badge_idle_meaning',
    ]) {
      assert.ok(!/auto\s*cad|2024/i.test(catalog[key]), `${key} names the reference product`);
    }
  }
});

const realRows = [
  { index: 0, kind: 'AcDbLine', layer: '0', handle: '1A' },
  { index: 1, kind: 'AcDbCircle', layer: 'WALLS', instance: '3' },
  { index: 2, kind: 'AcDbLine', layer: 'WALLS', subElement: 'face0' },
];
const listBlock = (overrides = {}) => ({
  ...base,
  selectionCycling: {
    value: 1,
    enabled: true,
    candidates: 3,
    index: null,
    candidateRows: realRows,
    ...overrides,
  },
});

test('candidateRows must be exactly one real row per candidate and are validated strictly', () => {
  const parsed = parseCadStatus(listBlock({ index: 1 }));
  assert.deepEqual(parsed.selectionCycling.candidateRows, realRows);
  const info = selectionCyclingList(listBlock({ index: 1 }));
  assert.deepEqual(info, { index: 1, rows: realRows });
  // An older host that reports only the count is still valid; the list box has
  // no real labels to show, so it stays absent.
  assert.equal(selectionCyclingList(block(1, 3, 1)), null);
  assert.equal(statusSelectionCycling(block(1, 3, 1))?.candidateRows, undefined);

  for (const bad of [
    { candidateRows: {} },
    { candidateRows: realRows.slice(0, 1) },
    { candidateRows: [...realRows, { index: 3, kind: 'AcDbLine', layer: '0' }] },
    { candidateRows: [{ index: 1, kind: 'AcDbLine', layer: '0' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: '', layer: '0' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine', layer: '' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine', layer: '0', handle: 1 }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine', layer: '0', handle: '  ' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine', layer: '0', instance: '' }, realRows[1], realRows[2]] },
    { candidateRows: [{ index: 0, kind: 'AcDbLine', layer: '0', subElement: null }, realRows[1], realRows[2]] },
    { candidateRows: [null, realRows[1], realRows[2]] },
    { candidateRows: [[], realRows[1], realRows[2]] },
  ]) {
    const status = listBlock(bad);
    assert.equal(statusSelectionCycling(status), null, JSON.stringify(bad));
    assert.throws(() => parseCadStatus(status), /CAD_STATUS_INVALID/, JSON.stringify(bad));
  }
  // A host cannot exceed the real pick bound or claim labels for an empty stack.
  assert.equal(
    statusSelectionCycling(listBlock({ candidates: 20, candidateRows: realRows })),
    null,
  );
  assert.equal(
    statusSelectionCycling(listBlock({ candidates: 0, candidateRows: realRows })),
    null,
  );
});

test('the list box renders only real candidates and highlights the live index', () => {
  assert.equal(selectionCyclingList(null), null);
  assert.equal(selectionCyclingList(listBlock({ value: 0, enabled: false })), null);
  assert.equal(selectionCyclingList(listBlock({ value: -1, enabled: false })), null);
  assert.equal(
    selectionCyclingList(listBlock({ candidates: 1, candidateRows: [realRows[0]] })),
    null,
  );
  assert.equal(
    selectionCyclingList(listBlock({ candidates: 2, candidateRows: realRows })),
    null,
    'the block itself rejects a row/candidate mismatch',
  );
  for (const index of [null, 0, 1, 2]) {
    const info = selectionCyclingList(listBlock({ index }));
    assert.deepEqual(info, { index, rows: realRows }, `index ${index}`);
  }
});

test('SelectionCycleList maps real rows, clicks through Shift+Space and never steals keys', async () => {
  const component = await readModule('components/SelectionCycleList.tsx');
  assert.ok(component.includes('selectionCyclingList(shell.status)'));
  assert.ok(component.includes('list.rows.map(row => {'));
  assert.ok(component.includes('const active = list.index === row.index;'));
  assert.ok(component.includes("active ? 'is-active' : ''"));
  assert.ok(component.includes('aria-selected={active}'));
  assert.ok(component.includes('data-candidate-index={row.index}'));
  assert.ok(component.includes('data-active={active ? \'true\' : \'false\'}'));
  // Clicking a row sends the same input as Shift+Space (never a direct select).
  assert.ok(component.includes('const cycleSelection = shell.cycleSelection;'));
  assert.ok(component.includes('setChannelUnavailable(!accepted)'));
  assert.ok(component.includes('selectionCycleStepsTo(list, target)'));
  assert.ok(component.includes('onClick={cycleOnce}'));
  assert.ok(component.includes("t('status.selection_cycling.read_only')"));
  assert.ok(component.includes("t('status.selection_cycling.list_label')"));
  assert.ok(component.includes("t('status.selection_cycling.list_aria'"));
  assert.ok(component.includes('disabled={cycleSelection === null}'));
  // Keyboard: no key handler, no tab stop, and a click never moves focus from
  // the command line into the list.
  assert.ok(component.includes('tabIndex={-1}'));
  assert.ok(component.includes('onMouseDown={event => { event.preventDefault(); }}'));
  assert.equal(component.includes('onKeyDown'), false);
  assert.equal(component.includes('addEventListener'), false);
  assert.equal(component.includes('autoFocus'), false);
  assert.equal(component.includes('invoke('), false);
  // The list is mounted in the drawing area (never over the command line).
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('<SelectionCycleList />'));
  const css = await readModule('components/selection-cycle-list.css');
  assert.ok(css.includes('.selection-cycle-list {'));
  assert.ok(css.includes('position: absolute;'));
  assert.ok(css.includes('left: 12px;'));
  assert.equal(css.includes('position: fixed'), false);
  // The shared shell callback is the single Shift+Space input path.
  const app = await readAppSource();
  assert.ok(app.includes('cycleSelection'));
  assert.ok(app.includes("pushInput({ kind: 'cycle_selection' })"));
  assert.ok(app.includes("setError(t('status.selection_cycling.read_only'))"));
});

test('candidate row labels are bilingual and built only from host data', () => {
  const tEn = createTranslator({ en, 'zh-CN': zh }, 'en');
  const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');
  const withHandle = realRows[0];
  assert.equal(
    selectionCycleCandidateLabel(withHandle, tEn),
    'AcDbLine · Layer 0 · Handle 1A',
  );
  assert.ok(selectionCycleCandidateLabel(withHandle, tZh).includes('图层 0'));
  assert.ok(selectionCycleCandidateLabel(withHandle, tZh).includes('句柄 1A'));
  assert.ok(selectionCycleCandidateLabel(withHandle, tZh).includes('AcDbLine'));
  const withInstance = realRows[1];
  const instanceLabel = selectionCycleCandidateLabel(withInstance, tEn);
  assert.ok(instanceLabel.includes('Layer WALLS'));
  assert.ok(instanceLabel.includes('Instance 3'));
  assert.equal(instanceLabel.includes('Handle'), false);
  const withSub = realRows[2];
  const subLabel = selectionCycleCandidateLabel(withSub, tEn);
  assert.ok(subLabel.includes('Sub-element face0'));
  assert.equal(subLabel.includes('Instance'), false);
  // New catalog keys exist in both locales with identical placeholders.
  for (const key of [
    'status.selection_cycling.candidate_layer',
    'status.selection_cycling.candidate_handle',
    'status.selection_cycling.candidate_instance',
    'status.selection_cycling.candidate_sub_element',
    'status.selection_cycling.list_label',
    'status.selection_cycling.list_title',
    'status.selection_cycling.list_aria',
    'status.selection_cycling.read_only',
    'status.selection_cycling.cycle_action',
  ]) {
    assert.ok(zh[key] && en[key], `missing key ${key}`);
    assert.notEqual(zh[key], en[key], `untranslated key ${key}`);
    const placeholders = text => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `placeholders ${key}`);
    assert.ok(!/auto\s*cad|2024/i.test(zh[key]) && !/auto\s*cad|2024/i.test(en[key]), key);
  }
});
