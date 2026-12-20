// The TextEditDialog selection-formatting model behind the toolbar.
//
// Every apply re-decodes its new raw markup with the read-only decoder so a
// range edit is verified against the format the drawing actually reads, never
// against the writer's own syntax expectations. The tests pin:
//
//   * source selection (plain or raw) -> real edit -> restored selection;
//   * plain text is unchanged by every formatting write;
//   * no selection / single-line TEXT / malformed markup / atom cuts are
//     refused with explicit reasons and leave the draft untouched;
//   * the buttons' on/off/mixed state reflects the selected characters;
//   * Clear touches only bold, italic, underline, overline, strike and color;
//   * a format that would exceed the 1024-character bound is refused.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { mtextPlainText, parseMtext } from '../src/cad/text-format.ts';
import {
  MTEXT_COLOR_SYMBOLS,
  applyMtextFormatAtSelection,
  mtextColorFromWire,
  mtextColorPayload,
  mtextColorWire,
  mtextFormatAciIndex,
  mtextFormatSelectionState,
  restoreMtextSelection,
  TEXT_FORMAT_DIALOG_KEYS,
} from '../src/cad/text-format-dialog.ts';
import { mtextEditPlain, parseMtextEdit } from '../src/cad/text-format-edit.ts';

const MODULE_SOURCE = await readModule('cad/text-format-dialog.ts');
const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const MAX = 1024;

function charStyles(raw) {
  const out = [];
  for (const paragraph of parseMtext(raw).paragraphs) {
    for (const run of paragraph.runs) {
      for (const ch of Array.from(run.text)) {
        out.push({
          ch,
          bold: run.bold,
          italic: run.italic,
          underline: run.underline,
          overline: run.overline,
          strike: run.strike,
          color: run.color,
        });
      }
    }
  }
  return out;
}

function expectFailure(result, reason) {
  assert.equal(result.ok, false, JSON.stringify(result));
  assert.equal(result.reason, reason);
  assert.equal(typeof result.hintKey, 'string');
}

function applyOk(draft, multiline, view, start, end, change, options = {}) {
  const result = applyMtextFormatAtSelection(draft, multiline, view, start, end, change, options);
  assert.equal(result.ok, true, JSON.stringify(result));
  assert.equal(mtextEditPlain(parseMtextEdit(result.raw).doc), mtextEditPlain(parseMtextEdit(draft).doc));
  assert.equal(mtextPlainText(result.raw), mtextPlainText(draft));
  return result;
}

