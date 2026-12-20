// The reversible MTEXT formatting model behind `cad/text-format-edit.ts`.
//
// Every assertion re-decodes the serialized markup with the read-only
// `parseMtext` so the writer is verified against the decoder it mirrors, not
// against its own syntax expectations.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import { parseMtext, mtextPlainText } from '../src/cad/text-format.ts';
import {
  applyMtextFormat,
  clearMtextFormatting,
  mtextEditFullRange,
  mtextEditPlain,
  mtextEditSelectionRange,
  parseMtextEdit,
  serializeMtextEdit,
  setMtextColor,
  toggleMtextBold,
  toggleMtextColor,
  toggleMtextItalic,
  toggleMtextUnderline,
} from '../src/cad/text-format-edit.ts';

const COMPLEX =
  '{\\fArial|b1|i1;\\H2x;\\W1.5;\\Q-12;\\A1;\\O\\K\\C3;Big}\\P' +
  'plain \\~ \\{brace\\} %%d %%p %%c %%%% \\U+4E2D \\S1/2; \\Ztail\\X';

const MODULE_SOURCE = await readModule('cad/text-format-edit.ts');

function parseDoc(raw) {
  const result = parseMtextEdit(raw);
  assert.equal(result.ok, true, JSON.stringify(result));
  return result.doc;
}

function editOk(result) {
  assert.equal(result.ok, true, JSON.stringify(result));
  return result.doc;
}

function expectReason(result, reason) {
  assert.equal(result.ok, false, JSON.stringify(result));
  assert.equal(result.reason, reason);
}

/** One entry per decoded character: which run attributes it carries. */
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

test('the model roundtrips a complex fixture with every run field intact', () => {
  const doc = parseDoc(COMPLEX);
  const serialized = serializeMtextEdit(doc);
  assert.equal(mtextEditPlain(doc), mtextPlainText(COMPLEX));
  assert.deepEqual(parseMtext(serialized).paragraphs, parseMtext(COMPLEX).paragraphs);
  assert.ok(serialized.includes('\\Z'), 'the unknown code stays verbatim');
  assert.ok(serialized.includes('\\S1/2;'), 'the stack stays verbatim');
  assert.ok(serialized.includes('\\U+4E2D'), 'the unicode escape stays verbatim');
  assert.ok(serialized.includes('%%d'), 'the special character escape stays verbatim');
});

test('bold, italic and underline toggle on the whole text and back', () => {
  for (const [toggle, field, code] of [
    [toggleMtextBold, 'bold', '\\f|b1;'],
    [toggleMtextItalic, 'italic', '\\f|i1;'],
    [toggleMtextUnderline, 'underline', '\\L'],
  ]) {
    const doc = parseDoc('Hello');
    const on = editOk(toggle(doc, mtextEditFullRange(doc)));
    const serialized = serializeMtextEdit(on);
    assert.ok(serialized.includes(code), `${field} code`);
    const parsedOn = parseMtext(serialized);
    assert.equal(parsedOn.paragraphs.length, 1);
    assert.equal(parsedOn.paragraphs[0].runs.length, 1);
    assert.equal(parsedOn.paragraphs[0].runs[0][field], true);
    assert.equal(mtextPlainText(serialized), 'Hello');
    const again = parseDoc(serialized);
    const off = editOk(toggle(again, mtextEditFullRange(again)));
    const offRaw = serializeMtextEdit(off);
    assert.equal(mtextPlainText(offRaw), 'Hello');
    assert.deepEqual(parseMtext(offRaw).paragraphs, parseMtext('Hello').paragraphs);
  }
});

test('overline and strikethrough toggle on the whole text and back', () => {
  for (const [attr, field, code] of [
    ['overline', 'overline', '\\O'],
    ['strike', 'strike', '\\K'],
  ]) {
    const doc = parseDoc('Hello');
    const on = editOk(applyMtextFormat(doc, mtextEditFullRange(doc), { kind: 'toggle-emphasis', attr }));
    const serialized = serializeMtextEdit(on);
    assert.ok(serialized.includes(code), `${field} code`);
    const parsedOn = parseMtext(serialized);
    assert.equal(parsedOn.paragraphs.length, 1);
    assert.equal(parsedOn.paragraphs[0].runs.length, 1);
    assert.equal(parsedOn.paragraphs[0].runs[0][field], true);
    assert.equal(mtextPlainText(serialized), 'Hello');
    const again = parseDoc(serialized);
    const off = editOk(applyMtextFormat(again, mtextEditFullRange(again), { kind: 'toggle-emphasis', attr }));
    const offRaw = serializeMtextEdit(off);
    assert.equal(mtextPlainText(offRaw), 'Hello');
    assert.deepEqual(parseMtext(offRaw).paragraphs, parseMtext('Hello').paragraphs);
  }
});

