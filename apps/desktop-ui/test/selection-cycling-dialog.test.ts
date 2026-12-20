// SELECTIONCYCLING = 2: the floating candidate dialog built from the host's
// real `candidateRows`, its cycle-only activation semantics and its keyboard
// policy (Enter cycles outside text entry, Escape closes without cycling).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  selectionCycleStepsTo,
  selectionCyclingList,
  selectionCyclingModal,
} from '../src/cad/cad-status-shape.ts';
import { selectionCycleDialogKeyAction } from '../src/shell/selection-cycle-dialog.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const realRows = [
  { index: 0, kind: 'AcDbLine', layer: '0', handle: '1A' },
  { index: 1, kind: 'AcDbCircle', layer: 'WALLS', instance: '3' },
  { index: 2, kind: 'AcDbLine', layer: 'WALLS', subElement: 'face0' },
];

const statusOf = (overrides = {}) => ({
  selectionCycling: {
    value: 2,
    enabled: true,
    candidates: 3,
    index: 1,
    candidateRows: realRows,
    ...overrides,
  },
});

const withoutRows = (overrides = {}) => {
  const status = statusOf(overrides);
  delete status.selectionCycling.candidateRows;
  return status;
};

test('value 2 opens the candidate dialog only with real candidate rows', () => {
  assert.deepEqual(selectionCyclingModal(statusOf()), { index: 1, rows: realRows });
  for (const index of [null, 0, 1, 2]) {
    assert.deepEqual(
      selectionCyclingModal(statusOf({ index })),
      { index, rows: realRows },
      `index ${index}`,
    );
  }
  // Values 0/1 and the remembered-off negatives never open the dialog; value 1
  // keeps the simplified list box on the very same rows.
  for (const [value, enabled] of [[0, false], [1, true], [-1, false], [-2, false]]) {
    assert.equal(selectionCyclingModal(statusOf({ value, enabled })), null, `value ${value}`);
  }
  assert.deepEqual(selectionCyclingList(statusOf({ value: 1 })), { index: 1, rows: realRows });
  // No real labels (an older host that reports only the count): no dialog, no
  // invented rows.
  assert.equal(selectionCyclingModal(withoutRows()), null);
  assert.equal(selectionCyclingList(withoutRows()), null);
  // Fewer than two real candidates is not a cycle, and malformed blocks are
  // refused as a whole rather than rendering a candidate dialog.
  assert.equal(
    selectionCyclingModal(statusOf({ candidates: 1, index: 0, candidateRows: [realRows[0]] })),
    null,
  );
  assert.equal(selectionCyclingModal(statusOf({ candidates: 0, index: null, candidateRows: [] })), null);
  assert.equal(selectionCyclingModal(statusOf({ index: 3 })), null);
  assert.equal(selectionCyclingModal(statusOf({ enabled: false })), null);
  assert.equal(selectionCyclingModal(statusOf({ candidateRows: realRows.slice(0, 2) })), null);
  assert.equal(selectionCyclingModal(null), null);
});

test('a clicked row cycles through the real input to reach that candidate', () => {
  const list = (index, rows = realRows) => ({ index, rows });
  // No live step yet: the host's first step selects index 1 (index 0 is what a
  // click already selects), then advances; reaching index 0 wraps around.
  assert.equal(selectionCycleStepsTo(list(null), 0), 3);
  assert.equal(selectionCycleStepsTo(list(null), 1), 1);
  assert.equal(selectionCycleStepsTo(list(null), 2), 2);
  // A live step advances `(index + 1) % count`; the current row needs no input.
  for (const [current, target, expected] of [
    [0, 0, 0], [0, 1, 1], [0, 2, 2],
    [1, 1, 0], [1, 2, 1], [1, 0, 2],
    [2, 2, 0], [2, 0, 1], [2, 1, 2],
  ]) {
    assert.equal(selectionCycleStepsTo(list(current), target), expected, `${current}->${target}`);
  }
  // Only a real row index can be reached; nothing imaginary is selected.
  for (const bad of [-1, 3, 1.5, Number.NaN]) {
    assert.equal(selectionCycleStepsTo(list(1), bad), null, String(bad));
  }
  assert.equal(selectionCycleStepsTo(list(null, realRows.slice(0, 2)), 0), 2);
  assert.equal(selectionCycleStepsTo(list(null, realRows.slice(0, 1)), 0), null);
});