test('a plain-view range edit roundtrips and keeps the selection', () => {
  const draft = 'Hello world';
  const bold = applyOk(draft, true, 'plain', 6, 11, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.equal(bold.changed, true);
  assert.deepEqual(bold.selection, { view: 'plain', start: 6, end: 11, cleared: false });
  assert.deepEqual(
    charStyles(bold.raw).map(entry => entry.bold),
    [false, false, false, false, false, false, true, true, true, true, true],
  );

  // The tool state follows the restored selection: bold is on there.
  const on = mtextFormatSelectionState(bold.raw, true, 'plain', 6, 11, 1);
  assert.equal(on.ready, true);
  assert.equal(on.states.bold, 'on');
  assert.equal(on.states.italic, 'off');

  // Toggling the same range again turns it back off.
  const off = applyOk(bold.raw, true, 'plain', 6, 11, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.equal(off.changed, true);
  assert.deepEqual(parseMtext(off.raw).paragraphs, parseMtext(draft).paragraphs);
  assert.equal(mtextFormatSelectionState(off.raw, true, 'plain', 6, 11, 1).states.bold, 'off');
});

test('a raw-view range edit maps through the source map and restores a raw selection', () => {
  const draft = 'Hello world';
  const italic = applyOk(draft, true, 'raw', 6, 11, { kind: 'toggle-emphasis', attr: 'italic' });
  assert.equal(italic.changed, true);
  assert.equal(italic.selection.view, 'raw');
  assert.equal(italic.selection.cleared, false);
  assert.equal(italic.raw.slice(italic.selection.start, italic.selection.end), 'world');

  const styles = charStyles(italic.raw);
  assert.deepEqual(styles.map(entry => entry.italic), [
    false, false, false, false, false, false, true, true, true, true, true,
  ]);
  // Applying underline from the restored raw selection targets the same chars.
  const underlined = applyOk(
    italic.raw,
    true,
    'raw',
    italic.selection.start,
    italic.selection.end,
    { kind: 'toggle-emphasis', attr: 'underline' },
  );
  assert.equal(underlined.raw.slice(underlined.selection.start, underlined.selection.end), 'world');
  const finalStyles = charStyles(underlined.raw);
  assert.deepEqual(finalStyles.map(entry => entry.italic), styles.map(entry => entry.italic));
  assert.deepEqual(finalStyles.map(entry => entry.underline), [
    false, false, false, false, false, false, true, true, true, true, true,
  ]);
});

test('raw-view edits tolerate zero-width codes inside a whole-token selection', () => {
  const draft = 'A\\LB';
  // Raw selection `A\LB` covers whole tokens, plain range is `AB`.
  const result = applyOk(draft, true, 'raw', 0, 4, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.equal(result.changed, true);
  assert.equal(mtextPlainText(result.raw), 'AB');
  // A raw selection that starts inside the control code (`L` onward) is refused.
  expectFailure(
    applyMtextFormatAtSelection(draft, true, 'raw', 2, 4, { kind: 'toggle-emphasis', attr: 'bold' }),
    'split_atom',
  );
});

test('escapes and stacks stay atomic when formatting through the dialog', () => {
  const escaped = 'A\\~B';
  const result = applyOk(escaped, true, 'plain', 0, 3, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.ok(result.raw.includes('\\~'));
  assert.equal(mtextPlainText(result.raw), restPlain(escaped));
  // Selecting only the backslash of the escape is refused, in raw and plain.
  expectFailure(
    applyMtextFormatAtSelection(escaped, true, 'raw', 1, 2, { kind: 'toggle-emphasis', attr: 'bold' }),
    'split_atom',
  );
  expectFailure(
    applyMtextFormatAtSelection('A\\S1/2;B', true, 'plain', 1, 2, { kind: 'toggle-emphasis', attr: 'bold' }),
    'split_atom',
  );
  // Whole stack selection works and preserves the raw stack spelling.
  const stack = applyOk('A\\S1/2;B', true, 'plain', 1, 4, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.ok(stack.raw.includes('\\S1/2;'));
  assert.equal(mtextPlainText(stack.raw), 'A1/2B');
});

function restPlain(raw) {
  return mtextPlainText(raw);
}

test('a surrogate-pair boundary is refused while the whole astral char is selectable', () => {
  const emoji = '\u{1F600}';
  const draft = `A${emoji}B`;
  expectFailure(
    applyMtextFormatAtSelection(draft, true, 'plain', 2, 4, { kind: 'toggle-emphasis', attr: 'bold' }),
    'split_surrogate',
  );
  expectFailure(
    applyMtextFormatAtSelection(draft, true, 'raw', 2, 4, { kind: 'toggle-emphasis', attr: 'bold' }),
    'split_surrogate',
  );
  const whole = applyOk(draft, true, 'plain', 1, 3, { kind: 'toggle-emphasis', attr: 'bold' });
  assert.equal(mtextPlainText(whole.raw), draft);
  assert.deepEqual(charStyles(whole.raw).map(entry => entry.bold), [false, true, false]);
});

test('no selection disables formatting and names the typing-state limit', () => {
  for (const [start, end] of [[0, 0], [3, 3], [0, undefined], [undefined, 2], [0.5, 2], ['1', 2]]) {
    const state = mtextFormatSelectionState('abc', true, 'raw', start, end, 1);
    assert.equal(state.ready, false, JSON.stringify([start, end]));
    assert.equal(state.reason, 'no_selection');
    assert.equal(state.hintKey, TEXT_FORMAT_DIALOG_KEYS.blockNoSelection);
    assert.deepEqual(state.states, {
      bold: 'off', italic: 'off', underline: 'off',
      overline: 'off', strike: 'off', color: 'off',
    });
    assert.equal(state.plainRange, null);
    assert.equal(state.rawRange, null);
  }
  expectFailure(
    applyMtextFormatAtSelection('abc', true, 'plain', 1, 1, { kind: 'toggle-emphasis', attr: 'bold' }),
    'no_selection',
  );
  // The hint copy says selection formatting at a bare typing cursor is pending.
  assert.match(en[TEXT_FORMAT_DIALOG_KEYS.blockNoSelection], /pending|not available/i);
  assert.match(en[TEXT_FORMAT_DIALOG_KEYS.blockNoSelection], /select text/i);
  assert.match(zh[TEXT_FORMAT_DIALOG_KEYS.blockNoSelection], /尚未接入/);
  assert.match(zh[TEXT_FORMAT_DIALOG_KEYS.blockNoSelection], /选择文字/);
});

test('single-line TEXT disables formatting even with a real selection', () => {
  const state = mtextFormatSelectionState('abc', false, 'raw', 0, 3, 1);
  assert.equal(state.ready, false);
  assert.equal(state.reason, 'single_line');
  assert.equal(state.hintKey, TEXT_FORMAT_DIALOG_KEYS.blockSingleLine);
  expectFailure(
    applyMtextFormatAtSelection('abc', false, 'raw', 0, 3, { kind: 'toggle-emphasis', attr: 'bold' }),
    'single_line',
  );
  // Single-line takes precedence over markup problems: TEXT is not format-able
  // even when its stored string contains MTEXT codes.
  const malformed = mtextFormatSelectionState('\\Cabc;x', false, 'raw', 0, 3, 1);
  assert.equal(malformed.reason, 'single_line');
});

test('malformed markup is refused by name and leaves the draft untouched', () => {
  for (const raw of ['\\Cabc;x', '\\H2', 'x\\', '\\S1;x', '\\U+D800']) {
    const state = mtextFormatSelectionState(raw, true, 'plain', 0, 1, 1);
    assert.equal(state.ready, false, raw);
    assert.equal(state.reason, 'malformed_markup', raw);
    assert.equal(state.hintKey, TEXT_FORMAT_DIALOG_KEYS.blockMalformed);
    expectFailure(
      applyMtextFormatAtSelection(raw, true, 'plain', 0, 1, { kind: 'toggle-emphasis', attr: 'bold' }),
      'malformed_markup',
    );
  }
});

test('out-of-bounds ranges and selections without text are refused', () => {
  expectFailure(
    applyMtextFormatAtSelection('abc', true, 'plain', 0, 9, { kind: 'toggle-emphasis', attr: 'bold' }),
    'range_out_of_bounds',
  );
  expectFailure(
    applyMtextFormatAtSelection('abc', true, 'plain', 2, 1, { kind: 'toggle-emphasis', attr: 'bold' }),
    'range_out_of_bounds',
  );
  // A paragraph break carries no style.
  expectFailure(
    applyMtextFormatAtSelection('A\\PB', true, 'plain', 1, 2, { kind: 'toggle-emphasis', attr: 'bold' }),
    'no_text_in_range',
  );
  const blank = mtextFormatSelectionState('A\\PB', true, 'plain', 1, 2, 1);
  assert.equal(blank.ready, false);
  assert.equal(blank.reason, 'no_text_in_range');
});

test('the toolbar state reports on, off and mixed across a selection', () => {
  const raw = '\\f|b1;Bo\\f|b0;ld';
  assert.equal(mtextEditPlain(parseMtextEdit(raw).doc), 'Bold');
  const full = mtextFormatSelectionState(raw, true, 'plain', 0, 4, 1);
  assert.equal(full.ready, true);
  assert.equal(full.states.bold, 'mixed');
  assert.equal(full.states.italic, 'off');
  const first = mtextFormatSelectionState(raw, true, 'plain', 0, 2, 1);
  assert.equal(first.states.bold, 'on');
  const rest = mtextFormatSelectionState(raw, true, 'plain', 2, 4, 1);
  assert.equal(rest.states.bold, 'off');

  const colored = '\\C1;A\\C2;B';
  const mixedColor = mtextFormatSelectionState(colored, true, 'plain', 0, 2, 1);
  assert.equal(mixedColor.states.color, 'mixed');
  const a = mtextFormatSelectionState(colored, true, 'plain', 0, 1, 1);
  assert.equal(a.states.color, 'on');
  const aOther = mtextFormatSelectionState(colored, true, 'plain', 0, 1, 2);
  assert.equal(aOther.states.color, 'off');

  const underlined = mtextFormatSelectionState('\\LA', true, 'plain', 0, 1, 1);
  assert.equal(underlined.states.underline, 'on');
  const decorated = '\\O\\KA\\o\\kB';
  const firstDecorated = mtextFormatSelectionState(decorated, true, 'plain', 0, 1, 1);
  assert.equal(firstDecorated.states.overline, 'on');
  assert.equal(firstDecorated.states.strike, 'on');
  const mixedDecorated = mtextFormatSelectionState(decorated, true, 'plain', 0, 2, 1);
  assert.equal(mixedDecorated.states.overline, 'mixed');
  assert.equal(mixedDecorated.states.strike, 'mixed');
  const secondDecorated = mtextFormatSelectionState(decorated, true, 'plain', 1, 2, 1);
  assert.equal(secondDecorated.states.overline, 'off');
  assert.equal(secondDecorated.states.strike, 'off');
});

test('overline and strikethrough toggle through the dialog on a selection', () => {
  const draft = 'Hello world';
  for (const [attr, field] of [['overline', 'overline'], ['strike', 'strike']]) {
    const on = applyOk(draft, true, 'plain', 6, 11, { kind: 'toggle-emphasis', attr });
    assert.equal(on.changed, true);
    assert.deepEqual(on.selection, { view: 'plain', start: 6, end: 11, cleared: false });
    assert.deepEqual(
      charStyles(on.raw).map(entry => entry[field]),
      [false, false, false, false, false, false, true, true, true, true, true],
    );
    const state = mtextFormatSelectionState(on.raw, true, 'plain', 6, 11, 1);
    assert.equal(state.states[field], 'on');
    const off = applyOk(on.raw, true, 'plain', 6, 11, { kind: 'toggle-emphasis', attr });
    assert.equal(off.changed, true);
    assert.deepEqual(parseMtext(off.raw).paragraphs, parseMtext(draft).paragraphs);
    assert.equal(mtextFormatSelectionState(off.raw, true, 'plain', 6, 11, 1).states[field], 'off');
  }
});

test('ACI color toggles on a range and invalid colors are refused', () => {
  const draft = 'Hello world';
  const color = { kind: 'aci', index: 2 };
  const on = applyOk(draft, true, 'plain', 6, 11, { kind: 'toggle-color', color });
  const styles = charStyles(on.raw);
  assert.equal(styles.slice(0, 6).every(entry => entry.color === null), true);
  assert.equal(styles.slice(6).every(entry => entry.color && entry.color.kind === 'aci' && entry.color.index === 2), true);
  assert.equal(mtextFormatSelectionState(on.raw, true, 'plain', 6, 11, 2).states.color, 'on');
  assert.equal(mtextFormatSelectionState(on.raw, true, 'plain', 6, 11, 1).states.color, 'off');

  const off = applyOk(on.raw, true, 'plain', 6, 11, { kind: 'toggle-color', color });
  assert.equal(charStyles(off.raw).every(entry => entry.color === null), true);

  expectFailure(
    applyMtextFormatAtSelection(draft, true, 'plain', 6, 11, {
      kind: 'toggle-color',
      color: { kind: 'aci', index: 300 },
    }),
    'invalid_color',
  );
  // A no-op set (same color already there) returns changed: false and keeps
  // both the raw string and the selection.
  const same = applyMtextFormatAtSelection(on.raw, true, 'plain', 6, 11, {
    kind: 'set-color',
    color,
  });
  assert.equal(same.ok, true);
  assert.equal(same.changed, false);
  assert.equal(same.raw, on.raw);
  assert.deepEqual(same.selection, { view: 'plain', start: 6, end: 11, cleared: false });
});

test('ACI input parsing accepts only integers 0..256', () => {
  assert.equal(mtextFormatAciIndex('1'), 1);
  assert.equal(mtextFormatAciIndex(' 256 '), 256);
  assert.equal(mtextFormatAciIndex('0'), 0);
  for (const bad of ['-1', '257', '1.5', '1e2', 'x', '', null, undefined, 7]) {
    assert.equal(mtextFormatAciIndex(bad), null, String(bad));
  }
});

test('the colour chooser wire spelling maps to and from MTEXT colours', () => {
  assert.equal(mtextColorWire({ kind: 'aci', index: 2 }), 'aci:2');
  assert.equal(mtextColorWire({ kind: 'aci', index: 256 }), 'aci:256');
  assert.equal(mtextColorWire({ kind: 'rgb', red: 10, green: 20, blue: 30 }), '#0a141e');
  assert.equal(mtextColorWire(null), '');
  assert.equal(mtextColorWire({ kind: 'aci', index: 300 }), '');
  assert.equal(mtextColorWire({ kind: 'rgb', red: 256, green: 0, blue: 0 }), '');
  for (const wire of ['aci:0', 'aci:1', 'aci:256', '#0a141e', '#FF0000']) {
    assert.equal(mtextColorPayload(wire), mtextColorWire(mtextColorFromWire(wire)), wire);
  }
  assert.deepEqual(mtextColorFromWire('aci:7'), { kind: 'aci', index: 7 });
  assert.deepEqual(mtextColorFromWire('ByLayer'), { kind: 'aci', index: 256 });
  assert.deepEqual(mtextColorFromWire('byblock'), { kind: 'aci', index: 0 });
  assert.deepEqual(mtextColorFromWire('#ff0000'), { kind: 'rgb', red: 255, green: 0, blue: 0 });
  for (const bad of ['', 'aci:300', 'aci:-1', '#ff00', 'red', null, undefined]) {
    assert.equal(mtextColorFromWire(bad), null, String(bad));
    assert.equal(mtextColorPayload(bad), '', String(bad));
  }
  assert.deepEqual(MTEXT_COLOR_SYMBOLS, ['ByLayer', 'ByBlock']);

  // A true-colour choice sets and clears through the same range button state.
  const rgb = { kind: 'rgb', red: 255, green: 0, blue: 0 };
  const set = applyOk('Hello world', true, 'plain', 6, 11, { kind: 'toggle-color', color: rgb });
  assert.equal(mtextFormatSelectionState(set.raw, true, 'plain', 6, 11, rgb).states.color, 'on');
  assert.equal(
    mtextFormatSelectionState(set.raw, true, 'plain', 6, 11, { kind: 'aci', index: 1 }).states.color,
    'off',
  );
  const cleared = applyOk(set.raw, true, 'plain', 6, 11, { kind: 'toggle-color', color: rgb });
  assert.equal(charStyles(cleared.raw).every(entry => entry.color === null), true);
});

test('Clear removes only bold, italic, underline, overline, strike and color', () => {
  const raw = '\\fArial|b1|i1;\\H2;\\L\\O\\K\\C1;X';
  const result = applyOk(raw, true, 'plain', 0, 1, { kind: 'clear' });
  const run = parseMtext(result.raw).paragraphs[0].runs[0];
  assert.equal(run.text, 'X');
  assert.equal(run.bold, false);
  assert.equal(run.italic, false);
  assert.equal(run.underline, false);
  assert.equal(run.overline, false);
  assert.equal(run.strike, false);
  assert.equal(run.color, null);
  // Attributes this build does not edit are carried through.
  assert.equal(run.font, 'Arial');
  assert.deepEqual(run.height, { kind: 'absolute', value: 2 });
});

test('a format that would exceed the 1024-character bound is refused without a write', () => {
  const draft = 'a'.repeat(1020);
  const result = applyMtextFormatAtSelection(
    draft,
    true,
    'plain',
    0,
    1020,
    { kind: 'toggle-emphasis', attr: 'bold' },
    { limit: MAX },
  );
  assert.equal(result.ok, false);
  assert.equal(result.reason, 'too_long');
  assert.equal(result.hintKey, TEXT_FORMAT_DIALOG_KEYS.blockTooLong);
  assert.deepEqual({ ...result.hintParams }, { max: MAX });
  // A short edit still succeeds under the same bound.
  const short = applyOk('abc', true, 'plain', 0, 3, { kind: 'toggle-emphasis', attr: 'bold' }, { limit: MAX });
  assert.equal(short.changed, true);
});

test('selection restoration falls back to a safe cleared caret when mapping fails', () => {
  // Normal mapping: plain offsets stay, raw offsets move to the new tokens.
  const okPlain = restoreMtextSelection('{\\f|b1;world}', 'plain', 0, 5);
  assert.deepEqual(okPlain, { view: 'plain', start: 0, end: 5, cleared: false });
  const okRaw = restoreMtextSelection('{\\f|b1;world}', 'raw', 0, 5);
  assert.equal(okRaw.cleared, false);
  assert.equal('{\\f|b1;world}'.slice(okRaw.start, okRaw.end), 'world');

  // Malformed markup has no map: cleared selection at the safe end boundary.
  const rawFallback = restoreMtextSelection('x\\', 'raw', 0, 1);
  assert.deepEqual(rawFallback, { view: 'raw', start: 2, end: 2, cleared: true });
  const plainFallback = restoreMtextSelection('x\\', 'plain', 0, 1);
  assert.equal(plainFallback.cleared, true);
  assert.equal(plainFallback.start, plainFallback.end);

  // A range with no surviving tokens also falls back, never a guessed range.
  const missing = restoreMtextSelection('abc', 'raw', 1, 1);
  assert.deepEqual(missing, { view: 'raw', start: 3, end: 3, cleared: true });
  const outside = restoreMtextSelection('abc', 'plain', 0, 9);
  assert.equal(outside.cleared, true);
  assert.equal(outside.start, 3);
  assert.equal(outside.end, 3);
});

test('the module source carries no hardcoded copy or product name', () => {
  assert.equal(/[\u3400-\u9fff]/.test(MODULE_SOURCE), false);
  assert.equal(/autocad|2024/i.test(MODULE_SOURCE), false);
});

test('every formatting toolbar key is a bilingual catalog entry', () => {
  const keys = Object.values(TEXT_FORMAT_DIALOG_KEYS);
  assert.ok(keys.length >= 18);
  const shape = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$/;
  const placeholders = text => (text.match(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g) ?? []).sort().join(',');
  for (const key of keys) {
    assert.match(key, shape, key);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.ok(en[key].trim().length > 0, key);
    assert.ok(zh[key].trim().length > 0, key);
    assert.equal(placeholders(en[key]), placeholders(zh[key]), key);
    assert.equal(/autocad|2024/i.test(en[key]), false, `${key} must stay product-neutral`);
    assert.equal(/autocad|2024/i.test(zh[key]), false, `${key} must stay product-neutral`);
  }
  // The Clear copy names exactly the six character attributes it clears; it
  // never claims to be "Clear All" or to touch paragraph formatting.
  const clearEn = en[TEXT_FORMAT_DIALOG_KEYS.clear];
  const clearZh = zh[TEXT_FORMAT_DIALOG_KEYS.clear];
  for (const word of ['bold', 'italic', 'underline', 'overline', 'strikethrough', 'color']) {
    assert.ok(clearEn.toLowerCase().includes(word), word);
  }
  for (const word of ['粗体', '斜体', '下划线', '上划线', '删除线', '颜色']) {
    assert.ok(clearZh.includes(word), word);
  }
  assert.equal(/remove all|clear all|paragraph/i.test(clearEn), false, clearEn);
  assert.equal(/全部|段落/.test(clearZh), false, clearZh);
  // Paragraph clearing stays explicitly pending in its own copy (the Clear
  // button's title), never silently claimed as done.
  const pendingEn = en[TEXT_FORMAT_DIALOG_KEYS.clearPending];
  const pendingZh = zh[TEXT_FORMAT_DIALOG_KEYS.clearPending];
  assert.match(pendingEn, /paragraph/i);
  assert.match(pendingEn, /pending/i);
  assert.match(pendingZh, /段落/);
  assert.match(pendingZh, /尚未接入/);
  // New controls and dialog-local undo/redo have bilingual keys too.
  for (const key of ['bold', 'italic', 'underline', 'overline', 'strike', 'color', 'undo', 'redo', 'historyHint']) {
    assert.ok(keys.includes(TEXT_FORMAT_DIALOG_KEYS[key]), key);
  }
});