test('a subrange edit changes only the selected characters', () => {
  const doc = parseDoc('Hello world');
  const bold = editOk(toggleMtextBold(doc, { start: 6, end: 11 }));
  const boldRaw = serializeMtextEdit(bold);
  const runs = parseMtext(boldRaw).paragraphs[0].runs;
  assert.deepEqual(runs.map(run => run.text), ['Hello ', 'world']);
  assert.deepEqual(runs.map(run => run.bold), [false, true]);
  assert.equal(mtextPlainText(boldRaw), 'Hello world');

  const color = { kind: 'aci', index: 1 };
  const colored = editOk(toggleMtextColor(parseDoc('Hello world'), { start: 6, end: 11 }, color));
  const coloredRaw = serializeMtextEdit(colored);
  const coloredRuns = parseMtext(coloredRaw).paragraphs[0].runs;
  assert.equal(coloredRuns[0].color, null);
  assert.deepEqual(coloredRuns[1].color, color);
  const again = parseDoc(coloredRaw);
  const cleared = editOk(toggleMtextColor(again, { start: 6, end: 11 }, color));
  assert.deepEqual(parseMtext(serializeMtextEdit(cleared)).paragraphs, parseMtext('Hello world').paragraphs);
});

test('true colour roundtrips and invalid colours are refused', () => {
  const doc = parseDoc('abc');
  const rgb = { kind: 'rgb', red: 10, green: 20, blue: 30 };
  const set = editOk(setMtextColor(doc, mtextEditFullRange(doc), rgb));
  const serialized = serializeMtextEdit(set);
  assert.ok(serialized.includes('\\c1971210;'));
  assert.deepEqual(parseMtext(serialized).paragraphs[0].runs[0].color, rgb);
  const noop = setMtextColor(set, mtextEditFullRange(set), rgb);
  assert.equal(noop.ok, true);
  assert.equal(noop.changed, false, 'setting the same colour is a no-op');
  assert.equal(noop.doc, set);
  for (const bad of [
    { kind: 'aci', index: 300 },
    { kind: 'aci', index: -1 },
    { kind: 'aci', index: 1.5 },
    { kind: 'rgb', red: 256, green: 0, blue: 0 },
  ]) {
    const result = setMtextColor(doc, mtextEditFullRange(doc), bad);
    expectReason(result, 'invalid_color');
    assert.equal(result.doc, doc, 'the document is unchanged');
  }
});

test('edits inside nested braces keep the surrounding styles', () => {
  const doc = parseDoc('{Big\\L{Under}}tail');
  assert.equal(mtextEditPlain(doc), 'BigUndertail');
  const colored = editOk(setMtextColor(doc, { start: 3, end: 8 }, { kind: 'aci', index: 2 }));
  const coloredRaw = serializeMtextEdit(colored);
  assert.equal(mtextPlainText(coloredRaw), 'BigUndertail');
  const styles = charStyles(coloredRaw);
  assert.deepEqual(styles.map(entry => entry.underline), [
    false, false, false, true, true, true, true, true, false, false, false, false,
  ]);
  assert.ok(
    styles.slice(3, 8).every(entry => entry.color && entry.color.kind === 'aci' && entry.color.index === 2),
    'the selected text carries the colour',
  );
  assert.ok(
    styles.slice(0, 3).every(entry => entry.color === null) &&
      styles.slice(8).every(entry => entry.color === null),
    'nothing outside the range is coloured',
  );

  // A range crossing the inner brace boundary: 'igUnd' = [1, 6).
  const bolded = editOk(toggleMtextBold(doc, { start: 1, end: 6 }));
  const boldRaw = serializeMtextEdit(bolded);
  assert.equal(mtextPlainText(boldRaw), 'BigUndertail');
  assert.deepEqual(charStyles(boldRaw).map(entry => entry.bold), [
    false, true, true, true, true, true, false, false, false, false, false, false,
  ]);
  // The underline from inside the original group is still intact.
  assert.deepEqual(charStyles(boldRaw).map(entry => entry.underline), [
    false, false, false, true, true, true, true, true, false, false, false, false,
  ]);
});