test('Escape closes without cycling and Enter cycles only outside text entry', () => {
  const context = (overrides = {}) => ({
    typing: false, popupOpen: false, canCycle: true, ...overrides,
  });
  const key = (keyName, overrides = {}) => ({ key: keyName, ...overrides });
  // Escape closes the dialog even when the command line keeps focus, and it
  // only ever resolves to `close` (never `cycle`).
  for (const typing of [false, true]) {
    assert.equal(selectionCycleDialogKeyAction(key('Escape'), context({ typing })), 'close');
  }
  // Enter is the same cycle step as Shift+Space, but a text-entry target keeps
  // its own Enter (command submit) and an unavailable lane claims nothing.
  assert.equal(selectionCycleDialogKeyAction(key('Enter'), context()), 'cycle');
  assert.equal(selectionCycleDialogKeyAction(key('Enter'), context({ typing: true })), null);
  assert.equal(selectionCycleDialogKeyAction(key('Enter'), context({ canCycle: false })), null);
  assert.equal(selectionCycleDialogKeyAction(key('Enter'), context({ popupOpen: true })), null);
  assert.equal(selectionCycleDialogKeyAction(key('Enter', { repeat: true }), context()), null);
  assert.equal(selectionCycleDialogKeyAction(key('Enter', { isComposing: true }), context()), null);
  for (const modifier of [{ ctrlKey: true }, { metaKey: true }, { altKey: true }]) {
    assert.equal(selectionCycleDialogKeyAction(key('Enter', modifier), context()), null);
    assert.equal(selectionCycleDialogKeyAction(key('Escape', modifier), context()), null);
  }
  // Every other key belongs to the shell/command line untouched.
  for (const other of [' ', 'a', 'ArrowDown', 'Tab', 'Delete']) {
    assert.equal(selectionCycleDialogKeyAction(key(other), context()), null, other);
  }
});

