// MTEXT UI P1 wiring in the TextEditDialog component source.
//
// The pure behavior lives in text-format-edit/dialog/history tests; this suite
// pins the component wiring a renderer test cannot see without a DOM:
//   * Strikethrough/Overline buttons call the real `toggle-emphasis` change;
//   * the shared ColorField/ColorChooser supplies the ACI palette, symbolic
//     ByLayer/ByBlock entries and true colour, and its pick maps to MtextColor;
//   * Undo/Redo buttons and Ctrl+Z/Ctrl+Y act on the dialog-local history only,
//     are IME safe (composition start/end tracked; shortcut ignores composing),
//     and never dispatch the drawing's UNDO/REDO command;
//   * Clear is a select menu with Character, Paragraph and All scopes, each
//     dispatching its own real change kind;
//   * the ribbon Formatting panel stays pending (no fake buttons) while its
//     copy names the real dialog capabilities and the remaining gaps.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { TEXT_FORMAT_DIALOG_KEYS } from '../src/cad/text-format-dialog.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const dialog = await readModule('components/TextEditDialog.tsx');
const contextual = await readModule('ribbon/contextual-text.ts');

function code(source) {
  return source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, '');
}

test('the dialog toolbar wires strike, overline, the colour chooser and the Clear menu', () => {
  for (const key of [
    'overline', 'strike', 'colorPicker', 'clear', 'clearCharacter',
    'clearParagraph', 'clearAll', 'clearHint',
  ]) {
    assert.ok(dialog.includes(`TEXT_FORMAT_DIALOG_KEYS.${key}`), key);
  }
  assert.ok(dialog.includes("attr: 'overline'"));
  assert.ok(dialog.includes("attr: 'strike'"));
  assert.ok(dialog.includes("import { ColorField } from './ColorChooser.tsx';"));
  assert.ok(dialog.includes('symbols={MTEXT_COLOR_SYMBOLS}'));
  assert.ok(dialog.includes('custom={mtextColorPayload}'));
  assert.ok(dialog.includes('value={mtextColorWire(color)}'));
  assert.ok(dialog.includes('const next = mtextColorFromWire(picked);'));
  // Clear is a real three-scope menu, not a character-only button pretending
  // to be Clear All: each option dispatches its own change kind.
  assert.ok(dialog.includes('data-testid="textedit-format-clear"'));
  assert.ok(dialog.includes('title={t(TEXT_FORMAT_DIALOG_KEYS.clearHint)}'));
  assert.ok(dialog.includes("onFormat({ kind: 'clear' })"));
  assert.ok(dialog.includes("onFormat({ kind: 'clear-paragraph' })"));
  assert.ok(dialog.includes("onFormat({ kind: 'clear-all' })"));
  assert.equal(dialog.includes('clearPending'), false);
  // Every formatting button (the new toggles included) stays disabled while
  // there is no selection, the text is single-line, the markup is malformed or
  // the dialog is busy; the colour button additionally needs a valid colour.
  assert.ok(dialog.includes('const disabled = busy || !state.ready;'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.ok(dialog.includes('disabled={disabled || color === null}'));
});

test('the dialog has local undo/redo buttons bound to the local history', () => {
  for (const token of [
    'createMtextDraftHistory(draftRef.current)',
    'recordMtextDraftHistory(',
    'undoMtextDraftHistory(',
    'redoMtextDraftHistory(',
    'mtextHistoryCanUndo(',
    'mtextHistoryCanRedo(',
    'disabled={busy || !canUndo}',
    'disabled={busy || !canRedo}',
    'onClick={undo}',
    'onClick={redo}',
    'aria-label={t(TEXT_FORMAT_DIALOG_KEYS.historyGroup)}',
    '{t(TEXT_FORMAT_DIALOG_KEYS.historyHint)}',
  ]) {
    assert.ok(dialog.includes(token), token);
  }
  // The drawing's undo stack is not involved: no command dispatch/IPC.
  const body = code(dialog);
  assert.equal(body.includes("'UNDO'"), false);
  assert.equal(body.includes("'REDO'"), false);
  assert.equal(body.includes('submitCommand'), false);
  // Undo/redo replay stays on the single draft writer.
  assert.equal((dialog.match(/setDraft\(/g) ?? []).length, 1);
});

test('the history shortcuts are IME safe and limited to the two draft surfaces', () => {
  assert.ok(dialog.includes('textEditHistoryKeyAction,'));
  assert.ok(dialog.includes('const action = textEditHistoryKeyAction(event);'));
  assert.ok(dialog.includes('if (handleHistoryKey(event)) return;'));
  assert.ok(dialog.includes('onKeyDown={handleHistoryKey}'));
  assert.ok(dialog.includes('onCompositionStart={() => {'));
  assert.ok(dialog.includes("changeKindRef.current = 'composition';"));
  assert.ok(dialog.includes('onCompositionEnd={() => {'));
  assert.ok(dialog.includes("changeKindRef.current = 'typing';"));
  // Formatting changes are their own undo step.
  assert.ok(dialog.includes("changeKindRef.current = 'format';"));
  // The ACI number field keeps its own native key handling: no history key
  // handler is attached to the input's onChange or onKeyDown.
  const inputStart = dialog.indexOf('data-testid="textedit-format-aci"');
  assert.ok(inputStart !== -1);
  const inputSlice = dialog.slice(inputStart, dialog.indexOf('/>', inputStart) + 2);
  assert.equal(inputSlice.includes('onKeyDown'), false, 'ACI input keeps its own undo');
  // Selection is restored onto the surface after an undo/redo replay.
  assert.ok(dialog.includes('pendingSelectionRef.current = restoreMtextSelection(next, view, start, end);'));
});

test('the ribbon Formatting panel remains pending with honest copy', () => {
  // Still no live command on the character toggles: they stay pending items
  // carrying a pendingKey (the existing contextual-text contract also pins
  // this; this assertion guards the fake-button regression).
  for (const id of ['BOLD', 'ITALIC', 'STRIKETHROUGH', 'UNDERLINE', 'OVERLINE']) {
    const line = contextual.split('\n').find(candidate => candidate.includes(`pendingItem('${id}'`));
    assert.ok(line, `${id} must stay a pendingItem`);
    assert.equal(/\bcommandItem\(/.test(line), false, `${id} must not send a command`);
  }
  const richEn = en['ribbon.text_editor.pending.rich_text'];
  const richZh = zh['ribbon.text_editor.pending.rich_text'];
  for (const word of ['overline', 'strikethrough', 'undo', 'redo', 'paragraph']) {
    assert.ok(richEn.toLowerCase().includes(word), word);
  }
  for (const word of ['上划线', '删除线', '撤销', '重做', '段落']) {
    assert.ok(richZh.includes(word), word);
  }
  assert.equal(/implemented|已实现|已支持/i.test(richEn), false);
  assert.equal(/已实现|已支持/.test(richZh), false);
  // The dialog-only scope is still stated (no in-place ribbon editor).
  assert.match(richEn, /ribbon has no in-place editor session/i);
  assert.match(richZh, /ribbon 仍无在位编辑会话/);
});

test('the new dialog keys are bilingual and product-neutral', () => {
  for (const key of [
    'strike', 'overline', 'undo', 'redo', 'undoHint', 'redoHint',
    'historyGroup', 'historyHint', 'colorPicker', 'clear', 'clearCharacter',
    'clearParagraph', 'clearAll', 'clearHint',
  ]) {
    const catalogKey = TEXT_FORMAT_DIALOG_KEYS[key];
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[catalogKey], 'string', catalogKey);
      assert.ok(catalog[catalogKey].trim().length > 0, catalogKey);
      assert.equal(/autocad|2024/i.test(catalog[catalogKey]), false, catalogKey);
    }
  }
  assert.equal(/[\u3400-\u9fff]/.test(code(dialog)), false, 'no hardcoded copy in the dialog');
});