test('a colour change inside an existing colour keeps the surrounding colour', () => {
  const doc = parseDoc('\\C1;red and blue');
  const edited = editOk(setMtextColor(doc, { start: 8, end: 12 }, { kind: 'aci', index: 4 }));
  const styles = charStyles(serializeMtextEdit(edited));
  assert.equal(styles.length, 12);
  assert.ok(styles.slice(0, 8).every(entry => entry.color && entry.color.kind === 'aci' && entry.color.index === 1));
  assert.ok(styles.slice(8).every(entry => entry.color && entry.color.kind === 'aci' && entry.color.index === 4));
});

test('paragraph breaks survive a range edit and split the plain text', () => {
  const doc = parseDoc('L1\\PL2');
  assert.equal(mtextEditPlain(doc), 'L1\nL2');
  const full = editOk(toggleMtextBold(doc, mtextEditFullRange(doc)));
  const parsed = parseMtext(serializeMtextEdit(full));
  assert.equal(parsed.paragraphs.length, 2);
  assert.equal(parsed.paragraphs[0].runs.map(run => run.text).join(''), 'L1');
  assert.equal(parsed.paragraphs[1].runs.map(run => run.text).join(''), 'L2');
  assert.equal(parsed.paragraphs[0].runs.every(run => run.bold), true);
  assert.equal(parsed.paragraphs[1].runs.every(run => run.bold), true);

  const second = parseDoc('L1\\PL2');
  const onlySecond = editOk(toggleMtextItalic(second, { start: 3, end: 5 }));
  const parsedPart = parseMtext(serializeMtextEdit(onlySecond));
  assert.equal(parsedPart.paragraphs[0].runs.every(run => !run.italic), true);
  assert.equal(parsedPart.paragraphs[1].runs.every(run => run.italic), true);
});

test('escapes and special characters stay raw and decode the same', () => {
  const raw = 'A\\~B\\{C\\}D%%dE\\U+4E2DG';
  const doc = parseDoc(raw);
  const plainBefore = mtextEditPlain(doc);
  assert.equal(
    plainBefore,
    `A\u00a0B{C}D\u00b0E${String.fromCodePoint(0x4e2d)}G`,
  );
  const edited = editOk(toggleMtextUnderline(doc, mtextEditFullRange(doc)));
  const serialized = serializeMtextEdit(edited);
  for (const token of ['\\~', '\\{', '\\}', '%%d', '\\U+4E2D']) {
    assert.ok(serialized.includes(token), token);
  }
  assert.equal(mtextPlainText(serialized), plainBefore);
});

test('stacks keep their raw markup and cannot be cut by a range', () => {
  const doc = parseDoc('A\\S1/2;B');
  assert.equal(mtextEditPlain(doc), 'A1/2B');
  const bolded = editOk(toggleMtextBold(doc, mtextEditFullRange(doc)));
  const serialized = serializeMtextEdit(bolded);
  assert.ok(serialized.includes('\\S1/2;'));
  const runs = parseMtext(serialized).paragraphs[0].runs;
  const stackRun = runs.find(run => run.stack !== null);
  assert.ok(stackRun);
  assert.deepEqual(stackRun.stack, { numerator: '1', denominator: '2', separator: '/' });
  assert.equal(stackRun.bold, true);
  // A=0, 1=1, /=2, 2=3, B=4
  expectReason(toggleMtextBold(doc, { start: 2, end: 3 }), 'split_atom');
  expectReason(toggleMtextBold(doc, { start: 1, end: 2 }), 'split_atom');
});