test('the value-2 dialog renders real rows, highlights the live index and states the cycle semantics', async () => {
  const component = await readModule('components/SelectionCycleList.tsx');
  assert.ok(component.includes('selectionCyclingList(shell.status)'));
  assert.ok(component.includes('selectionCyclingModal(shell.status)'));
  assert.ok(component.includes('const isModal = modal !== null;'));
  assert.ok(component.includes('if (isModal && dismissed) return null;'));
  assert.ok(component.includes('if (isModal) {'));
  // Modal dialog semantics; it never traps focus (aria-modal=false) and is not
  // in the tab order (tabIndex=-1 on rows and the close button).
  assert.ok(component.includes('role="dialog"'));
  assert.ok(component.includes('aria-modal="false"'));
  assert.ok(component.includes('aria-labelledby={titleId}'));
  assert.ok(component.includes('aria-describedby={hintId}'));
  assert.ok(component.includes('data-selection-cycle-modal=""'));
  // Real labels, real live highlight; no invented row or identity.
  assert.ok(component.includes('list.rows.map(row => {'));
  assert.ok(component.includes('selectionCycleCandidateLabel(row, t)'));
  assert.ok(component.includes('const active = list.index === row.index;'));
  assert.ok(component.includes('aria-selected={active}'));
  assert.ok(component.includes('role="listbox"'));
  // Click, double click and Enter all go through the same cycle step; there is
  // no direct candidate-select wire to fake.
  assert.ok(component.includes('onClick={cycleOnce}'));
  assert.ok(component.includes('onDoubleClick={event => { event.preventDefault(); }}'));
  assert.ok(component.includes('useSelectionCycleDialogKeys({'));
  assert.ok(component.includes('data-candidate-index={row.index}'));
  assert.ok(component.includes('selectionCycleStepsTo(list, target)'));
  assert.ok(component.includes('setChannelUnavailable(!accepted)'));
  assert.ok(component.includes("t('status.selection_cycling.dialog_hint')"));
  assert.ok(component.includes("t('status.selection_cycling.dialog_close')"));
  assert.ok(component.includes('onClick={() => setDismissed(true)}'));
  assert.equal(/select_candidate|kind:\s*'cycle_selection'|pushInput|invoke\(/.test(component), false);
  // The list box path for values 0/1 survives unchanged.
  assert.ok(component.includes('role="group"'));
  assert.ok(component.includes("t('status.selection_cycling.list_label')"));
});

test('the dialog key hook gates text entry and popups and is installed only while open', async () => {
  const hook = await readModule('shell/use-selection-cycle-dialog.ts');
  assert.ok(hook.includes('if (!active) return undefined;'));
  assert.ok(hook.includes('isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement)'));
  assert.ok(hook.includes('isErrorReportVisible()'));
  assert.ok(hook.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(hook.includes('event.preventDefault();'));
  assert.ok(hook.includes('event.stopPropagation();'));
  assert.ok(hook.includes('selectionCycleDialogKeyAction(event, {'));
  assert.ok(hook.includes('if (action === \'close\') onClose();'));
  assert.ok(hook.includes('else onCycle();'));
  // The component itself still takes no focus and no direct key handler.
  const component = await readModule('components/SelectionCycleList.tsx');
  assert.equal(component.includes('onKeyDown'), false);
  assert.equal(component.includes('addEventListener'), false);
  assert.equal(component.includes('autoFocus'), false);
});

test('value 0/1 never mount the dialog and the real list box stays value-1 only', async () => {
  const css = await readModule('components/selection-cycle-list.css');
  assert.ok(css.includes('.selection-cycle-list--dialog {'));
  assert.ok(css.includes('left: 50%;'));
  assert.ok(css.includes('top: 50%;'));
  assert.equal(css.includes('position: fixed'), false);
  assert.ok(css.includes('left: 12px;'));
  // The dialog is a modifier of the same overlay; the base list box keeps its
  // absolute, non-layout placement.
  const component = await readModule('components/SelectionCycleList.tsx');
  assert.ok(component.includes('selection-cycle-list selection-cycle-list--dialog'));
  assert.ok(component.includes("data-selection-cycle-readonly={readOnly ? 'true' : undefined}"));
});

test('the dialog copy is bilingual, cycle-only and names no reference product', async () => {
  for (const key of [
    'status.selection_cycling.dialog_hint',
    'status.selection_cycling.dialog_close',
    'status.selection_cycling.list_title',
    'status.selection_cycling.read_only',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.notEqual(zh[key], en[key], `untranslated ${key}`);
    assert.ok(!/auto\s*cad|2024/i.test(zh[key]), `${key} zh names the reference product`);
    assert.ok(!/auto\s*cad|2024/i.test(en[key]), `${key} en names the reference product`);
  }
  // The hint states the real selection semantics: same input as Shift+Space,
  // no direct row pick, Escape closes without changing the selection.
  for (const text of [zh['status.selection_cycling.dialog_hint'], en['status.selection_cycling.dialog_hint']]) {
    assert.ok(text.includes('Shift+Space'), 'must name the shared cycle input');
    assert.ok(text.includes('Enter'), 'must name Enter');
    assert.ok(text.includes('Esc'), 'must name Escape');
  }
  // Every selection-cycling catalog entry stays product-name free.
  for (const catalog of [zh, en]) {
    for (const [key, text] of Object.entries(catalog)) {
      if (!key.startsWith('status.selection_cycling.')) continue;
      assert.ok(!/auto\s*cad|2024/i.test(text), `${key} names the reference product`);
    }
  }
});
