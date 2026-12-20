// The TextEditDialog's dialog-local undo/redo history.
//
// One history covers the raw draft string, so typing (content) and formatting
// (markup codes) share the same undo/redo steps; nothing here touches the
// drawing's undo stack. The tests pin coalescing (typing window, IME
// composition bursts, formatting as its own step), the bounded past, reset on
// open, explicit no-op boundaries and the IME/modifier-safe shortcut mapping.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  MTEXT_HISTORY_LIMIT,
  MTEXT_HISTORY_MERGE_MS,
  createMtextDraftHistory,
  mtextHistoryCanRedo,
  mtextHistoryCanUndo,
  recordMtextDraftHistory,
  redoMtextDraftHistory,
  resetMtextDraftHistory,
  textEditHistoryKeyAction,
  undoMtextDraftHistory,
} from '../src/cad/text-format-history.ts';

const MODULE_SOURCE = await readModule('cad/text-format-history.ts');

test('a fresh history starts from the boot draft with nothing to undo or redo', () => {
  const history = createMtextDraftHistory('Hello');
  assert.equal(history.present, 'Hello');
  assert.deepEqual(history.past, []);
  assert.deepEqual(history.future, []);
  assert.equal(mtextHistoryCanUndo(history), false);
  assert.equal(mtextHistoryCanRedo(history), false);
  assert.equal(createMtextDraftHistory(null).present, '');
  assert.equal(createMtextDraftHistory(7).present, '');
  const back = undoMtextDraftHistory(history);
  assert.equal(back.changed, false);
  assert.equal(back.raw, 'Hello');
  assert.equal(back.history, history);
  const forward = redoMtextDraftHistory(history);
  assert.equal(forward.changed, false);
  assert.equal(forward.raw, 'Hello');
});

test('typing edits merge inside the merge window and split after it', () => {
  let history = createMtextDraftHistory('');
  history = recordMtextDraftHistory(history, 'a', 'typing', 0);
  history = recordMtextDraftHistory(history, 'ab', 'typing', 500);
  history = recordMtextDraftHistory(history, 'abc', 'typing', 1000);
  assert.deepEqual(history.past, ['']);
  assert.equal(history.present, 'abc');
  // A pause longer than the window starts a new undo step.
  history = recordMtextDraftHistory(history, 'abcd', 'typing', 1000 + MTEXT_HISTORY_MERGE_MS + 1);
  assert.deepEqual(history.past, ['', 'abc']);
  assert.equal(history.present, 'abcd');
  const undo = undoMtextDraftHistory(history);
  assert.equal(undo.changed, true);
  assert.equal(undo.raw, 'abc');
  const redo = redoMtextDraftHistory(undo.history);
  assert.equal(redo.changed, true);
  assert.equal(redo.raw, 'abcd');
});

test('a formatting change is always its own undo step', () => {
  let history = createMtextDraftHistory('Hello');
  history = recordMtextDraftHistory(history, 'Hello!', 'typing', 100);
  history = recordMtextDraftHistory(history, '{\\LHello!}', 'format', 110);
  assert.equal(history.past.length, 2);
  const undo = undoMtextDraftHistory(history);
  assert.equal(undo.raw, 'Hello!');
  const undoAgain = undoMtextDraftHistory(undo.history);
  assert.equal(undoAgain.raw, 'Hello');
  // A formatting change right after another formatting change never merges.
  let formats = createMtextDraftHistory('A');
  formats = recordMtextDraftHistory(formats, '{\\L A}', 'format', 0);
  formats = recordMtextDraftHistory(formats, '{\\L\\K A}', 'format', 1);
  assert.deepEqual(formats.past, ['A', '{\\L A}']);
});

test('content and formatting share one undo/redo history', () => {
  let history = createMtextDraftHistory('Hello world');
  history = recordMtextDraftHistory(history, '{\\f|b1;Hello} world', 'format', 100);
  history = recordMtextDraftHistory(history, '{\\f|b1;Hello} there', 'typing', 200);
  assert.equal(history.present, '{\\f|b1;Hello} there');
  const undo = undoMtextDraftHistory(history);
  assert.equal(undo.raw, '{\\f|b1;Hello} world');
  const undoAgain = undoMtextDraftHistory(undo.history);
  assert.equal(undoAgain.raw, 'Hello world');
  const redo = redoMtextDraftHistory(undoAgain.history);
  assert.equal(redo.raw, '{\\f|b1;Hello} world');
  const redoAgain = redoMtextDraftHistory(redo.history);
  assert.equal(redoAgain.raw, '{\\f|b1;Hello} there');
});

test('an IME composition burst coalesces regardless of the time window', () => {
  let history = createMtextDraftHistory('A');
  history = recordMtextDraftHistory(history, 'AB', 'composition', 0);
  history = recordMtextDraftHistory(history, 'ABC', 'composition', 60_000);
  assert.deepEqual(history.past, ['A']);
  assert.equal(history.present, 'ABC');
  // The final input after compositionend arrives as typing; inside the window
  // it joins the same step instead of splitting it.
  history = recordMtextDraftHistory(history, 'ABCD', 'typing', 60_100);
  assert.deepEqual(history.past, ['A']);
  assert.equal(history.present, 'ABCD');
  // A later typing burst is a separate step; nothing merges into format.
  history = recordMtextDraftHistory(history, '{\\L ABCD}', 'format', 60_200);
  assert.equal(history.past.length, 2);
  const undo = undoMtextDraftHistory(history);
  assert.equal(undo.raw, 'ABCD');
});