test('unknown codes are preserved verbatim and never split', () => {
  const raw = 'A\\Z B';
  const doc = parseDoc(raw);
  assert.equal(mtextEditPlain(doc), 'A\\Z B');
  const bolded = editOk(toggleMtextBold(doc, mtextEditFullRange(doc)));
  const serialized = serializeMtextEdit(bolded);
  assert.ok(serialized.includes('\\Z'));
  assert.equal(mtextPlainText(serialized), 'A\\Z B');
  const reparsed = parseMtext(serialized);
  assert.ok(reparsed.issues.some(issue => issue.code === 'mtext.unknown_code'));
  assert.equal(reparsed.paragraphs[0].runs.every(run => run.bold), true);
  // A=0, \=1, Z=2, space=3, B=4
  expectReason(toggleMtextBold(doc, { start: 1, end: 2 }), 'split_atom');
  expectReason(toggleMtextBold(doc, { start: 2, end: 3 }), 'split_atom');
});

test('style edits never merge raw tokens into new control sequences', () => {
  // A literal `^` followed by a state code then `I` must not become a `^I` tab.
  const caret = parseDoc('^\\LI');
  assert.equal(mtextEditPlain(caret), '^I');
  const caretEdited = editOk(toggleMtextUnderline(caret, mtextEditFullRange(caret)));
  assert.equal(mtextPlainText(serializeMtextEdit(caretEdited)), '^I');
  // `%` then a state code then `%d` must not flatten into the `%%d` degree code.
  const percent = parseDoc('%\\L%d');
  assert.equal(mtextEditPlain(percent), '%%d');
  const percentEdited = editOk(toggleMtextUnderline(percent, mtextEditFullRange(percent)));
  assert.equal(mtextPlainText(serializeMtextEdit(percentEdited)), '%%d');
  // A bare `\p` at the end stays a paragraph break when a group closes after it.
  const para = parseDoc('A\\p');
  assert.equal(mtextEditPlain(para), 'A\n');
  const paraEdited = editOk(toggleMtextBold(para, mtextEditFullRange(para)));
  const paraRaw = serializeMtextEdit(paraEdited);
  assert.equal(mtextPlainText(paraRaw), 'A\n');
  assert.equal(parseMtext(paraRaw).paragraphs.length, 2);
});

test('malformed markup is refused instead of rewritten', () => {
  for (const raw of ['\\Cabc;x', '\\H2', 'x\\', '\\S1;x', '\\U+D800']) {
    const result = parseMtextEdit(raw);
    assert.equal(result.ok, false, raw);
    assert.equal(result.reason, 'malformed_markup');
    assert.ok(
      result.issues.some(issue => issue.code === 'mtext.malformed_code'),
      `malformed issue for ${raw}`,
    );
  }
});

test('empty text, empty ranges and out-of-range edits are refused', () => {
  const empty = parseDoc('');
  assert.equal(mtextEditPlain(empty), '');
  assert.equal(serializeMtextEdit(empty), '');
  assert.deepEqual(mtextEditFullRange(empty), { start: 0, end: 0 });
  expectReason(toggleMtextBold(empty, mtextEditFullRange(empty)), 'empty_selection');
  expectReason(toggleMtextBold(empty, { start: 0, end: 1 }), 'range_out_of_bounds');

  const doc = parseDoc('abc');
  expectReason(toggleMtextBold(doc, { start: 1, end: 1 }), 'empty_selection');
  expectReason(toggleMtextBold(doc, { start: 2, end: 1 }), 'range_out_of_bounds');
  expectReason(toggleMtextBold(doc, { start: -1, end: 2 }), 'range_out_of_bounds');
  expectReason(toggleMtextBold(doc, { start: 0, end: 4 }), 'range_out_of_bounds');
  expectReason(toggleMtextBold(doc, { start: 0, end: 1.5 }), 'range_out_of_bounds');

  // A range made only of a paragraph break has no styled character.
  const broken = parseDoc('\\P');
  assert.equal(mtextEditPlain(broken), '\n');
  expectReason(toggleMtextBold(broken, { start: 0, end: 1 }), 'no_text_in_range');
});

test('the selection helper never fabricates a selection', () => {
  assert.equal(mtextEditSelectionRange(0, 0), null);
  assert.equal(mtextEditSelectionRange(4, 2), null);
  assert.equal(mtextEditSelectionRange(-1, 2), null);
  assert.equal(mtextEditSelectionRange(0.5, 2), null);
  assert.equal(mtextEditSelectionRange(Number.NaN, 2), null);
  assert.equal(mtextEditSelectionRange(undefined, 2), null);
  assert.equal(mtextEditSelectionRange('1', 2), null);
  assert.deepEqual(mtextEditSelectionRange(1, 3), { start: 1, end: 3 });
  // No selection means no range, and an empty range is an explicit refusal.
  assert.equal(mtextEditSelectionRange(2, 2), null);
  expectReason(
    applyMtextFormat(parseDoc('abc'), { start: 2, end: 2 }, { kind: 'toggle-emphasis', attr: 'bold' }),
    'empty_selection',
  );
});

test('clear formatting clears only the six editable character attributes', () => {
  const raw = '\\fArial|b1|i1;\\H2;\\L\\O\\K\\C1;X';
  const doc = parseDoc(raw);
  const cleared = editOk(clearMtextFormatting(doc, mtextEditFullRange(doc)));
  const run = parseMtext(serializeMtextEdit(cleared)).paragraphs[0].runs[0];
  assert.equal(run.text, 'X');
  assert.equal(run.bold, false);
  assert.equal(run.italic, false);
  assert.equal(run.underline, false);
  assert.equal(run.overline, false);
  assert.equal(run.strike, false);
  assert.equal(run.color, null);
  assert.equal(run.font, 'Arial');
  assert.deepEqual(run.height, { kind: 'absolute', value: 2 });
});

test('clear formatting on a subrange leaves the other segment untouched', () => {
  const raw = '{\\L\\O\\K\\C1;AB}{\\L\\C2;CD}';
  const doc = parseDoc(raw);
  assert.equal(mtextEditPlain(doc), 'ABCD');
  const cleared = editOk(clearMtextFormatting(doc, { start: 2, end: 4 }));
  const styles = charStyles(serializeMtextEdit(cleared));
  assert.equal(styles.length, 4);
  assert.ok(
    styles.slice(0, 2).every(entry =>
      entry.underline && entry.overline && entry.strike &&
      entry.color && entry.color.kind === 'aci' && entry.color.index === 1),
    'the unselected segment keeps its decoration and colour',
  );
  assert.ok(
    styles.slice(2).every(entry =>
      !entry.underline && !entry.overline && !entry.strike && entry.color === null),
    'the selected segment loses only the character attributes',
  );
  assert.equal(mtextPlainText(serializeMtextEdit(cleared)), 'ABCD');
});

test('bold toggle preserves the declared font family', () => {
  const doc = parseDoc('\\fArial|b1;Hi');
  const off = editOk(toggleMtextBold(doc, mtextEditFullRange(doc)));
  const run = parseMtext(serializeMtextEdit(off)).paragraphs[0].runs[0];
  assert.equal(run.text, 'Hi');
  assert.equal(run.font, 'Arial');
  assert.equal(run.bold, false);
});

test('ranges count UTF-16 units of the decoded text and refuse to split an escape', () => {
  const cjk = String.fromCodePoint(0x4e2d);
  const doc = parseDoc('A\\U+4E2DX');
  assert.equal(mtextEditPlain(doc), `A${cjk}X`);
  const edited = editOk(toggleMtextItalic(doc, { start: 1, end: 2 }));
  const serialized = serializeMtextEdit(edited);
  assert.equal(mtextPlainText(serialized), `A${cjk}X`);
  assert.deepEqual(charStyles(serialized).map(entry => entry.italic), [false, true, false]);

  // An astral escape is two UTF-16 units; a boundary inside it is refused.
  const astral = parseDoc('A\\U+1F600X');
  const emoji = String.fromCodePoint(0x1f600);
  assert.equal(mtextEditPlain(astral), `A${emoji}X`);
  expectReason(toggleMtextBold(astral, { start: 2, end: 3 }), 'split_atom');
  const astralEdited = editOk(toggleMtextBold(astral, { start: 0, end: 4 }));
  assert.equal(mtextPlainText(serializeMtextEdit(astralEdited)), `A${emoji}X`);
});

test('the module source carries no hardcoded copy or product name', () => {
  assert.equal(/[\u3400-\u9fff]/.test(MODULE_SOURCE), false);
  assert.equal(/autocad|2024/i.test(MODULE_SOURCE), false);
});