test('the past is bounded and a new edit clears the redo future', () => {
  let history = createMtextDraftHistory('');
  for (let index = 1; index <= 5; index += 1) {
    history = recordMtextDraftHistory(history, String(index), 'format', index, 3);
  }
  assert.equal(history.present, '5');
  assert.deepEqual(history.past, ['2', '3', '4']);
  assert.equal(mtextHistoryCanUndo(history), true);
  const undo = undoMtextDraftHistory(history);
  assert.equal(undo.raw, '4');
  assert.equal(mtextHistoryCanRedo(undo.history), true);
  const edited = recordMtextDraftHistory(undo.history, '4x', 'typing', 1000);
  assert.equal(mtextHistoryCanRedo(edited), false);
  assert.deepEqual(edited.future, []);
  assert.equal(redoMtextDraftHistory(edited).changed, false);
  assert.equal(MTEXT_HISTORY_LIMIT >= 10, true);
  // A zero limit keeps the current draft but no undo step.
  const empty = recordMtextDraftHistory(createMtextDraftHistory(''), 'x', 'format', 0, 0);
  assert.equal(empty.present, 'x');
  assert.deepEqual(empty.past, []);
});

test('undo and redo at the boundaries are explicit no-ops', () => {
  const history = createMtextDraftHistory('start');
  const firstUndo = undoMtextDraftHistory(history);
  assert.equal(firstUndo.changed, false);
  assert.equal(firstUndo.raw, 'start');
  const firstRedo = redoMtextDraftHistory(history);
  assert.equal(firstRedo.changed, false);
  assert.equal(firstRedo.raw, 'start');
  // An unchanged draft is never recorded as a step.
  assert.equal(recordMtextDraftHistory(history, 'start', 'typing', 0), history);
  assert.equal(recordMtextDraftHistory(history, 42, 'typing', 0), history);
});

test('reset drops the history but keeps the supplied baseline', () => {
  let history = createMtextDraftHistory('boot');
  history = recordMtextDraftHistory(history, 'boot!', 'typing', 0);
  const reset = resetMtextDraftHistory('boot!');
  assert.equal(reset.present, 'boot!');
  assert.deepEqual(reset.past, []);
  assert.deepEqual(reset.future, []);
  assert.equal(mtextHistoryCanUndo(reset), false);
  assert.equal(resetMtextDraftHistory(null).present, '');
});

test('the shortcut mapping is IME and modifier safe', () => {
  assert.equal(textEditHistoryKeyAction({ key: 'z', ctrlKey: true }), 'undo');
  assert.equal(textEditHistoryKeyAction({ key: 'Z', metaKey: true }), 'undo');
  assert.equal(textEditHistoryKeyAction({ key: 'z', ctrlKey: true, shiftKey: true }), 'redo');
  assert.equal(textEditHistoryKeyAction({ key: 'y', ctrlKey: true }), 'redo');
  assert.equal(textEditHistoryKeyAction({ key: 'y', metaKey: true }), 'redo');
  // Shift+Ctrl+Y is not a redo chord this dialog claims.
  assert.equal(textEditHistoryKeyAction({ key: 'y', ctrlKey: true, shiftKey: true }), 'none');
  // A bare key or a different chord stays with the field.
  for (const event of [
    { key: 'z' },
    { key: 'y' },
    { key: 'a', ctrlKey: true },
    { key: 'z', ctrlKey: true, altKey: true },
    { key: 'z', metaKey: true, altKey: true },
    { key: 'Enter', ctrlKey: true },
  ]) {
    assert.equal(textEditHistoryKeyAction(event), 'none', JSON.stringify(event));
  }
  // An IME composition owns every key it reports (modern and legacy signals).
  assert.equal(textEditHistoryKeyAction({ key: 'z', ctrlKey: true, isComposing: true }), 'none');
  assert.equal(textEditHistoryKeyAction({ key: 'z', ctrlKey: true, keyCode: 229 }), 'none');
  assert.equal(
    textEditHistoryKeyAction({ key: 'z', ctrlKey: true, nativeEvent: { isComposing: true } }),
    'none',
  );
  assert.equal(
    textEditHistoryKeyAction({ key: 'z', ctrlKey: true, nativeEvent: { keyCode: 229 } }),
    'none',
  );
  assert.equal(textEditHistoryKeyAction(null), 'none');
  assert.equal(textEditHistoryKeyAction(undefined), 'none');
});

test('the module source carries no hardcoded copy or product name', async () => {
  assert.equal(/[\u3400-\u9fff]/.test(MODULE_SOURCE), false);
  assert.equal(/autocad|2024/i.test(MODULE_SOURCE), false);
  assert.equal(/invoke\(|@tauri-apps|command/i.test(MODULE_SOURCE), false, 'no host channel');
});
